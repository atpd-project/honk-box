#!/usr/bin/env python3
"""Real Windows TUN (--tun) end-to-end smoke test & TUN benchmark for `honk-box.exe`.

Exercises the full userspace TUN datapath on an elevated Windows runner without
touching the host default route (no `--auto-route`):
  Windows TCP/IP -> Wintun driver -> vendor/tun-rs -> honk-netstack ->
  RouterFlowSink -> honk-outbound (SOCKS5) -> local TCP backend.

When `--bench` (and optionally `--sing-box <path>`) is passed, also benchmarks
1-stream download, 4-stream parallel download, 1-stream upload, RTT p50/p99,
and peak working-set memory against `sing-box.exe` (Go stack, MTU 9000).
`--baseline-exe` adds a second honk-box build to compare on the same runner.
Every engine runs once per round and the order rotates, so neither position nor
drift of the runner favours one of them.
"""

import argparse
import contextlib
import hashlib
import json
import os
import platform
import shutil
import socket
import ssl
import statistics
import struct
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

BULK_CHUNK = bytes(range(256)) * 1024  # 256 KiB reusable chunk


def start_socks5_backend():
    """Minimal no-auth SOCKS5 TCP backend supporting echo, bulk download/upload, and RTT ping."""
    srv = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    srv.bind(("127.0.0.1", 0))
    srv.listen(64)
    port = srv.getsockname()[1]
    stop = threading.Event()
    handled = {"count": 0}

    def recv_exact(conn, n):
        buf = bytearray()
        while len(buf) < n:
            chunk = conn.recv(n - len(buf))
            if not chunk:
                raise EOFError("unexpected EOF")
            buf.extend(chunk)
        return bytes(buf)

    def handle_client(conn):
        try:
            conn.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
            conn.settimeout(30.0)
            hdr = recv_exact(conn, 2)
            if hdr[0] != 5:
                return
            _methods = recv_exact(conn, hdr[1])
            conn.sendall(b"\x05\x00")
            req = recv_exact(conn, 4)
            if req[0] != 5 or req[1] != 1:
                return
            atyp = req[3]
            if atyp == 1:
                _ = recv_exact(conn, 4)
            elif atyp == 3:
                dlen = recv_exact(conn, 1)[0]
                _ = recv_exact(conn, dlen)
            elif atyp == 4:
                _ = recv_exact(conn, 16)
            else:
                return
            dst_port = struct.unpack("!H", recv_exact(conn, 2))[0]
            conn.sendall(b"\x05\x00\x00\x01\x00\x00\x00\x00\x00\x00")
            handled["count"] += 1

            if dst_port == 8081:
                # Bulk download: client sends 8-byte u64 total_bytes, server streams it back.
                (total_bytes,) = struct.unpack("!Q", recv_exact(conn, 8))
                mv = memoryview(BULK_CHUNK)
                rem = total_bytes
                while rem > 0:
                    n = min(rem, len(mv))
                    conn.sendall(mv[:n])
                    rem -= n
            elif dst_port == 8082:
                # Bulk upload: drain until EOF, then reply with 8-byte u64 received byte count.
                total = 0
                buf = bytearray(256 * 1024)
                mv = memoryview(buf)
                while True:
                    n = conn.recv_into(mv)
                    if n == 0:
                        break
                    total += n
                conn.sendall(struct.pack("!Q", total))
            elif dst_port == 8083:
                # 1-byte RTT ping-pong.
                while True:
                    b = conn.recv(1)
                    if not b:
                        break
                    conn.sendall(b)
            else:
                # Default (port 8080): echo every byte back.
                while True:
                    data = conn.recv(65536)
                    if not data:
                        break
                    conn.sendall(data)
        except Exception:
            pass
        finally:
            try:
                conn.close()
            except Exception:
                pass

    def accept_loop():
        srv.settimeout(0.5)
        while not stop.is_set():
            try:
                conn, _ = srv.accept()
            except socket.timeout:
                continue
            except OSError:
                break
            threading.Thread(target=handle_client, args=(conn,), daemon=True).start()

    thread = threading.Thread(target=accept_loop, daemon=True)
    thread.start()
    return port, stop, srv, handled


def _adapter_state(adapter_name: str) -> str | None:
    try:
        proc = subprocess.run(
            ["netsh", "interface", "show", "interface"],
            capture_output=True,
            encoding="utf-8",
            errors="replace",
            timeout=10,
        )
    except subprocess.TimeoutExpired:
        return ""
    if proc.returncode != 0:
        return ""
    target = adapter_name.casefold()
    for line in proc.stdout.splitlines():
        parts = line.strip().split(None, 3)
        if len(parts) == 4 and parts[3].strip().casefold() == target:
            return parts[1].casefold()
    return None


def wait_for_adapter(adapter_name: str, timeout_s: float = 45.0) -> None:
    deadline = time.monotonic() + timeout_s
    while time.monotonic() < deadline:
        if _adapter_state(adapter_name) == "connected":
            return
        time.sleep(0.3)
    raise RuntimeError(f"Windows TUN adapter '{adapter_name}' did not come Up within {timeout_s}s")


def wait_for_adapter_gone(adapter_name: str, timeout_s: float = 35.0) -> None:
    deadline = time.monotonic() + timeout_s
    while time.monotonic() < deadline:
        if _adapter_state(adapter_name) is None:
            return
        time.sleep(0.3)


def query_peak_working_set_mib(pid: int) -> float | None:
    try:
        proc = subprocess.run(
            [
                "powershell",
                "-NoProfile",
                "-Command",
                f"$p = Get-Process -Id {pid} -ErrorAction SilentlyContinue; "
                f"if ($p) {{ [Math]::Round($p.PeakWorkingSet64 / 1MB, 2) }}",
            ],
            capture_output=True,
            encoding="utf-8",
            errors="replace",
            timeout=10,
        )
        val = proc.stdout.strip()
        return float(val) if val else None
    except Exception:
        return None


def verify_icmp_echo(target_ip: str) -> None:
    proc = subprocess.run(
        ["ping", "-n", "2", "-w", "2000", target_ip],
        capture_output=True,
        encoding="utf-8",
        errors="replace",
        timeout=15,
    )
    if proc.returncode != 0:
        raise RuntimeError(
            f"ICMP ping to {target_ip} failed (rc={proc.returncode}):\n{proc.stdout}\n{proc.stderr}"
        )
    print(f"[PASS] ICMP echo to {target_ip} succeeded")


def verify_tcp_echo(target_ip: str, target_port: int, payload_bytes: int = 512 * 1024) -> str:
    payload = os.urandom(payload_bytes)
    expected_sha = hashlib.sha256(payload).hexdigest()

    sock = socket.create_connection((target_ip, target_port), timeout=15.0)
    try:
        sock.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
        sock.settimeout(20.0)

        received = bytearray()

        def reader():
            while len(received) < payload_bytes:
                chunk = sock.recv(65536)
                if not chunk:
                    break
                received.extend(chunk)

        t = threading.Thread(target=reader, daemon=True)
        t.start()
        sock.sendall(payload)
        t.join(timeout=20.0)

        if len(received) != payload_bytes:
            raise RuntimeError(
                f"TCP echo short read: got {len(received)} / {payload_bytes} bytes"
            )
        actual_sha = hashlib.sha256(received).hexdigest()
        if actual_sha != expected_sha:
            raise RuntimeError(
                f"TCP echo SHA-256 mismatch: expected {expected_sha}, got {actual_sha}"
            )
    finally:
        sock.close()
    print(f"[PASS] TCP echo through Windows TUN ({payload_bytes} bytes, sha256={expected_sha[:12]})")
    return expected_sha[:12]


def run_bulk_download_once(peer_ip: str, total_bytes: int) -> float:
    sock = socket.create_connection((peer_ip, 8081), timeout=15.0)
    try:
        sock.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
        sock.settimeout(30.0)
        buf = bytearray(256 * 1024)
        mv = memoryview(buf)
        t0 = time.perf_counter()
        sock.sendall(struct.pack("!Q", total_bytes))
        got = 0
        while got < total_bytes:
            n = sock.recv_into(mv)
            if n == 0:
                raise RuntimeError(f"download EOF at {got}/{total_bytes}")
            got += n
        dt = time.perf_counter() - t0
        return (total_bytes / (1024 * 1024)) / max(dt, 1e-6)
    finally:
        sock.close()


def run_par4_download_once(peer_ip: str, per_stream_bytes: int) -> float:
    errors: list[Exception] = []

    def worker():
        try:
            run_bulk_download_once(peer_ip, per_stream_bytes)
        except Exception as exc:
            errors.append(exc)

    t0 = time.perf_counter()
    threads = [threading.Thread(target=worker) for _ in range(4)]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    dt = time.perf_counter() - t0
    if errors:
        raise errors[0]
    total_mb = (4 * per_stream_bytes) / (1024 * 1024)
    return total_mb / max(dt, 1e-6)


def run_bulk_upload_once(peer_ip: str, total_bytes: int) -> float:
    sock = socket.create_connection((peer_ip, 8082), timeout=15.0)
    try:
        sock.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
        sock.settimeout(30.0)
        mv = memoryview(BULK_CHUNK)
        t0 = time.perf_counter()
        rem = total_bytes
        while rem > 0:
            n = min(rem, len(mv))
            sock.sendall(mv[:n])
            rem -= n
        sock.shutdown(socket.SHUT_WR)
        ack = bytearray()
        while len(ack) < 8:
            c = sock.recv(8 - len(ack))
            if not c:
                raise RuntimeError("upload ack EOF")
            ack.extend(c)
        (got,) = struct.unpack("!Q", ack)
        if got != total_bytes:
            raise RuntimeError(f"upload short count: {got}/{total_bytes}")
        dt = time.perf_counter() - t0
        return (total_bytes / (1024 * 1024)) / max(dt, 1e-6)
    finally:
        sock.close()


def run_rtt_bench(peer_ip: str, iters: int = 150) -> tuple[float, float]:
    sock = socket.create_connection((peer_ip, 8083), timeout=15.0)
    try:
        sock.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
        sock.settimeout(15.0)
        # Warmup
        for _ in range(10):
            sock.sendall(b"x")
            if sock.recv(1) != b"x":
                raise RuntimeError("RTT warmup failed")
        samples_ms: list[float] = []
        for _ in range(iters):
            t0 = time.perf_counter()
            sock.sendall(b"p")
            if sock.recv(1) != b"p":
                raise RuntimeError("RTT pong failed")
            samples_ms.append((time.perf_counter() - t0) * 1000.0)
        samples_ms.sort()
        p50 = samples_ms[len(samples_ms) // 2]
        p99 = samples_ms[min(len(samples_ms) - 1, int(len(samples_ms) * 0.99))]
        return p50, p99
    finally:
        sock.close()


def cpu_name() -> str:
    try:
        import winreg

        with winreg.OpenKey(
            winreg.HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0"
        ) as key:
            return str(winreg.QueryValueEx(key, "ProcessorNameString")[0]).strip()
    except (ImportError, OSError):
        return platform.processor() or "unknown"


def measure_round(peer_ip: str, pid: int, bulk_mb: int, par4_mb: int, rtt_iters: int = 150) -> dict:
    run_bulk_download_once(peer_ip, 4 * 1024 * 1024)  # warmup
    p50_ms, p99_ms = run_rtt_bench(peer_ip, iters=rtt_iters)
    return {
        "dl_1s": run_bulk_download_once(peer_ip, bulk_mb * 1024 * 1024),
        "dl_4s": run_par4_download_once(peer_ip, par4_mb * 1024 * 1024),
        "ul_1s": run_bulk_upload_once(peer_ip, bulk_mb * 1024 * 1024),
        "rtt_p50": p50_ms,
        "rtt_p99": p99_ms,
        "peak_mem": query_peak_working_set_mib(pid),
    }


def run_rounds(engines: list[tuple[str, object]], rounds: int, optional: set[str]) -> dict[str, list[dict]]:
    """Measures each `(label, measure)` once per round, rotating which one goes first."""
    samples: dict[str, list[dict]] = {label: [] for label, _ in engines}
    for index in range(rounds):
        shift = index % len(engines)
        for label, measure in engines[shift:] + engines[:shift]:
            if label not in samples:
                continue
            try:
                sample = measure()
            except Exception as exc:
                if label not in optional:
                    raise
                print(f"[WARN] {label} skipped: {exc}", file=sys.stderr)
                del samples[label]
                continue
            samples[label].append(sample)
            print(
                f"[BENCH] round {index + 1}/{rounds} {label}: 1s DL={sample['dl_1s']:.0f} "
                f"4s DL={sample['dl_4s']:.0f} 1s UL={sample['ul_1s']:.0f} MB/s | "
                f"RTT p50={sample['rtt_p50']:.3f}ms | PeakMem={sample['peak_mem']} MiB",
                flush=True,
            )
    return samples


def summarize(label: str, rounds: list[dict]) -> dict:
    def median(key: str, digits: int) -> float:
        return round(statistics.median(r[key] for r in rounds), digits)

    peaks = [r["peak_mem"] for r in rounds if r["peak_mem"] is not None]
    return {
        "engine": label,
        "dl_1s_mbs": median("dl_1s", 2),
        "dl_4s_mbs": median("dl_4s", 2),
        "ul_1s_mbs": median("ul_1s", 2),
        "rtt_p50_ms": median("rtt_p50", 3),
        "rtt_p99_ms": median("rtt_p99", 3),
        "peak_mem_mib": max(peaks) if peaks else None,
        "dl_1s_runs": [round(r["dl_1s"], 2) for r in rounds],
        "dl_4s_runs": [round(r["dl_4s"], 2) for r in rounds],
        "ul_1s_runs": [round(r["ul_1s"], 2) for r in rounds],
    }


def paired_delta(ours: list[float], theirs: list[float]) -> str:
    """Median and range of the per-round difference, in percent."""
    deltas = [(a / b - 1) * 100 for a, b in zip(ours, theirs, strict=True)]
    return f"{statistics.median(deltas):+.1f}% ({min(deltas):+.0f}..{max(deltas):+.0f})"


def render_bench_markdown(bench_results: list[dict], cpu: str) -> str:
    rounds = len(bench_results[0]["dl_1s_runs"])
    lines = [
        "### Windows TUN Performance (MTU 9000)",
        "",
        f"Runner: `{cpu}`, {os.cpu_count()} vCPU. Median of {rounds} rounds, engine order rotated.",
        "",
        "| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |",
        "| --- | ---: | ---: | ---: | ---: | ---: |",
    ]
    for r in bench_results:
        mem_s = f"{r['peak_mem_mib']:.2f}" if r["peak_mem_mib"] is not None else "-"
        lines.append(
            f"| **{r['engine']}** | {r['dl_1s_mbs']:.2f} | {r['dl_4s_mbs']:.2f} | "
            f"{r['ul_1s_mbs']:.2f} | {r['rtt_p50_ms']:.3f} / {r['rtt_p99_ms']:.3f} | {mem_s} |"
        )
    honk, *others = bench_results
    if others:
        lines.extend([
            "",
            f"`{honk['engine']}` against each engine, paired by round: median (min..max).",
            "",
            "| Against | 1-Stream DL | 4-Stream DL | 1-Stream UL |",
            "| --- | ---: | ---: | ---: |",
        ])
        for other in others:
            cells = " | ".join(
                paired_delta(honk[key], other[key]) for key in ("dl_1s_runs", "dl_4s_runs", "ul_1s_runs")
            )
            lines.append(f"| {other['engine']} | {cells} |")
    lines.append("")
    return "\n".join(lines)


def write_summary(rows: list[tuple[str, str, str]], bench_md: str = "") -> None:
    summary_path = os.environ.get("GITHUB_STEP_SUMMARY")
    if not summary_path:
        return
    lines = [
        "### E2E (Windows / TUN)",
        "",
        "| Check | Status | Detail |",
        "| --- | --- | --- |",
    ]
    for name, status, detail in rows:
        lines.append(f"| {name} | {status} | {detail} |")
    lines.append("")
    if bench_md:
        lines.append(bench_md)
    with open(summary_path, "a", encoding="utf-8") as f:
        f.write("\n".join(lines))


def run_singbox_tun_bench(
    singbox_exe: Path,
    adapter_name: str,
    tun_ip: str,
    peer_ip: str,
    socks_port: int,
    stack: str | None,
    label: str,
    tmpdir: Path,
    bulk_mb: int,
    par4_mb: int,
) -> dict:
    tun_inbound: dict = {
        "type": "tun",
        "tag": "tun-in",
        "interface_name": adapter_name,
        "address": [f"{tun_ip}/24"],
        "mtu": 9000,
        "auto_route": False,
        "strict_route": False,
    }
    if stack is not None:
        tun_inbound["stack"] = stack
    cfg = {
        "log": {"level": "warn"},
        "inbounds": [tun_inbound],
        "outbounds": [
            {
                "type": "socks",
                "tag": "socks-echo",
                "server": "127.0.0.1",
                "server_port": socks_port,
            }
        ],
        "route": {"final": "socks-echo"},
    }
    slug = (stack or "go").replace("-", "_")
    cfg_path = tmpdir / f"singbox_{slug}.json"
    log_path = tmpdir / f"singbox_{slug}.log"
    cfg_path.write_text(json.dumps(cfg, indent=2), encoding="utf-8")

    log_file = open(log_path, "wb")
    proc = subprocess.Popen(
        [str(singbox_exe), "run", "--disable-color", "-c", str(cfg_path)],
        stdout=log_file,
        stderr=subprocess.STDOUT,
    )
    try:
        wait_for_adapter(adapter_name, timeout_s=20.0)
        time.sleep(0.5)
        verify_tcp_echo(peer_ip, 8080, payload_bytes=512 * 1024)
        return measure_round(peer_ip, proc.pid, bulk_mb=bulk_mb, par4_mb=par4_mb)
    except Exception:
        log_file.flush()
        try:
            print(f"=== {label} log ===", file=sys.stderr)
            print(log_path.read_text(encoding="utf-8", errors="replace"), file=sys.stderr)
        except Exception:
            pass
        raise
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait(timeout=5)
        log_file.close()
        wait_for_adapter_gone(adapter_name, timeout_s=15.0)


@contextlib.contextmanager
def honk_tun(honk_exe: Path, adapter: str, tun_ip: str, socks_port: int, tmpdir: Path, log_level: str):
    """Runs `honk_exe --tun` until the block ends, printing its log if the block fails."""
    cfg_path = tmpdir / "config.json"
    log_path = tmpdir / "honk.log"
    cfg = {
        "outbounds": [
            {
                "tag": "socks-echo",
                "type": "socks",
                "server": "127.0.0.1",
                "server_port": socks_port,
            }
        ],
        "route": {"final": "socks-echo"},
    }
    cfg_path.write_text(json.dumps(cfg, indent=2), encoding="utf-8")
    with open(log_path, "wb") as log_file:
        proc = subprocess.Popen(
            [
                str(honk_exe),
                "--config",
                str(cfg_path),
                "--tun",
                "--tun-name",
                adapter,
                "--tun-ip",
                tun_ip,
                "--outbound",
                "socks-echo",
            ],
            stdout=log_file,
            stderr=subprocess.STDOUT,
            env={**os.environ, "RUST_LOG": log_level},
        )
        try:
            wait_for_adapter(adapter, timeout_s=20.0)
            time.sleep(0.5)
            yield proc
        except Exception:
            log_file.flush()
            print(f"=== {honk_exe} log ===", file=sys.stderr)
            print(log_path.read_text(encoding="utf-8", errors="replace"), file=sys.stderr)
            raise
        finally:
            proc.terminate()
            try:
                proc.wait(timeout=10)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait(timeout=5)
            wait_for_adapter_gone(adapter, timeout_s=15.0)


def verify_bulk_download(ip: str, host: str, size: int = 20_000_000) -> None:
    """Reads `size` bytes over HTTPS, enough for the network card to merge received packets."""
    context = ssl.create_default_context()
    with socket.create_connection((ip, 443), timeout=10.0) as raw:
        with context.wrap_socket(raw, server_hostname=host) as s:
            s.settimeout(30.0)
            path = f"/__down?bytes={size}"
            s.sendall(f"GET {path} HTTP/1.0\r\nHost: {host}\r\nUser-Agent: curl/8\r\n\r\n".encode())
            data = bytearray()
            while chunk := s.recv(65536):
                data += chunk
    head, _, body = bytes(data).partition(b"\r\n\r\n")
    status = head.split(b"\r\n")[0]
    # The server limits how often one address may ask; the TLS exchange has passed by then.
    if b" 200" in status and len(body) != size:
        raise OSError(f"got {len(body)} of {size} bytes")
    result = "PASS" if b" 200" in status else "SKIP"
    print(f"[{result}] HTTPS download: {status.decode(errors='replace')}, {len(body)} bytes")


def verify_direct_stays_off_tun(
    honk_exe: Path, tmpdir: Path, target: str = "1.1.1.1", bridge: bool = False
) -> None:
    """Route one public address into an auto-routed TUN and reach it through `direct`.

    With `bridge`, through a `bridge` outbound, whose packets WinDivert carries.

    honk's own direct sockets must leave by the physical interface; sent back into the TUN they
    loop and no reply ever arrives.
    """
    kind = "bridge" if bridge else "direct"
    adapter, tun_ip = f"honk-{kind}", "198.18.10.1" if bridge else "198.18.9.1"
    bulk_host = "speed.cloudflare.com"
    targets = [target]
    if bridge:
        targets.append(socket.getaddrinfo(bulk_host, 443, socket.AF_INET)[0][4][0])
    cfg = {
        "inbounds": [
            {
                "type": "tun",
                "tag": "tun-in",
                "interface_name": adapter,
                "address": [f"{tun_ip}/30"],
                "auto_route": True,
                "route_address": [f"{address}/32" for address in targets],
            }
        ],
        "outbounds": [{"type": kind, "tag": kind}],
        "route": {"final": kind},
    }
    cfg_path = tmpdir / f"{kind}.json"
    log_path = tmpdir / f"{kind}.log"
    cfg_path.write_text(json.dumps(cfg, indent=2), encoding="utf-8")
    with open(log_path, "wb") as log_file:
        proc = subprocess.Popen(
            [str(honk_exe), "--config", str(cfg_path)],
            stdout=log_file,
            stderr=subprocess.STDOUT,
            env={**os.environ, "RUST_LOG": "info,honk_tun=debug"},
        )
        try:
            wait_for_adapter(adapter)
            time.sleep(2.0)
            failures = []
            try:
                # A bridge loads its driver first.
                with socket.create_connection((target, 80), timeout=30.0 if bridge else 10.0) as s:
                    if s.getsockname()[0] != tun_ip:
                        failures.append(f"TCP left from {s.getsockname()[0]}, not through the TUN")
                    s.sendall(b"HEAD / HTTP/1.0\r\n\r\n")
                    if not s.recv(64).startswith(b"HTTP/"):
                        failures.append("TCP: no HTTP reply")
            except OSError as err:
                failures.append(f"TCP: {err}")
            query = struct.pack("!6H", 0x4242, 0x0100, 1, 0, 0, 0) + b"\x07example\x03com\0\0\1\0\1"
            with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as s:
                s.settimeout(3.0)
                s.connect((target, 53))
                if s.getsockname()[0] != tun_ip:
                    failures.append(f"UDP left from {s.getsockname()[0]}, not through the TUN")
                for attempt in range(3):
                    s.send(query)
                    try:
                        if s.recv(512)[:2] == query[:2]:
                            break
                    except OSError as err:
                        if attempt == 2:
                            failures.append(f"UDP: {err}")
            if bridge:
                for attempt in range(3):
                    try:
                        verify_bulk_download(targets[1], bulk_host)
                        break
                    except OSError as err:
                        if attempt == 2:
                            failures.append(f"bulk download: {err}")
                # A flow the bridge refuses connects directly and works just as well.
                log = log_path.read_text(encoding="utf-8", errors="replace").splitlines()
                for flow in (("Tcp", f"{target}:80"), ("Udp", f"{target}:53"), ("Tcp", f"{targets[1]}:443")):
                    if not any("flow is bridged" in line and all(part in line for part in flow) for line in log):
                        failures.append(f"{' '.join(flow)} was not bridged")
            if failures:
                log_file.flush()
                print(log_path.read_text(encoding="utf-8", errors="replace")[-8000:], file=sys.stderr)
                raise RuntimeError(f"{kind} traffic through the TUN failed: " + "; ".join(failures))
            print(f"[PASS] {kind} TCP and UDP to {target} through the TUN did not loop")
        finally:
            proc.kill()
            proc.wait(timeout=10)
            wait_for_adapter_gone(adapter, timeout_s=15.0)


def start_dns_backend(name: str, answer: str) -> tuple[int, socket.socket]:
    """UDP DNS server that knows one A record and fails every other name."""
    labels = b"".join(bytes([len(label)]) + label.encode() for label in name.split(".")) + b"\0"
    record = b"\xc0\x0c\0\1\0\1\0\0\0\1\0\4" + socket.inet_aton(answer)
    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    sock.bind(("127.0.0.1", 0))

    def serve() -> None:
        while True:
            try:
                query, peer = sock.recvfrom(4096)
            except ConnectionResetError:
                continue
            except OSError:
                return
            end = query.index(b"\0", 12) + 5
            asked, kind = query[12 : end - 4], query[end - 4 : end - 2]
            known = asked.lower() == labels
            answers = [record] if known and kind == b"\0\1" else []
            header = struct.pack("!BB4H", 0x81, 0x80 if known else 0x82, 1, len(answers), 0, 0)
            sock.sendto(query[:2] + header + query[12:end] + b"".join(answers), peer)

    threading.Thread(target=serve, daemon=True).start()
    return sock.getsockname()[1], sock


def verify_system_dns_is_hijacked(honk_exe: Path, tmpdir: Path) -> None:
    """Look a name up with the Windows resolver; only honk's own DNS server knows it.

    Other names fail there and only a test range is routed, so the runner keeps its network.
    """
    adapter, name, sentinel = "honk-dns", "sentinel.honk-e2e.example", "198.51.100.42"
    dns_port, dns_sock = start_dns_backend(name, sentinel)
    cfg = {
        "dns": {
            "servers": [
                {"tag": "mock", "type": "udp", "server": "127.0.0.1", "server_port": dns_port}
            ],
            "final": "mock",
        },
        "inbounds": [
            {
                "type": "tun",
                "tag": "tun-in",
                "interface_name": adapter,
                "address": ["198.18.10.1/30"],
                "auto_route": True,
                "route_address": ["198.51.100.0/24"],
            }
        ],
        "outbounds": [{"type": "direct", "tag": "direct"}],
        "route": {"rules": [{"port": 53, "action": "hijack-dns"}], "final": "direct"},
    }
    cfg_path = tmpdir / "dns.json"
    log_path = tmpdir / "dns.log"
    cfg_path.write_text(json.dumps(cfg, indent=2), encoding="utf-8")
    with contextlib.closing(dns_sock), open(log_path, "wb") as log_file:
        proc = subprocess.Popen(
            [str(honk_exe), "--config", str(cfg_path)], stdout=log_file, stderr=subprocess.STDOUT
        )
        try:
            wait_for_adapter(adapter)
            deadline = time.monotonic() + 15.0
            while True:
                try:
                    found = socket.gethostbyname(name)
                except OSError as err:
                    found = str(err)
                if found == sentinel:
                    break
                if time.monotonic() >= deadline:
                    log_file.flush()
                    print(log_path.read_text(encoding="utf-8", errors="replace")[-8000:], file=sys.stderr)
                    raise RuntimeError(f"system DNS did not go through honk: {name} gave {found}")
                time.sleep(1.0)
            print(f"[PASS] System DNS went through honk: {name} is {found}")
        finally:
            proc.kill()
            proc.wait(timeout=10)
            wait_for_adapter_gone(adapter, timeout_s=15.0)


def main() -> int:
    parser = argparse.ArgumentParser(description="Windows real TUN (--tun) E2E smoke & benchmark")
    parser.add_argument("honk_exe", help="Path to honk-box.exe binary")
    parser.add_argument("--adapter", default="honk-e2e", help="Windows TUN adapter name")
    parser.add_argument("--tun-ip", default="198.18.0.1", help="TUN interface IPv4 address")
    parser.add_argument("--peer-ip", default="198.18.0.2", help="In-subnet peer IPv4 target")
    parser.add_argument("--sing-box", dest="singbox_exe", default=None, help="Optional path to sing-box.exe for TUN Go stack comparison")
    parser.add_argument("--only-bridge", action="store_true", help="Only run the `bridge` outbound check")
    parser.add_argument("--bench", action="store_true", help="Run throughput/latency/memory TUN benchmark")
    parser.add_argument("--bulk-mb", type=int, default=512, help="Per-stream bulk transfer size in MiB")
    parser.add_argument("--par4-mb", type=int, default=256, help="Per-stream parallel-4 transfer size in MiB")
    parser.add_argument("--rounds", type=int, default=12, help="Benchmark rounds; every engine runs once in each")
    parser.add_argument("--baseline-exe", default=None, help="Optional second honk-box.exe to benchmark against")
    parser.add_argument("--md-out", default=None, help="Optional Markdown report path")
    parser.add_argument("--json-out", default=None, help="Optional JSON report path")
    args = parser.parse_args()

    honk_exe = Path(args.honk_exe).resolve()
    if not honk_exe.is_file():
        print(f"ERROR: honk-box.exe not found at {honk_exe}", file=sys.stderr)
        return 1
    baseline_exe = Path(args.baseline_exe).resolve() if args.baseline_exe else None
    singbox_exe = Path(args.singbox_exe).resolve() if args.singbox_exe else None
    if args.bench:
        if args.rounds < 1:
            parser.error("--rounds must be at least 1")
        for exe in filter(None, (baseline_exe, singbox_exe)):
            if not exe.is_file():
                print(f"ERROR: {exe} not found", file=sys.stderr)
                return 1

    if args.only_bridge:
        with tempfile.TemporaryDirectory(prefix="honk-win-tun-e2e-") as tmpdir:
            verify_direct_stays_off_tun(honk_exe, Path(tmpdir), bridge=True)
        return 0

    socks_port, stop_srv, srv_sock, handled = start_socks5_backend()
    print(f"[INFO] Local SOCKS5 backend listening on 127.0.0.1:{socks_port}")

    with tempfile.TemporaryDirectory(prefix="honk-win-tun-e2e-") as tmpdir_s:
        tmpdir = Path(tmpdir_s)
        rows: list[tuple[str, str, str]] = []
        bench_results: list[dict] = []
        cpu = cpu_name()
        print(f"[runner] cpu={cpu} cores={os.cpu_count()}")

        def run_honk(exe: Path) -> dict:
            with honk_tun(exe, args.adapter, args.tun_ip, socks_port, tmpdir, "warn") as proc:
                return measure_round(args.peer_ip, proc.pid, args.bulk_mb, args.par4_mb)

        def run_singbox(adapter: str, stack: str | None, label: str) -> dict:
            return run_singbox_tun_bench(
                singbox_exe,
                adapter,
                args.tun_ip,
                args.peer_ip,
                socks_port,
                stack=stack,
                label=label,
                tmpdir=tmpdir,
                bulk_mb=args.bulk_mb,
                par4_mb=args.par4_mb,
            )

        try:
            log_level = "warn" if args.bench else "info,honk_tun=debug"
            with honk_tun(honk_exe, args.adapter, args.tun_ip, socks_port, tmpdir, log_level):
                print(f"[PASS] Windows TUN adapter '{args.adapter}' is Up")
                rows.append(("Windows TUN adapter bring-up", "PASS", f"`{args.adapter}` (`{args.tun_ip}/24`) Up"))
                verify_icmp_echo(args.peer_ip)
                rows.append(("ICMP echo (in-subnet peer)", "PASS", f"`ping {args.peer_ip}` replied"))
                sha12 = verify_tcp_echo(args.peer_ip, 8080, payload_bytes=512 * 1024)
                if handled["count"] < 1:
                    raise RuntimeError("SOCKS5 backend handled 0 connections")
                rows.append(("TCP 512 KiB echo via SOCKS5", "PASS", f"sha256=`{sha12}`, conns={handled['count']}"))

            if args.bench:
                engines = [("honk-box (honk-netstack)", lambda: run_honk(honk_exe))]
                if baseline_exe:
                    engines.append(("baseline honk-box", lambda: run_honk(baseline_exe)))
                gvisor = "sing-box (gVisor)"
                if singbox_exe:
                    # Ensure wintun.dll is available beside sing-box.exe.
                    src_dll = honk_exe.parent / "wintun.dll"
                    dst_dll = singbox_exe.parent / "wintun.dll"
                    if src_dll.is_file() and not dst_dll.is_file():
                        shutil.copy2(src_dll, dst_dll)
                    go = "sing-box (Go stack)"
                    # An unset `stack` selects sing-tun's Go stack.
                    engines.append((go, lambda: run_singbox("sb-tun-go", None, go)))
                    engines.append((gvisor, lambda: run_singbox("sb-tun-gvisor", "gvisor", gvisor)))
                samples = run_rounds(engines, args.rounds, optional={gvisor})
                bench_results = [summarize(label, rounds) for label, rounds in samples.items()]
                rows.append(("TUN benchmark", "PASS", f"{args.rounds} rounds, {len(bench_results)} engines"))
        except Exception as exc:
            print(f"[FAIL] Windows TUN E2E failed: {exc}", file=sys.stderr)
            rows.append(("Windows TUN E2E", "FAIL", str(exc)))
            write_summary(rows)
            return 1

        if not args.bench:
            try:
                verify_direct_stays_off_tun(honk_exe, tmpdir)
                verify_direct_stays_off_tun(honk_exe, tmpdir, bridge=True)
            except Exception as exc:
                print(f"[FAIL] {exc}", file=sys.stderr)
                rows.append(("Direct traffic under auto_route", "FAIL", str(exc)))
                write_summary(rows)
                return 1
            rows.append(("Direct traffic under auto_route", "PASS", "TCP and UDP replies arrived"))
            try:
                verify_system_dns_is_hijacked(honk_exe, tmpdir)
            except Exception as exc:
                print(f"[FAIL] {exc}", file=sys.stderr)
                rows.append(("System DNS through hijack-dns", "FAIL", str(exc)))
                write_summary(rows)
                return 1
            rows.append(("System DNS through hijack-dns", "PASS", "the mock server's answer arrived"))

        bench_md = render_bench_markdown(bench_results, cpu) if bench_results else ""
        if args.md_out and bench_md:
            Path(args.md_out).parent.mkdir(parents=True, exist_ok=True)
            Path(args.md_out).write_text(bench_md, encoding="utf-8")
        if args.json_out and bench_results:
            Path(args.json_out).parent.mkdir(parents=True, exist_ok=True)
            Path(args.json_out).write_text(json.dumps(bench_results, indent=2), encoding="utf-8")

        print(f"[PASS] All Windows TUN checks passed (socks5_conns={handled['count']})")
        write_summary(rows, bench_md=bench_md)

    stop_srv.set()
    srv_sock.close()
    return 0


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""Official v314.03 bidirectional interop harness for honk-box Tsubasa.

Verifies three directions against official AFK-in-RL/tsubasa (tsubasa-tun) and
AFK-in-RL/yamabiko (yamabiko) v314.03 binaries:

1. honk-box Outbound (TsubasaHandler) <-> official tsubasa-tun v314.03 Server
   - obfs=none, obfs=tls and look=quic, the last also at 10% loss with --with-netem
   - HTTP 64 KiB + 4 MiB SHA-256 integrity over SOCKS5
   - UDP echo via honk-box SOCKS5 UDP ASSOCIATE, without loss also of a datagram longer than a packet
2. official yamabiko v314.03 Client <-> honk-box Inbound (TsubasaInbound)
   - obfs=none, obfs=tls and look=quic, the last also at 10% loss with --with-netem
   - HTTP 64 KiB + 4 MiB SHA-256 integrity via curl --socks5-hostname
   - UDP echo over SOCKS5, without loss also of a datagram longer than a packet
3. honk-box Outbound <-> honk-box Inbound under 10% bidirectional tc netem loss
   (enabled with --with-netem when running as root)
   - obfs=tls and look=quic: 4 MiB SHA-256 download completes cleanly without stall
   - UDP echo over SOCKS5
"""

from __future__ import annotations

import argparse
import hashlib
import http.server
import json
import os
import shutil
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time
import urllib.parse
from pathlib import Path
from typing import Sequence

PASSWORD = "honk-tsubasa-interop-v314-03-secret"
LOOK_SITE = "www.example.org"

UDP_PAYLOAD = b"tsubasa-socks5-udp-echo-v314.03"
# Longer than a packet. Official programs drop such a one if bit 6 of its first byte is set.
UDP_LONG_PAYLOAD = b"0123456789" * 300
PAYLOAD_64K = bytes((i * 31 + 17) & 0xFF for i in range(64 * 1024))
PAYLOAD_64K_SHA256 = hashlib.sha256(PAYLOAD_64K).hexdigest()

PAYLOAD_4M_BLOCK = bytes((i * 73 + 41) & 0xFF for i in range(64 * 1024))
PAYLOAD_4M_BLOCKS = 64  # 64 * 64 KiB = 4 MiB
PAYLOAD_4M_LEN = len(PAYLOAD_4M_BLOCK) * PAYLOAD_4M_BLOCKS
_h4m = hashlib.sha256()
for _ in range(PAYLOAD_4M_BLOCKS):
    _h4m.update(PAYLOAD_4M_BLOCK)
PAYLOAD_4M_SHA256 = _h4m.hexdigest()


class TargetHTTPHandler(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def do_GET(self) -> None:
        parsed = urllib.parse.urlparse(self.path)
        if parsed.path == "/64k":
            self.send_response(200)
            self.send_header("Content-Length", str(len(PAYLOAD_64K)))
            self.send_header("Connection", "close")
            self.end_headers()
            self.wfile.write(PAYLOAD_64K)
        elif parsed.path == "/4m":
            self.send_response(200)
            self.send_header("Content-Length", str(PAYLOAD_4M_LEN))
            self.send_header("Connection", "close")
            self.end_headers()
            for _ in range(PAYLOAD_4M_BLOCKS):
                self.wfile.write(PAYLOAD_4M_BLOCK)
        else:
            body = b"ok-tsubasa-interop"
            self.send_response(200)
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Connection", "close")
            self.end_headers()
            self.wfile.write(body)

    def log_message(self, format: str, *args: object) -> None:
        pass


class ReusableHTTPServer(http.server.ThreadingHTTPServer):
    allow_reuse_address = True
    daemon_threads = True


class UdpEchoServer:
    def __init__(self, bind_host: str = "0.0.0.0", bind_port: int = 0) -> None:
        self.sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.sock.bind((bind_host, bind_port))
        self.sock.settimeout(0.5)
        self.port = self.sock.getsockname()[1]
        self._stop = threading.Event()
        self._thread = threading.Thread(target=self._serve, daemon=True)

    def start(self) -> None:
        self._thread.start()

    def _serve(self) -> None:
        while not self._stop.is_set():
            try:
                data, addr = self.sock.recvfrom(65535)
            except socket.timeout:
                continue
            except OSError:
                break
            if data not in (UDP_PAYLOAD, UDP_LONG_PAYLOAD):
                print(f"  UDP echo target got {data[:64]!r}", flush=True)
                continue
            try:
                self.sock.sendto(data, addr)
            except OSError:
                break

    def close(self) -> None:
        self._stop.set()
        try:
            self.sock.close()
        except OSError:
            pass
        self._thread.join(timeout=2.0)


def wait_tcp(host: str, port: int, timeout: float = 15.0) -> None:
    deadline = time.monotonic() + timeout
    last_err: Exception | None = None
    while time.monotonic() < deadline:
        try:
            with socket.create_connection((host, port), timeout=0.5):
                return
        except OSError as exc:
            last_err = exc
            time.sleep(0.1)
    raise TimeoutError(f"TCP {host}:{port} did not open within {timeout}s (last error: {last_err})")


def dump_log_tail(label: str, path: Path, max_bytes: int = 8000) -> None:
    print(f"\n--- {label} ({path}) ---", file=sys.stderr, flush=True)
    if not path.exists():
        print("<missing>", file=sys.stderr, flush=True)
        return
    try:
        data = path.read_bytes()
        if len(data) > max_bytes:
            data = b"...[truncated]...\n" + data[-max_bytes:]
        sys.stderr.write(data.decode("utf-8", errors="replace"))
        if not data.endswith(b"\n"):
            sys.stderr.write("\n")
        sys.stderr.flush()
    except OSError as exc:
        print(f"<failed to read log: {exc}>", file=sys.stderr, flush=True)


def stop_process(proc: subprocess.Popen[bytes] | None) -> None:
    if proc is None:
        return
    if proc.poll() is None:
        proc.terminate()
        try:
            proc.wait(timeout=5.0)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait(timeout=5.0)


def curl_socks5_get(
    socks_host: str,
    socks_port: int,
    url: str,
    timeout: int = 45,
) -> bytes:
    cmd = [
        "curl",
        "-fsS",
        "--max-time",
        str(timeout),
        "--socks5-hostname",
        f"{socks_host}:{socks_port}",
        url,
    ]
    res = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
    if res.returncode != 0:
        err = res.stderr.decode("utf-8", errors="replace").strip()
        raise RuntimeError(f"curl failed (rc={res.returncode}) for {url} via {socks_host}:{socks_port}: {err}")
    return res.stdout


def print_report_cadence(label: str, honk_log: Path, offset: int, elapsed: float) -> None:
    """Print how often honk exchanged TALLYs and path Reports since `offset` in its log."""
    with open(honk_log, "rb") as f:
        f.seek(offset)
        data = f.read()
    counts = [(name, data.count(name.encode())) for name in ("tx TALLY", "rx TALLY", "tx Report", "rx ReportsWanted")]
    rates = ", ".join(f"{name} {n} ({n / max(elapsed, 1e-6):.1f}/s)" for name, n in counts)
    print(f"  [CADENCE] {label} 4 MiB over {elapsed:.2f}s: {rates}", flush=True)


def verify_http_downloads(
    label: str,
    socks_host: str,
    socks_port: int,
    target_host: str,
    http_port: int,
    honk_log: Path,
    timeout: int = 45,
    check_64k: bool = True,
) -> None:
    if check_64k:
        t0 = time.monotonic()
        body64 = curl_socks5_get(socks_host, socks_port, f"http://{target_host}:{http_port}/64k", timeout=timeout)
        dt64 = time.monotonic() - t0
        if len(body64) != len(PAYLOAD_64K):
            raise AssertionError(f"{label} 64k length mismatch: got {len(body64)}, expected {len(PAYLOAD_64K)}")
        got64 = hashlib.sha256(body64).hexdigest()
        if got64 != PAYLOAD_64K_SHA256:
            raise AssertionError(f"{label} 64k SHA-256 mismatch: got {got64}, expected {PAYLOAD_64K_SHA256}")
        print(f"  [PASS] {label} HTTP 64 KiB SHA-256 verified ({dt64:.2f}s)", flush=True)

    log_offset = honk_log.stat().st_size
    t0 = time.monotonic()
    try:
        body4m = curl_socks5_get(socks_host, socks_port, f"http://{target_host}:{http_port}/4m", timeout=timeout)
    finally:
        dt4m = time.monotonic() - t0
        print_report_cadence(label, honk_log, log_offset, dt4m)
    if len(body4m) != PAYLOAD_4M_LEN:
        raise AssertionError(f"{label} 4m length mismatch: got {len(body4m)}, expected {PAYLOAD_4M_LEN}")
    got4m = hashlib.sha256(body4m).hexdigest()
    if got4m != PAYLOAD_4M_SHA256:
        raise AssertionError(f"{label} 4m SHA-256 mismatch: got {got4m}, expected {PAYLOAD_4M_SHA256}")
    mbps = (PAYLOAD_4M_LEN * 8.0) / max(dt4m, 1e-6) / 1e6
    print(f"  [PASS] {label} HTTP 4 MiB SHA-256 verified ({dt4m:.2f}s, {mbps:.1f} Mbps)", flush=True)


def recv_exact(sock: socket.socket, n: int) -> bytes:
    buf = bytearray()
    while len(buf) < n:
        chunk = sock.recv(n - len(buf))
        if not chunk:
            raise EOFError(f"unexpected EOF after {len(buf)}/{n} bytes")
        buf.extend(chunk)
    return bytes(buf)


def verify_socks5_udp_echo(
    label: str,
    socks_host: str,
    socks_port: int,
    target_ip: str,
    target_port: int,
    payload: bytes = UDP_PAYLOAD,
    timeout: float = 10.0,
) -> None:
    ctrl = socket.create_connection((socks_host, socks_port), timeout=timeout)
    udp_sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    try:
        ctrl.settimeout(timeout)
        udp_sock.settimeout(timeout)
        udp_sock.bind(("127.0.0.1", 0))

        # SOCKS5 greeting: VER=5, NMETHODS=1, NO AUTH=0
        ctrl.sendall(b"\x05\x01\x00")
        resp = recv_exact(ctrl, 2)
        if resp != b"\x05\x00":
            raise RuntimeError(f"SOCKS5 auth negotiation failed: {resp!r}")

        # UDP ASSOCIATE: VER=5, CMD=3, RSV=0, ATYP=1, DST=0.0.0.0:0
        ctrl.sendall(b"\x05\x03\x00\x01\x00\x00\x00\x00\x00\x00")
        hdr = recv_exact(ctrl, 4)
        if hdr[0] != 0x05 or hdr[1] != 0x00:
            raise RuntimeError(f"SOCKS5 UDP ASSOCIATE rejected: {hdr!r}")
        atyp = hdr[3]
        if atyp == 0x01:
            bnd_ip = socket.inet_ntoa(recv_exact(ctrl, 4))
        elif atyp == 0x04:
            bnd_ip = socket.inet_ntop(socket.AF_INET6, recv_exact(ctrl, 16))
        elif atyp == 0x03:
            dlen = recv_exact(ctrl, 1)[0]
            bnd_ip = recv_exact(ctrl, dlen).decode("ascii")
        else:
            raise RuntimeError(f"SOCKS5 UDP ASSOCIATE unknown ATYP={atyp}")
        bnd_port = struct.unpack("!H", recv_exact(ctrl, 2))[0]
        relay_host = socks_host if bnd_ip in ("0.0.0.0", "::", "") else bnd_ip

        pkt = b"\x00\x00\x00\x01" + socket.inet_aton(target_ip) + struct.pack("!H", target_port) + payload

        last_err: Exception | None = None
        for attempt in range(3):
            udp_sock.sendto(pkt, (relay_host, bnd_port))
            try:
                reply, _ = udp_sock.recvfrom(65535)
                if len(reply) < 10 or reply[0:3] != b"\x00\x00\x00" or reply[3] != 0x01:
                    raise RuntimeError(f"invalid SOCKS5 UDP reply header: {reply[:10]!r}")
                reply_payload = reply[10:]
                if reply_payload != payload:
                    raise AssertionError(f"UDP echo mismatch: got {reply_payload[:64]!r}, expected {payload[:64]!r}")
                print(f"  [PASS] {label} SOCKS5 UDP echo of {len(payload)} bytes verified (attempt {attempt + 1})", flush=True)
                return
            except socket.timeout as exc:
                last_err = exc
        raise TimeoutError(f"{label} SOCKS5 UDP echo timed out after 3 attempts: {last_err}")
    finally:
        udp_sock.close()
        ctrl.close()


def write_honk_client_config(
    path: Path,
    socks_port: int,
    server_host: str,
    server_port: int,
    obfs_mode: str,
    fec: bool = True,
) -> None:
    node: dict[str, object] = {
        "tag": "tsubasa_out",
        "type": "tsubasa",
        "server": server_host,
        "server_port": server_port,
        "password": PASSWORD,
        "fec": fec,
        "streams": True,
    }
    if obfs_mode == "none":
        node["obfs"] = False
    elif obfs_mode == "tls":
        node["obfs"] = True
        node["obfs_prefix"] = "tls"
    elif obfs_mode == "quic":
        node["look"] = "quic"
        node["sni"] = LOOK_SITE
    else:
        raise ValueError(f"unsupported obfs_mode: {obfs_mode}")

    cfg = {
        "log": {"level": "debug"},
        "inbounds": [
            {"tag": "local_in", "type": "mixed", "listen": f"127.0.0.1:{socks_port}"},
        ],
        "outbounds": [
            node,
            {"tag": "proxy", "type": "selector", "outbounds": ["tsubasa_out"]},
        ],
        "route": {"final": "proxy"},
    }
    path.write_text(json.dumps(cfg, indent=2) + "\n", encoding="utf-8")


def write_honk_server_config(
    path: Path,
    listen_port: int,
    obfs_mode: str,
    fec: bool = True,
) -> None:
    inbound: dict[str, object] = {
        "tag": "tsubasa_in",
        "type": "tsubasa",
        "listen": f"127.0.0.1:{listen_port}",
        "password": PASSWORD,
        "fec": fec,
        "streams": True,
    }
    if obfs_mode in ("none", "quic"):
        inbound["obfs_prefix"] = "none"
    elif obfs_mode == "tls":
        inbound["obfs_prefix"] = "tls"
    else:
        raise ValueError(f"unsupported obfs_mode: {obfs_mode}")

    cfg = {
        "log": {"level": "debug"},
        "inbounds": [inbound],
        "outbounds": [
            {"tag": "direct", "type": "direct"},
        ],
        "route": {"final": "direct"},
    }
    path.write_text(json.dumps(cfg, indent=2) + "\n", encoding="utf-8")


def write_yamabiko_config(
    path: Path,
    socks_port: int,
    server_port: int,
    obfs_mode: str,
) -> None:
    look = ""
    if obfs_mode in ("none", "quic"):
        obfs_section = "[obfs]\nenabled = false\n"
    elif obfs_mode == "tls":
        obfs_section = '[obfs]\nenabled = true\nprefix = "tls"\n'
    else:
        raise ValueError(f"unsupported obfs_mode: {obfs_mode}")
    if obfs_mode == "quic":
        look = f'look = "quic"\nlook-name = "{LOOK_SITE}"\n'

    content = (
        f'password = "{PASSWORD}"\n'
        f'exits = ["lab=127.0.0.1:{server_port}"]\n'
        f'active = "lab"\n'
        f'mode = "proxy"\n'
        f'socks-listen = "127.0.0.1:{socks_port}"\n'
        f"verbose = true\n"
        f"{look}"
        f"\n"
        f"[fec]\n"
        f"enabled = true\n"
        f"\n"
        f"[streams]\n"
        f"tcp = true\n"
        f"udp = true\n"
        f"\n"
        f"{obfs_section}"
    )
    path.write_text(content, encoding="utf-8")


def honk_env() -> dict[str, str]:
    env = os.environ.copy()
    env["RUST_LOG"] = "info,honk_tsubasa=debug,honk_outbound=debug,honk_inbound=debug"
    return env


def start_logged(
    cmd: Sequence[str],
    log_path: Path,
    env: dict[str, str] | None = None,
) -> tuple[subprocess.Popen[bytes], object]:
    log_file = open(log_path, "wb")
    proc = subprocess.Popen(
        list(cmd),
        stdout=log_file,
        stderr=subprocess.STDOUT,
        env=env,
    )
    return proc, log_file


def modes(with_netem: bool) -> list[tuple[str, int]]:
    """What the client has the wire look like, and the loss in percent each way."""
    return [("none", 0), ("tls", 0), ("quic", 0), *([("quic", 10)] if with_netem else [])]


def run_direction_1(
    workdir: Path,
    honk_bin: str,
    tsubasa_tun_bin: str,
    http_port: int,
    udp_port: int,
    with_netem: bool,
) -> None:
    print("\n=== Direction 1: honk-box Outbound <-> official tsubasa-tun v314.03 Server ===", flush=True)
    server_port = 39900
    socks_port = 39901
    tun_ip = "10.252.0.1"

    server_log_path = workdir / "dir1_tsubasa_tun_server.log"
    server_env = os.environ.copy()
    server_env["TSUBASA_PASSWORD"] = PASSWORD

    server_cmd = [
        tsubasa_tun_bin,
        "-mode",
        "server",
        "-listen",
        f":{server_port}",
        "-tun",
        "lbts",
        "-tun-addr",
        f"{tun_ip}/24",
        "-fec",
        "-streams",
        "-firewall=false",
    ]

    server_proc: subprocess.Popen[bytes] | None = None
    server_log_f = None
    try:
        server_proc, server_log_f = start_logged(server_cmd, server_log_path, env=server_env)
        # Wait until tsubasa-tun brings up lbts with 10.252.0.1/24 so the local HTTP server is reachable on it.
        wait_tcp(tun_ip, http_port, timeout=15.0)
        if server_proc.poll() is not None:
            raise RuntimeError(f"tsubasa-tun exited early with code {server_proc.returncode}")

        for obfs_mode, loss in modes(with_netem):
            label = f"dir1[obfs={obfs_mode},loss={loss}%]"
            print(f"[RUN] {label}", flush=True)
            client_cfg = workdir / f"dir1_honk_client_{obfs_mode}_{loss}.json"
            client_data = workdir / f"dir1_honk_client_data_{obfs_mode}_{loss}"
            client_log_path = workdir / f"dir1_honk_client_{obfs_mode}_{loss}.log"
            write_honk_client_config(client_cfg, socks_port, "127.0.0.1", server_port, obfs_mode)

            client_proc: subprocess.Popen[bytes] | None = None
            client_log_f = None
            try:
                if loss:
                    apply_lo_udp_netem(server_port, loss_pct=loss)
                client_proc, client_log_f = start_logged(
                    [honk_bin, "--data-dir", str(client_data), "--config", str(client_cfg)],
                    client_log_path,
                    env=honk_env(),
                )
                wait_tcp("127.0.0.1", socks_port, timeout=15.0)
                verify_http_downloads(label, "127.0.0.1", socks_port, tun_ip, http_port, client_log_path)
                for payload in (UDP_PAYLOAD,) if loss else (UDP_PAYLOAD, UDP_LONG_PAYLOAD):
                    verify_socks5_udp_echo(label, "127.0.0.1", socks_port, tun_ip, udp_port, payload)
            except Exception:
                dump_log_tail(f"{label} honk-box client", client_log_path)
                dump_log_tail(f"{label} tsubasa-tun server", server_log_path)
                raise
            finally:
                if loss:
                    clear_lo_netem()
                stop_process(client_proc)
                if client_log_f is not None:
                    client_log_f.close()
    except Exception:
        dump_log_tail("dir1 tsubasa-tun server", server_log_path)
        raise
    finally:
        stop_process(server_proc)
        if server_log_f is not None:
            server_log_f.close()


def run_direction_2(
    workdir: Path,
    honk_bin: str,
    yamabiko_bin: str,
    http_port: int,
    udp_port: int,
    with_netem: bool,
) -> None:
    print("\n=== Direction 2: official yamabiko v314.03 Client <-> honk-box Inbound ===", flush=True)
    server_port = 39910
    socks_port = 39911

    for obfs_mode, loss in modes(with_netem):
        label = f"dir2[obfs={obfs_mode},loss={loss}%]"
        print(f"[RUN] {label}", flush=True)
        server_cfg = workdir / f"dir2_honk_server_{obfs_mode}_{loss}.json"
        server_data = workdir / f"dir2_honk_server_data_{obfs_mode}_{loss}"
        server_log_path = workdir / f"dir2_honk_server_{obfs_mode}_{loss}.log"
        write_honk_server_config(server_cfg, server_port, obfs_mode)

        client_cfg = workdir / f"dir2_yamabiko_{obfs_mode}_{loss}.toml"
        client_log_path = workdir / f"dir2_yamabiko_{obfs_mode}_{loss}.log"
        write_yamabiko_config(client_cfg, socks_port, server_port, obfs_mode)

        server_proc: subprocess.Popen[bytes] | None = None
        client_proc: subprocess.Popen[bytes] | None = None
        server_log_f = None
        client_log_f = None
        try:
            if loss:
                apply_lo_udp_netem(server_port, loss_pct=loss)
            server_proc, server_log_f = start_logged(
                [honk_bin, "--data-dir", str(server_data), "--config", str(server_cfg)],
                server_log_path,
                env=honk_env(),
            )
            time.sleep(0.5)
            if server_proc.poll() is not None:
                raise RuntimeError(f"honk-box server exited early with code {server_proc.returncode}")

            client_proc, client_log_f = start_logged(
                [yamabiko_bin, "-config", str(client_cfg)],
                client_log_path,
            )
            wait_tcp("127.0.0.1", socks_port, timeout=15.0)
            verify_http_downloads(label, "127.0.0.1", socks_port, "127.0.0.1", http_port, server_log_path)
            for payload in (UDP_PAYLOAD,) if loss else (UDP_PAYLOAD, UDP_LONG_PAYLOAD):
                verify_socks5_udp_echo(label, "127.0.0.1", socks_port, "127.0.0.1", udp_port, payload)
        except Exception:
            dump_log_tail(f"{label} honk-box server", server_log_path)
            dump_log_tail(f"{label} yamabiko client", client_log_path)
            raise
        finally:
            if loss:
                clear_lo_netem()
            stop_process(client_proc)
            stop_process(server_proc)
            if client_log_f is not None:
                client_log_f.close()
            if server_log_f is not None:
                server_log_f.close()


def apply_lo_udp_netem(udp_port: int, loss_pct: int = 10) -> None:
    subprocess.run(["tc", "qdisc", "del", "dev", "lo", "root"], check=False, stderr=subprocess.DEVNULL)
    subprocess.run(["tc", "qdisc", "add", "dev", "lo", "root", "handle", "1:", "prio"], check=True)
    subprocess.run(
        ["tc", "qdisc", "add", "dev", "lo", "parent", "1:3", "handle", "30:", "netem", "loss", f"{loss_pct}%"],
        check=True,
    )
    for field in ("dport", "sport"):
        subprocess.run(
            [
                "tc",
                "filter",
                "add",
                "dev",
                "lo",
                "protocol",
                "ip",
                "parent",
                "1:0",
                "prio",
                "3",
                "u32",
                "match",
                "ip",
                "protocol",
                "17",
                "0xff",
                "match",
                "ip",
                field,
                str(udp_port),
                "0xffff",
                "flowid",
                "1:3",
            ],
            check=True,
        )


def clear_lo_netem() -> None:
    subprocess.run(["tc", "qdisc", "del", "dev", "lo", "root"], check=False, stderr=subprocess.DEVNULL)


def run_direction_3(
    workdir: Path,
    honk_bin: str,
    http_port: int,
    udp_port: int,
    obfs_mode: str,
    with_netem: bool,
) -> None:
    print("\n=== Direction 3: honk-box Outbound <-> honk-box Inbound (10% bidirectional tc netem loss) ===", flush=True)
    if not with_netem:
        print("  [SKIP] --with-netem not enabled", flush=True)
        return
    if os.geteuid() != 0:
        raise RuntimeError("--with-netem requires root privileges for tc netem")
    if shutil.which("tc") is None:
        raise RuntimeError("--with-netem requires 'tc' (iproute2) in PATH")

    server_port = 39920
    socks_port = 39921
    label = f"dir3[honk<->honk,obfs={obfs_mode},loss=10%]"

    server_cfg = workdir / f"dir3_honk_server_{obfs_mode}.json"
    server_data = workdir / f"dir3_honk_server_data_{obfs_mode}"
    server_log_path = workdir / f"dir3_honk_server_{obfs_mode}.log"
    write_honk_server_config(server_cfg, server_port, obfs_mode, fec=True)

    client_cfg = workdir / f"dir3_honk_client_{obfs_mode}.json"
    client_data = workdir / f"dir3_honk_client_data_{obfs_mode}"
    client_log_path = workdir / f"dir3_honk_client_{obfs_mode}.log"
    write_honk_client_config(client_cfg, socks_port, "127.0.0.1", server_port, obfs_mode, fec=True)

    server_proc: subprocess.Popen[bytes] | None = None
    client_proc: subprocess.Popen[bytes] | None = None
    server_log_f = None
    client_log_f = None
    try:
        apply_lo_udp_netem(server_port, loss_pct=10)
        print(f"[RUN] {label} (UDP port {server_port} @ 10% bidirectional loss)", flush=True)

        server_proc, server_log_f = start_logged(
            [honk_bin, "--data-dir", str(server_data), "--config", str(server_cfg)],
            server_log_path,
            env=honk_env(),
        )
        time.sleep(0.5)
        if server_proc.poll() is not None:
            raise RuntimeError(f"honk-box server exited early with code {server_proc.returncode}")

        client_proc, client_log_f = start_logged(
            [honk_bin, "--data-dir", str(client_data), "--config", str(client_cfg)],
            client_log_path,
            env=honk_env(),
        )
        wait_tcp("127.0.0.1", socks_port, timeout=15.0)
        verify_http_downloads(label, "127.0.0.1", socks_port, "127.0.0.1", http_port, client_log_path, timeout=60, check_64k=False)
        verify_socks5_udp_echo(label, "127.0.0.1", socks_port, "127.0.0.1", udp_port)
    except Exception:
        dump_log_tail(f"{label} honk-box server", server_log_path)
        dump_log_tail(f"{label} honk-box client", client_log_path)
        raise
    finally:
        clear_lo_netem()
        stop_process(client_proc)
        stop_process(server_proc)
        if client_log_f is not None:
            client_log_f.close()
        if server_log_f is not None:
            server_log_f.close()


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="Official v314.03 bidirectional interop harness for honk-box Tsubasa")
    parser.add_argument("--honk", required=True, help="Path to honk-box binary (built with --features jemalloc,tsubasa)")
    parser.add_argument("--tsubasa-tun", required=True, help="Path to official AFK-in-RL/tsubasa v314.03 tsubasa-tun binary")
    parser.add_argument("--yamabiko", required=True, help="Path to official AFK-in-RL/yamabiko v314.03 yamabiko binary")
    parser.add_argument(
        "--with-netem",
        action="store_true",
        help="Also run the checks under 10%% bidirectional tc netem loss, Direction 3 among them; requires root",
    )
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    for name, path in (("--honk", args.honk), ("--tsubasa-tun", args.tsubasa_tun), ("--yamabiko", args.yamabiko)):
        if not os.path.isfile(path) or not os.access(path, os.X_OK):
            print(f"ERROR: {name} binary not found or not executable: {path}", file=sys.stderr)
            return 2

    if shutil.which("curl") is None:
        print("ERROR: curl is required in PATH", file=sys.stderr)
        return 2

    http_server = ReusableHTTPServer(("0.0.0.0", 0), TargetHTTPHandler)
    http_port = http_server.server_address[1]
    http_thread = threading.Thread(target=http_server.serve_forever, daemon=True)
    http_thread.start()

    udp_echo = UdpEchoServer("0.0.0.0", 0)
    udp_echo.start()

    print(f"Local targets listening: HTTP 0.0.0.0:{http_port}, UDP echo 0.0.0.0:{udp_echo.port}", flush=True)

    try:
        with tempfile.TemporaryDirectory(prefix="tsubasa-interop-") as tmp:
            workdir = Path(tmp)
            run_direction_1(workdir, args.honk, args.tsubasa_tun, http_port, udp_echo.port, args.with_netem)
            run_direction_2(workdir, args.honk, args.yamabiko, http_port, udp_echo.port, args.with_netem)
            for obfs_mode in ("tls", "quic"):
                run_direction_3(workdir, args.honk, http_port, udp_echo.port, obfs_mode, args.with_netem)
    finally:
        udp_echo.close()
        http_server.shutdown()
        http_server.server_close()

    print("\nALL TSUBASA v314.03 INTEROP CHECKS PASSED", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

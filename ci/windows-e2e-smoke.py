#!/usr/bin/env python3
"""Windows honk.exe multi-protocol client <-> server E2E & speed comparison.

Verifies real Windows `honk.exe` client dialing SS AEAD (AES-256-GCM /
ChaCha20-Poly1305), SS-2022, VLESS Plain, VLESS+TLS+Vision, Trojan+TLS, and
Hysteria2 against `honk.exe` server, plus Mixed HTTP/SOCKS5 and routing block
rules. When `--sing-box` is provided, also runs the identical dual-end
throughput & latency benchmark on `sing-box.exe <-> sing-box.exe` and writes a
Markdown comparison report.
"""

from __future__ import annotations

import argparse
import base64
import ctypes
import hashlib
import http.server
import json
import multiprocessing
import os
import platform
import re
import socket
import ssl
import statistics
import struct
import subprocess
import sys
import tempfile
import threading
import time
import urllib.parse

UUID_STR = "11111111-2222-3333-4444-555555555555"
SS_PASS = "honk-win-ss-pass"
SS2022_PSK = base64.b64encode(b"0123456789abcdef").decode("ascii")
SS2022_IPSK = base64.b64encode(b"server-ipsk-1234").decode("ascii")
SS2022_UPSK = base64.b64encode(b"alice-upsk-56789").decode("ascii")
TROJAN_PASS = "honk-win-trojan-pass"
HY2_PASS = "honk-win-hy2-pass"
SNELL_PSK = "honk-win-snell-psk-1234"
CHUNK_64K = bytes((i * 31 + 17) & 0xFF for i in range(65536))
CHUNK_64K_SHA256 = hashlib.sha256(CHUNK_64K).hexdigest()
BLOB_CHUNK = b"H" * (256 * 1024)


class TargetHandler(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def do_GET(self):
        parsed = urllib.parse.urlparse(self.path)
        if parsed.path == "/verify64k":
            body = CHUNK_64K
            self.send_response(200)
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Connection", "close")
            self.end_headers()
            self.wfile.write(body)
        elif parsed.path == "/blob":
            qs = urllib.parse.parse_qs(parsed.query)
            mb = int(qs.get("mb", ["32"])[0])
            total = mb * 1024 * 1024
            self.send_response(200)
            self.send_header("Content-Length", str(total))
            self.send_header("Connection", "close")
            self.end_headers()
            rem = total
            while rem > 0:
                n = min(rem, len(BLOB_CHUNK))
                self.wfile.write(BLOB_CHUNK[:n] if n < len(BLOB_CHUNK) else BLOB_CHUNK)
                rem -= n
        else:
            body = b"pong-win-smoke"
            self.send_response(200)
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Connection", "close")
            self.end_headers()
            self.wfile.write(body)

    def log_message(self, *args):
        pass


def wait_port(port: int, timeout: float = 15.0) -> None:
    deadline = time.time() + timeout
    while time.time() < deadline:
        try:
            with socket.create_connection(("127.0.0.1", port), timeout=0.5):
                return
        except OSError:
            time.sleep(0.1)
    raise TimeoutError(f"port 127.0.0.1:{port} did not open within {timeout}s")


SHORT_ID = "0123456789abcdef"
SHADOWTLS_PASS = "honk-shadowtls-secret"
HONK_ONLY_BACKEND_PROTOCOLS = {
    "trusttunnel-h2",
    "trusttunnel-h3",
    "vless-reality-vision",
    "naive",
    "shadowtls",
    "shadowtls-ss2022",
    "shadowtls-snell-v6",
    "shadowtls-vless-plain",
    "shadowtls-vmess",
    "shadowtls-trojan",
}
SHADOWTLS_PORTS = {
    "shadowtls": 20,
    "shadowtls-ss2022": 21,
    "shadowtls-snell-v6": 22,
    "shadowtls-vless-plain": 23,
    "shadowtls-vmess": 24,
    "shadowtls-trojan": 25,
}


class BackloggedHTTPServer(http.server.ThreadingHTTPServer):
    request_queue_size = 128

    def handle_error(self, request, client_address) -> None:
        exc = sys.exc_info()[1]
        if isinstance(exc, (BrokenPipeError, ConnectionResetError, OSError)):
            return
        super().handle_error(request, client_address)


def start_fallback_tls_server(cert_path: str, key_path: str) -> tuple[BackloggedHTTPServer, int]:
    """Start local TLS handshake target for REALITY and ShadowTLS v3."""
    tls_srv = BackloggedHTTPServer(("127.0.0.1", 0), TargetHandler)
    port = tls_srv.server_address[1]
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    ctx.load_cert_chain(certfile=cert_path, keyfile=key_path)
    ctx.sni_callback = lambda _sock, _name, _ctx: None
    tls_srv.socket = ctx.wrap_socket(tls_srv.socket, server_side=True, do_handshake_on_connect=False)
    threading.Thread(target=tls_srv.serve_forever, daemon=True).start()
    return tls_srv, port


def gen_self_signed_cert(workdir: str) -> tuple[str, str, str, str]:
    cert_path = os.path.join(workdir, "server.crt")
    key_path = os.path.join(workdir, "server.key")
    subprocess.run(
        [
            "openssl",
            "req",
            "-x509",
            "-newkey",
            "ec",
            "-pkeyopt",
            "ec_paramgen_curve:prime256v1",
            "-keyout",
            key_path,
            "-out",
            cert_path,
            "-days",
            "1",
            "-nodes",
            "-subj",
            "/CN=localhost",
            "-addext",
            "subjectAltName=DNS:localhost,IP:127.0.0.1,"
            + ",".join(f"DNS:reality-pad-{i:02d}.localhost" for i in range(16)),
        ],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    x_key = os.path.join(workdir, "x25519.der")
    x_pub = os.path.join(workdir, "x25519_pub.der")
    subprocess.run(
        ["openssl", "genpkey", "-algorithm", "X25519", "-outform", "DER", "-out", x_key],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    subprocess.run(
        ["openssl", "pkey", "-inform", "DER", "-in", x_key, "-pubout", "-outform", "DER", "-out", x_pub],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    with open(x_key, "rb") as f:
        priv_raw = f.read()[-32:]
    with open(x_pub, "rb") as f:
        pub_raw = f.read()[-32:]
    priv_b64 = base64.urlsafe_b64encode(priv_raw).decode("ascii").rstrip("=")
    pub_b64 = base64.urlsafe_b64encode(pub_raw).decode("ascii").rstrip("=")
    return cert_path.replace("\\", "/"), key_path.replace("\\", "/"), priv_b64, pub_b64


def socks5_connect(proxy_port: int, target_port: int, timeout: float = 20.0) -> socket.socket:
    s = socket.create_connection(("127.0.0.1", proxy_port), timeout=timeout)
    s.settimeout(timeout)
    s.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
    s.sendall(b"\x05\x01\x00")
    if s.recv(2) != b"\x05\x00":
        s.close()
        raise RuntimeError("SOCKS5 greeting failed")
    s.sendall(b"\x05\x01\x00\x01" + socket.inet_aton("127.0.0.1") + struct.pack("!H", target_port))
    rep = s.recv(10)
    if len(rep) < 2 or rep[:2] != b"\x05\x00":
        s.close()
        raise RuntimeError(f"SOCKS5 connect failed: {rep!r}")
    return s


def http_get_via_socks5(proxy_port: int, target_port: int, path: str, timeout: float = 20.0) -> bytes:
    with socks5_connect(proxy_port, target_port, timeout=timeout) as s:
        s.sendall(
            f"GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{target_port}\r\nConnection: close\r\n\r\n".encode()
        )
        chunks = []
        while chunk := s.recv(65536):
            chunks.append(chunk)
        _, _, body = b"".join(chunks).partition(b"\r\n\r\n")
        return body


def http_get_via_http_proxy(proxy_port: int, target_port: int, path: str, host: str | None = None) -> bytes:
    host_str = host or f"127.0.0.1:{target_port}"
    with socket.create_connection(("127.0.0.1", proxy_port), timeout=10.0) as s:
        s.settimeout(10.0)
        s.sendall(
            f"GET http://{host_str}{path} HTTP/1.1\r\nHost: {host_str}\r\nConnection: close\r\n\r\n".encode()
        )
        chunks = []
        while chunk := s.recv(65536):
            chunks.append(chunk)
        return b"".join(chunks)


def download_blob_bytes(proxy_port: int, target_port: int, mb: int) -> int:
    with socks5_connect(proxy_port, target_port, timeout=60.0) as s:
        s.sendall(
            f"GET /blob?mb={mb} HTTP/1.1\r\nHost: 127.0.0.1:{target_port}\r\nConnection: close\r\n\r\n".encode()
        )
        hdr = b""
        while b"\r\n\r\n" not in hdr:
            chunk = s.recv(4096)
            if not chunk:
                raise RuntimeError("EOF before HTTP headers")
            hdr += chunk
        _, _, rest = hdr.partition(b"\r\n\r\n")
        total = len(rest)
        buf = bytearray(256 * 1024)
        mv = memoryview(buf)
        while True:
            n = s.recv_into(mv)
            if n == 0:
                break
            total += n
        expected = mb * 1024 * 1024
        if total != expected:
            raise RuntimeError(f"short read: got {total}, expected {expected}")
        return total


STREAM_RUNS = 5


def serve_target(port_queue) -> None:
    """Target HTTP server in its own process, so it never shares a GIL with the clients."""
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), TargetHandler)
    port_queue.put(srv.server_address[1])
    srv.serve_forever()


def par4_download(proxy_port: int, target_port: int, mb: int) -> tuple[int, float]:
    """One 4-stream download in a pool worker; returns bytes and the worker's CPU ms."""
    cpu0 = time.process_time()
    n = download_blob_bytes(proxy_port, target_port, mb)
    return n, (time.process_time() - cpu0) * 1000.0


def rate_cell(res: dict[str, float], prefix: str) -> str:
    return f"{res[f'{prefix}_mbs']:.1f} MB/s ({res[f'{prefix}_min_mbs']:.0f}–{res[f'{prefix}_max_mbs']:.0f})"


def shorten_cpu_name(cpu: str) -> str:
    s = re.sub(r"\((?:R|TM)\)", "", cpu)
    s = re.sub(r"\b\d+-Core Processor\b|\bProcessor\b|\bCPU\b", "", s)
    s = re.sub(r"\s*@\s*\S+", "", s)
    return " ".join(s.split())


def classify_windows_tier(sb_bench: dict) -> str:
    ss22 = sb_bench.get("ss-2022")
    if isinstance(ss22, dict) and "par4_mbs" in ss22:
        p4 = float(ss22["par4_mbs"])
        if p4 >= 1200.0:
            return "fast"
        if p4 >= 950.0:
            return "mid"
        return "slow"
    return "unknown"


def collect_runner_info(sb_bench: dict) -> dict[str, object]:
    cpu = ""
    if os.name == "nt":
        try:
            import winreg

            with winreg.OpenKey(
                winreg.HKEY_LOCAL_MACHINE,
                r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
            ) as key:
                cpu = " ".join(str(winreg.QueryValueEx(key, "ProcessorNameString")[0]).split())
        except OSError:
            pass
    if not cpu:
        cpu = " ".join((platform.processor() or platform.machine()).split())

    ram_gib = 0.0
    if os.name == "nt":
        class _MemoryStatusEx(ctypes.Structure):
            _fields_ = [
                ("dwLength", ctypes.c_uint32),
                ("dwMemoryLoad", ctypes.c_uint32),
                ("ullTotalPhys", ctypes.c_uint64),
                ("ullAvailPhys", ctypes.c_uint64),
                ("ullTotalPageFile", ctypes.c_uint64),
                ("ullAvailPageFile", ctypes.c_uint64),
                ("ullTotalVirtual", ctypes.c_uint64),
                ("ullAvailVirtual", ctypes.c_uint64),
                ("ullAvailExtendedVirtual", ctypes.c_uint64),
            ]

        mem = _MemoryStatusEx()
        mem.dwLength = ctypes.sizeof(_MemoryStatusEx)
        if ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(mem)):
            ram_gib = round(mem.ullTotalPhys / (1024**3), 1)

    cores = os.cpu_count() or 0
    tier = classify_windows_tier(sb_bench)
    info: dict[str, object] = {
        "cpu": cpu,
        "cpu_short": shorten_cpu_name(cpu),
        "cores": cores,
        "ram_gib": ram_gib,
        "os": platform.system(),
        "arch": platform.machine(),
        "tier": tier,
    }
    if os.environ.get("ImageOS"):
        info["image"] = os.environ["ImageOS"]
    if os.environ.get("RUNNER_NAME"):
        info["runner_name"] = os.environ["RUNNER_NAME"]
    ss22 = sb_bench.get("ss-2022")
    if isinstance(ss22, dict) and "par4_mbs" in ss22:
        info["sb_ss2022_4s"] = round(float(ss22["par4_mbs"]), 1)
    vp = sb_bench.get("vless-plain")
    if isinstance(vp, dict) and "single_mbs" in vp:
        info["sb_vless_plain_1s"] = round(float(vp["single_mbs"]), 1)
    return info


def bench_protocol(
    proxy_port: int,
    target_port: int,
    mb: int,
    ping_iters: int = 24,
    cpu_pids: dict[str, int] | None = None,
    pool=None,
) -> dict[str, float]:
    # Warm-up
    _ = http_get_via_socks5(proxy_port, target_port, "/ping")

    # 1-Stream throughput: one download swings several-fold between runs on
    # unchanged code, so report the median and range of several.
    singles: list[float] = []
    for _ in range(STREAM_RUNS):
        t0 = time.perf_counter()
        n1 = download_blob_bytes(proxy_port, target_port, mb)
        t1 = time.perf_counter()
        singles.append((n1 / (1024 * 1024)) / max(t1 - t0, 1e-6))

    # 4-Stream throughput
    def par4_worker(idx: int, totals: list[int], errors: list[BaseException]) -> None:
        try:
            totals[idx] = download_blob_bytes(proxy_port, target_port, mb)
        except BaseException as exc:  # noqa: BLE001
            errors.append(exc)

    par4s: list[float] = []
    par4_bytes = 0
    par4_wall_s = 0.0
    downloader_cpu_ms = 0.0
    cpu0 = {role: process_cpu_ms(pid) for role, pid in (cpu_pids or {}).items()}
    for _ in range(STREAM_RUNS):
        if pool is not None:
            # One process per stream, so the clients do not share a GIL.
            t2 = time.perf_counter()
            done = pool.starmap(par4_download, [(proxy_port, target_port, mb)] * 4)
            t3 = time.perf_counter()
            totals = [n for n, _ in done]
            downloader_cpu_ms += sum(cpu for _, cpu in done)
        else:
            errors: list[BaseException] = []
            totals = [0] * 4
            t2 = time.perf_counter()
            threads = [threading.Thread(target=par4_worker, args=(i, totals, errors)) for i in range(4)]
            for th in threads:
                th.start()
            for th in threads:
                th.join()
            t3 = time.perf_counter()
            if errors:
                raise errors[0]
        par4s.append((sum(totals) / (1024 * 1024)) / max(t3 - t2, 1e-6))
        par4_bytes += sum(totals)
        par4_wall_s += t3 - t2
    par4_mbs = statistics.median(par4s)
    # CPU per MB and average busy cores over every 4-stream run.
    par4_cpu: dict[str, float] = {}
    for role, pid in (cpu_pids or {}).items():
        cpu1 = process_cpu_ms(pid)
        if cpu0[role] is not None and cpu1 is not None and par4_bytes:
            par4_cpu[f"par4_cpu_ms_per_mb_{role}"] = round((cpu1 - cpu0[role]) / (par4_bytes / (1024 * 1024)), 3)
            par4_cpu[f"par4_cores_{role}"] = round((cpu1 - cpu0[role]) / (par4_wall_s * 1000.0), 2)
    if pool is not None and par4_bytes:
        par4_cpu["par4_cpu_ms_per_mb_downloaders"] = round(downloader_cpu_ms / (par4_bytes / (1024 * 1024)), 3)
        par4_cpu["par4_cores_downloaders"] = round(downloader_cpu_ms / (par4_wall_s * 1000.0), 2)

    # p50/p95 latency (ms), split at the SOCKS5 reply: both clients reply after the
    # outbound dial, so `connect` holds the client dial and server accept.
    # Discard 2 warmup probes and use >=15 samples to damp Windows 15.6ms timer jitter.
    lats: list[float] = []
    connect_lats: list[float] = []
    sample_iters = max(ping_iters, 15)
    for idx in range(sample_iters + 2):
        ts = time.perf_counter()
        with socks5_connect(proxy_port, target_port) as s:
            tc = time.perf_counter()
            s.sendall(
                f"GET /ping HTTP/1.1\r\nHost: 127.0.0.1:{target_port}\r\nConnection: close\r\n\r\n".encode()
            )
            chunks = []
            while chunk := s.recv(65536):
                chunks.append(chunk)
        body = b"".join(chunks).partition(b"\r\n\r\n")[2]
        if body != b"pong-win-smoke":
            raise RuntimeError(f"unexpected ping body: {body!r}")
        te = time.perf_counter()
        if idx >= 2:
            lats.append((te - ts) * 1000.0)
            connect_lats.append((tc - ts) * 1000.0)

    lats_sorted = sorted(lats)
    p95_idx = min(len(lats_sorted) - 1, int(len(lats_sorted) * 0.95))
    return {
        "single_mbs": round(statistics.median(singles), 2),
        "single_min_mbs": round(min(singles), 2),
        "single_max_mbs": round(max(singles), 2),
        "par4_mbs": round(par4_mbs, 2),
        "par4_min_mbs": round(min(par4s), 2),
        "par4_max_mbs": round(max(par4s), 2),
        "p50_ms": round(statistics.median(lats), 2),
        "p95_ms": round(lats_sorted[p95_idx], 2),
        "connect_p50_ms": round(statistics.median(connect_lats), 2),
        **par4_cpu,
    }


def tls_accept_p50(port: int, iters: int = 24) -> float:
    """Median TCP connect + TLS handshake against a server port, using Python's
    own TLS client so only the server side differs between implementations."""
    ctx = ssl.create_default_context()
    ctx.check_hostname = False
    ctx.verify_mode = ssl.CERT_NONE
    lats: list[float] = []
    for _ in range(iters + 1):
        ts = time.perf_counter()
        with socket.create_connection(("127.0.0.1", port), timeout=10.0) as raw:
            raw.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
            with ctx.wrap_socket(raw, server_hostname="localhost"):
                lats.append((time.perf_counter() - ts) * 1000.0)
    return round(statistics.median(lats[1:]), 2)


def vless_plain_eager_p50(port: int, target_port: int, iters: int = 24) -> float:
    """Median connect-to-EOF of a raw VLESS plain request sent at connect.

    Unlike the honk client (which defers the header until the first payload),
    this sends at once, so the bytes land before the server registers the
    accepted socket: the same timing a TLS ClientHello has.
    """
    uuid = bytes.fromhex(UUID_STR.replace("-", ""))
    req = (
        b"\x00" + uuid + b"\x00\x01" + struct.pack("!H", target_port) + b"\x01" + socket.inet_aton("127.0.0.1")
        + f"GET /ping HTTP/1.1\r\nHost: 127.0.0.1:{target_port}\r\nConnection: close\r\n\r\n".encode()
    )
    lats: list[float] = []
    for _ in range(iters + 1):
        ts = time.perf_counter()
        with socket.create_connection(("127.0.0.1", port), timeout=10.0) as s:
            s.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
            s.sendall(req)
            data = b""
            while chunk := s.recv(65536):
                data += chunk
        if b"pong-win-smoke" not in data:
            raise RuntimeError(f"vless eager probe got {data[:64]!r}")
        lats.append((time.perf_counter() - ts) * 1000.0)
    return round(statistics.median(lats[1:]), 2)


def tls_accept_timeline(port: int, iters: int = 24) -> str:
    """Split the TLS accept time at the socket: TCP connect, ClientHello sent to
    the server's first byte, and first byte to a complete server flight."""
    ctx = ssl.create_default_context()
    ctx.check_hostname = False
    ctx.verify_mode = ssl.CERT_NONE
    rows: list[tuple[float, float, float, int, int]] = []
    for _ in range(iters + 1):
        ts = time.perf_counter()
        with socket.create_connection(("127.0.0.1", port), timeout=10.0) as raw:
            raw.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
            tc = time.perf_counter()
            incoming, outgoing = ssl.MemoryBIO(), ssl.MemoryBIO()
            tls = ctx.wrap_bio(incoming, outgoing, server_hostname="localhost")
            t_sent = t_first = None
            recvs = received = 0
            while True:
                try:
                    tls.do_handshake()
                    break
                except ssl.SSLWantReadError:
                    pending = outgoing.read()
                    if pending:
                        raw.sendall(pending)
                        t_sent = t_sent or time.perf_counter()
                    chunk = raw.recv(65536)
                    if not chunk:
                        raise RuntimeError("EOF during TLS handshake")
                    t_first = t_first or time.perf_counter()
                    recvs += 1
                    received += len(chunk)
                    incoming.write(chunk)
            te = time.perf_counter()
            rows.append(((tc - ts) * 1000.0, (t_first - t_sent) * 1000.0, (te - t_first) * 1000.0, recvs, received))
    rows = rows[1:]
    med = lambda i: statistics.median(r[i] for r in rows)  # noqa: E731
    connects = [r[0] for r in rows]
    return (
        f"connect={med(0):.2f} ms ({min(connects):.2f}-{max(connects):.2f}), ClientHello->first byte={med(1):.2f} ms, "
        f"first byte->flight done={med(2):.2f} ms, recv calls={med(3):.0f}, flight bytes={med(4):.0f}"
    )


def connect_only_p50(port: int, iters: int = 24) -> str:
    """TCP connect time to a port when no TLS handshake runs on it."""
    lats: list[float] = []
    for _ in range(iters + 1):
        ts = time.perf_counter()
        with socket.create_connection(("127.0.0.1", port), timeout=10.0):
            lats.append((time.perf_counter() - ts) * 1000.0)
    lats = lats[1:]
    return f"{statistics.median(lats):.2f} ms ({min(lats):.2f}-{max(lats):.2f})"


def process_cpu_ms(pid: int) -> float | None:
    """User + kernel CPU time of a Windows process, or None elsewhere."""
    if os.name != "nt":
        return None
    import ctypes
    from ctypes import wintypes

    k32 = ctypes.WinDLL("kernel32", use_last_error=True)
    k32.OpenProcess.restype = wintypes.HANDLE
    k32.GetProcessTimes.argtypes = [wintypes.HANDLE] + [ctypes.POINTER(wintypes.FILETIME)] * 4
    k32.CloseHandle.argtypes = [wintypes.HANDLE]
    handle = k32.OpenProcess(0x1000, False, pid)  # PROCESS_QUERY_LIMITED_INFORMATION
    if not handle:
        return None
    try:
        times = [wintypes.FILETIME() for _ in range(4)]
        if not k32.GetProcessTimes(handle, *(ctypes.byref(t) for t in times)):
            return None
        ticks = sum((t.dwHighDateTime << 32 | t.dwLowDateTime) for t in times[2:])
        return ticks / 10_000.0  # 100 ns units
    finally:
        k32.CloseHandle(handle)


def print_par4_cpu(impl: str, name: str, res: dict[str, float]) -> None:
    roles = [r for r in ("client", "server", "target", "downloaders", "harness") if f"par4_cpu_ms_per_mb_{r}" in res]
    if roles:
        cells = ", ".join(
            f"{r}={res[f'par4_cpu_ms_per_mb_{r}']:.3f} ms ({res[f'par4_cores_{r}']:.2f} cores)" for r in roles
        )
        print(f"[win-diag][{impl}] {name} 4-stream CPU per MB: {cells}", flush=True)


def print_tls_accept(impl: str, ports: dict[str, int], server_pid: int | None = None) -> dict[str, float]:
    out = {name: tls_accept_p50(port) for name, port in ports.items()}
    for name, ms in out.items():
        print(f"[win-diag][{impl}] {name} server TLS accept p50={ms:.2f} ms", flush=True)
        cpu0 = process_cpu_ms(server_pid) if server_pid else None
        print(f"[win-diag][{impl}] {name} TLS timeline p50: {tls_accept_timeline(ports[name])}", flush=True)
        cpu1 = process_cpu_ms(server_pid) if server_pid else None
        if cpu0 is not None and cpu1 is not None:
            # tls_accept_timeline runs its default 24 timed handshakes plus one warm-up.
            print(f"[win-diag][{impl}] {name} server CPU per TLS connection: {(cpu1 - cpu0) / 25:.2f} ms", flush=True)
        print(f"[win-diag][{impl}] {name} TCP connect without TLS p50: {connect_only_p50(ports[name])}", flush=True)
    return out


def stop_procs(procs: list[subprocess.Popen]) -> None:
    for p in procs:
        if p.poll() is None:
            p.terminate()
    for p in procs:
        try:
            p.wait(timeout=5)
        except subprocess.TimeoutExpired:
            p.kill()


def build_honk_client_protocols(server_host: str, base_port: int) -> list[tuple[str, int, str]]:
    ss_b64 = base64.b64encode(f"aes-256-gcm:{SS_PASS}".encode()).decode()
    ss_chacha_b64 = base64.b64encode(f"chacha20-ietf-poly1305:{SS_PASS}".encode()).decode()
    ss2022_b64 = base64.b64encode(f"2022-blake3-aes-128-gcm:{SS2022_PSK}".encode()).decode()
    ss2022_multi_b64 = base64.b64encode(f"2022-blake3-aes-128-gcm:{SS2022_IPSK}:{SS2022_UPSK}".encode()).decode()
    return [
        ("ss-aes256", 29002, f"ss://{ss_b64}@{server_host}:{base_port + 2}#win-ss"),
        ("ss-chacha20", 29003, f"ss://{ss_chacha_b64}@{server_host}:{base_port + 3}#win-ss-chacha"),
        ("ss-2022", 29004, f"ss://{ss2022_b64}@{server_host}:{base_port + 4}#win-ss2022"),
        ("ss-2022-multi", 29017, f"ss://{ss2022_multi_b64}@{server_host}:{base_port + 13}#win-ss2022-multi"),
        ("vless-plain", 29005, f"vless://{UUID_STR}@{server_host}:{base_port + 5}?security=none#win-vless-plain"),
        (
            "vless-tls-vision",
            29006,
            f"vless://{UUID_STR}@{server_host}:{base_port + 6}?security=tls&sni=localhost&allowInsecure=1&flow=xtls-rprx-vision#win-vision",
        ),
        (
            "trojan-tls",
            29007,
            f"trojan://{TROJAN_PASS}@{server_host}:{base_port + 7}?sni=localhost&allowInsecure=1#win-trojan",
        ),
        (
            "hysteria2",
            29008,
            f"hysteria2://{HY2_PASS}@{server_host}:{base_port + 8}?sni=localhost&insecure=1#win-hy2",
        ),
        (
            "snell-v6",
            29009,
            f"snell://{SNELL_PSK}@{server_host}:{base_port + 9}?version=6&mode=default#win-snell-v6",
        ),
        ("vmess", 29010, f"vmess://{UUID_STR}@{server_host}:{base_port + 10}#win-vmess"),
        (
            "anytls",
            29011,
            f"anytls://{TROJAN_PASS}@{server_host}:{base_port + 11}?sni=localhost&insecure=1#win-anytls",
        ),
        (
            "tuic",
            29012,
            f"tuic://{UUID_STR}:{TROJAN_PASS}@{server_host}:{base_port + 12}?sni=localhost&allow_insecure=1#win-tuic",
        ),
        ("http", 29013, f"http://{server_host}:{base_port + 1}#win-http"),
        ("socks", 29014, f"socks5://{server_host}:{base_port + 1}#win-socks"),
        (
            "trusttunnel-h2",
            29015,
            f"trusttunnel://alice:{TROJAN_PASS}@{server_host}:{base_port + 15}#win-trusttunnel-h2",
        ),
        (
            "trusttunnel-h3",
            29016,
            f"trusttunnel://alice:{TROJAN_PASS}@{server_host}:{base_port + 15}?h3=true#win-trusttunnel-h3",
        ),
        ("vless-reality-vision", 29018, ""),
        ("naive", 29019, ""),
        ("shadowtls", 29020, ""),
        ("shadowtls-ss2022", 29021, ""),
        ("shadowtls-snell-v6", 29022, ""),
        ("shadowtls-vless-plain", 29023, ""),
        ("shadowtls-vmess", 29024, ""),
        ("shadowtls-trojan", 29025, ""),
    ]


def singbox_supports_naive_outbound(singbox_bin: str) -> bool:
    if not singbox_bin:
        return False
    out = subprocess.run([singbox_bin, "version"], text=True, capture_output=True, check=False)
    return "with_naive_outbound" in (out.stdout or "")


def build_singbox_outbounds(
    server_host: str,
    base_port: int,
    pub_b64: str = "",
    include_naive: bool = False,
    cert_path: str = "",
) -> list[tuple[str, int, list[dict]]]:
    single_items: list[tuple[str, int, dict]] = [
        (
            "ss-aes256",
            39002,
            {
                "type": "shadowsocks",
                "tag": "proxy",
                "server": server_host,
                "server_port": base_port + 2,
                "method": "aes-256-gcm",
                "password": SS_PASS,
            },
        ),
        (
            "ss-chacha20",
            39003,
            {
                "type": "shadowsocks",
                "tag": "proxy",
                "server": server_host,
                "server_port": base_port + 3,
                "method": "chacha20-ietf-poly1305",
                "password": SS_PASS,
            },
        ),
        (
            "ss-2022",
            39004,
            {
                "type": "shadowsocks",
                "tag": "proxy",
                "server": server_host,
                "server_port": base_port + 4,
                "method": "2022-blake3-aes-128-gcm",
                "password": SS2022_PSK,
            },
        ),
        (
            "ss-2022-multi",
            39017,
            {
                "type": "shadowsocks",
                "tag": "proxy",
                "server": server_host,
                "server_port": base_port + 13,
                "method": "2022-blake3-aes-128-gcm",
                "password": f"{SS2022_IPSK}:{SS2022_UPSK}",
            },
        ),
        (
            "vless-plain",
            39005,
            {
                "type": "vless",
                "tag": "proxy",
                "server": server_host,
                "server_port": base_port + 5,
                "uuid": UUID_STR,
            },
        ),
        (
            "vless-tls-vision",
            39006,
            {
                "type": "vless",
                "tag": "proxy",
                "server": server_host,
                "server_port": base_port + 6,
                "uuid": UUID_STR,
                "flow": "xtls-rprx-vision",
                "tls": {"enabled": True, "server_name": "localhost", "insecure": True},
            },
        ),
        (
            "trojan-tls",
            39007,
            {
                "type": "trojan",
                "tag": "proxy",
                "server": server_host,
                "server_port": base_port + 7,
                "password": TROJAN_PASS,
                "tls": {"enabled": True, "server_name": "localhost", "insecure": True},
            },
        ),
        (
            "hysteria2",
            39008,
            {
                "type": "hysteria2",
                "tag": "proxy",
                "server": server_host,
                "server_port": base_port + 8,
                "password": HY2_PASS,
                "tls": {"enabled": True, "server_name": "localhost", "insecure": True},
            },
        ),
        (
            "snell-v6",
            39009,
            {
                "type": "snell",
                "tag": "proxy",
                "server": server_host,
                "server_port": base_port + 9,
                "version": 6,
                "psk": SNELL_PSK,
                "mode": "default",
            },
        ),
        (
            "vmess",
            39010,
            {
                "type": "vmess",
                "tag": "proxy",
                "server": server_host,
                "server_port": base_port + 10,
                "uuid": UUID_STR,
                "security": "aes-128-gcm",
                "alter_id": 0,
            },
        ),
        (
            "anytls",
            39011,
            {
                "type": "anytls",
                "tag": "proxy",
                "server": server_host,
                "server_port": base_port + 11,
                "password": TROJAN_PASS,
                "tls": {"enabled": True, "server_name": "localhost", "insecure": True},
            },
        ),
        (
            "tuic",
            39012,
            {
                "type": "tuic",
                "tag": "proxy",
                "server": server_host,
                "server_port": base_port + 12,
                "uuid": UUID_STR,
                "password": TROJAN_PASS,
                "congestion_control": "bbr",
                "tls": {
                    "enabled": True,
                    "server_name": "localhost",
                    "insecure": True,
                    "alpn": ["h3"],
                },
            },
        ),
        (
            "http",
            39013,
            {
                "type": "http",
                "tag": "proxy",
                "server": server_host,
                "server_port": base_port + 1,
            },
        ),
        (
            "socks",
            39014,
            {
                "type": "socks",
                "tag": "proxy",
                "server": server_host,
                "server_port": base_port + 1,
            },
        ),
    ]
    if pub_b64:
        single_items.append(
            (
                "vless-reality-vision",
                39018,
                {
                    "type": "vless",
                    "tag": "proxy",
                    "server": server_host,
                    "server_port": base_port + 16,
                    "uuid": UUID_STR,
                    "flow": "xtls-rprx-vision",
                    "tls": {
                        "enabled": True,
                        "server_name": "localhost",
                        "utls": {"enabled": True, "fingerprint": "chrome"},
                        "reality": {
                            "enabled": True,
                            "public_key": pub_b64,
                            "short_id": SHORT_ID,
                        },
                    },
                },
            )
        )
    if include_naive and cert_path:
        single_items.append(
            (
                "naive",
                39019,
                {
                    "type": "naive",
                    "tag": "proxy",
                    "server": server_host,
                    "server_port": base_port + 17,
                    "username": "alice",
                    "password": TROJAN_PASS,
                    "tls": {"enabled": True, "server_name": "localhost", "certificate_path": cert_path},
                },
            )
        )

    def stls(name: str, port: int, stls_offset: int, inner: dict) -> tuple[str, int, list[dict]]:
        detour_tag = f"stls-detour-{name}"
        detour = {
            "type": "shadowtls",
            "tag": detour_tag,
            "server": server_host,
            "server_port": base_port + stls_offset,
            "version": 3,
            "password": SHADOWTLS_PASS,
            "tls": {"enabled": True, "server_name": "localhost", "insecure": True},
        }
        return (name, port, [detour, {**inner, "tag": "proxy", "detour": detour_tag}])

    out: list[tuple[str, int, list[dict]]] = [(n, p, [c]) for n, p, c in single_items]
    out.extend(
        [
            stls(
                "shadowtls",
                39020,
                20,
                {"type": "shadowsocks", "method": "aes-256-gcm", "password": SS_PASS},
            ),
            stls(
                "shadowtls-ss2022",
                39021,
                21,
                {"type": "shadowsocks", "method": "2022-blake3-aes-128-gcm", "password": SS2022_PSK},
            ),
            stls(
                "shadowtls-snell-v6",
                39022,
                22,
                {"type": "snell", "version": 6, "psk": SNELL_PSK, "mode": "default"},
            ),
            stls(
                "shadowtls-vless-plain",
                39023,
                23,
                {"type": "vless", "uuid": UUID_STR},
            ),
            stls(
                "shadowtls-vmess",
                39024,
                24,
                {"type": "vmess", "uuid": UUID_STR, "security": "aes-128-gcm", "alter_id": 0},
            ),
            stls(
                "shadowtls-trojan",
                39025,
                25,
                {
                    "type": "trojan",
                    "password": TROJAN_PASS,
                    "tls": {"enabled": True, "server_name": "localhost", "insecure": True},
                },
            ),
        ]
    )
    return out


def build_concord_proxies(server_host: str, base_port: int) -> list[tuple[str, int, dict]]:
    return [
        (
            "ss-aes256",
            49002,
            {
                "name": "proxy",
                "type": "ss",
                "server": server_host,
                "port": base_port + 2,
                "cipher": "aes-256-gcm",
                "password": SS_PASS,
            },
        ),
        (
            "ss-chacha20",
            49003,
            {
                "name": "proxy",
                "type": "ss",
                "server": server_host,
                "port": base_port + 3,
                "cipher": "chacha20-ietf-poly1305",
                "password": SS_PASS,
            },
        ),
        (
            "ss-2022",
            49004,
            {
                "name": "proxy",
                "type": "ss",
                "server": server_host,
                "port": base_port + 4,
                "cipher": "2022-blake3-aes-128-gcm",
                "password": SS2022_PSK,
            },
        ),
        (
            "ss-2022-multi",
            49017,
            {
                "name": "proxy",
                "type": "ss",
                "server": server_host,
                "port": base_port + 13,
                "cipher": "2022-blake3-aes-128-gcm",
                "password": f"{SS2022_IPSK}:{SS2022_UPSK}",
            },
        ),
        (
            "vless-plain",
            49005,
            {
                "name": "proxy",
                "type": "vless",
                "server": server_host,
                "port": base_port + 5,
                "uuid": UUID_STR,
            },
        ),
        (
            "vless-tls-vision",
            49006,
            {
                "name": "proxy",
                "type": "vless",
                "server": server_host,
                "port": base_port + 6,
                "uuid": UUID_STR,
                "flow": "xtls-rprx-vision",
                "tls": True,
                "servername": "localhost",
                "skip-cert-verify": True,
            },
        ),
        (
            "trojan-tls",
            49007,
            {
                "name": "proxy",
                "type": "trojan",
                "server": server_host,
                "port": base_port + 7,
                "password": TROJAN_PASS,
                "sni": "localhost",
                "skip-cert-verify": True,
            },
        ),
        (
            "hysteria2",
            49008,
            {
                "name": "proxy",
                "type": "hysteria2",
                "server": server_host,
                "port": base_port + 8,
                "password": HY2_PASS,
                "sni": "localhost",
                "skip-cert-verify": True,
            },
        ),
        (
            "snell-v6",
            49009,
            {
                "name": "proxy",
                "type": "snell",
                "server": server_host,
                "port": base_port + 9,
                "psk": SNELL_PSK,
                "version": 6,
                "mode": "default",
            },
        ),
    ]


def write_concord_client_config(path: str, cport: int, proxy_cfg: dict) -> None:
    with open(path, "w", encoding="utf-8") as f:
        f.write(
            f"mixed-port: {cport}\n"
            'bind-address: "127.0.0.1"\n'
            "dns: {enable: false}\n"
            "ipv6: false\n"
            "log-level: error\n"
            "find-process-mode: off\n"
            f"proxies:\n  - {json.dumps(proxy_cfg)}\n"
            'rules:\n  - "MATCH,proxy"\n'
        )


def win_node_for_protocol(
    name: str, host: str = "127.0.0.1", base: int = 28000, pub_b64: str = ""
) -> dict[str, object]:
    if name == "ss-aes256":
        return {"tag": "target_node", "type": "shadowsocks", "server": host, "server_port": base + 2, "method": "aes-256-gcm", "password": SS_PASS}
    if name == "ss-chacha20":
        return {"tag": "target_node", "type": "shadowsocks", "server": host, "server_port": base + 3, "method": "chacha20-ietf-poly1305", "password": SS_PASS}
    if name == "ss-2022":
        return {"tag": "target_node", "type": "shadowsocks", "server": host, "server_port": base + 4, "method": "2022-blake3-aes-128-gcm", "password": SS2022_PSK}
    if name == "ss-2022-multi":
        return {"tag": "target_node", "type": "shadowsocks", "server": host, "server_port": base + 13, "method": "2022-blake3-aes-128-gcm", "password": f"{SS2022_IPSK}:{SS2022_UPSK}"}
    if name == "vless-plain":
        return {"tag": "target_node", "type": "vless", "server": host, "server_port": base + 5, "uuid": UUID_STR}
    if name == "vless-tls-vision":
        return {"tag": "target_node", "type": "vless", "server": host, "server_port": base + 6, "uuid": UUID_STR, "flow": "xtls-rprx-vision", "tls": {"enabled": True, "server_name": "localhost", "insecure": True}}
    if name == "trojan-tls":
        return {"tag": "target_node", "type": "trojan", "server": host, "server_port": base + 7, "password": TROJAN_PASS, "tls": {"enabled": True, "server_name": "localhost", "insecure": True}}
    if name == "hysteria2":
        return {"tag": "target_node", "type": "hysteria2", "server": host, "server_port": base + 8, "password": HY2_PASS, "tls": {"enabled": True, "server_name": "localhost", "insecure": True}}
    if name == "snell-v6":
        return {"tag": "target_node", "type": "snell", "server": host, "server_port": base + 9, "psk": SNELL_PSK, "version": 6, "mode": "default"}
    if name == "vmess":
        return {"tag": "target_node", "type": "vmess", "server": host, "server_port": base + 10, "uuid": UUID_STR, "security": "aes-128-gcm"}
    if name == "anytls":
        return {"tag": "target_node", "type": "anytls", "server": host, "server_port": base + 11, "password": TROJAN_PASS, "tls": {"enabled": True, "server_name": "localhost", "insecure": True}}
    if name == "tuic":
        return {"tag": "target_node", "type": "tuic", "server": host, "server_port": base + 12, "uuid": UUID_STR, "password": TROJAN_PASS, "congestion_control": "bbr", "tls": {"enabled": True, "server_name": "localhost", "insecure": True, "alpn": ["h3"]}}
    if name == "http":
        return {"tag": "target_node", "type": "http", "server": host, "server_port": base + 1}
    if name == "socks":
        return {"tag": "target_node", "type": "socks", "server": host, "server_port": base + 1}
    if name == "trusttunnel-h2":
        return {
            "tag": "target_node",
            "type": "trusttunnel",
            "server": host,
            "server_port": base + 15,
            "username": "alice",
            "password": TROJAN_PASS,
            "tls": {"enabled": True, "server_name": "localhost", "insecure": True, "alpn": ["h2"]},
        }
    if name == "trusttunnel-h3":
        return {
            "tag": "target_node",
            "type": "trusttunnel",
            "server": host,
            "server_port": base + 15,
            "username": "alice",
            "password": TROJAN_PASS,
            "quic": True,
            "congestion_controller": "bbr",
            "tls": {"enabled": True, "server_name": "localhost", "insecure": True, "alpn": ["h3"]},
        }
    if name == "vless-reality-vision":
        return {
            "tag": "target_node",
            "type": "vless",
            "server": host,
            "server_port": base + 16,
            "uuid": UUID_STR,
            "flow": "xtls-rprx-vision",
            "tls": {
                "enabled": True,
                "server_name": "localhost",
                "reality": {"enabled": True, "public_key": pub_b64, "short_id": SHORT_ID},
            },
        }
    if name == "naive":
        return {
            "tag": "target_node",
            "type": "naive",
            "server": host,
            "server_port": base + 17,
            "username": "alice",
            "password": TROJAN_PASS,
            "tls": {"enabled": True, "server_name": "localhost", "insecure": True},
        }
    if name == "shadowtls":
        return {"tag": "target_node", "type": "shadowsocks", "server": host, "server_port": base + 2, "method": "aes-256-gcm", "password": SS_PASS, "detour": "shadowtls_detour"}
    if name == "shadowtls-ss2022":
        return {"tag": "target_node", "type": "shadowsocks", "server": host, "server_port": base + 4, "method": "2022-blake3-aes-128-gcm", "password": SS2022_PSK, "detour": "shadowtls_detour"}
    if name == "shadowtls-snell-v6":
        return {"tag": "target_node", "type": "snell", "server": host, "server_port": base + 9, "psk": SNELL_PSK, "version": 6, "mode": "default", "detour": "shadowtls_detour"}
    if name == "shadowtls-vless-plain":
        return {"tag": "target_node", "type": "vless", "server": host, "server_port": base + 5, "uuid": UUID_STR, "detour": "shadowtls_detour"}
    if name == "shadowtls-vmess":
        return {"tag": "target_node", "type": "vmess", "server": host, "server_port": base + 10, "uuid": UUID_STR, "security": "aes-128-gcm", "detour": "shadowtls_detour"}
    if name == "shadowtls-trojan":
        return {"tag": "target_node", "type": "trojan", "server": host, "server_port": base + 7, "password": TROJAN_PASS, "tls": {"enabled": True, "server_name": "localhost", "insecure": True}, "detour": "shadowtls_detour"}
    raise ValueError(name)


def write_honk_client_config(
    path: str,
    cport: int,
    name: str,
    host: str = "127.0.0.1",
    base: int = 28000,
    pub_b64: str = "",
) -> None:
    outbounds: list[dict[str, object]] = []
    if name in SHADOWTLS_PORTS:
        outbounds.append(
            {
                "tag": "shadowtls_detour",
                "type": "shadowtls",
                "server": host,
                "server_port": base + SHADOWTLS_PORTS[name],
                "version": 3,
                "password": SHADOWTLS_PASS,
                "tls": {"enabled": True, "server_name": "localhost", "insecure": True},
            }
        )
    outbounds.append(win_node_for_protocol(name, host, base, pub_b64=pub_b64))
    outbounds.append({"tag": "proxy", "type": "selector", "outbounds": ["target_node"]})
    with open(path, "w", encoding="utf-8") as f:
        json.dump(
            {
                "log": {"level": "warn"},
                "inbounds": [
                    {"tag": "local_in", "type": "mixed", "listen": f"127.0.0.1:{cport}"}
                ],
                "outbounds": outbounds,
                "route": {
                    "rules": [{"domain_suffix": ["blocked.invalid"], "outbound": "block"}],
                    "final": "proxy",
                },
            },
            f,
            indent=2,
        )


def run_shared_client_suite(
    honk_bin: str,
    singbox_bin: str,
    td: str,
    cert_path: str,
    key_path: str,
    http_port: int,
    mb: int,
    pool,
    harness_pids: dict[str, int],
    selected_protocols: set[str] | None = None,
    external_server_host: str = "",
    concord_bin: str = "",
    server_backend: str = "sing-box",
    honk_server_cfg: str = "",
    functional: list[dict[str, str]] | None = None,
    server_bin: str = "",
    pub_b64: str = "",
) -> tuple[dict[str, dict[str, float]], dict[str, dict[str, float]], dict[str, dict[str, float]]]:
    """Compare `honk.exe`, `sing-box.exe`, and optional `concord.exe` as Windows clients against the same server."""
    honk_results: dict[str, dict[str, float]] = {}
    sb_results: dict[str, dict[str, float]] = {}
    concord_results: dict[str, dict[str, float]] = {}
    procs: list[subprocess.Popen] = []
    backend_tag = "ext" if external_server_host else server_backend
    print(f"\n[win-bench] === Shared server backend: {backend_tag} ===", flush=True)

    if external_server_host:
        server_host = external_server_host
        base_port = 28000
    elif server_backend == "honk":
        if not honk_server_cfg:
            raise ValueError("honk_server_cfg is required when server_backend='honk'")
        server_host = "127.0.0.1"
        base_port = 28000
        srv_env = {**os.environ, "RUST_LOG": "warn"}
        procs.append(
            subprocess.Popen(
                [
                    server_bin or honk_bin,
                    "--data-dir",
                    os.path.abspath(os.path.join(td, f"{backend_tag}-honk-server-data")),
                    "--config",
                    honk_server_cfg,
                ],
                env=srv_env,
            )
        )
        for p in [
            28001, 28002, 28003, 28004, 28005, 28006, 28007,
            28009, 28010, 28011, 28013, 28015, 28016, 28017,
            28020, 28021, 28022, 28023, 28024, 28025,
        ]:
            wait_port(p, timeout=15.0)
        time.sleep(0.3)
    else:
        server_host = "127.0.0.1"
        base_port = 38000
        sb_srv_cfg = os.path.join(td, "sb_server.json")
        with open(sb_srv_cfg, "w", encoding="utf-8") as f:
            json.dump(
                {
                    "log": {"level": "error"},
                    "inbounds": [
                        {
                            "type": "mixed",
                            "tag": "mixed",
                            "listen": "127.0.0.1",
                            "listen_port": 38001,
                        },
                        {
                            "type": "shadowsocks",
                            "tag": "ss-aes",
                            "listen": "127.0.0.1",
                            "listen_port": 38002,
                            "method": "aes-256-gcm",
                            "password": SS_PASS,
                        },
                        {
                            "type": "shadowsocks",
                            "tag": "ss-chacha",
                            "listen": "127.0.0.1",
                            "listen_port": 38003,
                            "method": "chacha20-ietf-poly1305",
                            "password": SS_PASS,
                        },
                        {
                            "type": "shadowsocks",
                            "tag": "ss-2022",
                            "listen": "127.0.0.1",
                            "listen_port": 38004,
                            "method": "2022-blake3-aes-128-gcm",
                            "password": SS2022_PSK,
                        },
                        {
                            "type": "shadowsocks",
                            "tag": "ss-2022-multi",
                            "listen": "127.0.0.1",
                            "listen_port": 38013,
                            "method": "2022-blake3-aes-128-gcm",
                            "password": SS2022_IPSK,
                            "users": [{"name": "alice", "password": SS2022_UPSK}],
                        },
                        {
                            "type": "vless",
                            "tag": "vless-plain",
                            "listen": "127.0.0.1",
                            "listen_port": 38005,
                            "users": [{"uuid": UUID_STR}],
                        },
                        {
                            "type": "vless",
                            "tag": "vless-vision",
                            "listen": "127.0.0.1",
                            "listen_port": 38006,
                            "users": [{"uuid": UUID_STR, "flow": "xtls-rprx-vision"}],
                            "tls": {
                                "enabled": True,
                                "server_name": "localhost",
                                "certificate_path": cert_path,
                                "key_path": key_path,
                            },
                        },
                        {
                            "type": "trojan",
                            "tag": "trojan",
                            "listen": "127.0.0.1",
                            "listen_port": 38007,
                            "users": [{"password": TROJAN_PASS}],
                            "tls": {
                                "enabled": True,
                                "server_name": "localhost",
                                "certificate_path": cert_path,
                                "key_path": key_path,
                            },
                        },
                        {
                            "type": "hysteria2",
                            "tag": "hy2",
                            "listen": "127.0.0.1",
                            "listen_port": 38008,
                            "users": [{"password": HY2_PASS}],
                            "tls": {
                                "enabled": True,
                                "server_name": "localhost",
                                "certificate_path": cert_path,
                                "key_path": key_path,
                            },
                        },
                        {
                            "type": "snell",
                            "tag": "snell-v6",
                            "listen": "127.0.0.1",
                            "listen_port": 38009,
                            "version": 6,
                            "psk": SNELL_PSK,
                            "mode": "default",
                        },
                        {
                            "type": "vmess",
                            "tag": "vmess",
                            "listen": "127.0.0.1",
                            "listen_port": 38010,
                            "users": [{"uuid": UUID_STR, "alterId": 0}],
                        },
                        {
                            "type": "anytls",
                            "tag": "anytls",
                            "listen": "127.0.0.1",
                            "listen_port": 38011,
                            "users": [{"name": "alice", "password": TROJAN_PASS}],
                            "tls": {
                                "enabled": True,
                                "server_name": "localhost",
                                "certificate_path": cert_path,
                                "key_path": key_path,
                            },
                        },
                        {
                            "type": "tuic",
                            "tag": "tuic",
                            "listen": "127.0.0.1",
                            "listen_port": 38012,
                            "users": [{"uuid": UUID_STR, "password": TROJAN_PASS}],
                            "congestion_control": "bbr",
                            "tls": {
                                "enabled": True,
                                "server_name": "localhost",
                                "certificate_path": cert_path,
                                "key_path": key_path,
                                "alpn": ["h3"],
                            },
                        },
                    ],
                    "outbounds": [{"type": "direct", "tag": "direct"}],
                },
                f,
            )
        procs.append(subprocess.Popen([singbox_bin, "run", "--disable-color", "-c", sb_srv_cfg]))
        for p in [38001, 38002, 38003, 38004, 38005, 38006, 38007, 38009, 38010, 38011, 38013]:
            wait_port(p, timeout=15.0)
        time.sleep(0.3)

    try:
        server_pids = {"server": procs[0].pid} if procs else {}
        hk_items = [
            item
            for item in build_honk_client_protocols(server_host, base_port)
            if (selected_protocols is None or item[0] in selected_protocols)
            and not (backend_tag == "sing-box" and item[0] in HONK_ONLY_BACKEND_PROTOCOLS)
        ]
        block_checked = False
        for name, cport, _uri in hk_items:
            ccfg = os.path.join(td, f"{backend_tag}_honk_client_{name}.json")
            write_honk_client_config(ccfg, cport, name, server_host, base_port, pub_b64=pub_b64)
            cproc = subprocess.Popen(
                [
                    honk_bin,
                    "--data-dir",
                    os.path.abspath(os.path.join(td, f"{backend_tag}-honk-client-data-{name}")),
                    "--config",
                    ccfg,
                ]
            )
            try:
                wait_port(cport, timeout=15.0)
                body = http_get_via_socks5(cport, http_port, "/verify64k")
                assert hashlib.sha256(body).hexdigest() == CHUNK_64K_SHA256, f"honk {name} SHA-256 mismatch"
                if functional is not None:
                    functional.append({"case": name, "status": "PASS", "detail": "64 KiB SHA-256 verified"})
                    print(f"[win-e2e] PASS {name}", flush=True)
                    if not block_checked:
                        raw = http_get_via_http_proxy(cport, http_port, "/ping", host="sub.blocked.invalid:80")
                        assert b"200 OK" not in raw, f"blocked.invalid was not rejected: {raw!r}"
                        functional.append(
                            {"case": "routing-block", "status": "PASS", "detail": "blocked.invalid rejected"}
                        )
                        print("[win-e2e] PASS routing-block", flush=True)
                        block_checked = True
                res = bench_protocol(
                    cport,
                    http_port,
                    mb,
                    cpu_pids={"client": cproc.pid, **server_pids, **harness_pids},
                    pool=pool,
                )
                honk_results[name] = res
                print_par4_cpu(f"honk-client@{backend_tag}", name, res)
                print(
                    f"[win-bench][honk-client@{backend_tag}] {name}: 1s={res['single_mbs']:.1f} MB/s, 4s={res['par4_mbs']:.1f} MB/s, p50={res['p50_ms']:.2f} ms, connect p50={res['connect_p50_ms']:.2f} ms",
                    flush=True,
                )
            finally:
                stop_procs([cproc])

        if singbox_bin:
            sb_items = [
                item
                for item in build_singbox_outbounds(
                    server_host,
                    base_port,
                    pub_b64=pub_b64 if backend_tag != "sing-box" else "",
                    include_naive=backend_tag != "sing-box" and singbox_supports_naive_outbound(singbox_bin),
                    cert_path=cert_path if not external_server_host else "",
                )
                if (selected_protocols is None or item[0] in selected_protocols)
                and not (backend_tag == "sing-box" and item[0] in HONK_ONLY_BACKEND_PROTOCOLS)
            ]
            for name, cport, out_cfgs in sb_items:
                ccfg = os.path.join(td, f"{backend_tag}_sb_client_{name}.json")
                with open(ccfg, "w", encoding="utf-8") as f:
                    json.dump(
                        {
                            "log": {"level": "error"},
                            "inbounds": [
                                {
                                    "type": "mixed",
                                    "tag": "mixed-in",
                                    "listen": "127.0.0.1",
                                    "listen_port": cport,
                                }
                            ],
                            "outbounds": out_cfgs,
                            "route": {"final": "proxy"},
                        },
                        f,
                    )
                sblog_path = os.path.join(td, f"{backend_tag}_sb_client_{name}.log")
                with open(sblog_path, "w", encoding="utf-8") as sblog:
                    cproc = subprocess.Popen(
                        [singbox_bin, "run", "--disable-color", "-c", ccfg],
                        stdout=sblog,
                        stderr=subprocess.STDOUT,
                    )
                    try:
                        wait_port(cport, timeout=15.0)
                        body = http_get_via_socks5(cport, http_port, "/verify64k")
                        assert hashlib.sha256(body).hexdigest() == CHUNK_64K_SHA256, f"sing-box {name} SHA-256 mismatch"
                        res = bench_protocol(
                            cport,
                            http_port,
                            mb,
                            cpu_pids={"client": cproc.pid, **server_pids, **harness_pids},
                            pool=pool,
                        )
                        sb_results[name] = res
                        print_par4_cpu(f"sing-box-client@{backend_tag}", name, res)
                        print(
                            f"[win-bench][sing-box-client@{backend_tag}] {name}: 1s={res['single_mbs']:.1f} MB/s, 4s={res['par4_mbs']:.1f} MB/s, p50={res['p50_ms']:.2f} ms, connect p50={res['connect_p50_ms']:.2f} ms",
                            flush=True,
                        )
                    except Exception as exc:
                        sb_results[name] = {"failed": str(exc)}
                        print(f"[win-bench][sing-box-client@{backend_tag}] ERROR {name} failed: {exc}", flush=True)
                        sblog.flush()
                        with open(sblog_path, encoding="utf-8", errors="replace") as f:
                            tail = f.read()[-3000:]
                        if tail.strip():
                            print(f"--- sing-box {name} log ---\n{tail}", flush=True)
                    finally:
                        stop_procs([cproc])

        if concord_bin:
            concord_items = [
                item
                for item in build_concord_proxies(server_host, base_port)
                if selected_protocols is None or item[0] in selected_protocols
            ]
            for name, cport, proxy_cfg in concord_items:
                ccfg = os.path.join(td, f"{backend_tag}_concord_client_{name}.yaml")
                cdir = os.path.join(td, f"{backend_tag}_concord_home_{name}")
                os.makedirs(cdir, exist_ok=True)
                write_concord_client_config(ccfg, cport, proxy_cfg)
                clog_path = os.path.join(td, f"{backend_tag}_concord_client_{name}.log")
                with open(clog_path, "w", encoding="utf-8") as clog:
                    cproc = subprocess.Popen(
                        [concord_bin, "run", "-c", ccfg, "-d", cdir],
                        stdout=clog,
                        stderr=subprocess.STDOUT,
                    )
                    try:
                        wait_port(cport, timeout=15.0)
                        body = http_get_via_socks5(cport, http_port, "/verify64k")
                        assert hashlib.sha256(body).hexdigest() == CHUNK_64K_SHA256, f"concord {name} SHA-256 mismatch"
                        res = bench_protocol(
                            cport,
                            http_port,
                            mb,
                            cpu_pids={"client": cproc.pid, **server_pids, **harness_pids},
                            pool=pool,
                        )
                        concord_results[name] = res
                        print_par4_cpu(f"concord-client@{backend_tag}", name, res)
                        print(
                            f"[win-bench][concord-client@{backend_tag}] {name}: 1s={res['single_mbs']:.1f} MB/s, 4s={res['par4_mbs']:.1f} MB/s, p50={res['p50_ms']:.2f} ms, connect p50={res['connect_p50_ms']:.2f} ms",
                            flush=True,
                        )
                    except Exception as exc:
                        concord_results[name] = {"failed": str(exc)}
                        print(f"[win-bench][concord-client@{backend_tag}] ERROR {name} failed: {exc}", flush=True)
                        clog.flush()
                        with open(clog_path, encoding="utf-8", errors="replace") as f:
                            tail = f.read()[-3000:]
                        if tail.strip():
                            print(f"--- concord {name} log ---\n{tail}", flush=True)
                    finally:
                        stop_procs([cproc])
    finally:
        stop_procs(procs)
    return honk_results, sb_results, concord_results


def _contention_flag(a: dict[str, float], b: dict[str, float]) -> str:
    ac = a.get("par4_cores_client", 0.0) + a.get("par4_cores_server", 0.0)
    bc = b.get("par4_cores_client", 0.0) + b.get("par4_cores_server", 0.0)
    hi = max(ac, bc)
    lo = min(ac, bc)
    if hi >= 2.5 and lo > 0.0 and lo < hi * 0.75:
        return " ⚠️"
    return ""


def _render_backend_sections(
    lines: list[str],
    sec_num: int,
    backend_desc: str,
    hk_map: dict[str, dict[str, float]],
    sb_map: dict[str, dict[str, float]],
    cc_map: dict[str, dict[str, float]],
) -> int:
    def _cpu_cell(m: dict[str, float] | None) -> str:
        if not m:
            return "N/A"
        cc = m.get("par4_cpu_ms_per_mb_client")
        sc = m.get("par4_cpu_ms_per_mb_server")
        cco = m.get("par4_cores_client")
        sco = m.get("par4_cores_server")
        if cc is None and sc is None:
            return "N/A"
        c_txt = f"{cc:.2f} ({cco:.2f}c)" if cc is not None and cco is not None else "N/A"
        s_txt = f"{sc:.2f} ({sco:.2f}c)" if sc is not None and sco is not None else "N/A"
        return f"{c_txt} / {s_txt}"

    # Protocols already verified ahead of sing-box on 12-core real PC / decoupled WSL2 server.
    # Keep measuring them on CI, but mark them clearly as informational (non-gate) due to 4-vCPU same-host contention.
    real_pc_win = {"anytls", "hysteria2", "tuic"}

    def _proto_label(name: str) -> str:
        return f"`{name}`¹" if name in real_pc_win else f"`{name}`"

    lines += [
        "",
        f"### {sec_num}. Windows Client Speed Comparison (`honk.exe` vs `sing-box.exe` client, `{backend_desc}`)",
        "",
        f"1-Stream and 4-Stream are each the median of {STREAM_RUNS} runs, with their min–max in parentheses. `N/A` = protocol not supported/configured for that competitor. `cli / srv ms/MB` reports 4-stream CPU cost per MiB and average busy cores. `⚠️` = one side had `<75%` of the peer's total busy cores (`>=2.5c`), indicating likely host CPU contention. `¹` = already verified leading on 12-core real hardware / decoupled WSL2 server; tracked for reference only (not a primary 4-vCPU CI gate). Compare Δ within the same runner tier (`slow` / `mid` / `fast`), not raw MB/s across tiers.",
        "",
        "| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `sb` cli / srv ms/MB | p50 (`honk` / `sb`) |",
        "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for name, hk in hk_map.items():
        sb = sb_map.get(name)
        label = _proto_label(name)
        if sb and sb.get("failed"):
            reason = str(sb["failed"]).replace("|", "/").replace("\n", " ")[:80]
            lines.append(
                f"| {label} | **{rate_cell(hk, 'single')}** | **FAIL** | {reason} | "
                f"**{rate_cell(hk, 'par4')}** | **FAIL** | — | "
                f"{_cpu_cell(hk)} | FAIL | {hk['p50_ms']:.2f} / FAIL |"
            )
        elif sb:
            d1 = (hk["single_mbs"] - sb["single_mbs"]) / max(sb["single_mbs"], 1e-6) * 100.0
            d4 = (hk["par4_mbs"] - sb["par4_mbs"]) / max(sb["par4_mbs"], 1e-6) * 100.0
            lines.append(
                f"| {label} | **{rate_cell(hk, 'single')}** | {rate_cell(sb, 'single')} | {d1:+.1f}% | "
                f"**{rate_cell(hk, 'par4')}** | {rate_cell(sb, 'par4')} | {d4:+.1f}%{_contention_flag(hk, sb)} | "
                f"{_cpu_cell(hk)} | {_cpu_cell(sb)} | "
                f"{hk['p50_ms']:.2f} / {sb['p50_ms']:.2f} ms |"
            )
        else:
            lines.append(
                f"| {label} | **{rate_cell(hk, 'single')}** | N/A | N/A | "
                f"**{rate_cell(hk, 'par4')}** | N/A | N/A | "
                f"{_cpu_cell(hk)} | N/A | {hk['p50_ms']:.2f} / N/A ms |"
            )

    sec_num += 1
    lines += [
        "",
        f"### {sec_num}. Client Latency Breakdown (`{backend_desc}`, sequential p50 / p95)",
        "",
        "`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).",
        "",
        "| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |",
        "| :--- | ---: | ---: | ---: |",
    ]
    lines.extend(
        f"| `{name}` | {hk['connect_p50_ms']:.2f} / FAIL | {hk['p50_ms']:.2f} / FAIL | {hk.get('p95_ms', 0):.2f} / FAIL |"
        if (sb := sb_map.get(name)) and sb.get("failed")
        else (
            f"| `{name}` | {hk['connect_p50_ms']:.2f} / {sb.get('connect_p50_ms', 0):.2f} ms | {hk['p50_ms']:.2f} / {sb.get('p50_ms', 0):.2f} ms | {hk.get('p95_ms', 0):.2f} / {sb.get('p95_ms', 0):.2f} ms |"
            if sb
            else f"| `{name}` | {hk['connect_p50_ms']:.2f} / N/A ms | {hk['p50_ms']:.2f} / N/A ms | {hk.get('p95_ms', 0):.2f} / N/A ms |"
        )
        for name, hk in hk_map.items()
    )
    sec_num += 1
    if cc_map:
        lines += [
            "",
            f"### {sec_num}. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `{backend_desc}`)",
            "",
            "| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |",
            "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
        ]
        for name, hk in hk_map.items():
            cc = cc_map.get(name)
            label = _proto_label(name)
            if cc and cc.get("failed"):
                reason = str(cc["failed"]).replace("|", "/").replace("\n", " ")[:80]
                lines.append(
                    f"| {label} | **{rate_cell(hk, 'single')}** | **FAIL** | {reason} | "
                    f"**{rate_cell(hk, 'par4')}** | **FAIL** | — | "
                    f"{_cpu_cell(hk)} | FAIL | {hk['p50_ms']:.2f} / FAIL |"
                )
            elif cc:
                d1 = (hk["single_mbs"] - cc["single_mbs"]) / max(cc["single_mbs"], 1e-6) * 100.0
                d4 = (hk["par4_mbs"] - cc["par4_mbs"]) / max(cc["par4_mbs"], 1e-6) * 100.0
                lines.append(
                    f"| {label} | **{rate_cell(hk, 'single')}** | {rate_cell(cc, 'single')} | {d1:+.1f}% | "
                    f"**{rate_cell(hk, 'par4')}** | {rate_cell(cc, 'par4')} | {d4:+.1f}%{_contention_flag(hk, cc)} | "
                    f"{_cpu_cell(hk)} | {_cpu_cell(cc)} | "
                    f"{hk['p50_ms']:.2f} / {cc['p50_ms']:.2f} ms |"
                )
            else:
                lines.append(
                    f"| {label} | **{rate_cell(hk, 'single')}** | N/A | N/A | "
                    f"**{rate_cell(hk, 'par4')}** | N/A | N/A | "
                    f"{_cpu_cell(hk)} | N/A | {hk['p50_ms']:.2f} / N/A ms |"
                )
        sec_num += 1
    return sec_num


def render_markdown(report: dict) -> str:
    runner = report.get("runner", {})
    runner_line = []
    if isinstance(runner, dict) and runner.get("cpu"):
        tier = runner.get("tier", "unknown")
        tier_suffix = f" | **Tier**: `{tier}`" if tier != "unknown" else ""
        runner_line = [
            f"- **Runner**: `{runner['cpu']}` ({runner.get('cores', 0)} vCPU, {runner.get('ram_gib', 0.0)} GiB RAM, {runner.get('os', '')}/{runner.get('arch', '')}){tier_suffix}",
        ]
    lines = [
        "## Windows `honk.exe` Functional E2E & Speed Comparison",
        "",
        f"- **honk.exe**: `{report['honk_size_mib']:.2f} MiB`"
        + (
            f" | **sing-box.exe**: `{report['singbox_size_mib']:.2f} MiB` (`{report.get('singbox_version', '')}`)"
            if report.get("singbox_size_mib")
            else ""
        )
        + (
            f" | **concord.exe**: `{report['concord_size_mib']:.2f} MiB`"
            if report.get("concord_size_mib")
            else ""
        ),
        *runner_line,
        "",
        "### 1. Functional E2E Matrix",
        "",
        "| Test Case | Status | Details |",
        "| :--- | :---: | :--- |",
    ]
    for item in report["functional"]:
        lines.append(f"| `{item['case']}` | **{item['status']}** | {item['detail']} |")

    sec_num = 2
    backends = report.get("backends", {})
    if backends:
        if "honk" in backends and "sing-box" in backends:
            hk_dual = backends["honk"].get("honk", {})
            sb_dual = backends["sing-box"].get("singbox", {})
            if hk_dual and sb_dual:
                lines += [
                    "",
                    f"### {sec_num}. Dual-End Self-Hosting Comparison (`honk.exe↔honk.exe` vs `sing-box.exe↔sing-box.exe`)",
                    "",
                    "| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sb`) |",
                    "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
                ]
                for name, hk in hk_dual.items():
                    sb = sb_dual.get(name)
                    if sb and sb.get("failed"):
                        reason = str(sb["failed"]).replace("|", "/").replace("\n", " ")[:80]
                        lines.append(
                            f"| `{name}` | **{rate_cell(hk, 'single')}** | **FAIL** | {reason} | "
                            f"**{rate_cell(hk, 'par4')}** | **FAIL** | — | "
                            f"{hk['p50_ms']:.2f} / FAIL |"
                        )
                    elif sb:
                        d1 = (hk["single_mbs"] - sb["single_mbs"]) / max(sb["single_mbs"], 1e-6) * 100.0
                        d4 = (hk["par4_mbs"] - sb["par4_mbs"]) / max(sb["par4_mbs"], 1e-6) * 100.0
                        lines.append(
                            f"| `{name}` | **{rate_cell(hk, 'single')}** | {rate_cell(sb, 'single')} | {d1:+.1f}% | "
                            f"**{rate_cell(hk, 'par4')}** | {rate_cell(sb, 'par4')} | {d4:+.1f}%{_contention_flag(hk, sb)} | "
                            f"{hk['p50_ms']:.2f} / {sb['p50_ms']:.2f} ms |"
                        )
                sec_num += 1
        for key, desc in (("honk", "shared honk.exe backend"), ("sing-box", "shared sing-box backend")):
            if key in backends:
                b = backends[key]
                sec_num = _render_backend_sections(lines, sec_num, desc, b.get("honk", {}), b.get("singbox", {}), b.get("concord", {}))
    else:
        backend_desc = report.get("server_backend", "shared backend")
        _render_backend_sections(lines, sec_num, backend_desc, report["honk"], report.get("singbox", {}), report.get("concord", {}))
    return "\n".join(lines) + "\n"


def parse_protocols(raw: str) -> set[str] | None:
    tokens = [t.strip().lower().replace("_", "-") for t in raw.replace(",", " ").split() if t.strip()]
    if not tokens or tokens == ["all"]:
        return None
    valid = {
        "ss-aes256",
        "ss-chacha20",
        "ss-2022",
        "ss-2022-multi",
        "vless-plain",
        "vless-tls-vision",
        "trojan-tls",
        "hysteria2",
        "snell-v6",
        "vmess",
        "anytls",
        "tuic",
        "http",
        "socks",
        "trusttunnel-h2",
        "trusttunnel-h3",
        "vless-reality-vision",
        "naive",
        "shadowtls",
        "shadowtls-ss2022",
        "shadowtls-snell-v6",
        "shadowtls-vless-plain",
        "shadowtls-vmess",
        "shadowtls-trojan",
    }
    aliases = {
        "hy2": "hysteria2",
        "vless-vision": "vless-tls-vision",
        "ss-aead": "ss-aes256",
        "snell": "snell-v6",
        "tuic-v5": "tuic",
        "trusttunnel": "trusttunnel-h2",
    }
    linux_only: set[str] = set()
    selected: set[str] = set()
    unknown: list[str] = []
    for tok in tokens:
        canon = aliases.get(tok, tok)
        if canon in valid:
            selected.add(canon)
        elif canon not in linux_only:
            unknown.append(tok)
    if unknown:
        raise SystemExit(f"error: unknown protocol(s) {unknown}; valid: {', '.join(sorted(valid))}")
    return selected


def main() -> int:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("honk_bin", help="Path to honk.exe")
    ap.add_argument("--sing-box", default="", help="Optional path to sing-box.exe control group")
    ap.add_argument("--concord", default="", help="Optional path to concord.exe control group")
    ap.add_argument("--bytes-mb", type=int, default=32, help="Payload size per stream in MiB")
    ap.add_argument("--md-out", default="", help="Optional Markdown summary output path")
    ap.add_argument("--json-out", default="", help="Optional JSON report output path")
    ap.add_argument("--protocols", default="", help="Comma-separated protocol filter (empty = all)")
    ap.add_argument(
        "--server-backend",
        choices=("sing-box", "honk", "both"),
        default="sing-box",
        help="Local shared server backend for client benchmarks (default: sing-box)",
    )
    ap.add_argument(
        "--server-bin",
        default="",
        help="Optional honk-server.exe used when --server-backend includes honk; defaults to honk_bin",
    )
    ap.add_argument(
        "--server-host",
        default="",
        help="Optional external Linux server host IP; bypasses starting local servers for speed compare",
    )
    ap.add_argument("--target-port", type=int, default=0, help="Optional external HTTP target port")
    args = ap.parse_args()
    selected_protocols = parse_protocols(args.protocols)
    if selected_protocols == set():
        note = f"No Windows protocols selected by --protocols {args.protocols!r}; skipped.\n"
        print(note, end="", flush=True)
        if args.md_out:
            with open(args.md_out, "w", encoding="utf-8") as f:
                f.write(note)
        return 0

    if args.target_port:
        http_port = args.target_port
        target_proc = None
        harness_pids = {"harness": os.getpid()}
    else:
        port_queue = multiprocessing.Queue()
        target_proc = multiprocessing.Process(target=serve_target, args=(port_queue,), daemon=True)
        target_proc.start()
        http_port = port_queue.get(timeout=30)
        harness_pids = {"target": target_proc.pid, "harness": os.getpid()}
    pool = multiprocessing.Pool(4)

    functional: list[dict[str, str]] = []
    honk_bench: dict[str, dict[str, float]] = {}

    with tempfile.TemporaryDirectory(prefix="honk-win-e2e-") as td:
        cert_path, key_path, priv_b64, pub_b64 = gen_self_signed_cert(td)
        tls_decoy_srv, fallback_tls_port = start_fallback_tls_server(cert_path, key_path)
        server_bin = args.server_bin or args.honk_bin
        server_cfg = os.path.join(td, "server.json")
        with open(server_cfg, "w", encoding="utf-8") as f:
            json.dump(
                {
                    "log": {"level": "warn"},
                    "inbounds": [
                        {"tag": "in_mixed", "type": "mixed", "listen": "127.0.0.1:28001"},
                        {"tag": "in_ss", "type": "ss", "listen": "127.0.0.1:28002", "method": "aes-256-gcm", "password": SS_PASS},
                        {"tag": "in_ss_chacha", "type": "ss", "listen": "127.0.0.1:28003", "method": "chacha20-ietf-poly1305", "password": SS_PASS},
                        {"tag": "in_ss2022", "type": "ss", "listen": "127.0.0.1:28004", "method": "2022-blake3-aes-128-gcm", "password": SS2022_PSK},
                        {"tag": "in_ss2022_multi", "type": "ss", "listen": "127.0.0.1:28013", "method": "2022-blake3-aes-128-gcm", "password": SS2022_IPSK, "users": [{"name": "alice", "credential": SS2022_UPSK}]},
                        {"tag": "in_vless_plain", "type": "vless", "listen": "127.0.0.1:28005", "uuid": UUID_STR},
                        {"tag": "in_vless_vision", "type": "vless", "listen": "127.0.0.1:28006", "uuid": UUID_STR, "flow": "xtls-rprx-vision", "tls": {"enabled": True, "certificate_path": cert_path, "key_path": key_path}},
                        {"tag": "in_trojan", "type": "trojan", "listen": "127.0.0.1:28007", "password": TROJAN_PASS, "tls": {"enabled": True, "certificate_path": cert_path, "key_path": key_path}},
                        {"tag": "in_hy2", "type": "hysteria2", "listen": "127.0.0.1:28008", "password": HY2_PASS, "tls": {"enabled": True, "certificate_path": cert_path, "key_path": key_path}},
                        {"tag": "in_snell_v6", "type": "snell", "listen": "127.0.0.1:28009", "password": SNELL_PSK, "version": 6, "snell_mode": "default"},
                        {"tag": "in_vmess", "type": "vmess", "listen": "127.0.0.1:28010", "uuid": UUID_STR},
                        {"tag": "in_anytls", "type": "anytls", "listen": "127.0.0.1:28011", "password": TROJAN_PASS, "tls": {"enabled": True, "certificate_path": cert_path, "key_path": key_path}},
                        {"tag": "in_tuic", "type": "tuic", "listen": "127.0.0.1:28012", "uuid": UUID_STR, "password": TROJAN_PASS, "congestion_control": "bbr", "tls": {"enabled": True, "certificate_path": cert_path, "key_path": key_path}},
                        {"tag": "in_trusttunnel", "type": "trusttunnel", "listen": "127.0.0.1:28015", "users": [{"name": "alice", "credential": TROJAN_PASS}], "http3": True, "tls": {"enabled": True, "certificate_path": cert_path, "key_path": key_path, "alpn": ["h2"]}},
                        {"tag": "in_vless_reality", "type": "vless", "listen": "127.0.0.1:28016", "uuid": UUID_STR, "flow": "xtls-rprx-vision", "tls": {"enabled": True, "server_name": ["localhost"], "reality": {"enabled": True, "handshake": {"server": "127.0.0.1", "server_port": fallback_tls_port}, "private_key": priv_b64, "short_id": [SHORT_ID]}}},
                        {"tag": "in_naive", "type": "naive", "listen": "127.0.0.1:28017", "users": [{"name": "alice", "credential": TROJAN_PASS}], "tls": {"enabled": True, "certificate_path": cert_path, "key_path": key_path, "alpn": ["h2"]}},
                        {"tag": "in_shadowtls", "type": "shadowtls", "listen": "127.0.0.1:28020", "password": SHADOWTLS_PASS, "handshake_dest": f"127.0.0.1:{fallback_tls_port}", "inner_dest": "127.0.0.1:28002"},
                        {"tag": "in_shadowtls_ss2022", "type": "shadowtls", "listen": "127.0.0.1:28021", "password": SHADOWTLS_PASS, "handshake_dest": f"127.0.0.1:{fallback_tls_port}", "inner_dest": "127.0.0.1:28004"},
                        {"tag": "in_shadowtls_snell_v6", "type": "shadowtls", "listen": "127.0.0.1:28022", "password": SHADOWTLS_PASS, "handshake_dest": f"127.0.0.1:{fallback_tls_port}", "inner_dest": "127.0.0.1:28009"},
                        {"tag": "in_shadowtls_vless_plain", "type": "shadowtls", "listen": "127.0.0.1:28023", "password": SHADOWTLS_PASS, "handshake_dest": f"127.0.0.1:{fallback_tls_port}", "inner_dest": "127.0.0.1:28005"},
                        {"tag": "in_shadowtls_vmess", "type": "shadowtls", "listen": "127.0.0.1:28024", "password": SHADOWTLS_PASS, "handshake_dest": f"127.0.0.1:{fallback_tls_port}", "inner_dest": "127.0.0.1:28010"},
                        {"tag": "in_shadowtls_trojan", "type": "shadowtls", "listen": "127.0.0.1:28025", "password": SHADOWTLS_PASS, "handshake_dest": f"127.0.0.1:{fallback_tls_port}", "inner_dest": "127.0.0.1:28007"},
                    ],
                    "route": {"final": "direct"},
                },
                f,
                indent=2,
            )

        ss_b64 = base64.b64encode(f"aes-256-gcm:{SS_PASS}".encode()).decode()
        ss_chacha_b64 = base64.b64encode(f"chacha20-ietf-poly1305:{SS_PASS}".encode()).decode()
        ss2022_b64 = base64.b64encode(f"2022-blake3-aes-128-gcm:{SS2022_PSK}".encode()).decode()
        ss2022_multi_b64 = base64.b64encode(f"2022-blake3-aes-128-gcm:{SS2022_IPSK}:{SS2022_UPSK}".encode()).decode()
        protocols = [
            ("ss-aes256", 29002, f"ss://{ss_b64}@127.0.0.1:28002#win-ss"),
            ("ss-chacha20", 29003, f"ss://{ss_chacha_b64}@127.0.0.1:28003#win-ss-chacha"),
            ("ss-2022", 29004, f"ss://{ss2022_b64}@127.0.0.1:28004#win-ss2022"),
            ("ss-2022-multi", 29017, f"ss://{ss2022_multi_b64}@127.0.0.1:28013#win-ss2022-multi"),
            ("vless-plain", 29005, f"vless://{UUID_STR}@127.0.0.1:28005?security=none#win-vless-plain"),
            (
                "vless-tls-vision",
                29006,
                f"vless://{UUID_STR}@127.0.0.1:28006?security=tls&sni=localhost&allowInsecure=1&flow=xtls-rprx-vision#win-vision",
            ),
            (
                "trojan-tls",
                29007,
                f"trojan://{TROJAN_PASS}@127.0.0.1:28007?sni=localhost&allowInsecure=1#win-trojan",
            ),
            (
                "hysteria2",
                29008,
                f"hysteria2://{HY2_PASS}@127.0.0.1:28008?sni=localhost&insecure=1#win-hy2",
            ),
            (
                "snell-v6",
                29009,
                f"snell://{SNELL_PSK}@127.0.0.1:28009?version=6&mode=default#win-snell-v6",
            ),
            ("vmess", 29010, f"vmess://{UUID_STR}@127.0.0.1:28010#win-vmess"),
            (
                "anytls",
                29011,
                f"anytls://{TROJAN_PASS}@127.0.0.1:28011?sni=localhost&insecure=1#win-anytls",
            ),
            (
                "tuic",
                29012,
                f"tuic://{UUID_STR}:{TROJAN_PASS}@127.0.0.1:28012?sni=localhost&allow_insecure=1#win-tuic",
            ),
            ("http", 29013, "http://127.0.0.1:28001#win-http"),
            ("socks", 29014, "socks5://127.0.0.1:28001#win-socks"),
            ("trusttunnel-h2", 29015, f"trusttunnel://alice:{TROJAN_PASS}@127.0.0.1:28015#win-trusttunnel-h2"),
            ("trusttunnel-h3", 29016, f"trusttunnel://alice:{TROJAN_PASS}@127.0.0.1:28015?h3=true#win-trusttunnel-h3"),
            ("vless-reality-vision", 29018, ""),
            ("naive", 29019, ""),
            ("shadowtls", 29020, ""),
            ("shadowtls-ss2022", 29021, ""),
            ("shadowtls-snell-v6", 29022, ""),
            ("shadowtls-vless-plain", 29023, ""),
            ("shadowtls-vmess", 29024, ""),
            ("shadowtls-trojan", 29025, ""),
        ]
        if selected_protocols is not None:
            protocols = [item for item in protocols if item[0] in selected_protocols]
        if not protocols:
            raise RuntimeError("No protocols selected by --protocols")

        if not args.server_host and args.server_backend != "sing-box":
            srv_procs: list[subprocess.Popen] = []
            try:
                srv_env = {**os.environ, "RUST_LOG": "warn"}
                srv_procs.append(
                    subprocess.Popen(
                        [
                            server_bin,
                            "--data-dir",
                            os.path.abspath(os.path.join(td, "honk-server-data")),
                            "--config",
                            server_cfg,
                        ],
                        env=srv_env,
                    )
                )
                for p in [
                    28001, 28002, 28003, 28004, 28005, 28006, 28007,
                    28009, 28010, 28011, 28013, 28015, 28016, 28017,
                    28020, 28021, 28022, 28023, 28024, 28025,
                ]:
                    wait_port(p, timeout=15.0)
                time.sleep(0.3)

                raw = http_get_via_http_proxy(28001, http_port, "/ping")
                assert b"pong-win-smoke" in raw, f"mixed-http failed: {raw!r}"
                functional.append({"case": "mixed-http", "status": "PASS", "detail": "HTTP proxy verified"})
                print("[win-e2e] PASS mixed-http", flush=True)

                body = http_get_via_socks5(28001, http_port, "/verify64k")
                assert hashlib.sha256(body).hexdigest() == CHUNK_64K_SHA256
                functional.append({"case": "mixed-socks5", "status": "PASS", "detail": "64 KiB SHA-256 verified"})
                print("[win-e2e] PASS mixed-socks5", flush=True)

                block_checked = False
                for name, cport, _uri in protocols:
                    ccfg = os.path.join(td, f"client_{name}.json")
                    write_honk_client_config(ccfg, cport, name, pub_b64=pub_b64)
                    cproc = subprocess.Popen(
                        [
                            args.honk_bin,
                            "--data-dir",
                            os.path.abspath(os.path.join(td, f"honk-client-data-{name}")),
                            "--config",
                            ccfg,
                        ]
                    )
                    try:
                        wait_port(cport, timeout=15.0)
                        body = http_get_via_socks5(cport, http_port, "/verify64k")
                        assert hashlib.sha256(body).hexdigest() == CHUNK_64K_SHA256, f"{name} SHA-256 mismatch"
                        functional.append({"case": name, "status": "PASS", "detail": "64 KiB SHA-256 verified"})
                        print(f"[win-e2e] PASS {name}", flush=True)

                        if not block_checked:
                            raw = http_get_via_http_proxy(cport, http_port, "/ping", host="sub.blocked.invalid:80")
                            assert b"200 OK" not in raw, f"blocked.invalid was not rejected: {raw!r}"
                            functional.append(
                                {"case": "routing-block", "status": "PASS", "detail": "blocked.invalid rejected"}
                            )
                            print("[win-e2e] PASS routing-block", flush=True)
                            block_checked = True

                        if not args.sing_box and not args.concord and args.server_backend == "sing-box":
                            res = bench_protocol(
                                cport,
                                http_port,
                                args.bytes_mb,
                                cpu_pids={"client": cproc.pid, "server": srv_procs[0].pid, **harness_pids},
                                pool=pool,
                            )
                            honk_bench[name] = res
                            print_par4_cpu("honk-client", name, res)
                    finally:
                        stop_procs([cproc])
            finally:
                stop_procs(srv_procs)
        elif args.server_host:
            for name, cport, _uri in build_honk_client_protocols(args.server_host, 28000):
                if selected_protocols is not None and name not in selected_protocols:
                    continue
                ccfg = os.path.join(td, f"ext_client_{name}.json")
                write_honk_client_config(ccfg, cport, name, args.server_host, 28000)
                cproc = subprocess.Popen(
                    [
                        args.honk_bin,
                        "--data-dir",
                        os.path.abspath(os.path.join(td, f"ext-honk-client-data-{name}")),
                        "--config",
                        ccfg,
                    ]
                )
                try:
                    wait_port(cport, timeout=15.0)
                    body = http_get_via_socks5(cport, http_port, "/verify64k")
                    assert hashlib.sha256(body).hexdigest() == CHUNK_64K_SHA256, f"{name} SHA-256 mismatch"
                    functional.append({"case": name, "status": "PASS", "detail": "64 KiB SHA-256 verified"})
                    print(f"[win-e2e] PASS {name}", flush=True)
                finally:
                    stop_procs([cproc])

        sb_bench: dict[str, dict[str, float]] = {}
        cc_bench: dict[str, dict[str, float]] = {}
        backends_report: dict[str, dict[str, dict[str, dict[str, float]]]] = {}
        sb_size_mib = round(os.path.getsize(args.sing_box) / (1024 * 1024), 2) if args.sing_box else 0.0
        cc_size_mib = round(os.path.getsize(args.concord) / (1024 * 1024), 2) if args.concord else 0.0
        sb_version = ""
        if args.sing_box:
            out = subprocess.run([args.sing_box, "version"], text=True, capture_output=True, check=False)
            sb_version = out.stdout.splitlines()[0].strip() if out.stdout else ""

        if args.server_host:
            server_backend = f"external Linux server ({args.server_host})"
            if args.sing_box or args.concord:
                honk_bench, sb_bench, cc_bench = run_shared_client_suite(
                    args.honk_bin,
                    args.sing_box,
                    td,
                    cert_path,
                    key_path,
                    http_port,
                    args.bytes_mb,
                    pool,
                    harness_pids,
                    selected_protocols,
                    external_server_host=args.server_host,
                    concord_bin=args.concord,
                )
        else:
            if args.server_backend == "both":
                run_backends = ["honk", "sing-box"] if args.sing_box else ["honk"]
            elif args.server_backend == "sing-box":
                run_backends = ["sing-box"] if (args.sing_box or args.concord) else []
            else:
                run_backends = ["honk"]

            for backend in run_backends:
                hk_b, sb_b, cc_b = run_shared_client_suite(
                    args.honk_bin,
                    args.sing_box,
                    td,
                    cert_path,
                    key_path,
                    http_port,
                    args.bytes_mb,
                    pool,
                    harness_pids,
                    selected_protocols,
                    concord_bin=args.concord,
                    server_backend=backend,
                    honk_server_cfg=server_cfg,
                    functional=functional if (backend == "sing-box" and not functional) else None,
                    server_bin=server_bin,
                    pub_b64=pub_b64,
                )
                backends_report[backend] = {"honk": hk_b, "singbox": sb_b, "concord": cc_b}

            if "sing-box" in backends_report:
                primary = backends_report["sing-box"]
                server_backend = "both (honk.exe & sing-box.exe)" if "honk" in backends_report else "shared sing-box backend"
            elif "honk" in backends_report:
                primary = backends_report["honk"]
                server_backend = "shared honk.exe backend"
            else:
                primary = None
                server_backend = "honk.exe self-hosted"

            if primary is not None:
                honk_bench = primary["honk"]
                sb_bench = primary["singbox"]
                cc_bench = primary["concord"]

        pool.close()
        pool.join()
        tls_decoy_srv.shutdown()
        tls_decoy_srv.server_close()
        if target_proc is not None:
            target_proc.terminate()
            target_proc.join(timeout=5)

    runner_info = collect_runner_info(sb_bench or cc_bench)
    print(
        f"[runner] cpu={runner_info['cpu']} cores={runner_info['cores']} "
        f"ram={runner_info['ram_gib']}GiB tier={runner_info['tier']}",
        flush=True,
    )
    report = {
        "honk_size_mib": round(os.path.getsize(args.honk_bin) / (1024 * 1024), 2),
        "singbox_size_mib": sb_size_mib,
        "concord_size_mib": cc_size_mib,
        "singbox_version": sb_version,
        "server_backend": server_backend,
        "runner": runner_info,
        "bytes_mb": args.bytes_mb,
        "functional": functional,
        "honk": honk_bench,
        "singbox": sb_bench,
        "concord": cc_bench,
        "backends": backends_report,
    }
    md = render_markdown(report)
    print("\n" + md, flush=True)

    if args.json_out:
        os.makedirs(os.path.dirname(os.path.abspath(args.json_out)), exist_ok=True)
        with open(args.json_out, "w", encoding="utf-8") as f:
            json.dump(report, f, indent=2)
    if args.md_out:
        os.makedirs(os.path.dirname(os.path.abspath(args.md_out)), exist_ok=True)
        with open(args.md_out, "w", encoding="utf-8") as f:
            f.write(md)

    bench_failures = []
    for backend, bdata in backends_report.items():
        for engine, emap in bdata.items():
            if isinstance(emap, dict):
                for proto, entry in emap.items():
                    if isinstance(entry, dict) and entry.get("failed"):
                        bench_failures.append(f"{backend}/{engine}/{proto}: {entry['failed']}")
    if bench_failures:
        print(
            f"[win-bench] ERROR {len(bench_failures)} benchmark case(s) failed:",
            file=sys.stderr,
            flush=True,
        )
        for item in bench_failures:
            print(f"  - {item}", file=sys.stderr, flush=True)
        return 1
    print(f"All {len(functional)} Windows client E2E checks PASSED!", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

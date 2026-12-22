#!/usr/bin/env python3
"""Local real-machine Windows client benchmark driven from WSL2.

Runs the `sing-box` backend server and HTTP download target inside WSL2 Linux
(measuring exact server CPU ms/MB via /proc/<pid>/stat), launches Windows
`honk-box.exe` (with `--outbound proxy`) and optional `sing-box.exe` clients,
and drives downloads with Windows built-in `curl.exe --socks5-hostname 127.0.0.1`
to avoid WSL2->host firewall issues.
"""
import argparse
import base64
import concurrent.futures
import http.server
import json
import os
import shutil
import socket
import statistics
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

HY2_PASS = "honk-hy2-test-pass"
TUIC_UUID = "00000000-0000-4000-8000-000000000001"
TUIC_PASS = "honk-tuic-test-pass"
VLESS_UUID = "00000000-0000-4000-8000-000000000002"
VMESS_UUID = "00000000-0000-4000-8000-000000000003"
TROJAN_PASS = "honk-trojan-test-pass"
ANYTLS_PASS = "honk-anytls-test-pass"
SS_AES_PASS = "honk-ss-aes-test-pass"
SS_CHACHA_PASS = "honk-ss-chacha-test-pass"
SS_2022_KEY = base64.b64encode(bytes(range(1, 17))).decode()
SS_2022_USER_KEY = base64.b64encode(bytes(range(17, 33))).decode()
HTTP_USER = "honk"
HTTP_PASS = "honk-http-pass"

PORTS = {
    "ss-aes256": 38001,
    "ss-chacha20": 38002,
    "ss-2022": 38003,
    "ss-2022-multi": 38004,
    "vless-plain": 38005,
    "trojan-tls": 38007,
    "hysteria2": 38008,
    "vmess": 38010,
    "anytls": 38011,
    "tuic": 38012,
    "http": 38014,
    "socks": 38015,
}
DEFAULT_PROTOCOLS = list(PORTS.keys())
TARGET_PORT = 18080
CHUNK = bytes([0x42]) * (256 * 1024)


def detect_wsl_ip() -> str:
    out = subprocess.check_output(["hostname", "-I"], text=True).strip()
    for tok in out.split():
        if not tok.startswith("127.") and ":" not in tok:
            return tok
    raise RuntimeError(f"could not detect WSL2 IPv4 from hostname -I: {out!r}")


def wsl_to_win_path(path: str) -> str:
    return subprocess.check_output(["wslpath", "-w", path], text=True).strip()


def free_port() -> int:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def read_proc_cpu_sec(pid: int) -> float:
    with open(f"/proc/{pid}/stat", "r", encoding="utf-8") as f:
        parts = f.read().split(")")[-1].split()
    utime = int(parts[11])
    stime = int(parts[12])
    return (utime + stime) / os.sysconf("SC_CLK_TCK")


def gen_cert(td: str) -> tuple[str, str]:
    cert = os.path.join(td, "cert.pem")
    key = os.path.join(td, "key.pem")
    subprocess.run(
        [
            "openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes",
            "-keyout", key, "-out", cert, "-days", "1", "-subj", "/CN=localhost",
        ],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    return cert, key


def build_server_inbounds(listen: str, cert: str, key: str, protos: list[str]) -> list[dict]:
    tls = {"enabled": True, "server_name": "localhost", "certificate_path": cert, "key_path": key}
    tls_h3 = {**tls, "alpn": ["h3"]}
    defs = {
        "ss-aes256": {"type": "shadowsocks", "tag": "ss-aes256", "listen": listen, "listen_port": PORTS["ss-aes256"], "method": "aes-256-gcm", "password": SS_AES_PASS},
        "ss-chacha20": {"type": "shadowsocks", "tag": "ss-chacha20", "listen": listen, "listen_port": PORTS["ss-chacha20"], "method": "chacha20-ietf-poly1305", "password": SS_CHACHA_PASS},
        "ss-2022": {"type": "shadowsocks", "tag": "ss-2022", "listen": listen, "listen_port": PORTS["ss-2022"], "method": "2022-blake3-aes-128-gcm", "password": SS_2022_KEY},
        "ss-2022-multi": {"type": "shadowsocks", "tag": "ss-2022-multi", "listen": listen, "listen_port": PORTS["ss-2022-multi"], "method": "2022-blake3-aes-128-gcm", "password": SS_2022_KEY, "users": [{"name": "alice", "password": SS_2022_USER_KEY}]},
        "vless-plain": {"type": "vless", "tag": "vless-plain", "listen": listen, "listen_port": PORTS["vless-plain"], "users": [{"uuid": VLESS_UUID}]},
        "trojan-tls": {"type": "trojan", "tag": "trojan-tls", "listen": listen, "listen_port": PORTS["trojan-tls"], "users": [{"password": TROJAN_PASS}], "tls": tls},
        "hysteria2": {"type": "hysteria2", "tag": "hysteria2", "listen": listen, "listen_port": PORTS["hysteria2"], "users": [{"password": HY2_PASS}], "tls": tls},
        "vmess": {"type": "vmess", "tag": "vmess", "listen": listen, "listen_port": PORTS["vmess"], "users": [{"uuid": VMESS_UUID}]},
        "anytls": {"type": "anytls", "tag": "anytls", "listen": listen, "listen_port": PORTS["anytls"], "users": [{"name": "alice", "password": ANYTLS_PASS}], "tls": tls},
        "tuic": {"type": "tuic", "tag": "tuic", "listen": listen, "listen_port": PORTS["tuic"], "users": [{"uuid": TUIC_UUID, "password": TUIC_PASS}], "congestion_control": "bbr", "tls": tls_h3},
        "http": {"type": "http", "tag": "http", "listen": listen, "listen_port": PORTS["http"], "users": [{"username": HTTP_USER, "password": HTTP_PASS}]},
        "socks": {"type": "socks", "tag": "socks", "listen": listen, "listen_port": PORTS["socks"], "users": [{"username": HTTP_USER, "password": HTTP_PASS}]},
    }
    return [defs[p] for p in protos]


def build_outbound(proto: str, server: str) -> dict:
    tls = {"enabled": True, "server_name": "localhost", "insecure": True}
    tls_h3 = {**tls, "alpn": ["h3"]}
    port = PORTS[proto]
    defs = {
        "ss-aes256": {"type": "shadowsocks", "tag": "proxy", "server": server, "server_port": port, "method": "aes-256-gcm", "password": SS_AES_PASS},
        "ss-chacha20": {"type": "shadowsocks", "tag": "proxy", "server": server, "server_port": port, "method": "chacha20-ietf-poly1305", "password": SS_CHACHA_PASS},
        "ss-2022": {"type": "shadowsocks", "tag": "proxy", "server": server, "server_port": port, "method": "2022-blake3-aes-128-gcm", "password": SS_2022_KEY},
        "ss-2022-multi": {"type": "shadowsocks", "tag": "proxy", "server": server, "server_port": port, "method": "2022-blake3-aes-128-gcm", "password": f"{SS_2022_KEY}:{SS_2022_USER_KEY}"},
        "vless-plain": {"type": "vless", "tag": "proxy", "server": server, "server_port": port, "uuid": VLESS_UUID},
        "trojan-tls": {"type": "trojan", "tag": "proxy", "server": server, "server_port": port, "password": TROJAN_PASS, "tls": tls},
        "hysteria2": {"type": "hysteria2", "tag": "proxy", "server": server, "server_port": port, "password": HY2_PASS, "tls": tls},
        "vmess": {"type": "vmess", "tag": "proxy", "server": server, "server_port": port, "uuid": VMESS_UUID, "security": "aes-128-gcm"},
        "anytls": {"type": "anytls", "tag": "proxy", "server": server, "server_port": port, "password": ANYTLS_PASS, "tls": tls},
        "tuic": {"type": "tuic", "tag": "proxy", "server": server, "server_port": port, "uuid": TUIC_UUID, "password": TUIC_PASS, "congestion_control": "bbr", "tls": tls_h3},
        "http": {"type": "http", "tag": "proxy", "server": server, "server_port": port, "username": HTTP_USER, "password": HTTP_PASS},
        "socks": {"type": "socks", "tag": "proxy", "server": server, "server_port": port, "username": HTTP_USER, "password": HTTP_PASS},
    }
    return defs[proto]


def make_handler(stream_bytes: int):
    class TargetHandler(http.server.BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def log_message(self, format, *args):
            pass

        def do_GET(self):
            self.send_response(200)
            self.send_header("Content-Length", str(stream_bytes))
            self.send_header("Content-Type", "application/octet-stream")
            self.end_headers()
            rem = stream_bytes
            while rem > 0:
                take = min(rem, len(CHUNK))
                try:
                    self.wfile.write(CHUNK[:take])
                except OSError:
                    return
                rem -= take

    return TargetHandler


def curl_download(proxy_port: int, wsl_ip: str) -> int:
    out = subprocess.run(
        [
            "curl.exe", "-sS", "--max-time", "30",
            "--socks5-hostname", f"127.0.0.1:{proxy_port}",
            "-o", "NUL", "-w", "%{size_download}",
            f"http://{wsl_ip}:{TARGET_PORT}/blob",
        ],
        capture_output=True,
        text=True,
        timeout=35,
    )
    if out.returncode != 0:
        raise RuntimeError(f"curl rc={out.returncode}: {out.stderr.strip()}")
    return int(out.stdout.strip() or "0")


def wait_proxy(proxy_port: int, wsl_ip: str, stream_bytes: int, timeout: float = 15.0):
    deadline = time.time() + timeout
    last_err = None
    while time.time() < deadline:
        try:
            got = curl_download(proxy_port, wsl_ip)
            if got == stream_bytes:
                return
            last_err = f"short read {got}"
        except Exception as e:
            last_err = e
            time.sleep(0.35)
    raise RuntimeError(f"proxy port {proxy_port} failed: {last_err}")


def render_markdown(rows: list[dict]) -> str:
    lines = [
        "### Windows Local Real-Machine Benchmark (WSL2 Linux `sing-box` Server)",
        "",
        "| Protocol | Streams | Engine | Median MB/s | Min–Max | WSL2 srv CPU ms/MB (cores) | Valid |",
        "| :--- | :---: | :--- | ---: | ---: | ---: | :---: |",
    ]
    for r in rows:
        lo, hi = min(r["rounds_mbps"]), max(r["rounds_mbps"])
        valid = "PASS" if r["valid"] else "INVALID (direct bypass?)"
        lines.append(
            f"| `{r['protocol']}` | {r['streams']}s | `{r['engine']}` | "
            f"{r['median_mbps']:.1f} | {lo:.1f}–{hi:.1f} | "
            f"{r['srv_cpu_ms_per_mb']:.2f} ({r['srv_cores']:.2f}c) | {valid} |"
        )
    return "\n".join(lines) + "\n"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--honk-exe", required=True, help="Path to Windows honk-box.exe")
    ap.add_argument("--sing-box-win", default="", help="Optional path to Windows sing-box.exe")
    ap.add_argument("--sing-box-linux", default="/usr/bin/sing-box", help="Linux sing-box server binary")
    ap.add_argument("--protocols", default=",".join(DEFAULT_PROTOCOLS), help="Comma-separated protocol list")
    ap.add_argument("--bytes-mb", type=int, default=32, help="Payload size per stream in MiB")
    ap.add_argument("--rounds", type=int, default=3, help="Rounds per (protocol, engine, streams)")
    ap.add_argument("--streams", default="1,4", help="Comma-separated stream counts")
    ap.add_argument("--wsl-ip", default="", help="WSL2 IPv4 (auto-detected if omitted)")
    ap.add_argument("--stage-dir", default="/mnt/c/Temp/honk-local-bench", help="Windows staging directory")
    ap.add_argument("--md-out", default="", help="Markdown output path")
    ap.add_argument("--json-out", default="", help="JSON output path")
    args = ap.parse_args()

    protos = [p.strip() for p in args.protocols.split(",") if p.strip()]
    unknown = [p for p in protos if p not in PORTS]
    if unknown:
        sys.exit(f"unknown protocol(s): {unknown}; valid: {DEFAULT_PROTOCOLS}")
    stream_counts = [int(s.strip()) for s in args.streams.split(",") if s.strip()]
    stream_bytes = args.bytes_mb * 1024 * 1024
    wsl_ip = args.wsl_ip or detect_wsl_ip()

    os.makedirs(args.stage_dir, exist_ok=True)
    staged_honk = os.path.join(args.stage_dir, "honk-box.exe")
    if os.path.abspath(args.honk_exe) != os.path.abspath(staged_honk):
        shutil.copy2(args.honk_exe, staged_honk)

    engines = [("honk", staged_honk)]
    if args.sing_box_win:
        engines.append(("sing-box", args.sing_box_win))

    rows: list[dict] = []
    with tempfile.TemporaryDirectory() as td:
        cert, key = gen_cert(td)
        srv_cfg = os.path.join(td, "server.json")
        with open(srv_cfg, "w") as f:
            json.dump({
                "log": {"level": "error"},
                "inbounds": build_server_inbounds(wsl_ip, cert, key, protos),
                "outbounds": [{"type": "direct", "tag": "direct"}],
            }, f)

        http_srv = http.server.ThreadingHTTPServer(("0.0.0.0", TARGET_PORT), make_handler(stream_bytes))
        threading.Thread(target=http_srv.serve_forever, daemon=True).start()
        sb_srv = subprocess.Popen([args.sing_box_linux, "run", "-c", srv_cfg])
        time.sleep(1.0)
        if sb_srv.poll() is not None:
            raise RuntimeError("WSL2 sing-box server exited early")

        try:
            for proto in protos:
                for engine, exe in engines:
                    socks_port = free_port()
                    cfg_wsl = os.path.join(args.stage_dir, f"{engine}-{proto}.json")
                    cfg_win = wsl_to_win_path(cfg_wsl)
                    with open(cfg_wsl, "w") as f:
                        json.dump({
                            "log": {"level": "error"},
                            "inbounds": [{"type": "socks", "tag": "in", "listen": "127.0.0.1", "listen_port": socks_port}],
                            "outbounds": [build_outbound(proto, wsl_ip)],
                        }, f)
                    cmd = [exe, "-c", cfg_win, "--outbound", "proxy"] if engine == "honk" else [exe, "run", "-c", cfg_win]
                    proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
                    try:
                        wait_proxy(socks_port, wsl_ip, stream_bytes)
                        for streams in stream_counts:
                            mbs_all, cpu_all, cores_all = [], [], []
                            for _ in range(args.rounds):
                                cpu0 = read_proc_cpu_sec(sb_srv.pid)
                                t0 = time.perf_counter()
                                with concurrent.futures.ThreadPoolExecutor(max_workers=streams) as ex:
                                    totals = list(ex.map(lambda _: curl_download(socks_port, wsl_ip), range(streams)))
                                dt = time.perf_counter() - t0
                                cpu1 = read_proc_cpu_sec(sb_srv.pid)
                                total_mb = sum(totals) / (1024 * 1024)
                                mbs_all.append(total_mb / dt)
                                cpu_all.append(((cpu1 - cpu0) * 1000.0) / total_mb)
                                cores_all.append((cpu1 - cpu0) / dt)
                            srv_cpu = statistics.median(cpu_all)
                            row = {
                                "protocol": proto,
                                "engine": engine,
                                "streams": streams,
                                "median_mbps": statistics.median(mbs_all),
                                "rounds_mbps": mbs_all,
                                "srv_cpu_ms_per_mb": srv_cpu,
                                "srv_cores": statistics.median(cores_all),
                                "valid": srv_cpu > 0.0,
                            }
                            rows.append(row)
                            flag = "OK" if row["valid"] else "INVALID(srv_cpu=0)"
                            print(
                                f"{proto:14s} | {engine:8s} | {streams}s | {row['median_mbps']:7.1f} MB/s | "
                                f"srv CPU {srv_cpu:6.2f} ms/MB ({row['srv_cores']:.2f}c) | {flag}",
                                flush=True,
                            )
                    except Exception as e:
                        print(f"SKIP {engine} {proto}: {e}", flush=True)
                    finally:
                        proc.terminate()
                        try:
                            proc.wait(timeout=4)
                        except subprocess.TimeoutExpired:
                            proc.kill()
                        if os.path.exists(cfg_wsl):
                            os.remove(cfg_wsl)
        finally:
            sb_srv.terminate()
            http_srv.shutdown()

    md = render_markdown(rows)
    if args.md_out:
        Path(args.md_out).parent.mkdir(parents=True, exist_ok=True)
        Path(args.md_out).write_text(md, encoding="utf-8")
    if args.json_out:
        Path(args.json_out).parent.mkdir(parents=True, exist_ok=True)
        Path(args.json_out).write_text(json.dumps({"wsl_ip": wsl_ip, "rows": rows}, indent=2), encoding="utf-8")
    print("\n" + md, flush=True)


if __name__ == "__main__":
    main()

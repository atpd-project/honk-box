#!/usr/bin/env python3
"""M2 Lossy-WAN benchmark for Tsubasa v2 (100 Mbit/s, 120 ms RTT, 0%–30% loss).

Builds a 3-netns veth topology (ns_cli <-> ns_mid <-> ns_srv) with symmetric
tc netem shaping (100 Mbit/s, 60 ms one-way delay -> 120 ms RTT, configurable
bidirectional packet loss) and benchmarks both Download (GET /16m) and Upload
(POST /upload 16 MiB) plus 3x 64 KiB median latency on the same machine for:

1. honk-box 4-path (paths=4, obfs=tls) <-> honk-box Inbound (2 ports, obfs=tls)
2. honk-box 4-path (paths=4, obfs=tls) <-> official tsubasa-tun v314.03 Server
3. official yamabiko / tsubasa-tun v314.03 baseline (obfs=tls)

With --look all three go over one path under look=quic.
"""

from __future__ import annotations

import argparse
import http.server
import json
import os
import signal
import socketserver
import statistics
import subprocess
import sys
import tempfile
import time
from dataclasses import dataclass
from pathlib import Path
from typing import Sequence

PASSWORD = "honk-tsubasa-m2-wan-bench-password"
CLI_IP = "10.201.1.2"
MID_CLI_IP = "10.201.1.1"
MID_SRV_IP = "10.201.2.1"
SRV_IP = "10.201.2.2"
TUN_IP = "10.252.0.1"
HTTP_PORT = 18080
SERVER_PORT_0 = 39900
SERVER_PORT_1 = 39901
SOCKS_PORT_BASE = 39920
LOOK_SITE = "www.example.org"

SMALL_BYTES = 64 * 1024
BULK_BYTES = 16 * 1024 * 1024
CHUNK_BYTES = 256 * 1024


class BenchHTTPHandler(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    _small_buf = bytes((i * 31) & 0xFF for i in range(SMALL_BYTES))
    _chunk_buf = bytes((i * 17 + 5) & 0xFF for i in range(CHUNK_BYTES))

    def do_GET(self) -> None:
        if self.path == "/64k":
            self.send_response(200)
            self.send_header("Content-Type", "application/octet-stream")
            self.send_header("Content-Length", str(SMALL_BYTES))
            self.send_header("Connection", "close")
            self.end_headers()
            try:
                self.wfile.write(self._small_buf)
            except (BrokenPipeError, ConnectionResetError):
                pass
            return

        if self.path == "/16m":
            self.send_response(200)
            self.send_header("Content-Type", "application/octet-stream")
            self.send_header("Content-Length", str(BULK_BYTES))
            self.send_header("Connection", "close")
            self.end_headers()
            remaining = BULK_BYTES
            try:
                while remaining > 0:
                    n = min(remaining, CHUNK_BYTES)
                    self.wfile.write(self._chunk_buf[:n])
                    remaining -= n
            except (BrokenPipeError, ConnectionResetError):
                pass
            return

        self.send_response(404)
        self.send_header("Content-Length", "0")
        self.send_header("Connection", "close")
        self.end_headers()

    def do_POST(self) -> None:
        if self.path != "/upload":
            self.send_response(404)
            self.send_header("Content-Length", "0")
            self.send_header("Connection", "close")
            self.end_headers()
            return

        raw_len = self.headers.get("Content-Length", "0")
        try:
            content_len = max(0, int(raw_len))
        except ValueError:
            content_len = 0

        received = 0
        try:
            while received < content_len:
                chunk = self.rfile.read(min(CHUNK_BYTES, content_len - received))
                if not chunk:
                    break
                received += len(chunk)
        except (BrokenPipeError, ConnectionResetError):
            return

        body = f"{received}\n".encode("ascii")
        self.send_response(200)
        self.send_header("Content-Type", "text/plain")
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Connection", "close")
        self.end_headers()
        try:
            self.wfile.write(body)
        except (BrokenPipeError, ConnectionResetError):
            pass

    def log_message(self, format: str, *args: object) -> None:
        return


class ThreadedHTTPServer(socketserver.ThreadingMixIn, http.server.HTTPServer):
    daemon_threads = True
    allow_reuse_address = True


def serve_http_forever(bind_ip: str, port: int) -> None:
    srv = ThreadedHTTPServer((bind_ip, port), BenchHTTPHandler)
    try:
        srv.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        srv.server_close()


@dataclass
class ContenderResult:
    loss_pct: float
    contender: str
    download_mbps: float | None
    upload_mbps: float | None
    latency_64k_ms: float | None
    note: str = ""


def run_cmd(cmd: Sequence[str], check: bool = True) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        list(cmd),
        check=check,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )


def netns_cmd(ns: str, cmd: Sequence[str]) -> list[str]:
    return ["ip", "netns", "exec", ns, *cmd]


class WanTopology:
    """Manages 3-netns veth topology: ns_cli <-> ns_mid <-> ns_srv."""

    def __init__(self, suffix: str) -> None:
        self.ns_cli = f"tsw_c_{suffix}"
        self.ns_mid = f"tsw_m_{suffix}"
        self.ns_srv = f"tsw_s_{suffix}"
        self.v_cm = f"vcm_{suffix}"
        self.v_mc = f"vmc_{suffix}"
        self.v_ms = f"vms_{suffix}"
        self.v_sm = f"vsm_{suffix}"

    def setup(self) -> None:
        for ns in (self.ns_cli, self.ns_mid, self.ns_srv):
            run_cmd(["ip", "netns", "add", ns])
            run_cmd(netns_cmd(ns, ["ip", "link", "set", "lo", "up"]))

        run_cmd(["ip", "link", "add", self.v_cm, "type", "veth", "peer", "name", self.v_mc])
        run_cmd(["ip", "link", "add", self.v_ms, "type", "veth", "peer", "name", self.v_sm])

        run_cmd(["ip", "link", "set", self.v_cm, "netns", self.ns_cli])
        run_cmd(["ip", "link", "set", self.v_mc, "netns", self.ns_mid])
        run_cmd(["ip", "link", "set", self.v_ms, "netns", self.ns_mid])
        run_cmd(["ip", "link", "set", self.v_sm, "netns", self.ns_srv])

        run_cmd(netns_cmd(self.ns_cli, ["ip", "addr", "add", f"{CLI_IP}/24", "dev", self.v_cm]))
        run_cmd(netns_cmd(self.ns_cli, ["ip", "link", "set", self.v_cm, "up"]))
        run_cmd(netns_cmd(self.ns_cli, ["ip", "route", "add", "default", "via", MID_CLI_IP]))

        run_cmd(netns_cmd(self.ns_mid, ["ip", "addr", "add", f"{MID_CLI_IP}/24", "dev", self.v_mc]))
        run_cmd(netns_cmd(self.ns_mid, ["ip", "link", "set", self.v_mc, "up"]))
        run_cmd(netns_cmd(self.ns_mid, ["ip", "addr", "add", f"{MID_SRV_IP}/24", "dev", self.v_ms]))
        run_cmd(netns_cmd(self.ns_mid, ["ip", "link", "set", self.v_ms, "up"]))
        run_cmd(netns_cmd(self.ns_mid, ["sysctl", "-qw", "net.ipv4.ip_forward=1"]))

        run_cmd(netns_cmd(self.ns_srv, ["ip", "addr", "add", f"{SRV_IP}/24", "dev", self.v_sm]))
        run_cmd(netns_cmd(self.ns_srv, ["ip", "link", "set", self.v_sm, "up"]))
        run_cmd(netns_cmd(self.ns_srv, ["ip", "route", "add", "default", "via", MID_SRV_IP]))

    def apply_netem(self, rate_mbit: int, one_way_delay_ms: int, loss_pct: float) -> None:
        base = [
            "netem",
            "limit",
            "2000",
            "rate",
            f"{rate_mbit}mbit",
            "delay",
            f"{one_way_delay_ms}ms",
        ]
        if loss_pct > 0.0:
            base.extend(["loss", f"{loss_pct:g}%"])
        for dev in (self.v_mc, self.v_ms):
            run_cmd(netns_cmd(self.ns_mid, ["tc", "qdisc", "replace", "dev", dev, "root", *base]))

    def cleanup(self) -> None:
        for ns in (self.ns_cli, self.ns_mid, self.ns_srv):
            run_cmd(["ip", "netns", "del", ns], check=False)
        for dev in (self.v_cm, self.v_mc, self.v_ms, self.v_sm):
            run_cmd(["ip", "link", "del", dev], check=False)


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
        start_new_session=True,
    )
    return proc, log_file


def stop_process(proc: subprocess.Popen[bytes] | None) -> None:
    if proc is None or proc.poll() is not None:
        return
    try:
        os.killpg(proc.pid, signal.SIGTERM)
    except ProcessLookupError:
        return
    try:
        proc.wait(timeout=5.0)
    except subprocess.TimeoutExpired:
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        proc.wait(timeout=5.0)


def dump_log_tail(label: str, path: Path, lines: int = 30) -> None:
    if not path.exists():
        return
    text = path.read_text(encoding="utf-8", errors="replace").splitlines()
    tail = "\n".join(text[-lines:])
    print(f"--- tail({label}: {path.name}) ---\n{tail}\n---", file=sys.stderr, flush=True)


def wait_tcp_in_ns(ns: str, host: str, port: int, timeout: float = 15.0) -> None:
    deadline = time.monotonic() + timeout
    probe = (
        "import socket, sys; "
        f"s = socket.create_connection(({host!r}, {port}), timeout=1.0); s.close()"
    )
    while time.monotonic() < deadline:
        res = subprocess.run(
            netns_cmd(ns, [sys.executable, "-c", probe]),
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        if res.returncode == 0:
            return
        time.sleep(0.1)
    raise RuntimeError(f"timed out waiting for {host}:{port} in {ns}")


def write_honk_server_config(path: Path, listen_ip: str, ports: Sequence[int]) -> None:
    cfg = {
        "log": {"level": "info"},
        "inbounds": [
            {
                "tag": "tsubasa_in",
                "type": "tsubasa",
                "listen": listen_ip,
                "listen_ports": [str(p) for p in ports],
                "password": PASSWORD,
                "fec": True,
                "streams": True,
                "obfs_prefix": "tls",
            }
        ],
        "outbounds": [{"tag": "direct", "type": "direct"}],
        "route": {"final": "direct"},
    }
    path.write_text(json.dumps(cfg, indent=2) + "\n", encoding="utf-8")


def write_honk_client_config(
    path: Path,
    socks_port: int,
    server_host: str,
    server_ports: Sequence[int],
    look: bool,
) -> None:
    node: dict[str, object] = {
        "tag": "tsubasa_out",
        "type": "tsubasa",
        "server": server_host,
        "server_port": server_ports[0],
        "paths": 1 if look else 4,
        "password": PASSWORD,
        "fec": True,
        "streams": True,
        **({"look": "quic", "sni": LOOK_SITE} if look else {"obfs": True, "obfs_prefix": "tls"}),
    }
    if len(server_ports) > 1:
        node["server_ports"] = list(server_ports)

    cfg = {
        "log": {"level": "info"},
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


def write_yamabiko_config(path: Path, socks_port: int, server_host: str, server_port: int, look: bool) -> None:
    obfs = "enabled = false\n" if look else 'enabled = true\nprefix = "tls"\n'
    content = (
        f'password = "{PASSWORD}"\n'
        f'exits = ["lab={server_host}:{server_port}"]\n'
        f'active = "lab"\n'
        f'mode = "proxy"\n'
        f'socks-listen = "127.0.0.1:{socks_port}"\n'
        + (f'look = "quic"\nlook-name = "{LOOK_SITE}"\n' if look else "")
        + f"\n"
        f"[fec]\n"
        f"enabled = true\n"
        f"\n"
        f"[streams]\n"
        f"tcp = true\n"
        f"udp = true\n"
        f"\n"
        f"[obfs]\n"
        f"{obfs}"
    )
    path.write_text(content, encoding="utf-8")


def curl_transfer_mbps(
    ns_cli: str,
    socks_port: int,
    url: str,
    max_time: float,
    upload_file: Path | None = None,
) -> tuple[float | None, str]:
    cmd = [
        "curl",
        "-sS",
        "--socks5-hostname",
        f"127.0.0.1:{socks_port}",
        "--connect-timeout",
        "10",
        "--max-time",
        f"{max_time:g}",
        "-o",
        "/dev/null",
    ]
    if upload_file is not None:
        cmd.extend(
            [
                "-X",
                "POST",
                "-H",
                "Expect:",
                "--data-binary",
                f"@{upload_file}",
                "-w",
                "%{size_upload} %{time_total} %{http_code}",
            ]
        )
    else:
        cmd.extend(["-w", "%{size_download} %{time_total} %{http_code}"])
    cmd.append(url)

    res = subprocess.run(
        netns_cmd(ns_cli, cmd),
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    parts = res.stdout.strip().split()
    if len(parts) < 3:
        return None, f"rc={res.returncode} err={res.stderr.strip()[:80]}"
    try:
        nbytes = float(parts[0])
        elapsed = float(parts[1])
        code = int(parts[2])
    except ValueError:
        return None, f"bad-metrics={res.stdout.strip()}"

    # Accept full completion (rc=0, HTTP 200) or timed transfer window (rc=28 with meaningful bytes).
    if elapsed <= 0.0:
        return None, "zero-elapsed"
    if res.returncode == 0 and code == 200 and nbytes > 0:
        return (nbytes * 8.0) / (elapsed * 1_000_000.0), ""
    if res.returncode == 28 and nbytes >= SMALL_BYTES:
        return (nbytes * 8.0) / (elapsed * 1_000_000.0), "windowed"
    return None, f"rc={res.returncode} http={code} bytes={int(nbytes)}"


def curl_latency_ms(
    ns_cli: str,
    socks_port: int,
    url: str,
    runs: int = 3,
    max_time: float = 15.0,
) -> float | None:
    samples: list[float] = []
    for _ in range(runs):
        cmd = [
            "curl",
            "-fsS",
            "--socks5-hostname",
            f"127.0.0.1:{socks_port}",
            "--connect-timeout",
            "10",
            "--max-time",
            f"{max_time:g}",
            "-o",
            "/dev/null",
            "-w",
            "%{size_download} %{time_total}",
            url,
        ]
        res = subprocess.run(
            netns_cmd(ns_cli, cmd),
            text=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        )
        if res.returncode != 0:
            err = res.stderr.strip().replace("\n", " ")[:160]
            print(f"    [lat-probe] curl rc={res.returncode}: {err}", file=sys.stderr, flush=True)
            continue
        parts = res.stdout.strip().split()
        if len(parts) == 2 and int(float(parts[0])) == SMALL_BYTES:
            samples.append(float(parts[1]) * 1000.0)
    if not samples:
        return None
    return statistics.median(samples)


def measure_contender(
    topo: WanTopology,
    socks_port: int,
    target_ip: str,
    upload_file: Path,
    loss_pct: float,
    contender: str,
    max_time: float,
) -> ContenderResult:
    base_url = f"http://{target_ip}:{HTTP_PORT}"
    # Warm up session (handshake + ML-KEM + multipath registration).
    curl_latency_ms(topo.ns_cli, socks_port, f"{base_url}/64k", runs=1, max_time=15.0)

    # Measure 3x /64k median latency before bulk transfers saturate queues.
    lat_ms = curl_latency_ms(topo.ns_cli, socks_port, f"{base_url}/64k", runs=3, max_time=15.0)

    dl_mbps, dl_note = curl_transfer_mbps(
        topo.ns_cli, socks_port, f"{base_url}/16m", max_time=max_time
    )
    ul_mbps, ul_note = curl_transfer_mbps(
        topo.ns_cli, socks_port, f"{base_url}/upload", max_time=max_time, upload_file=upload_file
    )
    notes = [n for n in (dl_note, ul_note) if n]
    return ContenderResult(
        loss_pct=loss_pct,
        contender=contender,
        download_mbps=dl_mbps,
        upload_mbps=ul_mbps,
        latency_64k_ms=lat_ms,
        note="; ".join(notes),
    )


def run_honk_vs_honk(
    topo: WanTopology,
    workdir: Path,
    honk_bin: str,
    upload_file: Path,
    loss_pct: float,
    max_time: float,
    look: bool,
) -> ContenderResult:
    tag = f"honk_honk_{loss_pct:g}"
    socks_port = SOCKS_PORT_BASE
    srv_cfg = workdir / f"{tag}_srv.json"
    cli_cfg = workdir / f"{tag}_cli.json"
    srv_data = workdir / f"{tag}_srv_data"
    cli_data = workdir / f"{tag}_cli_data"
    srv_log = workdir / f"{tag}_srv.log"
    cli_log = workdir / f"{tag}_cli.log"

    write_honk_server_config(srv_cfg, SRV_IP, [SERVER_PORT_0, SERVER_PORT_1])
    write_honk_client_config(cli_cfg, socks_port, SRV_IP, [SERVER_PORT_0] if look else [SERVER_PORT_0, SERVER_PORT_1], look)

    srv_proc: subprocess.Popen[bytes] | None = None
    cli_proc: subprocess.Popen[bytes] | None = None
    srv_log_f = None
    cli_log_f = None
    try:
        srv_proc, srv_log_f = start_logged(
            netns_cmd(topo.ns_srv, [honk_bin, "--data-dir", str(srv_data), "--config", str(srv_cfg)]),
            srv_log,
        )
        time.sleep(0.4)
        cli_proc, cli_log_f = start_logged(
            netns_cmd(topo.ns_cli, [honk_bin, "--data-dir", str(cli_data), "--config", str(cli_cfg)]),
            cli_log,
        )
        wait_tcp_in_ns(topo.ns_cli, "127.0.0.1", socks_port, timeout=15.0)
        res = measure_contender(
            topo,
            socks_port,
            SRV_IP,
            upload_file,
            loss_pct,
            "honk-1p -> honk (quic)" if look else "honk-4p -> honk-2port",
            max_time,
        )
        low_thresh = 55.0 if loss_pct == 5.0 else 30.0
        if (
            res.download_mbps is None
            or res.download_mbps < low_thresh
            or res.upload_mbps is None
            or res.upload_mbps < low_thresh
        ):
            dump_log_tail(f"{tag} server", srv_log)
            dump_log_tail(f"{tag} client", cli_log)
        return res
    finally:
        stop_process(cli_proc)
        stop_process(srv_proc)
        if cli_log_f is not None:
            cli_log_f.close()
        if srv_log_f is not None:
            srv_log_f.close()


def run_honk_vs_official(
    topo: WanTopology,
    workdir: Path,
    honk_bin: str,
    tsubasa_tun_bin: str,
    upload_file: Path,
    loss_pct: float,
    max_time: float,
    look: bool,
) -> ContenderResult:
    tag = f"honk_off_{loss_pct:g}"
    socks_port = SOCKS_PORT_BASE + 1
    cli_cfg = workdir / f"{tag}_cli.json"
    cli_data = workdir / f"{tag}_cli_data"
    srv_log = workdir / f"{tag}_srv.log"
    cli_log = workdir / f"{tag}_cli.log"

    write_honk_client_config(cli_cfg, socks_port, SRV_IP, [SERVER_PORT_0], look)

    srv_env = os.environ.copy()
    srv_env["TSUBASA_PASSWORD"] = PASSWORD
    srv_cmd = netns_cmd(
        topo.ns_srv,
        [
            tsubasa_tun_bin,
            "-mode",
            "server",
            "-listen",
            f":{SERVER_PORT_0}",
            "-tun",
            "lbts",
            "-tun-addr",
            f"{TUN_IP}/24",
            "-fec",
            "-streams",
            "-firewall=false",
        ],
    )

    srv_proc: subprocess.Popen[bytes] | None = None
    cli_proc: subprocess.Popen[bytes] | None = None
    srv_log_f = None
    cli_log_f = None
    try:
        srv_proc, srv_log_f = start_logged(srv_cmd, srv_log, env=srv_env)
        wait_tcp_in_ns(topo.ns_srv, TUN_IP, HTTP_PORT, timeout=15.0)
        cli_proc, cli_log_f = start_logged(
            netns_cmd(topo.ns_cli, [honk_bin, "--data-dir", str(cli_data), "--config", str(cli_cfg)]),
            cli_log,
        )
        wait_tcp_in_ns(topo.ns_cli, "127.0.0.1", socks_port, timeout=15.0)
        res = measure_contender(
            topo,
            socks_port,
            TUN_IP,
            upload_file,
            loss_pct,
            "honk-1p -> official-v314 (quic)" if look else "honk-4p -> official-v314",
            max_time,
        )
        if res.download_mbps is None or res.upload_mbps is None:
            dump_log_tail(f"{tag} tsubasa-tun", srv_log)
            dump_log_tail(f"{tag} honk-client", cli_log)
        return res
    finally:
        stop_process(cli_proc)
        stop_process(srv_proc)
        if cli_log_f is not None:
            cli_log_f.close()
        if srv_log_f is not None:
            srv_log_f.close()


def run_official_baseline(
    topo: WanTopology,
    workdir: Path,
    tsubasa_tun_bin: str,
    yamabiko_bin: str,
    upload_file: Path,
    loss_pct: float,
    max_time: float,
    look: bool,
) -> ContenderResult:
    tag = f"off_off_{loss_pct:g}"
    socks_port = SOCKS_PORT_BASE + 2
    cli_cfg = workdir / f"{tag}_yamabiko.toml"
    srv_log = workdir / f"{tag}_srv.log"
    cli_log = workdir / f"{tag}_cli.log"

    write_yamabiko_config(cli_cfg, socks_port, SRV_IP, SERVER_PORT_0, look)

    srv_env = os.environ.copy()
    srv_env["TSUBASA_PASSWORD"] = PASSWORD
    srv_cmd = netns_cmd(
        topo.ns_srv,
        [
            tsubasa_tun_bin,
            "-mode",
            "server",
            "-listen",
            f":{SERVER_PORT_0}",
            "-tun",
            "lbts",
            "-tun-addr",
            f"{TUN_IP}/24",
            "-fec",
            "-streams",
            "-firewall=false",
        ],
    )

    srv_proc: subprocess.Popen[bytes] | None = None
    cli_proc: subprocess.Popen[bytes] | None = None
    srv_log_f = None
    cli_log_f = None
    try:
        srv_proc, srv_log_f = start_logged(srv_cmd, srv_log, env=srv_env)
        wait_tcp_in_ns(topo.ns_srv, TUN_IP, HTTP_PORT, timeout=15.0)
        cli_proc, cli_log_f = start_logged(
            netns_cmd(topo.ns_cli, [yamabiko_bin, "-config", str(cli_cfg)]),
            cli_log,
        )
        wait_tcp_in_ns(topo.ns_cli, "127.0.0.1", socks_port, timeout=15.0)
        res = measure_contender(
            topo,
            socks_port,
            TUN_IP,
            upload_file,
            loss_pct,
            "official-v314 baseline",
            max_time,
        )
        if res.download_mbps is None or res.upload_mbps is None:
            dump_log_tail(f"{tag} tsubasa-tun", srv_log)
            dump_log_tail(f"{tag} yamabiko", cli_log)
        return res
    finally:
        stop_process(cli_proc)
        stop_process(srv_proc)
        if cli_log_f is not None:
            cli_log_f.close()
        if srv_log_f is not None:
            srv_log_f.close()


def fmt_mbps(val: float | None) -> str:
    return f"{val:.2f}" if val is not None else "FAIL"


def fmt_ms(val: float | None) -> str:
    return f"{val:.1f}" if val is not None else "FAIL"


def fmt_ratio(val: float | None, base: float | None) -> str:
    if val is None or base is None or base <= 0.0:
        return "N/A"
    return f"{(val / base) * 100.0:.1f}%"


def print_summary_table(results: Sequence[ContenderResult]) -> tuple[bool, int]:
    baselines: dict[float, ContenderResult] = {
        r.loss_pct: r for r in results if r.contender == "official-v314 baseline"
    }

    print("\n## Tsubasa M2 Lossy-WAN Benchmark Summary (100 Mbit/s, 120 ms RTT, Bidirectional Loss)\n")
    print(
        "| Loss % | Contender | Download (Mbit/s) | DL vs Official | Upload (Mbit/s) | UL vs Official | 64 KiB Median (ms) | Beat (>100% Both) |"
    )
    print("|---:|---|---:|---:|---:|---:|---:|---|")

    all_honk_beat = True
    checked_rows = 0
    for r in results:
        base = baselines.get(r.loss_pct)
        if r.contender == "official-v314 baseline":
            dl_vs = "100.0% (base)"
            ul_vs = "100.0% (base)"
            gate = "baseline"
        else:
            dl_vs = fmt_ratio(r.download_mbps, base.download_mbps if base else None)
            ul_vs = fmt_ratio(r.upload_mbps, base.upload_mbps if base else None)
            if base and base.download_mbps and base.upload_mbps:
                dl_ok = r.download_mbps is not None and r.download_mbps > base.download_mbps
                ul_ok = r.upload_mbps is not None and r.upload_mbps > base.upload_mbps
                gate = "PASS (>100%)" if (dl_ok and ul_ok) else "BELOW"
                if r.contender in ("honk-4p -> honk-2port", "honk-1p -> honk (quic)"):
                    checked_rows += 1
                    if not (dl_ok and ul_ok):
                        all_honk_beat = False
            else:
                gate = "N/A"
        print(
            f"| {r.loss_pct:g}% | {r.contender} | {fmt_mbps(r.download_mbps)} | {dl_vs} | "
            f"{fmt_mbps(r.upload_mbps)} | {ul_vs} | {fmt_ms(r.latency_64k_ms)} | {gate} |"
        )
    print("", flush=True)
    return all_honk_beat, checked_rows


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--honk", help="Path to honk-box binary")
    parser.add_argument("--tsubasa-tun", help="Path to official tsubasa-tun v314.03 binary")
    parser.add_argument("--yamabiko", help="Path to official yamabiko v314.03 binary")
    parser.add_argument(
        "--losses",
        default="0,5,10,20,30",
        help="Comma-separated bidirectional packet loss percentages (default: 0,5,10,20,30)",
    )
    parser.add_argument(
        "--rate-mbit",
        type=int,
        default=100,
        help="Symmetric bottleneck rate in Mbit/s (default: 100)",
    )
    parser.add_argument(
        "--rtt-ms",
        type=int,
        default=120,
        help="Symmetric RTT in ms (split equally across both directions, default: 120)",
    )
    parser.add_argument(
        "--max-time",
        type=float,
        default=12.0,
        help="Max curl transfer seconds per 16 MiB download/upload (default: 12)",
    )
    parser.add_argument("--look", action="store_true", help="Compare over one path under look=quic")
    parser.add_argument(
        "--enforce-beat",
        action="store_true",
        help="Fail with non-zero exit if honk-4p -> honk-2port does not beat official (>100%%) in both DL and UL",
    )
    parser.add_argument("--_http-server", nargs=2, metavar=("IP", "PORT"), help=argparse.SUPPRESS)
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    if args._http_server:
        serve_http_forever(args._http_server[0], int(args._http_server[1]))
        return 0

    if not args.honk:
        print("error: --honk is required", file=sys.stderr)
        return 2

    honk_bin = str(Path(args.honk).resolve())
    tsubasa_tun_bin = str(Path(args.tsubasa_tun).resolve()) if args.tsubasa_tun else None
    yamabiko_bin = str(Path(args.yamabiko).resolve()) if args.yamabiko else None
    losses = [float(x.strip()) for x in args.losses.split(",") if x.strip()]
    one_way_delay_ms = max(1, args.rtt_ms // 2)

    suffix = f"{os.getpid() % 10000:04d}"
    topo = WanTopology(suffix)
    http_proc: subprocess.Popen[bytes] | None = None
    http_log_f = None
    results: list[ContenderResult] = []

    with tempfile.TemporaryDirectory(prefix="tsubasa-wan-bench-") as tmp:
        workdir = Path(tmp)
        upload_file = workdir / "upload_16m.bin"
        chunk = bytes((i * 29 + 7) & 0xFF for i in range(CHUNK_BYTES))
        with open(upload_file, "wb") as uf:
            for _ in range(BULK_BYTES // CHUNK_BYTES):
                uf.write(chunk)

        try:
            topo.setup()
            http_log = workdir / "http_server.log"
            http_proc, http_log_f = start_logged(
                netns_cmd(
                    topo.ns_srv,
                    [sys.executable, str(Path(__file__).resolve()), "--_http-server", "0.0.0.0", str(HTTP_PORT)],
                ),
                http_log,
            )
            wait_tcp_in_ns(topo.ns_srv, SRV_IP, HTTP_PORT, timeout=10.0)

            for loss_pct in losses:
                print(
                    f"\n=== Loss {loss_pct:g}% (rate={args.rate_mbit} Mbit/s, RTT={one_way_delay_ms * 2} ms) ===",
                    flush=True,
                )
                topo.apply_netem(args.rate_mbit, one_way_delay_ms, loss_pct)

                r1 = run_honk_vs_honk(topo, workdir, honk_bin, upload_file, loss_pct, args.max_time, args.look)
                print(
                    f"  [1] {r1.contender}: DL={fmt_mbps(r1.download_mbps)} Mbit/s, "
                    f"UL={fmt_mbps(r1.upload_mbps)} Mbit/s, 64k={fmt_ms(r1.latency_64k_ms)} ms",
                    flush=True,
                )
                results.append(r1)

                if tsubasa_tun_bin:
                    r2 = run_honk_vs_official(
                        topo, workdir, honk_bin, tsubasa_tun_bin, upload_file, loss_pct, args.max_time, args.look
                    )
                    print(
                        f"  [2] {r2.contender}: DL={fmt_mbps(r2.download_mbps)} Mbit/s, "
                        f"UL={fmt_mbps(r2.upload_mbps)} Mbit/s, 64k={fmt_ms(r2.latency_64k_ms)} ms",
                        flush=True,
                    )
                    results.append(r2)

                if tsubasa_tun_bin and yamabiko_bin:
                    r3 = run_official_baseline(
                        topo, workdir, tsubasa_tun_bin, yamabiko_bin, upload_file, loss_pct, args.max_time, args.look
                    )
                    print(
                        f"  [3] {r3.contender}: DL={fmt_mbps(r3.download_mbps)} Mbit/s, "
                        f"UL={fmt_mbps(r3.upload_mbps)} Mbit/s, 64k={fmt_ms(r3.latency_64k_ms)} ms",
                        flush=True,
                    )
                    results.append(r3)
        finally:
            stop_process(http_proc)
            if http_log_f is not None:
                http_log_f.close()
            topo.cleanup()

    all_beat, checked = print_summary_table(results)
    if args.enforce_beat and checked > 0 and not all_beat:
        print("FAIL: honk-4p -> honk-2port did not beat official (>100%) in both DL and UL.", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

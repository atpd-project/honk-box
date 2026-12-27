#!/usr/bin/env python3
"""Real Linux /dev/net/tun end-to-end smoke test for `honk-core`.

Exercises the full userspace TUN datapath on an elevated Linux runner without
touching the host default route (`auto_route: false`):
  Linux TCP/IP -> /dev/net/tun -> vendor/tun-rs -> honk-netstack ->
  RouterFlowSink -> honk-outbound (SOCKS5) -> local TCP echo backend.

Then runs `auto_route: true` between two network namespaces, where honk's own
direct sockets must leave by the WAN link and not come back into the TUN, and where the packets of
`bridge` outbounds are forwarded.
"""

import argparse
import errno
import hashlib
import json
import os
import re
import signal
import socket
import subprocess
import sys
import tempfile
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from pathlib import Path


def start_socks5_echo_server():
    """Minimal no-auth SOCKS5 TCP server that echoes every byte back."""
    srv = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    srv.bind(("127.0.0.1", 0))
    srv.listen(32)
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
            conn.settimeout(15.0)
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
            _ = recv_exact(conn, 2)  # port
            conn.sendall(b"\x05\x00\x00\x01\x00\x00\x00\x00\x00\x00")
            handled["count"] += 1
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


def wait_for_interface(iface: str, timeout_s: float = 20.0, netns: str | None = None) -> None:
    deadline = time.monotonic() + timeout_s
    while time.monotonic() < deadline:
        proc = subprocess.run(
            ["ip", *(["-n", netns] if netns else []), "link", "show", iface],
            capture_output=True,
            text=True,
            timeout=5,
        )
        if proc.returncode == 0 and "<" in proc.stdout:
            flags = proc.stdout.split("<", 1)[1].split(">", 1)[0].split(",")
            if "UP" in flags:
                return
        time.sleep(0.3)
    raise RuntimeError(f"Linux TUN interface '{iface}' did not come UP within {timeout_s}s")


def verify_icmp_echo(target_ip: str) -> None:
    proc = subprocess.run(
        ["ping", "-c", "2", "-W", "2", target_ip],
        capture_output=True,
        text=True,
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
    print(f"[PASS] TCP echo through Linux TUN ({payload_bytes} bytes, sha256={expected_sha[:12]})")
    return expected_sha[:12]


def ip(*args: str, check: bool = True) -> None:
    subprocess.run(["ip", *args], check=check, capture_output=not check, timeout=10)


def socket_in(netns: str, family: int, kind: int) -> socket.socket:
    """A socket stays in the namespace of the thread that created it."""

    def make() -> socket.socket:
        with open(f"/run/netns/{netns}") as handle:
            os.setns(handle.fileno(), os.CLONE_NEWNET)
        return socket.socket(family, kind)

    with ThreadPoolExecutor(max_workers=1) as pool:
        return pool.submit(make).result()


def serve_echo(netns: str, family: int, kind: int, address: tuple[str, int], peers: list) -> socket.socket:
    """Echo server that records every TCP connection or UDP datagram source it sees."""
    srv = socket_in(netns, family, kind)
    srv.bind(address)

    def serve_tcp():
        while True:
            try:
                conn, peer = srv.accept()
            except OSError:
                return
            peers.append(peer[:2])
            with conn:
                conn.settimeout(10.0)
                try:
                    while data := conn.recv(65536):
                        conn.sendall(data)
                except OSError:
                    pass

    def serve_udp():
        while True:
            try:
                data, peer = srv.recvfrom(65536)
                peers.append(peer[:2])
                srv.sendto(data, peer)
            except OSError:
                return

    if kind == socket.SOCK_STREAM:
        srv.listen(8)
    threading.Thread(
        target=serve_tcp if kind == socket.SOCK_STREAM else serve_udp, daemon=True
    ).start()
    return srv


@contextmanager
def wan_network(client: str, wan: str):
    """Two namespaces: `client` has a default route through `wan`, which has the servers."""
    for name in (client, wan):
        ip("netns", "del", name, check=False)
    try:
        ip("netns", "add", client)
        ip("netns", "add", wan)
        ip("-n", client, "link", "add", "wan0", "type", "veth", "peer", "name", "lan0", "netns", wan)
        ip("-n", client, "addr", "add", "10.66.0.2/24", "dev", "wan0")
        ip("-n", client, "addr", "add", "fd66::2/64", "dev", "wan0", "nodad")
        ip("-n", wan, "addr", "add", "10.66.0.1/24", "dev", "lan0")
        ip("-n", wan, "addr", "add", "fd66::1/64", "dev", "lan0", "nodad")
        ip("-n", wan, "addr", "add", "203.0.113.9/32", "dev", "lo")
        ip("-n", wan, "addr", "add", "2001:db8::9/128", "dev", "lo", "nodad")
        for name, link in ((client, "lo"), (wan, "lo"), (client, "wan0"), (wan, "lan0")):
            ip("-n", name, "link", "set", link, "up")
        ip("-n", client, "route", "add", "default", "via", "10.66.0.1")
        ip("-n", client, "-6", "route", "add", "default", "via", "fd66::1")
        yield
    finally:
        for name in (client, wan):
            ip("netns", "del", name, check=False)


@contextmanager
def honk_in(netns: str, command: list[str], cfg_path: Path, log_path: Path):
    with open(log_path, "wb") as log_file:
        # The host's systemd-resolved would take the namespace's interface index for its own.
        hide_resolved = (
            "[ ! -e /usr/bin/resolvectl ] || mount --bind /dev/null /usr/bin/resolvectl; "
            'exec "$@"'
        )
        proc = subprocess.Popen(
            ["ip", "netns", "exec", netns, "sh", "-ec", hide_resolved, "sh"]
            + [*command, "--config", str(cfg_path)],
            stdout=log_file,
            stderr=subprocess.STDOUT,
            env={**os.environ, "RUST_LOG": "info,honk_tun=debug"},
        )
    try:
        yield proc
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait(timeout=5)


def exchange(netns: str, family: int, kind: int, target: tuple[str, int], payload: bytes) -> str:
    """Echo `payload` and return the local address the kernel chose."""
    with socket_in(netns, family, kind) as sock:
        sock.settimeout(10.0)
        sock.connect(target)
        local = sock.getsockname()[0]
        sender = threading.Thread(target=sock.sendall, args=(payload,), daemon=True)
        sender.start()
        received = bytearray()
        retried = False
        while len(received) < len(payload):
            try:
                data = sock.recv(65536)
            except OSError as exc:
                # A router on the way takes less than the TUN. The kernel splits the next one.
                if exc.errno != errno.EMSGSIZE or retried:
                    raise
                retried = True
                sender.join(timeout=10.0)
                sock.send(payload)
                continue
            if not data:
                break
            received += data
        sender.join(timeout=10.0)
        if received != payload:
            raise RuntimeError(f"wrong echo: {len(received)} of {len(payload)} bytes")
        return local


def verify_direct_leaves_once(command: list[str], tmpdir: Path) -> None:
    """Send TCP and UDP into an auto-routed TUN whose only outbound is `direct`.

    Each flow must enter the TUN and reach the server exactly once, from the WAN address. A direct
    socket that follows the TUN's own rules comes back in, loops and never gets there.
    """
    client, wan = "honk-e2e-client", "honk-e2e-wan"
    iface = "honkdirect0"
    port = 7000
    # family, TUN address, WAN address, server address (behind the WAN's default route)
    families = [
        (socket.AF_INET, "198.18.9.1", "10.66.0.2", "203.0.113.9"),
        (socket.AF_INET6, "fdfe:9::1", "fd66::2", "2001:db8::9"),
    ]
    cfg = {
        "inbounds": [
            {
                "tag": "tun-in",
                "type": "tun",
                "interface_name": iface,
                "address": ["198.18.9.1/30", "fdfe:9::1/126"],
                "auto_route": True,
            }
        ],
        "outbounds": [{"tag": "direct", "type": "direct"}],
        "route": {"final": "direct"},
    }
    cfg_path, log_path = tmpdir / "direct.json", tmpdir / "direct.log"
    cfg_path.write_text(json.dumps(cfg, indent=2), encoding="utf-8")

    servers = []
    with wan_network(client, wan):
        flows = []
        for family, tun_ip, wan_ip, target in families:
            for kind in (socket.SOCK_STREAM, socket.SOCK_DGRAM):
                peers = []
                servers.append(serve_echo(wan, family, kind, (target, port), peers))
                flows.append((family, kind, tun_ip, wan_ip, target, peers))

        # Without the TUN, so a broken test network is not mistaken for a loop.
        for family, kind, _, wan_ip, target, peers in flows:
            local = exchange(client, family, kind, (target, port), b"once")
            if local != wan_ip or len(peers) != 1:
                raise RuntimeError(f"test network is broken: {target} from {local}, seen {peers}")
            peers.clear()

        with honk_in(client, command, cfg_path, log_path):
            wait_for_interface(iface, netns=client)
            time.sleep(2.0)

            failures = []
            for family, kind, tun_ip, wan_ip, target, peers in flows:
                label = f"{'TCP' if kind == socket.SOCK_STREAM else 'UDP'} to {target}"
                try:
                    local = exchange(client, family, kind, (target, port), b"once")
                    if local != tun_ip:
                        failures.append(f"{label} left from {local}, not through the TUN")
                except (OSError, RuntimeError) as err:
                    failures.append(f"{label}: {err}")
                if [peer[0] for peer in peers] != [wan_ip]:
                    failures.append(f"{label}: the server saw {peers}, not one flow from {wan_ip}")
            if failures:
                subprocess.run(["ip", "-n", client, "rule"], stdout=sys.stderr, timeout=10)
                print(log_path.read_text(encoding="utf-8", errors="replace")[-8000:], file=sys.stderr)
                raise RuntimeError("; ".join(failures))
            print("[PASS] Direct TCP and UDP under auto_route left through the WAN exactly once")
    for srv in servers:
        srv.close()


BRIDGE_TRACES = r"hkbr0|honk-bridge|192\.0\.2\.|2001:db8::3\b|proto 72\b"


def bridge_leftovers(netns: str) -> list[str]:
    """Every line of the namespace's network setup that a packet bridge made."""
    lines = []
    for query in (
        ["ip", "address"],
        ["ip", "rule"],
        ["ip", "-6", "rule"],
        ["ip", "route", "show", "table", "all"],
        ["ip", "-6", "route", "show", "table", "all"],
        ["nft", "list", "ruleset"],
    ):
        shown = subprocess.run(
            ["ip", "netns", "exec", netns, *query],
            check=True,
            capture_output=True,
            text=True,
            timeout=10,
        ).stdout
        lines += [line.strip() for line in shown.splitlines() if re.search(BRIDGE_TRACES, line)]
    return lines


def forwarding(netns: str) -> list[str]:
    """What the kernel forwards in the namespace now."""
    names = ["net.ipv4.ip_forward", "net.ipv6.conf.all.forwarding"]
    query = ["ip", "netns", "exec", netns, "sysctl", "-n", *names]
    return subprocess.run(
        query, check=True, capture_output=True, text=True, timeout=10
    ).stdout.split()


def wait_until(what: str, done, timeout_s: float = 45.0) -> None:
    deadline = time.monotonic() + timeout_s
    while not done():
        if time.monotonic() > deadline:
            raise RuntimeError(f"not within {timeout_s}s: {what}")
        time.sleep(0.5)


def verify_bridge_forwards(command: list[str], tmpdir: Path) -> None:
    """TUN flows of `bridge` outbounds leave as packets, and nothing stays behind.

    One bridge leaves by the interface it names, the other by the default route.
    """
    client, wan = "honk-e2e-client", "honk-e2e-wan"
    iface, port = "honkbridge0", 7000
    # family, server address, the address it must see: first by `alt0`, then by the default route
    routes = [
        (socket.AF_INET, "203.0.113.9", "10.77.0.2"),
        (socket.AF_INET6, "2001:db8:9::9", "fd77::2"),
        (socket.AF_INET, "203.0.113.10", "10.66.0.2"),
        (socket.AF_INET6, "2001:db8:9::a", "fd66::2"),
    ]
    cfg = {
        "inbounds": [
            {
                "tag": "tun-in",
                "type": "tun",
                "interface_name": iface,
                "address": ["198.18.9.1/30", "fdfe:9::1/126"],
                "auto_route": True,
            }
        ],
        "outbounds": [
            {
                "tag": "alt",
                "type": "bridge",
                "interface": "alt0",
                "bridge_name": "hkbr0",
                "iproute2_table_index": 2345,
                "iproute2_rule_index": 90,
            },
            {"tag": "plain", "type": "bridge"},
            {"tag": "direct", "type": "direct"},
        ],
        "route": {
            "rules": [{"ip_cidr": ["203.0.113.10/32", "2001:db8:9::a/128"], "outbound": "plain"}],
            "final": "alt",
        },
    }
    without = {**cfg, "outbounds": cfg["outbounds"][2:], "route": {"final": "direct"}}
    cfg_path, log_path = tmpdir / "bridge.json", tmpdir / "bridge.log"
    cfg_path.write_text(json.dumps(cfg, indent=2), encoding="utf-8")
    log = lambda: log_path.read_text(encoding="utf-8", errors="replace")

    servers, flows = [], []

    def check_flows(large: bool) -> None:
        for family, kind, target, source, peers in flows:
            tcp = kind == socket.SOCK_STREAM
            sizes = [4, 8 << 20 if tcp else 3000] if large else [4]
            for size in sizes:
                peers.clear()
                exchange(client, family, kind, (target, port), os.urandom(size))
                if [peer[0] for peer in peers] != [source]:
                    label = f"{'TCP' if tcp else 'UDP'} to {target}"
                    raise RuntimeError(f"{label}: the server saw {peers}, not one from {source}")

    def ping(target: str, size: int) -> bool:
        command = ["ip", "netns", "exec", client, "ping", "-c", "2", "-i", "0.3", "-W", "2"]
        command += ["-s", str(size), target]
        return subprocess.run(command, capture_output=True, timeout=15).returncode == 0

    with wan_network(client, wan):
        try:
            ip("-n", client, "link", "add", "alt0", "type", "veth", "peer", "name", "lan1", "netns", wan)
            for name, link, v4, v6 in (
                (client, "alt0", "10.77.0.2/24", "fd77::2/64"),
                (wan, "lan1", "10.77.0.1/24", "fd77::1/64"),
            ):
                ip("-n", name, "addr", "add", v4, "dev", link)
                ip("-n", name, "addr", "add", v6, "dev", link, "nodad")
                ip("-n", name, "link", "set", link, "up")
            # Another uplink has a default route of its own, behind the first one.
            ip("-n", client, "route", "add", "default", "via", "10.77.0.1", "metric", "500")
            ip("-n", client, "-6", "route", "add", "default", "via", "fd77::1", "metric", "5000")
            ip("-n", wan, "addr", "add", "203.0.113.10/32", "dev", "lo")
            for target in ("2001:db8:9::9/128", "2001:db8:9::a/128"):
                ip("-n", wan, "addr", "add", target, "dev", "lo", "nodad")
            for family, target, source in routes:
                for kind in (socket.SOCK_STREAM, socket.SOCK_DGRAM):
                    peers = []
                    servers.append(serve_echo(wan, family, kind, (target, port), peers))
                    flows.append((family, kind, target, source, peers))
            before = forwarding(client)

            try:
                with honk_in(client, command, cfg_path, log_path) as proc:
                    wait_for_interface(iface, netns=client)
                    time.sleep(2.0)
                    check_flows(large=True)
                    bridged = log().count("flow is bridged")
                    if bridged < 2 * len(flows):
                        raise RuntimeError(f"only {bridged} flows left as packets")
                    for target in ("203.0.113.9", "2001:db8:9::a"):
                        if not (ping(target, 56) and ping(target, 3000)):
                            raise RuntimeError(f"no ping to {target}")
                    # The TUN answers these itself unless they really go out.
                    if ping("203.0.113.77", 56):
                        raise RuntimeError("a ping to nobody was answered")
                    print("[PASS] TCP, UDP and ping left through both bridges as packets")

                    # Its default route takes over when the first uplink goes.
                    ip("-n", client, "link", "set", "wan0", "down")
                    time.sleep(2.0)
                    *_, peers = next(flow for flow in flows if flow[1:3] == (socket.SOCK_DGRAM, "203.0.113.10"))
                    peers.clear()
                    exchange(client, socket.AF_INET, socket.SOCK_DGRAM, ("203.0.113.10", port), b"x")
                    if [peer[0] for peer in peers] != ["10.77.0.2"]:
                        raise RuntimeError(f"after the failover the server saw {peers}")
                    ip("-n", client, "link", "set", "wan0", "up")
                    ip("-n", client, "route", "add", "default", "via", "10.66.0.1")
                    ip("-n", client, "addr", "replace", "fd66::2/64", "dev", "wan0", "nodad")
                    ip("-n", client, "-6", "route", "add", "default", "via", "fd66::1")
                    print("[PASS] The bridge followed the default route")

                    # The name of a changed bridge is free again while a flow of the old one is open.
                    with socket_in(client, socket.AF_INET, socket.SOCK_STREAM) as idle:
                        idle.settimeout(10.0)
                        idle.connect(("203.0.113.9", port))
                        changed = json.loads(json.dumps(cfg))
                        changed["outbounds"][0]["iproute2_rule_index"] = 91
                        cfg_path.write_text(json.dumps(changed, indent=2), encoding="utf-8")
                        proc.send_signal(signal.SIGHUP)
                        time.sleep(3.0)
                        check_flows(large=False)
                    if "no packet bridge" in log():
                        raise RuntimeError("a changed bridge did not open")
                    print("[PASS] A reload changed a bridge in use")

                    cfg_path.write_text(json.dumps(without, indent=2), encoding="utf-8")
                    proc.send_signal(signal.SIGHUP)
                    wait_until("a reload removes the bridges", lambda: not bridge_leftovers(client))
                    if forwarding(client) != before:
                        raise RuntimeError(f"forwarding is {forwarding(client)}, was {before}")
                    cfg_path.write_text(json.dumps(cfg, indent=2), encoding="utf-8")
                    proc.send_signal(signal.SIGHUP)
                    time.sleep(3.0)
                    check_flows(large=False)
                    if not bridge_leftovers(client):
                        raise RuntimeError("no bridge after the second reload")
                left = bridge_leftovers(client)
                if left or forwarding(client) != before:
                    raise RuntimeError(f"left behind: {left}, forwarding {forwarding(client)}")
                print("[PASS] A reload and a stop left nothing behind")

                closed = "add table inet closed; add chain inet closed forward "
                closed += "{ type filter hook forward priority 0; policy drop; }"
                subprocess.run(
                    ["ip", "netns", "exec", client, "nft", closed], check=True, timeout=10
                )
                with honk_in(client, command, cfg_path, log_path):
                    wait_for_interface(iface, netns=client)
                    time.sleep(2.0)
                    check_flows(large=False)
                    left, warned = bridge_leftovers(client), log().count("no packet bridge")
                    if left or warned != 2 or "flow is bridged" in log():
                        raise RuntimeError(f"left behind: {left}, {warned} warnings")
                print("[PASS] A host that forwards nothing got direct connections instead")
            except Exception:
                shown = ["ip", "netns", "exec", client, "sh", "-c"]
                state = "ip addr; ip rule; ip -6 rule; ip route show table all; nft list ruleset"
                subprocess.run([*shown, state], stdout=sys.stderr, timeout=10)
                print(log()[-12000:], file=sys.stderr)
                raise
        finally:
            for srv in servers:
                srv.close()


def check_bridge(command: list[str], rows: list[tuple[str, str, str]]) -> int:
    with tempfile.TemporaryDirectory(prefix="honk-linux-tun-bridge-") as tmpdir:
        try:
            verify_bridge_forwards(command, Path(tmpdir))
        except Exception as exc:
            print(f"[FAIL] Packet bridge: {exc}", file=sys.stderr)
            rows.append(("Packet bridge", "FAIL", str(exc)))
            return 1
    rows.append(("Packet bridge", "PASS", "TCP, UDP and ping, IPv4 and IPv6; clean after a stop"))
    return 0


def check_direct(command: list[str], rows: list[tuple[str, str, str]]) -> int:
    with tempfile.TemporaryDirectory(prefix="honk-linux-tun-direct-") as tmpdir:
        try:
            verify_direct_leaves_once(command, Path(tmpdir))
        except Exception as exc:
            print(f"[FAIL] Direct traffic under auto_route: {exc}", file=sys.stderr)
            rows.append(("Direct traffic under auto_route", "FAIL", str(exc)))
            return 1
    rows.append(("Direct traffic under auto_route", "PASS", "TCP and UDP, IPv4 and IPv6, once each"))
    return 0


def write_summary(rows: list[tuple[str, str, str]]) -> None:
    summary_path = os.environ.get("GITHUB_STEP_SUMMARY")
    if not summary_path:
        return
    lines = [
        "### E2E (Linux / TUN)",
        "",
        "| Check | Status | Detail |",
        "| --- | --- | --- |",
    ]
    for name, status, detail in rows:
        lines.append(f"| {name} | {status} | {detail} |")
    lines.append("")
    with open(summary_path, "a", encoding="utf-8") as f:
        f.write("\n".join(lines))


def main() -> int:
    parser = argparse.ArgumentParser(description="Linux real /dev/net/tun E2E smoke test")
    parser.add_argument("honk_core", help="Path to honk-core binary")
    parser.add_argument("--iface", default="honktun0", help="Linux TUN interface name")
    parser.add_argument("--tun-ip", default="198.18.0.1", help="TUN interface IPv4 address")
    parser.add_argument("--peer-ip", default="198.18.0.2", help="In-subnet peer IPv4 target")
    parser.add_argument(
        "--userspace",
        action="store_true",
        help="The binary was built without `core`; run only the auto_route and bridge checks",
    )
    parser.add_argument(
        "--only-bridge", action="store_true", help="Run only the packet bridge check"
    )
    args = parser.parse_args()

    honk_core = Path(args.honk_core).resolve()
    if not honk_core.is_file():
        print(f"ERROR: honk-core not found at {honk_core}", file=sys.stderr)
        return 1

    command = [str(honk_core), *([] if args.userspace else ["--mock-ebpf"])]
    if args.userspace or args.only_bridge:
        rows = []
        status = 0 if args.only_bridge else check_direct(command, rows)
        status |= check_bridge(command, rows)
        write_summary(rows)
        return status

    socks_port, stop_srv, srv_sock, handled = start_socks5_echo_server()
    print(f"[INFO] Local SOCKS5 echo backend listening on 127.0.0.1:{socks_port}")

    rows: list[tuple[str, str, str]] = []
    with tempfile.TemporaryDirectory(prefix="honk-linux-tun-e2e-") as tmpdir:
        cfg_path = Path(tmpdir) / "config.json"
        log_path = Path(tmpdir) / "honk.log"
        cfg = {
            "inbounds": [
                {
                    "tag": "tun-in",
                    "type": "tun",
                    "interface_name": args.iface,
                    "address": [f"{args.tun_ip}/24"],
                    "auto_route": False,
                    "dns_hijack": [f"{args.peer_ip}:53"],
                }
            ],
            "outbounds": [
                {
                    "tag": "socks-echo",
                    "type": "socks",
                    "server": "127.0.0.1",
                    "server_port": socks_port,
                },
                {
                    "tag": "proxy",
                    "type": "selector",
                    "outbounds": ["socks-echo"],
                },
            ],
            "route": {"final": "proxy"},
        }
        cfg_path.write_text(json.dumps(cfg, indent=2), encoding="utf-8")

        log_file = open(log_path, "wb")
        env = os.environ.copy()
        env["RUST_LOG"] = "info,honk_tun=debug"
        proc = subprocess.Popen(
            [str(honk_core), "--mock-ebpf", "--config", str(cfg_path)],
            stdout=log_file,
            stderr=subprocess.STDOUT,
            env=env,
        )

        try:
            wait_for_interface(args.iface, timeout_s=20.0)
            print(f"[PASS] Linux TUN interface '{args.iface}' is UP")
            rows.append(("TUN interface bring-up", "PASS", f"`{args.iface}` (`{args.tun_ip}/24`) UP"))
            time.sleep(0.3)
            verify_icmp_echo(args.peer_ip)
            rows.append(("ICMP echo (virtual DNS IP)", "PASS", f"`ping {args.peer_ip}` replied locally"))
            sha12 = verify_tcp_echo(args.peer_ip, 8080, payload_bytes=512 * 1024)
            if handled["count"] < 1:
                raise RuntimeError("SOCKS5 echo server handled 0 connections")
            rows.append(("TCP 512 KiB echo via SOCKS5", "PASS", f"sha256=`{sha12}`, conns={handled['count']}"))
            print(f"[PASS] All SOCKS5 TUN checks passed (socks5_conns={handled['count']})")
        except Exception as exc:
            print(f"[FAIL] Linux TUN E2E failed: {exc}", file=sys.stderr)
            rows.append(("Linux TUN E2E", "FAIL", str(exc)))
            write_summary(rows)
            log_file.flush()
            try:
                print("=== honk-core log ===", file=sys.stderr)
                print(log_path.read_text(encoding="utf-8", errors="replace"), file=sys.stderr)
            except Exception:
                pass
            return 1
        finally:
            proc.terminate()
            try:
                proc.wait(timeout=10)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait(timeout=5)
            log_file.close()
            stop_srv.set()
            srv_sock.close()

    status = check_direct(command, rows) | check_bridge(command, rows)
    write_summary(rows)
    return status


if __name__ == "__main__":
    sys.exit(main())

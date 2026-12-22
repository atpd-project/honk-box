"""Windows clients using AnyTLS through TUN and through a mixed proxy port.

Usage: python tun_proxy_ab.py <bins> <sing-box.exe> [linux-server-host]
"""
import ctypes, http.server, json, multiprocessing, os, random, socket, statistics as st, subprocess, sys, tempfile, time

import linux_server as ls
from source import load, smoke as w

ROUNDS, RUNS, MB = 5, 3, 32
TUN_IP, PEER = "10.213.77.1", ls.TUN_PEER


def fetch(via_port, mb):
    """Download over TUN (via_port 0) or through a local SOCKS port."""
    if via_port:
        return w.download_blob_bytes(via_port, ls.PORT, mb)
    with socket.create_connection((PEER, ls.PORT), timeout=30) as s:
        s.sendall(f"GET /blob?mb={mb} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n".encode())
        hdr = b""
        while b"\r\n\r\n" not in hdr:
            chunk = s.recv(4096)
            if not chunk:
                raise RuntimeError("EOF before HTTP headers")
            hdr += chunk
        total, mv = len(hdr.partition(b"\r\n\r\n")[2]), memoryview(bytearray(256 * 1024))
        while n := s.recv_into(mv):
            total += n
    if total != mb * 2**20:
        raise RuntimeError(f"short read {total}")
    return total


def serve():
    http.server.ThreadingHTTPServer(("127.0.0.1", ls.PORT), w.TargetHandler).serve_forever()


def measure(pool, pid, via):
    pool.starmap(fetch, [(via, 8)] * 4)
    c, rates = w.process_cpu_ms(pid), []
    for _ in range(RUNS):
        t = time.perf_counter()
        pool.starmap(fetch, [(via, MB)] * 4)
        rates.append(4 * MB / (time.perf_counter() - t))
    cpu, one = (w.process_cpu_ms(pid) - c) / (4 * MB * RUNS), []
    for _ in range(RUNS):
        t = time.perf_counter()
        pool.apply(fetch, (via, MB))
        one.append(MB / (time.perf_counter() - t))
    return {"four": st.median(rates), "one": st.median(one), "cpu": cpu}


def main():
    if not ctypes.windll.shell32.IsUserAnAdmin():
        raise SystemExit("Run this from an Administrator PowerShell: TUN needs it.")
    bins, sb = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
    host = sys.argv[3] if len(sys.argv) > 3 else ""
    tun = load("honk_win_tun", "ci/windows-tun-e2e.py")
    td, srv = tempfile.mkdtemp(), None
    if not host:
        multiprocessing.Process(target=serve, daemon=True).start()
        scfg = os.path.join(td, "server.json")
        with open(scfg, "w") as f:
            json.dump(ls.config(*w.gen_self_signed_cert(td), "127.0.0.1"), f)
        srv = subprocess.Popen([sb, "run", "-c", scfg])
        w.wait_port(38011); w.wait_port(ls.PORT)
    pool = multiprocessing.Pool(4)
    addr = host or "127.0.0.1"
    out = {n: o for n, _, o in w.build_singbox_outbounds(addr, 38000)}["anytls"]
    cells = [("honk", "default"), ("honk", "4"), ("honk", "2"), ("honk", "1"), ("sing-box", "default")]
    base = ("honk", "default")
    res, port = {c: [] for c in cells}, 30000
    try:
        for rnd in range(ROUNDS):
            order = cells[:]; random.Random(rnd).shuffle(order)
            for cell in order:
                port += 1
                cfg, env = os.path.join(td, "client.json"), dict(os.environ, RUST_LOG="warn")
                env.pop("TOKIO_WORKER_THREADS", None)
                name = "ab-" + cell[0]
                if cell[0] == "honk":
                    w.write_honk_client_config(cfg, port, "anytls", addr, 38000)
                    if cell[1] != "default":
                        env["TOKIO_WORKER_THREADS"] = cell[1]
                    exe = "mt1.exe" if cell[1] == "1" else "base.exe"
                    cmd = [os.path.join(bins, exe), "--config", cfg, "--tun", "--tun-name", name, "--tun-ip", TUN_IP, "--outbound", "target_node"]
                else:
                    with open(cfg, "w") as f:
                        json.dump({"log": {"level": "error"}, "inbounds": [
                            {"type": "mixed", "tag": "in", "listen": "127.0.0.1", "listen_port": port},
                            {"type": "tun", "tag": "tun", "interface_name": name, "address": [TUN_IP + "/24"], "mtu": 9000, "auto_route": False}],
                            "outbounds": [out]}, f)
                    cmd = [sb, "run", "-c", cfg]
                p = subprocess.Popen(cmd, env=env)
                try:
                    tun.wait_for_adapter(name); w.wait_port(port); time.sleep(0.5)
                    res[cell].append({"tun": measure(pool, p.pid, 0), "proxy": measure(pool, p.pid, port)})
                finally:
                    w.stop_procs([p]); tun.wait_for_adapter_gone(name)
                print("done", rnd + 1, cell, flush=True)
    finally:
        w.stop_procs([srv] if srv else [])
    lines = [f"CPU: `{os.environ.get('PROCESSOR_IDENTIFIER')}` cores {os.cpu_count()}; AnyTLS to {'remote' if host else 'local Windows'} server; {ROUNDS} shuffled rounds", "",
             "| path | client | workers | 4-stream MB/s (min-max) | vs honk default | rounds won | 1-stream MB/s | client CPU ms/MB |", "|---|---|---|---:|---:|---:|---:|---:|"]
    for path in ("tun", "proxy"):
        ref = [r[path]["four"] for r in res[base]]
        for c in cells:
            v = [r[path]["four"] for r in res[c]]; q = [a / b for a, b in zip(v, ref)]
            med = lambda k: st.median(r[path][k] for r in res[c])
            lines.append(f"| {path} | {c[0]} | {c[1]} | {st.median(v):.0f} ({min(v):.0f}-{max(v):.0f}) | {100 * (st.median(q) - 1):+.1f}% | {sum(x > 1 for x in q)}/{len(q)} | {med('one'):.0f} | {med('cpu'):.2f} |")
    print("\n".join(lines))
    os.makedirs("results", exist_ok=True)
    with open("results/ab.md", "w") as f:
        f.write("\n".join(lines) + "\n")
    with open("results/ab.json", "w") as f:
        json.dump({" ".join(k): v for k, v in res.items()}, f, indent=1)


if __name__ == "__main__":
    main()

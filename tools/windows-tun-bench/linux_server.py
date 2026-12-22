"""Linux side of the A/B: sing-box (AnyTLS + Snell) in front of a local download target.

Usage: python3 linux_server.py <path-to-sing-box> [listen-address]   (Ctrl-C to stop)
Listens on 127.0.0.1 unless an address is given. Uses the public test passwords, so
the proxy only reaches the download target on this host and rejects everything else.
"""
import http.server, json, os, subprocess, sys, tempfile, threading

from source import smoke as w

PORT = 18080
TUN_PEER = "10.213.77.2"  # what TUN clients dial; mapped to the target below


def config(cert, key, listen):
    tls = {"enabled": True, "server_name": "localhost", "certificate_path": cert, "key_path": key}
    return {"log": {"level": "error"}, "inbounds": [
        {"type": "snell", "tag": "s", "listen": listen, "listen_port": 38009, "version": 6, "psk": w.SNELL_PSK, "mode": "default"},
        {"type": "anytls", "tag": "a", "listen": listen, "listen_port": 38011, "users": [{"name": "alice", "password": w.TROJAN_PASS}], "tls": tls},
    ], "outbounds": [{"type": "direct", "tag": "direct"}],
        "route": {"rules": [{"ip_cidr": [TUN_PEER + "/32"], "port": [PORT], "outbound": "direct", "override_address": "127.0.0.1"},
                            {"ip_cidr": ["127.0.0.1/32"], "port": [PORT], "outbound": "direct"}, {"action": "reject"}]}}


if __name__ == "__main__":
    listen = sys.argv[2] if len(sys.argv) > 2 else "127.0.0.1"
    with tempfile.TemporaryDirectory() as td:
        cfg = os.path.join(td, "server.json")
        with open(cfg, "w") as f:
            json.dump(config(*w.gen_self_signed_cert(td), listen), f)
        srv = http.server.ThreadingHTTPServer(("127.0.0.1", PORT), w.TargetHandler)
        threading.Thread(target=srv.serve_forever, daemon=True).start()
        proxy = subprocess.Popen([sys.argv[1], "run", "-c", cfg])
        print(f"Listening on {listen} TCP 38009 and 38011. Ctrl-C to stop.", flush=True)
        try:
            sys.exit(proxy.wait())
        except KeyboardInterrupt:
            pass
        finally:
            w.stop_procs([proxy])

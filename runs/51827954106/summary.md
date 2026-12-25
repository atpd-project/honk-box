# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `47.75 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `30s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 97.4 | 43.14 | 60.04 | 133.016 | 0.1 | 187937.4 / 2.86 | 26052.5 | 405327.6 / 0.117 | 0.1 | 86491.4 (0.764) | 43.89 |
| `honk_tun_direct` | 36.9 | 42.37 | 94.92 | 55.463 | 158.6 | 129900.2 / 3.3 | 30265.0 | 147188.9 / 0.352 | 108.7 | 70994.3 (0.971) | 69.11 |
| `honk_tun_redirect_direct` | 64.5 | 42.35 | 46.46 | 65.745 | 77.6 | 127742.2 / 2.37 | 10656.0 | 141459.6 / 0.353 | 107.9 | 80702.3 (0.498) | 46.43 |
| `honk_tproxy_direct` | 24.1 | 38.52 | 49.52 | 65.018 | 76.0 | 134499.8 / 2.24 | 11193.1 | 143946.7 / 0.31 | 90.1 | 73647.6 (0.682) | 49.3 |
| `singbox_ebpf_socket_assign_direct` | 147.8 | 64.59 | 115.86 | 65.889 | 81.7 | 122339.8 / 2.82 | 4897.7 | 78633.8 / 0.912 | 162.8 | 36941.9 (1.068) | 105.47 |
| `singbox_tun_go_direct` | 163.4 | 61.62 | 87.27 | 64.08 | 84.6 | 113626.0 / 3.0 | 3749.2 | 94050.6 / 0.827 | 58.2 | 36918.7 (0.765) | 87.27 |
| `singbox_tun_go_pure_direct` | 50.1 | 61.19 | 234.22 | 20.098 | 101.4 | 82835.3 / 2.34 | 4916.3 | 108963.3 / 0.94 | 57.6 | 68496.0 (0.806) | 89.95 |
| `concord_tproxy_direct` | 22.7 | 17.86 | 27.63 | 62.962 | 76.0 | 123868.4 / 2.45 | 6342.8 | 139316.6 / 0.308 | 109.6 | 69446.4 (0.583) | 19.77 |
| `concord_tun_system_direct` | 23.2 | 19.01 | 48.0 | 55.347 | 159.9 | 125759.4 / 3.18 | 20327.7 | 137841.5 / 0.365 | 110.3 | 66930.1 (0.682) | 23.92 |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 133.02G / 187.9k / 60.0M | 65.89G / 122.3k / 115.9M | 64.08G / 113.6k / 87.3M | 62.96G / 123.9k / 27.6M | 55.35G / 125.8k / 48.0M |
| **VLESS+TLS** | - | - | - | - | - |
| **VLESS+Vision** | - | - | - | - | - |
| **SS AEAD** | - | - | - | - | - |
| **SS-2022** | - | - | - | - | - |
| **Snell v6** | - | - | - | - | - |
| **Hysteria2** | - | - | - | - | - |
| **Trojan+TLS** | - | - | - | - | - |
| **VMess** | - | - | - | - | - |
| **AnyTLS** | - | - | - | - | - |
| **TUIC** | - | - | - | - | - |
| **Naive** | - | - | - | - | - |
| **TrustTunnel H2** | - | - | - | - | - |
| **TrustTunnel H3** | - | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +101.9% (honk better) | +53.6% (honk better) | -48.2% (honk better) |
| Direct (honk eBPF vs honk TUN) | +139.8% (honk better) | +44.7% (honk better) | -36.7% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +3.3% (honk better) | +8.6% (honk better) | +79.2% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -13.4% (sing-box better) | +14.3% (honk better) | +8.8% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +2.6% (honk better) | +12.4% (honk better) | -46.8% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +176.0% (honk better) | +56.8% (honk better) | -59.5% (honk better) |
| Direct (honk TUN vs concord TUN system) | +0.2% (honk better) | +3.3% (honk better) | +97.8% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +107.6% (honk better) | +65.4% (honk better) | -31.2% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +111.3% (honk better) | +51.7% (honk better) | +117.3% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +140.3% (honk better) | +49.4% (honk better) | +25.1% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "Gbps" 0 --> 167
  bar [133.016, 55.463, 65.745, 65.018, 65.889, 64.08, 20.098, 62.962, 55.347]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "MiB" 0 --> 292
  bar [60.04, 94.92, 46.46, 49.52, 115.86, 87.27, 234.22, 27.63, 48.0]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct"]
  y-axis "Req/sec" 0 --> 225524
  bar [187937.4, 129900.2, 127742.2, 134499.8, 122339.8, 113626.0, 82835.3, 123868.4, 125759.4]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 38809 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 765 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1444, `ns_proxy.Tcp.RetransSegs` 7 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 2 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3759, `ns_proxy.Tcp.RetransSegs` 80864, `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 211, `ns_proxy.Tcp.RetransSegs` 23 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1918, `ns_proxy.Tcp.RetransSegs` 61280 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1690, `ns_proxy.Tcp.RetransSegs` 18263 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 137, `ns_proxy.Tcp.RetransSegs` 47 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 32676, `ns_proxy.Tcp.RetransSegs` 63472 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 540 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2373, `ns_proxy.Tcp.RetransSegs` 1 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 3942, `ns_proxy.Tcp.RetransSegs` 2 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 28395, `ns_proxy.Tcp.RetransSegs` 75754 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 90 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 796, `ns_proxy.Tcp.RetransSegs` 4 |

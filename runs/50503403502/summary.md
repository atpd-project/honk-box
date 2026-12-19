# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `28.42 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 80.0 | 44.47 | 44.97 | 131.412 | 0.1 | 188738.2 / 2.7 | 30451.3 | 58566.2 / 0.795 | 0.2 | 91755.0 (0.837) | 37.64 |
| `honk_tun_direct` | 36.1 | 29.96 | 30.11 | 150.149 | 0.0 | 208053.4 / 2.58 | 80385.7 | 60071.8 / 0.775 | 0.0 | 141095.4 (0.279) | 29.02 |
| `singbox_ebpf_socket_assign_direct` | 134.1 | 65.19 | 119.1 | 65.785 | 79.8 | 123180.0 / 2.83 | 9329.6 | 71799.2 / 1.002 | 145.6 | 37125.3 (1.066) | 106.46 |
| `singbox_tun_go_direct` | 188.0 | 62.2 | 85.2 | 63.599 | 83.1 | 113893.0 / 3.03 | 6036.7 | 70441.9 / 1.148 | 49.0 | 36276.4 (0.756) | 85.2 |
| `concord_tproxy_direct` | 23.1 | 17.8 | 19.8 | 64.434 | 79.2 | 125038.2 / 2.43 | 11326.6 | 57136.2 / 0.893 | 51.4 | 70520.3 (0.62) | 19.8 |
| `concord_tun_system_direct` | 23.3 | 18.84 | 47.77 | 53.829 | 158.9 | 123506.2 / 3.72 | 20735.6 | 57964.9 / 0.873 | 57.6 | 68281.3 (0.676) | 24.48 |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 131.41G / 188.7k / 45.0M | 65.78G / 123.2k / 119.1M | 63.60G / 113.9k / 85.2M | 64.43G / 125.0k / 19.8M | 53.83G / 123.5k / 47.8M |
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

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +99.8% (honk better) | +53.2% (honk better) | -62.2% (honk better) |
| Direct (honk eBPF vs honk TUN) | -12.5% (sing-box better) | -9.3% (sing-box better) | +49.4% (sing-box better) |
| Direct (honk TUN vs sing-box TUN Go stack) | +136.1% (honk better) | +82.7% (honk better) | -64.7% (honk better) |
| Direct (honk TUN vs concord TUN system) | +178.9% (honk better) | +68.5% (honk better) | -37.0% (honk better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +106.6% (honk better) | +65.7% (honk better) | -47.2% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +103.9% (honk better) | +50.9% (honk better) | +127.1% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +144.1% (honk better) | +52.8% (honk better) | -5.9% (honk better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "sb sock direct", "sb tun direct", "concord tp direct", "concord tun direct"]
  y-axis "Gbps" 0 --> 188
  bar [131.412, 150.149, 65.785, 63.599, 64.434, 53.829]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "sb sock direct", "sb tun direct", "concord tp direct", "concord tun direct"]
  y-axis "MiB" 0 --> 148
  bar [44.97, 30.11, 119.1, 85.2, 19.8, 47.77]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "sb sock direct", "sb tun direct", "concord tp direct", "concord tun direct"]
  y-axis "Req/sec" 0 --> 249664
  bar [188738.2, 208053.4, 123180.0, 113893.0, 125038.2, 123506.2]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 93 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1037 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_proxy.Tcp.RetransSegs` 1 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 771, `ns_proxy.Tcp.RetransSegs` 11670 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 958 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 22608, `ns_proxy.Tcp.RetransSegs` 25919 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2016 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 991, `ns_proxy.Tcp.RetransSegs` 18512 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 683 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 640 |

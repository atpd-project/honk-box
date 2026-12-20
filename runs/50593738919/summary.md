# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `32.20 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 119.8 | 47.37 | 47.57 | 129.535 | 0.1 | 192556.8 / 2.78 | 26599.3 | 379536.4 / 0.105 | 0.1 | 85432.6 (0.812) | 39.77 |
| `honk_tun_direct` | 36.0 | 35.34 | 91.11 | 40.368 | 212.7 | 125017.6 / 2.61 | 32461.1 | 150113.0 / 0.347 | 106.5 | 67371.2 (0.948) | 62.05 |
| `honk_tun_redirect_direct` | 77.4 | 35.62 | 43.87 | 69.567 | 78.5 | 128165.6 / 2.35 | 20653.6 | 144173.2 / 0.384 | 102.5 | 79115.8 (0.55) | 43.87 |
| `honk_tproxy_direct` | 37.4 | 33.11 | 59.87 | 68.095 | 73.3 | 135034.8 / 2.17 | 20343.5 | 141330.4 / 0.326 | 88.3 | 71859.1 (0.688) | 59.67 |
| `singbox_ebpf_socket_assign_direct` | 131.8 | 64.51 | 114.39 | 69.113 | 88.1 | 124234.4 / 2.85 | 8746.8 | 80339.8 / 0.826 | 154.9 | 38746.8 (1.059) | 104.06 |
| `singbox_tun_go_direct` | 173.4 | 61.21 | 86.02 | 66.197 | 86.9 | 115578.4 / 2.95 | 6301.3 | 95323.3 / 0.316 | 55.8 | 36928.3 (0.763) | 86.02 |
| `singbox_tun_go_pure_direct` | 50.5 | 61.25 | 234.16 | 20.332 | 101.2 | 78709.7 / 2.4 | 8672.8 | 111085.8 / 0.403 | 55.3 | 68061.0 (0.809) | 89.13 |
| `concord_tproxy_direct` | 22.3 | 17.72 | 27.36 | 68.37 | 80.9 | 126842.4 / 2.36 | 11840.7 | 139510.6 / 0.316 | 103.3 | 71884.9 (0.597) | 19.46 |
| `concord_tun_system_direct` | 23.1 | 18.82 | 48.14 | 54.6 | 158.2 | 123429.1 / 3.53 | 21065.0 | 137438.7 / 0.383 | 105.2 | 65365.2 (0.788) | 25.0 |
| `honk_vless_tls` | 87.2 | 60.96 | 61.87 | 31.486 | 138.8 | 89454.3 / 3.24 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 147.6 | 66.43 | 106.62 | 18.804 | 123.4 | 79751.5 / 3.94 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 119.0 | 62.61 | 101.82 | 18.123 | 126.8 | 75862.4 / 4.07 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.3 | 21.03 | 26.77 | 19.292 | 181.5 | 88768.5 / 3.17 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 23.5 | 22.2 | 59.27 | 13.9 | 194.6 | 82017.1 / 3.18 | - | - | - | - | - |
| `honk_vless_vision` | 88.4 | 54.26 | 58.7 | 25.543 | 152.4 | 84709.8 / 3.24 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 147.2 | 66.73 | 108.91 | 18.065 | 134.5 | 79131.1 / 3.89 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 133.2 | 62.72 | 98.39 | 18.116 | 140.1 | 75509.4 / 4.1 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.2 | 20.5 | 26.69 | 18.842 | 180.9 | 86791.8 / 3.14 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 23.3 | 22.46 | 60.29 | 13.871 | 194.8 | 80088.8 / 3.29 | - | - | - | - | - |
| `honk_ss_aead` | 84.2 | 54.39 | 55.21 | 31.741 | 137.3 | 85557.5 / 3.26 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 148.1 | 66.25 | 90.46 | 17.806 | 124.5 | 79632.6 / 3.8 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 118.7 | 63.27 | 81.07 | 18.612 | 121.3 | 76080.6 / 3.94 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 22.3 | 19.2 | 22.23 | 29.084 | 151.2 | 87203.9 / 3.29 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 22.8 | 20.66 | 58.18 | 19.434 | 182.5 | 80282.8 / 3.23 | - | - | - | - | - |
| `honk_ss_2022` | 77.5 | 52.52 | 52.8 | 30.944 | 136.2 | 86001.4 / 3.22 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 132.8 | 65.56 | 88.44 | 20.275 | 124.9 | 79366.8 / 3.75 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 132.7 | 62.2 | 80.91 | 20.276 | 128.5 | 75800.6 / 3.89 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 22.4 | 19.12 | 23.12 | 33.264 | 139.5 | 87223.1 / 3.25 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.2 | 21.05 | 58.5 | 19.405 | 184.3 | 80728.1 / 3.22 | - | - | - | - | - |
| `honk_snell_v6` | 85.6 | 52.29 | 57.41 | 23.327 | 150.7 | 65545.0 / 4.08 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 145.5 | 65.98 | 87.05 | 16.041 | 179.3 | 61159.7 / 5.06 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 144.1 | 63.22 | 77.94 | 15.969 | 179.5 | 58592.8 / 5.25 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 22.5 | 19.09 | 24.09 | 21.885 | 155.8 | 62183.7 / 4.42 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.3 | 20.72 | 58.16 | 15.196 | 182.3 | 58670.3 / 4.72 | - | - | - | - | - |
| `honk_hy2` | 90.1 | 46.88 | 77.29 | 6.824 | 117.6 | 79164.1 / 3.09 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 147.1 | 68.23 | 116.91 | 3.604 | 125.5 | 70522.3 / 3.62 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 132.8 | 66.05 | 99.62 | 3.629 | 126.8 | 68212.8 / 3.72 | - | - | - | - | - |
| `concord_tproxy_hy2` | 24.2 | 21.77 | 43.53 | 3.697 | 118.8 | 78217.1 / 3.11 | - | - | - | - | - |
| `concord_tun_system_hy2` | 23.9 | 23.09 | 79.31 | 3.414 | 129.0 | 70145.4 / 3.38 | - | - | - | - | - |
| `honk_trojan` | 86.1 | 46.94 | 52.21 | 31.52 | 139.6 | 89452.0 / 3.26 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 159.9 | 66.15 | 105.84 | 18.809 | 123.3 | 80500.2 / 3.86 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 158.7 | 62.53 | 101.34 | 19.146 | 125.6 | 76915.2 / 4.03 | - | - | - | - | - |
| `concord_tproxy_trojan` | 22.5 | 20.98 | 26.86 | 19.47 | 181.6 | 88723.2 / 3.21 | - | - | - | - | - |
| `concord_tun_system_trojan` | 23.9 | 22.03 | 59.34 | 13.921 | 193.7 | 81452.2 / 3.19 | - | - | - | - | - |
| `honk_vmess` | 93.0 | 47.58 | 57.7 | 20.636 | 141.4 | 83029.9 / 3.19 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 132.9 | 64.97 | 109.2 | 17.456 | 117.8 | 78037.5 / 3.85 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 130.8 | 61.84 | 97.28 | 17.502 | 119.7 | 74452.2 / 3.98 | - | - | - | - | - |
| `honk_anytls` | 85.7 | 53.22 | 64.94 | 23.556 | 151.5 | 87708.4 / 3.23 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 147.4 | 66.52 | 92.5 | 19.36 | 142.8 | 73427.6 / 4.22 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 119.8 | 63.19 | 84.79 | 18.335 | 147.3 | 70322.2 / 4.39 | - | - | - | - | - |
| `honk_tuic` | 84.2 | 53.58 | 76.65 | 5.542 | 111.9 | 79622.4 / 3.14 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 133.7 | 68.21 | 108.65 | 3.578 | 125.4 | 70078.8 / 3.65 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 132.6 | 64.88 | 101.5 | 3.601 | 126.6 | 67824.5 / 3.77 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 129.53G / 192.6k / 47.6M | 69.11G / 124.2k / 114.4M | 66.20G / 115.6k / 86.0M | 68.37G / 126.8k / 27.4M | 54.60G / 123.4k / 48.1M |
| **VLESS+TLS** | 31.49G / 89.5k / 61.9M | 18.80G / 79.8k / 106.6M | 18.12G / 75.9k / 101.8M | 19.29G / 88.8k / 26.8M | 13.90G / 82.0k / 59.3M |
| **VLESS+Vision** | 25.54G / 84.7k / 58.7M | 18.07G / 79.1k / 108.9M | 18.12G / 75.5k / 98.4M | 18.84G / 86.8k / 26.7M | 13.87G / 80.1k / 60.3M |
| **SS AEAD** | 31.74G / 85.6k / 55.2M | 17.81G / 79.6k / 90.5M | 18.61G / 76.1k / 81.1M | 29.08G / 87.2k / 22.2M | 19.43G / 80.3k / 58.2M |
| **SS-2022** | 30.94G / 86.0k / 52.8M | 20.27G / 79.4k / 88.4M | 20.28G / 75.8k / 80.9M | 33.26G / 87.2k / 23.1M | 19.41G / 80.7k / 58.5M |
| **Snell v6** | 23.33G / 65.5k / 57.4M | 16.04G / 61.2k / 87.0M | 15.97G / 58.6k / 77.9M | 21.89G / 62.2k / 24.1M | 15.20G / 58.7k / 58.2M |
| **Hysteria2** | 6.82G / 79.2k / 77.3M | 3.60G / 70.5k / 116.9M | 3.63G / 68.2k / 99.6M | 3.70G / 78.2k / 43.5M | 3.41G / 70.1k / 79.3M |
| **Trojan+TLS** | 31.52G / 89.5k / 52.2M | 18.81G / 80.5k / 105.8M | 19.15G / 76.9k / 101.3M | 19.47G / 88.7k / 26.9M | 13.92G / 81.5k / 59.3M |
| **VMess** | 20.64G / 83.0k / 57.7M | 17.46G / 78.0k / 109.2M | 17.50G / 74.5k / 97.3M | - | - |
| **AnyTLS** | 23.56G / 87.7k / 64.9M | 19.36G / 73.4k / 92.5M | 18.34G / 70.3k / 84.8M | - | - |
| **TUIC** | 5.54G / 79.6k / 76.7M | 3.58G / 70.1k / 108.7M | 3.60G / 67.8k / 101.5M | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +87.4% (honk better) | +55.0% (honk better) | -58.4% (honk better) |
| Direct (honk eBPF vs honk TUN) | +220.9% (honk better) | +54.0% (honk better) | -47.8% (honk better) |
| Direct (honk TProxy vs concord TProxy) | -0.4% (concord better) | +6.5% (honk better) | +118.8% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -39.0% (sing-box better) | +8.2% (honk better) | +5.9% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +5.1% (honk better) | +10.9% (honk better) | -49.0% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +98.5% (honk better) | +58.8% (honk better) | -61.1% (honk better) |
| Direct (honk TUN vs concord TUN system) | -26.1% (concord better) | +1.3% (honk better) | +89.3% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +95.7% (honk better) | +66.6% (honk better) | -44.7% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +67.4% (honk better) | +12.2% (honk better) | -42.0% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +73.7% (honk better) | +17.9% (honk better) | -39.2% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +41.4% (honk better) | +7.0% (honk better) | -46.1% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +41.0% (honk better) | +12.2% (honk better) | -40.3% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +78.3% (honk better) | +7.4% (honk better) | -39.0% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +70.5% (honk better) | +12.5% (honk better) | -31.9% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +52.6% (honk better) | +8.4% (honk better) | -40.3% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +52.6% (honk better) | +13.5% (honk better) | -34.7% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +45.4% (honk better) | +7.2% (honk better) | -34.0% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +46.1% (honk better) | +11.9% (honk better) | -26.3% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +89.3% (honk better) | +12.3% (honk better) | -33.9% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +88.0% (honk better) | +16.1% (honk better) | -22.4% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +89.5% (honk better) | +51.8% (honk better) | +73.9% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +137.2% (honk better) | +56.0% (honk better) | -1.2% (honk better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +63.2% (honk better) | +0.8% (honk better) | +131.1% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +126.5% (honk better) | +9.1% (honk better) | +4.4% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +35.6% (honk better) | -2.4% (concord better) | +119.9% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +84.1% (honk better) | +5.8% (honk better) | -2.6% (honk better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +9.1% (honk better) | -1.9% (concord better) | +148.4% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +63.3% (honk better) | +6.6% (honk better) | -5.1% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -7.0% (concord better) | -1.4% (concord better) | +128.4% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +59.5% (honk better) | +6.5% (honk better) | -9.7% (honk better) |
| Snell v6 (honk eBPF vs concord TProxy) | +6.6% (honk better) | +5.4% (honk better) | +138.3% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +53.5% (honk better) | +11.7% (honk better) | -1.3% (honk better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +84.6% (honk better) | +1.2% (honk better) | +77.6% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +99.9% (honk better) | +12.9% (honk better) | -2.5% (honk better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "Gbps" 0 --> 162
  bar [129.535, 40.368, 69.567, 68.095, 69.113, 66.197, 20.332, 68.37, 54.6, 31.486, 18.804, 18.123, 19.292, 13.9, 25.543, 18.065, 18.116, 18.842, 13.871, 31.741, 17.806, 18.612, 29.084, 19.434, 30.944, 20.275, 20.276, 33.264, 19.405, 23.327, 16.041, 15.969, 21.885, 15.196, 6.824, 3.604, 3.629, 3.697, 3.414, 31.52, 18.809, 19.146, 19.47, 13.921, 20.636, 17.456, 17.502, 23.556, 19.36, 18.335, 5.542, 3.578, 3.601]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "MiB" 0 --> 292
  bar [47.57, 91.11, 43.87, 59.87, 114.39, 86.02, 234.16, 27.36, 48.14, 61.87, 106.62, 101.82, 26.77, 59.27, 58.7, 108.91, 98.39, 26.69, 60.29, 55.21, 90.46, 81.07, 22.23, 58.18, 52.8, 88.44, 80.91, 23.12, 58.5, 57.41, 87.05, 77.94, 24.09, 58.16, 77.29, 116.91, 99.62, 43.53, 79.31, 52.21, 105.84, 101.34, 26.86, 59.34, 57.7, 109.2, 97.28, 64.94, 92.5, 84.79, 76.65, 108.65, 101.5]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "Req/sec" 0 --> 231068
  bar [192556.8, 125017.6, 128165.6, 135034.8, 124234.4, 115578.4, 78709.7, 126842.4, 123429.1, 89454.3, 79751.5, 75862.4, 88768.5, 82017.1, 84709.8, 79131.1, 75509.4, 86791.8, 80088.8, 85557.5, 79632.6, 76080.6, 87203.9, 80282.8, 86001.4, 79366.8, 75800.6, 87223.1, 80728.1, 65545.0, 61159.7, 58592.8, 62183.7, 58670.3, 79164.1, 70522.3, 68212.8, 78217.1, 70145.4, 89452.0, 80500.2, 76915.2, 88723.2, 81452.2, 83029.9, 78037.5, 74452.2, 87708.4, 73427.6, 70322.2, 79622.4, 70078.8, 67824.5]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2834 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 618 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5948, `ns_proxy.Tcp.RetransSegs` 5 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 675, `ns_proxy.Tcp.RetransSegs` 11 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1654, `ns_proxy.Tcp.RetransSegs` 26504 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1106, `ns_upstream.TcpExt.PruneCalled` 2 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1264, `ns_proxy.Tcp.RetransSegs` 51719, `ns_upstream.TcpExt.PruneCalled` 6 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1573 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 17830, `ns_proxy.Tcp.RetransSegs` 3959, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 45 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 30116, `ns_proxy.Tcp.RetransSegs` 14130, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1919 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 275 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1055, `ns_proxy.Tcp.RetransSegs` 25441, `ns_upstream.TcpExt.PruneCalled` 4 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 980 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 362 |
| `honk_vless_tls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 1 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7165, `ns_proxy.Tcp.RetransSegs` 1094, `ns_upstream.Tcp.RetransSegs` 31 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 353 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7616, `ns_proxy.Tcp.RetransSegs` 1247, `ns_upstream.Tcp.RetransSegs` 6234, `ns_upstream.TcpExt.PruneCalled` 6 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 378 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2508, `ns_proxy.Tcp.RetransSegs` 1689, `ns_upstream.Tcp.RetransSegs` 6771 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4332, `ns_proxy.Tcp.RetransSegs` 182, `ns_upstream.Tcp.RetransSegs` 28 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3296, `ns_proxy.Tcp.RetransSegs` 48, `ns_upstream.Tcp.RetransSegs` 63 |
| `honk_vless_vision` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 47 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7167, `ns_proxy.Tcp.RetransSegs` 1233, `ns_upstream.Tcp.RetransSegs` 123 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 326 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7182, `ns_proxy.Tcp.RetransSegs` 3149, `ns_upstream.Tcp.RetransSegs` 5063, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 204 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3126, `ns_proxy.Tcp.RetransSegs` 3494, `ns_upstream.Tcp.RetransSegs` 6680, `ns_upstream.TcpExt.PruneCalled` 4 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4087, `ns_proxy.Tcp.RetransSegs` 177, `ns_upstream.Tcp.RetransSegs` 80 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3408, `ns_proxy.Tcp.RetransSegs` 65, `ns_upstream.Tcp.RetransSegs` 54 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7236, `ns_proxy.Tcp.RetransSegs` 1276, `ns_upstream.Tcp.RetransSegs` 26 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 220 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3471, `ns_proxy.Tcp.RetransSegs` 1074, `ns_upstream.Tcp.RetransSegs` 5557, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 105, `ns_upstream.Tcp.RetransSegs` 272 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2063, `ns_proxy.Tcp.RetransSegs` 949, `ns_upstream.Tcp.RetransSegs` 7281 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 35, `ns_upstream.Tcp.RetransSegs` 35 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4709, `ns_proxy.Tcp.RetransSegs` 537, `ns_upstream.Tcp.RetransSegs` 49 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1416, `ns_upstream.Tcp.RetransSegs` 48 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12868, `ns_proxy.Tcp.RetransSegs` 58, `ns_upstream.Tcp.RetransSegs` 50 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8653, `ns_proxy.Tcp.RetransSegs` 1305, `ns_upstream.Tcp.RetransSegs` 43 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 8, `ns_upstream.Tcp.RetransSegs` 184 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6302, `ns_proxy.Tcp.RetransSegs` 2078, `ns_upstream.Tcp.RetransSegs` 4410 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 3, `ns_upstream.Tcp.RetransSegs` 3 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3502, `ns_proxy.Tcp.RetransSegs` 1306, `ns_upstream.Tcp.RetransSegs` 4184, `ns_upstream.TcpExt.PruneCalled` 2 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 20 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6493, `ns_proxy.Tcp.RetransSegs` 1078, `ns_upstream.Tcp.RetransSegs` 37 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 379, `ns_upstream.Tcp.RetransSegs` 9 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5216, `ns_proxy.Tcp.RetransSegs` 86, `ns_upstream.Tcp.RetransSegs` 27 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6099, `ns_proxy.Tcp.RetransSegs` 1034, `ns_upstream.Tcp.RetransSegs` 6 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 13 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5858, `ns_proxy.Tcp.RetransSegs` 275, `ns_upstream.Tcp.RetransSegs` 58 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3602, `ns_proxy.Tcp.RetransSegs` 306, `ns_upstream.Tcp.RetransSegs` 63 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3597, `ns_proxy.Tcp.RetransSegs` 667, `ns_upstream.Tcp.RetransSegs` 12 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 11 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4818, `ns_proxy.Tcp.RetransSegs` 129, `ns_upstream.Tcp.RetransSegs` 53 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 379, `ns_upstream.Tcp.RetransSegs` 18 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6282 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 15 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 395, `ns_upstream.Tcp.RetransSegs` 14 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2060 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 306, `ns_upstream.Tcp.RetransSegs` 21 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 141 |
| `honk_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 65 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6617, `ns_proxy.Tcp.RetransSegs` 1014, `ns_upstream.Tcp.RetransSegs` 44 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 383 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7435, `ns_proxy.Tcp.RetransSegs` 1183, `ns_upstream.Tcp.RetransSegs` 5475, `ns_upstream.TcpExt.PruneCalled` 13 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 718 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2866, `ns_proxy.Tcp.RetransSegs` 1147, `ns_upstream.Tcp.RetransSegs` 7167, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4379, `ns_proxy.Tcp.RetransSegs` 162, `ns_upstream.Tcp.RetransSegs` 83 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3004, `ns_proxy.Tcp.RetransSegs` 80, `ns_upstream.Tcp.RetransSegs` 28 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 580 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5593, `ns_proxy.Tcp.RetransSegs` 881, `ns_upstream.Tcp.RetransSegs` 807 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 459 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7117, `ns_proxy.Tcp.RetransSegs` 1469, `ns_upstream.Tcp.RetransSegs` 7666, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 426 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3518, `ns_proxy.Tcp.RetransSegs` 929, `ns_upstream.Tcp.RetransSegs` 8160 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 240 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6161, `ns_proxy.Tcp.RetransSegs` 802, `ns_upstream.Tcp.RetransSegs` 55 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6668, `ns_proxy.Tcp.RetransSegs` 2578, `ns_upstream.Tcp.RetransSegs` 208, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 46 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2696, `ns_proxy.Tcp.RetransSegs` 2285, `ns_upstream.Tcp.RetransSegs` 376 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 739, `ns_upstream.Tcp.RetransSegs` 600 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4969 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 15 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 68 |

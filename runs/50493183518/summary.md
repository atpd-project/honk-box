# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `28.42 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 84.1 | 45.9 | 45.98 | 132.972 | 0.2 | 189266.2 / 2.73 | 30537.6 | 57724.0 / 0.81 | 0.2 | 86174.5 (0.811) | 37.67 |
| `singbox_ebpf_socket_assign_direct` | 159.3 | 66.09 | 116.16 | 66.049 | 78.7 | 121320.6 / 2.9 | 8003.4 | 72197.0 / 0.967 | 146.9 | 36999.3 (1.077) | 104.82 |
| `singbox_tun_go_direct` | 205.9 | 62.04 | 85.31 | 62.418 | 78.2 | 112781.7 / 3.07 | 6335.2 | 68998.2 / 1.22 | 49.0 | 35990.8 (0.765) | 85.31 |
| `concord_tproxy_direct` | 24.6 | 17.9 | 19.48 | 62.283 | 73.2 | 123371.3 / 2.45 | 11525.5 | 57459.1 / 0.889 | 51.8 | 71290.5 (0.613) | 19.41 |
| `concord_tun_system_direct` | 23.5 | 18.85 | 47.8 | 52.871 | 157.6 | 121776.6 / 3.44 | 20266.2 | 56598.1 / 0.895 | 57.0 | 68551.4 (0.674) | 24.68 |
| `honk_vless_tls` | 79.7 | 45.98 | 54.02 | 27.137 | 137.2 | 87209.4 / 3.32 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 150.2 | 66.38 | 106.86 | 17.872 | 124.5 | 78274.1 / 3.99 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 122.3 | 62.93 | 105.56 | 17.51 | 125.9 | 74302.8 / 4.28 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.7 | 21.2 | 27.46 | 17.75 | 179.3 | 86692.2 / 3.23 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.5 | 22.44 | 60.07 | 12.994 | 194.3 | 80378.5 / 3.26 | - | - | - | - | - |
| `honk_vless_vision` | 86.8 | 51.72 | 58.9 | 24.48 | 152.6 | 83116.6 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 147.7 | 66.49 | 113.77 | 17.489 | 137.4 | 77750.8 / 3.99 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 147.0 | 62.85 | 103.39 | 16.634 | 137.5 | 73640.8 / 4.31 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.2 | 20.44 | 26.8 | 17.225 | 178.7 | 84583.3 / 3.25 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 24.5 | 22.2 | 59.72 | 13.002 | 194.2 | 78352.6 / 3.33 | - | - | - | - | - |
| `honk_ss_aead` | 85.0 | 41.01 | 54.14 | 28.45 | 137.4 | 83925.4 / 3.32 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 148.6 | 65.64 | 88.3 | 17.198 | 121.9 | 77901.9 / 3.91 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 121.2 | 62.1 | 80.36 | 17.144 | 122.8 | 74146.5 / 4.12 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 23.0 | 19.32 | 22.54 | 26.186 | 148.5 | 84353.7 / 3.35 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.7 | 20.69 | 58.3 | 17.701 | 183.5 | 78603.5 / 3.34 | - | - | - | - | - |
| `honk_ss_2022` | 87.1 | 50.36 | 52.0 | 28.853 | 136.2 | 84024.6 / 3.32 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 147.3 | 65.32 | 89.27 | 19.384 | 124.6 | 78228.1 / 3.86 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 132.9 | 62.6 | 79.59 | 18.873 | 125.4 | 74227.6 / 4.04 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.1 | 19.2 | 23.12 | 29.523 | 137.8 | 85072.7 / 3.31 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.6 | 20.79 | 58.32 | 17.519 | 182.8 | 78755.1 / 3.35 | - | - | - | - | - |
| `honk_snell_v6` | 99.7 | 47.38 | 56.44 | 20.359 | 148.8 | 63939.7 / 4.16 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 149.6 | 65.86 | 86.27 | 15.27 | 177.5 | 59751.0 / 5.2 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 145.6 | 62.21 | 77.23 | 15.153 | 177.5 | 57222.0 / 5.45 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.0 | 19.3 | 23.8 | 20.936 | 155.5 | 60803.0 / 4.52 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.4 | 20.57 | 57.94 | 14.148 | 181.6 | 57656.4 / 4.8 | - | - | - | - | - |
| `honk_hy2` | 85.3 | 53.85 | 72.88 | 6.153 | 117.6 | 77958.9 / 3.16 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 148.7 | 68.09 | 111.96 | 3.513 | 125.6 | 68616.7 / 3.89 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 122.2 | 65.79 | 102.51 | 3.473 | 128.7 | 66406.5 / 3.91 | - | - | - | - | - |
| `concord_tproxy_hy2` | 24.8 | 22.2 | 43.77 | 3.451 | 118.6 | 76168.3 / 3.22 | - | - | - | - | - |
| `concord_tun_system_hy2` | 25.3 | 22.69 | 78.92 | 3.099 | 129.7 | 68588.4 / 3.43 | - | - | - | - | - |
| `honk_trojan` | 87.4 | 59.22 | 61.58 | 28.594 | 138.1 | 87314.2 / 3.3 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 151.1 | 65.87 | 103.71 | 18.062 | 123.7 | 78605.9 / 4.03 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 134.9 | 63.12 | 97.54 | 17.627 | 124.5 | 75324.9 / 4.19 | - | - | - | - | - |
| `concord_tproxy_trojan` | 24.0 | 20.82 | 26.45 | 18.247 | 180.2 | 87110.0 / 3.23 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.3 | 22.07 | 59.58 | 12.791 | 194.3 | 80665.7 / 3.26 | - | - | - | - | - |
| `honk_vmess` | 98.0 | 49.25 | 54.99 | 19.312 | 143.2 | 81019.0 / 3.28 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 147.2 | 65.19 | 106.01 | 16.855 | 117.1 | 76746.2 / 3.91 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 133.0 | 62.9 | 95.79 | 16.184 | 119.1 | 72801.8 / 4.14 | - | - | - | - | - |
| `honk_anytls` | 86.6 | 58.11 | 60.62 | 19.098 | 155.5 | 81317.2 / 3.27 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 161.7 | 67.25 | 96.05 | 18.494 | 143.4 | 72883.1 / 4.29 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 159.5 | 63.23 | 85.74 | 18.015 | 145.5 | 69265.5 / 4.48 | - | - | - | - | - |
| `honk_tuic` | 86.8 | 43.94 | 75.12 | 5.185 | 112.5 | 78747.0 / 3.19 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 136.3 | 67.78 | 113.12 | 3.604 | 126.4 | 68028.7 / 3.9 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 136.1 | 64.72 | 103.35 | 3.552 | 125.3 | 65233.3 / 4.04 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 132.97G / 189.3k / 46.0M | 66.05G / 121.3k / 116.2M | 62.42G / 112.8k / 85.3M | 62.28G / 123.4k / 19.5M | 52.87G / 121.8k / 47.8M |
| **VLESS+TLS** | 27.14G / 87.2k / 54.0M | 17.87G / 78.3k / 106.9M | 17.51G / 74.3k / 105.6M | 17.75G / 86.7k / 27.5M | 12.99G / 80.4k / 60.1M |
| **VLESS+Vision** | 24.48G / 83.1k / 58.9M | 17.49G / 77.8k / 113.8M | 16.63G / 73.6k / 103.4M | 17.23G / 84.6k / 26.8M | 13.00G / 78.4k / 59.7M |
| **SS AEAD** | 28.45G / 83.9k / 54.1M | 17.20G / 77.9k / 88.3M | 17.14G / 74.1k / 80.4M | 26.19G / 84.4k / 22.5M | 17.70G / 78.6k / 58.3M |
| **SS-2022** | 28.85G / 84.0k / 52.0M | 19.38G / 78.2k / 89.3M | 18.87G / 74.2k / 79.6M | 29.52G / 85.1k / 23.1M | 17.52G / 78.8k / 58.3M |
| **Snell v6** | 20.36G / 63.9k / 56.4M | 15.27G / 59.8k / 86.3M | 15.15G / 57.2k / 77.2M | 20.94G / 60.8k / 23.8M | 14.15G / 57.7k / 57.9M |
| **Hysteria2** | 6.15G / 78.0k / 72.9M | 3.51G / 68.6k / 112.0M | 3.47G / 66.4k / 102.5M | 3.45G / 76.2k / 43.8M | 3.10G / 68.6k / 78.9M |
| **Trojan+TLS** | 28.59G / 87.3k / 61.6M | 18.06G / 78.6k / 103.7M | 17.63G / 75.3k / 97.5M | 18.25G / 87.1k / 26.4M | 12.79G / 80.7k / 59.6M |
| **VMess** | 19.31G / 81.0k / 55.0M | 16.86G / 76.7k / 106.0M | 16.18G / 72.8k / 95.8M | - | - |
| **AnyTLS** | 19.10G / 81.3k / 60.6M | 18.49G / 72.9k / 96.0M | 18.02G / 69.3k / 85.7M | - | - |
| **TUIC** | 5.18G / 78.7k / 75.1M | 3.60G / 68.0k / 113.1M | 3.55G / 65.2k / 103.3M | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +101.3% (honk better) | +56.0% (honk better) | -60.4% (honk better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +113.0% (honk better) | +67.8% (honk better) | -46.1% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +51.8% (honk better) | +11.4% (honk better) | -49.4% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +55.0% (honk better) | +17.4% (honk better) | -48.8% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +40.0% (honk better) | +6.9% (honk better) | -48.2% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +47.2% (honk better) | +12.9% (honk better) | -43.0% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +65.4% (honk better) | +7.7% (honk better) | -38.7% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +65.9% (honk better) | +13.2% (honk better) | -32.6% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +48.8% (honk better) | +7.4% (honk better) | -41.7% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +52.9% (honk better) | +13.2% (honk better) | -34.7% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +33.3% (honk better) | +7.0% (honk better) | -34.6% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +34.4% (honk better) | +11.7% (honk better) | -26.9% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +75.1% (honk better) | +13.6% (honk better) | -34.9% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +77.2% (honk better) | +17.4% (honk better) | -28.9% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +113.5% (honk better) | +53.4% (honk better) | +136.0% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +151.5% (honk better) | +55.4% (honk better) | -3.8% (honk better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +52.9% (honk better) | +0.6% (honk better) | +96.7% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +108.8% (honk better) | +8.5% (honk better) | -10.1% (honk better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +42.1% (honk better) | -1.7% (concord better) | +119.8% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +88.3% (honk better) | +6.1% (honk better) | -1.4% (honk better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +8.6% (honk better) | -0.5% (concord better) | +140.2% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +60.7% (honk better) | +6.8% (honk better) | -7.1% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -2.3% (concord better) | -1.2% (concord better) | +124.9% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +64.7% (honk better) | +6.7% (honk better) | -10.8% (honk better) |
| Snell v6 (honk eBPF vs concord TProxy) | -2.8% (concord better) | +5.2% (honk better) | +137.1% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +43.9% (honk better) | +10.9% (honk better) | -2.6% (honk better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +78.3% (honk better) | +2.4% (honk better) | +66.5% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +98.5% (honk better) | +13.7% (honk better) | -7.7% (honk better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "sb sock direct", "sb tun direct", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "Gbps" 0 --> 167
  bar [132.972, 66.049, 62.418, 62.283, 52.871, 27.137, 17.872, 17.51, 17.75, 12.994, 24.48, 17.489, 16.634, 17.225, 13.002, 28.45, 17.198, 17.144, 26.186, 17.701, 28.853, 19.384, 18.873, 29.523, 17.519, 20.359, 15.27, 15.153, 20.936, 14.148, 6.153, 3.513, 3.473, 3.451, 3.099, 28.594, 18.062, 17.627, 18.247, 12.791, 19.312, 16.855, 16.184, 19.098, 18.494, 18.015, 5.185, 3.604, 3.552]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "sb sock direct", "sb tun direct", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "MiB" 0 --> 145
  bar [45.98, 116.16, 85.31, 19.48, 47.8, 54.02, 106.86, 105.56, 27.46, 60.07, 58.9, 113.77, 103.39, 26.8, 59.72, 54.14, 88.3, 80.36, 22.54, 58.3, 52.0, 89.27, 79.59, 23.12, 58.32, 56.44, 86.27, 77.23, 23.8, 57.94, 72.88, 111.96, 102.51, 43.77, 78.92, 61.58, 103.71, 97.54, 26.45, 59.58, 54.99, 106.01, 95.79, 60.62, 96.05, 85.74, 75.12, 113.12, 103.35]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "sb sock direct", "sb tun direct", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "Req/sec" 0 --> 227119
  bar [189266.2, 121320.6, 112781.7, 123371.3, 121776.6, 87209.4, 78274.1, 74302.8, 86692.2, 80378.5, 83116.6, 77750.8, 73640.8, 84583.3, 78352.6, 83925.4, 77901.9, 74146.5, 84353.7, 78603.5, 84024.6, 78228.1, 74227.6, 85072.7, 78755.1, 63939.7, 59751.0, 57222.0, 60803.0, 57656.4, 77958.9, 68616.7, 66406.5, 76168.3, 68588.4, 87314.2, 78605.9, 75324.9, 87110.0, 80665.7, 81019.0, 76746.2, 72801.8, 81317.2, 72883.1, 69265.5, 78747.0, 68028.7, 65233.3]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7851 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1521 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 852, `ns_proxy.Tcp.RetransSegs` 9513 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 913, `ns_proxy.Tcp.RetransSegs` 42762, `ns_upstream.TcpExt.PruneCalled` 10 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1413 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2210, `ns_proxy.Tcp.RetransSegs` 34207 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 440 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1, `ns_proxy.Tcp.RetransSegs` 5 |
| `honk_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 3 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6716, `ns_proxy.Tcp.RetransSegs` 829, `ns_upstream.Tcp.RetransSegs` 32 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 440 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7402, `ns_proxy.Tcp.RetransSegs` 1719, `ns_upstream.Tcp.RetransSegs` 5169, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 6, `ns_upstream.Tcp.RetransSegs` 559 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2942, `ns_proxy.Tcp.RetransSegs` 1074, `ns_upstream.Tcp.RetransSegs` 6267, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4497, `ns_proxy.Tcp.RetransSegs` 177, `ns_upstream.Tcp.RetransSegs` 9 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3899, `ns_proxy.Tcp.RetransSegs` 65, `ns_upstream.Tcp.RetransSegs` 37 |
| `honk_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 31 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7464, `ns_proxy.Tcp.RetransSegs` 464, `ns_upstream.Tcp.RetransSegs` 73 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 580 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7017, `ns_proxy.Tcp.RetransSegs` 1546, `ns_upstream.Tcp.RetransSegs` 5103, `ns_upstream.TcpExt.PruneCalled` 6 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 277 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2408, `ns_proxy.Tcp.RetransSegs` 1295, `ns_upstream.Tcp.RetransSegs` 3675 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2761, `ns_proxy.Tcp.RetransSegs` 178, `ns_upstream.Tcp.RetransSegs` 28 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3458, `ns_proxy.Tcp.RetransSegs` 72, `ns_upstream.Tcp.RetransSegs` 83 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6541, `ns_proxy.Tcp.RetransSegs` 1619, `ns_upstream.Tcp.RetransSegs` 16 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 242 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3399, `ns_proxy.Tcp.RetransSegs` 1247, `ns_upstream.Tcp.RetransSegs` 5033, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 305 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2097, `ns_proxy.Tcp.RetransSegs` 2121, `ns_upstream.Tcp.RetransSegs` 5065 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 29 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4617, `ns_proxy.Tcp.RetransSegs` 744, `ns_upstream.Tcp.RetransSegs` 30 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 46 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 10132, `ns_proxy.Tcp.RetransSegs` 89, `ns_upstream.Tcp.RetransSegs` 22 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6804, `ns_proxy.Tcp.RetransSegs` 646, `ns_upstream.Tcp.RetransSegs` 26 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 117 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6931, `ns_proxy.Tcp.RetransSegs` 3158, `ns_upstream.Tcp.RetransSegs` 2649 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 190 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3275, `ns_proxy.Tcp.RetransSegs` 1081, `ns_upstream.Tcp.RetransSegs` 3093 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5465, `ns_proxy.Tcp.RetransSegs` 880, `ns_upstream.Tcp.RetransSegs` 43 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5396, `ns_proxy.Tcp.RetransSegs` 70, `ns_upstream.Tcp.RetransSegs` 38 |
| `honk_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 28 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5008, `ns_proxy.Tcp.RetransSegs` 1031, `ns_upstream.Tcp.RetransSegs` 5 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 5 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6282, `ns_proxy.Tcp.RetransSegs` 329, `ns_upstream.Tcp.RetransSegs` 32 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 84 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3320, `ns_proxy.Tcp.RetransSegs` 278, `ns_upstream.Tcp.RetransSegs` 23 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 28, `ns_upstream.Tcp.RetransSegs` 7 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5740, `ns_proxy.Tcp.RetransSegs` 824, `ns_upstream.Tcp.RetransSegs` 17 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 193 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4037, `ns_proxy.Tcp.RetransSegs` 125, `ns_upstream.Tcp.RetransSegs` 38 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 367 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5843 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 19 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 25 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 446, `ns_upstream.Tcp.RetransSegs` 34 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1248 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 130, `ns_upstream.Tcp.RetransSegs` 29 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 9 |
| `honk_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 32 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6666, `ns_proxy.Tcp.RetransSegs` 1467, `ns_upstream.Tcp.RetransSegs` 33 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_proxy.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 312 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7202, `ns_proxy.Tcp.RetransSegs` 1167, `ns_upstream.Tcp.RetransSegs` 6060 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 502 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3289, `ns_proxy.Tcp.RetransSegs` 1099, `ns_upstream.Tcp.RetransSegs` 5330, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4366, `ns_proxy.Tcp.RetransSegs` 153, `ns_upstream.Tcp.RetransSegs` 40 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3784, `ns_proxy.Tcp.RetransSegs` 79, `ns_upstream.Tcp.RetransSegs` 38 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 243 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5602, `ns_proxy.Tcp.RetransSegs` 808, `ns_upstream.Tcp.RetransSegs` 605, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 512 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7187, `ns_proxy.Tcp.RetransSegs` 933, `ns_upstream.Tcp.RetransSegs` 7228 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 531 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2780, `ns_proxy.Tcp.RetransSegs` 1248, `ns_upstream.Tcp.RetransSegs` 6135, `ns_upstream.TcpExt.PruneCalled` 3 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 12 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7975, `ns_proxy.Tcp.RetransSegs` 811, `ns_upstream.Tcp.RetransSegs` 76 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7123, `ns_proxy.Tcp.RetransSegs` 1356, `ns_upstream.Tcp.RetransSegs` 344 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 8 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2523, `ns_proxy.Tcp.RetransSegs` 2035, `ns_upstream.Tcp.RetransSegs` 612 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 714, `ns_upstream.Tcp.RetransSegs` 415 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4425, `ns_upstream.Tcp.RetransSegs` 4 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 16 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 30 |

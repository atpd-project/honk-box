# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `32.21 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 93.5 | 43.54 | 46.61 | 131.408 | 0.1 | 189443.8 / 2.81 | 30701.9 | 362502.9 / 0.142 | 0.2 | 93664.2 (0.812) | 35.84 |
| `honk_tun_direct` | 37.3 | 35.59 | 96.9 | 32.95 | 216.3 | 118912.3 / 2.79 | 30111.5 | 144508.2 / 0.335 | 104.4 | 67262.8 (1.012) | 54.39 |
| `honk_tun_redirect_direct` | 64.3 | 35.81 | 39.36 | 63.976 | 76.4 | 124589.9 / 2.48 | 20367.3 | 141371.1 / 0.328 | 104.1 | 77726.0 (0.534) | 39.36 |
| `honk_tproxy_direct` | 38.0 | 32.37 | 43.46 | 62.163 | 72.2 | 131366.1 / 2.34 | 21586.4 | 139618.6 / 0.325 | 87.9 | 73029.3 (0.592) | 43.34 |
| `singbox_ebpf_socket_assign_direct` | 148.2 | 65.51 | 114.55 | 64.576 | 80.0 | 121271.3 / 2.93 | 7606.0 | 78637.7 / 0.885 | 157.8 | 36593.0 (1.094) | 110.57 |
| `singbox_tun_go_direct` | 189.1 | 61.68 | 86.84 | 61.508 | 85.5 | 112860.6 / 3.08 | 6595.8 | 93818.3 / 0.362 | 56.7 | 36161.1 (0.797) | 86.84 |
| `singbox_tun_go_pure_direct` | 50.5 | 61.15 | 235.48 | 19.419 | 101.3 | 75641.6 / 2.48 | 8708.0 | 109820.4 / 0.268 | 56.2 | 68613.0 (0.798) | 88.8 |
| `concord_tproxy_direct` | 22.6 | 17.54 | 27.29 | 62.971 | 76.6 | 124521.4 / 2.43 | 11148.4 | 137186.0 / 0.322 | 103.4 | 71751.0 (0.633) | 19.39 |
| `concord_tun_system_direct` | 23.2 | 18.87 | 48.07 | 55.183 | 158.5 | 121978.2 / 3.42 | 20279.0 | 135332.1 / 0.416 | 105.0 | 69497.6 (0.659) | 24.75 |
| `honk_vless_tls` | 87.7 | 55.53 | 57.79 | 27.352 | 138.0 | 86282.9 / 3.36 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 148.9 | 66.98 | 108.93 | 17.71 | 123.3 | 77687.3 / 4.08 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 122.2 | 62.33 | 99.37 | 17.634 | 126.2 | 75078.8 / 4.11 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 24.3 | 20.75 | 26.93 | 18.154 | 180.8 | 87334.7 / 3.26 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.0 | 22.63 | 62.69 | 13.457 | 194.5 | 80561.6 / 3.23 | - | - | - | - | - |
| `honk_vless_vision` | 87.9 | 61.9 | 62.52 | 25.245 | 152.8 | 83795.3 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 148.0 | 66.44 | 107.94 | 17.789 | 135.0 | 77950.3 / 4.0 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 120.5 | 62.4 | 98.98 | 17.44 | 135.3 | 74327.7 / 4.19 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.5 | 20.5 | 26.84 | 18.366 | 180.6 | 84785.4 / 3.27 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 23.7 | 22.23 | 59.78 | 13.669 | 194.5 | 79115.7 / 3.31 | - | - | - | - | - |
| `honk_ss_aead` | 88.7 | 53.21 | 55.51 | 30.447 | 137.2 | 84019.7 / 3.29 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 146.6 | 65.42 | 89.07 | 17.723 | 125.0 | 78843.1 / 3.83 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 132.0 | 61.77 | 79.93 | 17.423 | 121.2 | 74505.5 / 4.01 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 23.0 | 19.46 | 22.53 | 28.535 | 149.1 | 85650.1 / 3.27 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 24.0 | 20.64 | 58.09 | 18.636 | 183.0 | 79032.4 / 3.32 | - | - | - | - | - |
| `honk_ss_2022` | 86.7 | 52.32 | 53.75 | 30.136 | 135.4 | 84685.2 / 3.22 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 160.7 | 65.06 | 88.73 | 19.839 | 124.4 | 78217.6 / 3.77 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 119.3 | 61.94 | 80.21 | 19.942 | 125.8 | 74520.9 / 4.03 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.1 | 19.37 | 23.41 | 31.305 | 139.0 | 84909.6 / 3.31 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.1 | 20.78 | 58.32 | 18.627 | 184.1 | 79055.7 / 3.29 | - | - | - | - | - |
| `honk_snell_v6` | 88.4 | 51.8 | 56.45 | 22.042 | 149.0 | 63432.3 / 4.26 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 147.8 | 65.9 | 87.65 | 15.611 | 177.7 | 60091.2 / 5.14 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 120.1 | 62.77 | 78.05 | 15.341 | 178.1 | 57097.1 / 5.48 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.0 | 19.23 | 23.68 | 21.427 | 155.4 | 61110.8 / 4.53 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.7 | 20.62 | 58.07 | 14.361 | 182.4 | 57267.5 / 4.81 | - | - | - | - | - |
| `honk_hy2` | 85.3 | 50.54 | 78.67 | 6.359 | 117.3 | 77785.6 / 3.21 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 150.0 | 68.14 | 112.69 | 3.667 | 127.8 | 68535.2 / 3.79 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 122.4 | 65.46 | 99.39 | 3.492 | 127.6 | 66717.6 / 3.88 | - | - | - | - | - |
| `concord_tproxy_hy2` | 24.7 | 22.11 | 44.21 | 3.43 | 119.6 | 75800.6 / 3.26 | - | - | - | - | - |
| `concord_tun_system_hy2` | 25.0 | 23.23 | 79.22 | 3.086 | 129.7 | 68146.9 / 3.48 | - | - | - | - | - |
| `honk_trojan` | 87.4 | 47.15 | 58.91 | 29.853 | 138.9 | 86458.1 / 3.39 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 134.4 | 66.73 | 115.25 | 17.872 | 123.1 | 78538.9 / 4.01 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 121.0 | 61.88 | 99.52 | 16.8 | 126.4 | 74133.3 / 4.17 | - | - | - | - | - |
| `concord_tproxy_trojan` | 24.3 | 20.85 | 27.11 | 17.629 | 179.4 | 85890.3 / 3.33 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.4 | 22.28 | 59.83 | 12.873 | 193.6 | 78779.5 / 3.3 | - | - | - | - | - |
| `honk_vmess` | 86.8 | 46.12 | 55.25 | 18.767 | 141.8 | 78574.5 / 3.38 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 150.6 | 65.29 | 104.48 | 16.016 | 118.3 | 74462.1 / 4.06 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 124.0 | 61.69 | 94.24 | 15.403 | 120.6 | 71984.7 / 4.18 | - | - | - | - | - |
| `honk_anytls` | 83.4 | 49.08 | 61.81 | 21.071 | 152.5 | 84346.8 / 3.37 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 136.2 | 66.12 | 94.48 | 18.14 | 143.1 | 71890.8 / 4.4 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 136.4 | 62.48 | 83.46 | 17.481 | 146.1 | 68644.0 / 4.56 | - | - | - | - | - |
| `honk_tuic` | 89.8 | 46.82 | 77.89 | 5.099 | 112.8 | 77105.9 / 3.32 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 152.4 | 67.29 | 108.24 | 3.524 | 125.9 | 68440.8 / 3.78 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 122.1 | 65.0 | 100.47 | 3.504 | 127.5 | 65514.8 / 3.94 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 131.41G / 189.4k / 46.6M | 64.58G / 121.3k / 114.5M | 61.51G / 112.9k / 86.8M | 62.97G / 124.5k / 27.3M | 55.18G / 122.0k / 48.1M |
| **VLESS+TLS** | 27.35G / 86.3k / 57.8M | 17.71G / 77.7k / 108.9M | 17.63G / 75.1k / 99.4M | 18.15G / 87.3k / 26.9M | 13.46G / 80.6k / 62.7M |
| **VLESS+Vision** | 25.25G / 83.8k / 62.5M | 17.79G / 78.0k / 107.9M | 17.44G / 74.3k / 99.0M | 18.37G / 84.8k / 26.8M | 13.67G / 79.1k / 59.8M |
| **SS AEAD** | 30.45G / 84.0k / 55.5M | 17.72G / 78.8k / 89.1M | 17.42G / 74.5k / 79.9M | 28.54G / 85.7k / 22.5M | 18.64G / 79.0k / 58.1M |
| **SS-2022** | 30.14G / 84.7k / 53.8M | 19.84G / 78.2k / 88.7M | 19.94G / 74.5k / 80.2M | 31.30G / 84.9k / 23.4M | 18.63G / 79.1k / 58.3M |
| **Snell v6** | 22.04G / 63.4k / 56.5M | 15.61G / 60.1k / 87.7M | 15.34G / 57.1k / 78.0M | 21.43G / 61.1k / 23.7M | 14.36G / 57.3k / 58.1M |
| **Hysteria2** | 6.36G / 77.8k / 78.7M | 3.67G / 68.5k / 112.7M | 3.49G / 66.7k / 99.4M | 3.43G / 75.8k / 44.2M | 3.09G / 68.1k / 79.2M |
| **Trojan+TLS** | 29.85G / 86.5k / 58.9M | 17.87G / 78.5k / 115.2M | 16.80G / 74.1k / 99.5M | 17.63G / 85.9k / 27.1M | 12.87G / 78.8k / 59.8M |
| **VMess** | 18.77G / 78.6k / 55.2M | 16.02G / 74.5k / 104.5M | 15.40G / 72.0k / 94.2M | - | - |
| **AnyTLS** | 21.07G / 84.3k / 61.8M | 18.14G / 71.9k / 94.5M | 17.48G / 68.6k / 83.5M | - | - |
| **TUIC** | 5.10G / 77.1k / 77.9M | 3.52G / 68.4k / 108.2M | 3.50G / 65.5k / 100.5M | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +103.5% (honk better) | +56.2% (honk better) | -59.3% (honk better) |
| Direct (honk eBPF vs honk TUN) | +298.8% (honk better) | +59.3% (honk better) | -51.9% (honk better) |
| Direct (honk TProxy vs concord TProxy) | -1.3% (concord better) | +5.5% (honk better) | +59.3% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -46.4% (sing-box better) | +5.4% (honk better) | +11.6% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +4.0% (honk better) | +10.4% (honk better) | -54.7% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +69.7% (honk better) | +57.2% (honk better) | -58.9% (honk better) |
| Direct (honk TUN vs concord TUN system) | -40.3% (concord better) | -2.5% (concord better) | +101.6% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +113.6% (honk better) | +67.9% (honk better) | -46.3% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +54.4% (honk better) | +11.1% (honk better) | -46.9% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +55.1% (honk better) | +14.9% (honk better) | -41.8% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +41.9% (honk better) | +7.5% (honk better) | -42.1% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +44.8% (honk better) | +12.7% (honk better) | -36.8% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +71.8% (honk better) | +6.6% (honk better) | -37.7% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +74.8% (honk better) | +12.8% (honk better) | -30.6% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +51.9% (honk better) | +8.3% (honk better) | -39.4% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +51.1% (honk better) | +13.6% (honk better) | -33.0% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +41.2% (honk better) | +5.6% (honk better) | -35.6% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +43.7% (honk better) | +11.1% (honk better) | -27.7% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +73.4% (honk better) | +13.5% (honk better) | -30.2% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +82.1% (honk better) | +16.6% (honk better) | -20.8% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +108.7% (honk better) | +52.1% (honk better) | +70.8% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +138.1% (honk better) | +55.3% (honk better) | -3.0% (honk better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +50.7% (honk better) | -1.2% (concord better) | +114.6% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +103.3% (honk better) | +7.1% (honk better) | -7.8% (honk better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +37.5% (honk better) | -1.2% (concord better) | +132.9% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +84.7% (honk better) | +5.9% (honk better) | +4.6% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +6.7% (honk better) | -1.9% (concord better) | +146.4% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +63.4% (honk better) | +6.3% (honk better) | -4.4% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -3.7% (concord better) | -0.3% (concord better) | +129.6% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +61.8% (honk better) | +7.1% (honk better) | -7.8% (honk better) |
| Snell v6 (honk eBPF vs concord TProxy) | +2.9% (honk better) | +3.8% (honk better) | +138.4% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +53.5% (honk better) | +10.8% (honk better) | -2.8% (honk better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +85.4% (honk better) | +2.6% (honk better) | +77.9% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +106.1% (honk better) | +14.1% (honk better) | -0.7% (honk better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "Gbps" 0 --> 165
  bar [131.408, 32.95, 63.976, 62.163, 64.576, 61.508, 19.419, 62.971, 55.183, 27.352, 17.71, 17.634, 18.154, 13.457, 25.245, 17.789, 17.44, 18.366, 13.669, 30.447, 17.723, 17.423, 28.535, 18.636, 30.136, 19.839, 19.942, 31.305, 18.627, 22.042, 15.611, 15.341, 21.427, 14.361, 6.359, 3.667, 3.492, 3.43, 3.086, 29.853, 17.872, 16.8, 17.629, 12.873, 18.767, 16.016, 15.403, 21.071, 18.14, 17.481, 5.099, 3.524, 3.504]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "MiB" 0 --> 294
  bar [46.61, 96.9, 39.36, 43.46, 114.55, 86.84, 235.48, 27.29, 48.07, 57.79, 108.93, 99.37, 26.93, 62.69, 62.52, 107.94, 98.98, 26.84, 59.78, 55.51, 89.07, 79.93, 22.53, 58.09, 53.75, 88.73, 80.21, 23.41, 58.32, 56.45, 87.65, 78.05, 23.68, 58.07, 78.67, 112.69, 99.39, 44.21, 79.22, 58.91, 115.25, 99.52, 27.11, 59.83, 55.25, 104.48, 94.24, 61.81, 94.48, 83.46, 77.89, 108.24, 100.47]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "Req/sec" 0 --> 227332
  bar [189443.8, 118912.3, 124589.9, 131366.1, 121271.3, 112860.6, 75641.6, 124521.4, 121978.2, 86282.9, 77687.3, 75078.8, 87334.7, 80561.6, 83795.3, 77950.3, 74327.7, 84785.4, 79115.7, 84019.7, 78843.1, 74505.5, 85650.1, 79032.4, 84685.2, 78217.6, 74520.9, 84909.6, 79055.7, 63432.3, 60091.2, 57097.1, 61110.8, 57267.5, 77785.6, 68535.2, 66717.6, 75800.6, 68146.9, 86458.1, 78538.9, 74133.3, 85890.3, 78779.5, 78574.5, 74462.1, 71984.7, 84346.8, 71890.8, 68644.0, 77105.9, 68440.8, 65514.8]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7781 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1463 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1493, `ns_proxy.Tcp.RetransSegs` 4 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5139, `ns_proxy.Tcp.RetransSegs` 26516 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 509 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1761, `ns_proxy.Tcp.RetransSegs` 34811 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 763, `ns_proxy.Tcp.RetransSegs` 9678 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 946, `ns_proxy.Tcp.RetransSegs` 15455, `ns_upstream.TcpExt.PruneCalled` 8 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 360 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2055 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1007 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 867, `ns_proxy.Tcp.RetransSegs` 17814 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 720 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_proxy.Tcp.RetransSegs` 14 |
| `honk_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6839, `ns_proxy.Tcp.RetransSegs` 1936, `ns_upstream.Tcp.RetransSegs` 27 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 279 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6875, `ns_proxy.Tcp.RetransSegs` 1012, `ns_upstream.Tcp.RetransSegs` 5345 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 514 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3239, `ns_proxy.Tcp.RetransSegs` 1491, `ns_upstream.Tcp.RetransSegs` 4867, `ns_upstream.TcpExt.PruneCalled` 6 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3229, `ns_proxy.Tcp.RetransSegs` 177, `ns_upstream.Tcp.RetransSegs` 12 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2845, `ns_proxy.Tcp.RetransSegs` 51, `ns_upstream.Tcp.RetransSegs` 13 |
| `honk_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 19 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6793, `ns_proxy.Tcp.RetransSegs` 356, `ns_upstream.Tcp.RetransSegs` 72 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 289 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7180, `ns_proxy.Tcp.RetransSegs` 2000, `ns_upstream.Tcp.RetransSegs` 5637 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 157, `ns_upstream.TcpExt.PruneCalled` 5 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2380, `ns_proxy.Tcp.RetransSegs` 1268, `ns_upstream.Tcp.RetransSegs` 5639, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3494, `ns_proxy.Tcp.RetransSegs` 166, `ns_upstream.Tcp.RetransSegs` 16 |
| `concord_tun_system_vless_vision` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 96, `ns_upstream.Tcp.RetransSegs` 4 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3573, `ns_proxy.Tcp.RetransSegs` 75, `ns_upstream.Tcp.RetransSegs` 40 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6806, `ns_proxy.Tcp.RetransSegs` 1252, `ns_upstream.Tcp.RetransSegs` 14 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 190 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3329, `ns_proxy.Tcp.RetransSegs` 1695, `ns_upstream.Tcp.RetransSegs` 5712, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 288 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2118, `ns_proxy.Tcp.RetransSegs` 937, `ns_upstream.Tcp.RetransSegs` 5856, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 45 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4429, `ns_proxy.Tcp.RetransSegs` 586, `ns_upstream.Tcp.RetransSegs` 57 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 70 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6318, `ns_proxy.Tcp.RetransSegs` 64, `ns_upstream.Tcp.RetransSegs` 39 |
| `honk_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 2 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7506, `ns_proxy.Tcp.RetransSegs` 1253, `ns_upstream.Tcp.RetransSegs` 23 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 185, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6971, `ns_proxy.Tcp.RetransSegs` 1779, `ns_upstream.Tcp.RetransSegs` 4210, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 2 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3474, `ns_proxy.Tcp.RetransSegs` 1616, `ns_upstream.Tcp.RetransSegs` 3904 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 3 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5397, `ns_proxy.Tcp.RetransSegs` 1054, `ns_upstream.Tcp.RetransSegs` 35 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5461, `ns_proxy.Tcp.RetransSegs` 71, `ns_upstream.Tcp.RetransSegs` 31 |
| `honk_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 11 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6465, `ns_proxy.Tcp.RetransSegs` 1448, `ns_upstream.Tcp.RetransSegs` 19 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 4 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6058, `ns_proxy.Tcp.RetransSegs` 329, `ns_upstream.Tcp.RetransSegs` 41 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3407, `ns_proxy.Tcp.RetransSegs` 255, `ns_upstream.Tcp.RetransSegs` 39 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5737, `ns_proxy.Tcp.RetransSegs` 772, `ns_upstream.Tcp.RetransSegs` 30 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6366, `ns_proxy.Tcp.RetransSegs` 151, `ns_upstream.Tcp.RetransSegs` 58 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 375, `ns_upstream.Tcp.RetransSegs` 12 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5974 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 9 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 14 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 437, `ns_upstream.Tcp.RetransSegs` 10 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1438 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 150 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7078, `ns_proxy.Tcp.RetransSegs` 1188, `ns_upstream.Tcp.RetransSegs` 17 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 293 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6432, `ns_proxy.Tcp.RetransSegs` 1354, `ns_upstream.Tcp.RetransSegs` 5702 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 51, `ns_upstream.Tcp.RetransSegs` 489 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3447, `ns_proxy.Tcp.RetransSegs` 2073, `ns_upstream.Tcp.RetransSegs` 5136 |
| `concord_tproxy_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 17 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3616, `ns_proxy.Tcp.RetransSegs` 180, `ns_upstream.Tcp.RetransSegs` 67 |
| `concord_tun_system_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 574, `ns_upstream.Tcp.RetransSegs` 5 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2433, `ns_proxy.Tcp.RetransSegs` 69, `ns_upstream.Tcp.RetransSegs` 69 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1659 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4342, `ns_proxy.Tcp.RetransSegs` 515, `ns_upstream.Tcp.RetransSegs` 542, `ns_upstream.TcpExt.PruneCalled` 11 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 430 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6174, `ns_proxy.Tcp.RetransSegs` 1022, `ns_upstream.Tcp.RetransSegs` 6869, `ns_upstream.TcpExt.PruneCalled` 10 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 278 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3750, `ns_proxy.Tcp.RetransSegs` 1163, `ns_upstream.Tcp.RetransSegs` 5682 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5473, `ns_proxy.Tcp.RetransSegs` 925, `ns_upstream.Tcp.RetransSegs` 42 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 63, `ns_upstream.Tcp.RetransSegs` 9 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7441, `ns_proxy.Tcp.RetransSegs` 1809, `ns_upstream.Tcp.RetransSegs` 480 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2719, `ns_proxy.Tcp.RetransSegs` 1384, `ns_upstream.Tcp.RetransSegs` 215 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 604, `ns_upstream.Tcp.RetransSegs` 356 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5211, `ns_upstream.Tcp.RetransSegs` 1 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 18 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 26 |

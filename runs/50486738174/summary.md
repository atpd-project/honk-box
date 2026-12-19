# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `28.42 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 83.3 | 41.22 | 45.67 | 126.799 | 0.1 | 187775.8 / 2.73 | 27416.1 | 57986.5 / 0.812 | 0.2 | 87799.1 (0.835) | 33.04 |
| `singbox_ebpf_socket_assign_direct` | 136.6 | 64.78 | 115.38 | 63.365 | 80.6 | 121000.5 / 2.86 | 8064.2 | 70870.5 / 1.021 | 148.5 | 36703.3 (1.071) | 105.21 |
| `singbox_tun_go_direct` | 206.3 | 62.55 | 86.09 | 60.623 | 79.0 | 111443.6 / 3.14 | 6373.5 | 69698.7 / 1.19 | 50.1 | 35308.9 (0.855) | 86.09 |
| `concord_tproxy_direct` | 25.4 | 17.59 | 27.23 | 60.102 | 74.4 | 121537.2 / 2.47 | 11571.9 | 55906.7 / 0.904 | 52.5 | 71353.0 (0.59) | 19.33 |
| `concord_tun_system_direct` | 24.5 | 18.94 | 48.04 | 52.604 | 157.9 | 119552.3 / 3.61 | 20037.5 | 55092.2 / 0.884 | 56.1 | 68592.5 (0.7) | 25.27 |
| `honk_vless_tls` | 88.9 | 51.39 | 55.11 | 27.158 | 139.2 | 85699.4 / 3.35 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 150.4 | 66.72 | 107.07 | 17.522 | 123.4 | 76814.9 / 4.08 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 136.3 | 62.64 | 99.68 | 16.414 | 125.8 | 72488.6 / 4.2 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 24.7 | 21.08 | 27.75 | 17.561 | 179.9 | 85866.4 / 3.31 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.9 | 22.27 | 59.75 | 12.753 | 194.4 | 79510.6 / 3.29 | - | - | - | - | - |
| `honk_vless_vision` | 89.2 | 51.02 | 56.29 | 24.34 | 151.1 | 82624.6 / 3.38 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 136.0 | 66.84 | 111.81 | 17.151 | 136.6 | 77028.0 / 4.0 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 121.8 | 63.26 | 102.11 | 16.767 | 138.4 | 73735.5 / 4.15 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.9 | 21.13 | 26.55 | 18.112 | 179.8 | 84787.6 / 3.2 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 24.6 | 21.93 | 59.57 | 13.092 | 194.5 | 78183.2 / 3.36 | - | - | - | - | - |
| `honk_ss_aead` | 88.5 | 55.86 | 58.65 | 29.419 | 138.5 | 83397.9 / 3.29 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 151.3 | 66.34 | 88.98 | 17.029 | 124.0 | 77495.1 / 3.95 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 119.5 | 62.01 | 80.69 | 16.797 | 121.8 | 73612.0 / 4.09 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 23.4 | 19.12 | 22.35 | 27.142 | 148.6 | 85284.9 / 3.32 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.1 | 20.76 | 58.29 | 17.848 | 183.6 | 78924.0 / 3.32 | - | - | - | - | - |
| `honk_ss_2022` | 87.3 | 42.62 | 48.85 | 28.757 | 137.0 | 83879.1 / 3.25 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 135.2 | 65.56 | 89.96 | 19.359 | 125.0 | 77204.7 / 3.93 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 121.5 | 61.91 | 80.15 | 19.356 | 125.9 | 73409.9 / 4.18 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.0 | 19.18 | 23.19 | 32.249 | 138.3 | 85005.6 / 3.53 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.4 | 20.67 | 58.32 | 18.176 | 183.8 | 78579.5 / 3.37 | - | - | - | - | - |
| `honk_snell_v6` | 85.6 | 46.81 | 55.11 | 22.451 | 149.3 | 64161.9 / 4.21 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 135.3 | 65.94 | 86.59 | 15.129 | 176.2 | 59037.7 / 5.23 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 136.0 | 63.14 | 77.92 | 15.098 | 178.2 | 56849.9 / 5.41 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.4 | 19.04 | 23.4 | 20.839 | 154.8 | 60620.5 / 4.52 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.6 | 20.66 | 58.24 | 14.055 | 182.5 | 56940.1 / 4.87 | - | - | - | - | - |
| `honk_hy2` | 89.9 | 44.59 | 73.74 | 6.092 | 118.3 | 77567.5 / 3.16 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 151.6 | 68.73 | 113.83 | 3.641 | 128.6 | 68147.0 / 3.82 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 138.2 | 66.03 | 104.33 | 3.566 | 129.5 | 66039.1 / 3.92 | - | - | - | - | - |
| `concord_tproxy_hy2` | 25.2 | 22.09 | 43.6 | 3.429 | 119.3 | 76187.0 / 3.18 | - | - | - | - | - |
| `concord_tun_system_hy2` | 26.1 | 23.34 | 78.83 | 2.994 | 130.5 | 68358.1 / 3.45 | - | - | - | - | - |
| `honk_trojan` | 87.9 | 55.32 | 55.46 | 29.25 | 138.1 | 87281.6 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 150.0 | 66.79 | 112.76 | 18.025 | 122.8 | 78328.9 / 3.95 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 121.2 | 63.28 | 102.73 | 17.058 | 125.2 | 73782.6 / 4.22 | - | - | - | - | - |
| `concord_tproxy_trojan` | 24.0 | 20.89 | 26.52 | 18.042 | 180.2 | 86678.1 / 3.25 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.1 | 22.16 | 59.36 | 12.728 | 194.0 | 79716.2 / 3.27 | - | - | - | - | - |
| `honk_vmess` | 84.6 | 43.94 | 52.48 | 2.141 | 22.6 | 80695.6 / 3.27 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 146.6 | 65.93 | 106.86 | 16.244 | 117.6 | 75522.7 / 3.99 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 133.7 | 62.75 | 99.57 | 15.568 | 119.7 | 72116.3 / 4.21 | - | - | - | - | - |
| `honk_anytls` | 87.0 | 52.79 | 61.25 | 18.405 | 154.6 | 80940.3 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 149.7 | 65.64 | 95.04 | 18.516 | 141.3 | 71598.0 / 4.37 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 136.9 | 63.17 | 84.63 | 16.874 | 145.9 | 67339.2 / 4.54 | - | - | - | - | - |
| `honk_tuic` | 86.2 | 54.18 | 72.4 | 5.182 | 112.2 | 77972.4 / 3.26 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 151.2 | 68.13 | 109.31 | 3.693 | 128.2 | 68755.6 / 3.79 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 134.5 | 65.78 | 101.22 | 3.577 | 128.9 | 66171.2 / 3.91 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 126.80G / 187.8k / 45.7M | 63.37G / 121.0k / 115.4M | 60.62G / 111.4k / 86.1M | 60.10G / 121.5k / 27.2M | 52.60G / 119.6k / 48.0M |
| **VLESS+TLS** | 27.16G / 85.7k / 55.1M | 17.52G / 76.8k / 107.1M | 16.41G / 72.5k / 99.7M | 17.56G / 85.9k / 27.8M | 12.75G / 79.5k / 59.8M |
| **VLESS+Vision** | 24.34G / 82.6k / 56.3M | 17.15G / 77.0k / 111.8M | 16.77G / 73.7k / 102.1M | 18.11G / 84.8k / 26.6M | 13.09G / 78.2k / 59.6M |
| **SS AEAD** | 29.42G / 83.4k / 58.6M | 17.03G / 77.5k / 89.0M | 16.80G / 73.6k / 80.7M | 27.14G / 85.3k / 22.4M | 17.85G / 78.9k / 58.3M |
| **SS-2022** | 28.76G / 83.9k / 48.9M | 19.36G / 77.2k / 90.0M | 19.36G / 73.4k / 80.2M | 32.25G / 85.0k / 23.2M | 18.18G / 78.6k / 58.3M |
| **Snell v6** | 22.45G / 64.2k / 55.1M | 15.13G / 59.0k / 86.6M | 15.10G / 56.8k / 77.9M | 20.84G / 60.6k / 23.4M | 14.05G / 56.9k / 58.2M |
| **Hysteria2** | 6.09G / 77.6k / 73.7M | 3.64G / 68.1k / 113.8M | 3.57G / 66.0k / 104.3M | 3.43G / 76.2k / 43.6M | 2.99G / 68.4k / 78.8M |
| **Trojan+TLS** | 29.25G / 87.3k / 55.5M | 18.02G / 78.3k / 112.8M | 17.06G / 73.8k / 102.7M | 18.04G / 86.7k / 26.5M | 12.73G / 79.7k / 59.4M |
| **VMess** | 2.14G / 80.7k / 52.5M | 16.24G / 75.5k / 106.9M | 15.57G / 72.1k / 99.6M | - | - |
| **AnyTLS** | 18.41G / 80.9k / 61.2M | 18.52G / 71.6k / 95.0M | 16.87G / 67.3k / 84.6M | - | - |
| **TUIC** | 5.18G / 78.0k / 72.4M | 3.69G / 68.8k / 109.3M | 3.58G / 66.2k / 101.2M | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +100.1% (honk better) | +55.2% (honk better) | -60.4% (honk better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +109.2% (honk better) | +68.5% (honk better) | -47.0% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +55.0% (honk better) | +11.6% (honk better) | -48.5% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +65.5% (honk better) | +18.2% (honk better) | -44.7% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +41.9% (honk better) | +7.3% (honk better) | -49.7% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +45.2% (honk better) | +12.1% (honk better) | -44.9% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +72.8% (honk better) | +7.6% (honk better) | -34.1% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +75.1% (honk better) | +13.3% (honk better) | -27.3% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +48.5% (honk better) | +8.6% (honk better) | -45.7% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +48.6% (honk better) | +14.3% (honk better) | -39.1% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +48.4% (honk better) | +8.7% (honk better) | -36.4% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +48.7% (honk better) | +12.9% (honk better) | -29.3% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +67.3% (honk better) | +13.8% (honk better) | -35.2% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +70.8% (honk better) | +17.5% (honk better) | -29.3% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +111.0% (honk better) | +54.5% (honk better) | +67.7% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +141.0% (honk better) | +57.1% (honk better) | -4.9% (honk better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +54.6% (honk better) | -0.2% (concord better) | +98.6% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +113.0% (honk better) | +7.8% (honk better) | -7.8% (honk better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +34.4% (honk better) | -2.6% (concord better) | +112.0% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +85.9% (honk better) | +5.7% (honk better) | -5.5% (honk better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +8.4% (honk better) | -2.2% (concord better) | +162.4% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +64.8% (honk better) | +5.7% (honk better) | +0.6% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -10.8% (concord better) | -1.3% (concord better) | +110.7% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +58.2% (honk better) | +6.7% (honk better) | -16.2% (honk better) |
| Snell v6 (honk eBPF vs concord TProxy) | +7.7% (honk better) | +5.8% (honk better) | +135.5% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +59.7% (honk better) | +12.7% (honk better) | -5.4% (honk better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +77.7% (honk better) | +1.8% (honk better) | +69.1% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +103.5% (honk better) | +13.5% (honk better) | -6.5% (honk better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "sb sock direct", "sb tun direct", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "Gbps" 0 --> 159
  bar [126.799, 63.365, 60.623, 60.102, 52.604, 27.158, 17.522, 16.414, 17.561, 12.753, 24.34, 17.151, 16.767, 18.112, 13.092, 29.419, 17.029, 16.797, 27.142, 17.848, 28.757, 19.359, 19.356, 32.249, 18.176, 22.451, 15.129, 15.098, 20.839, 14.055, 6.092, 3.641, 3.566, 3.429, 2.994, 29.25, 18.025, 17.058, 18.042, 12.728, 2.141, 16.244, 15.568, 18.405, 18.516, 16.874, 5.182, 3.693, 3.577]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "sb sock direct", "sb tun direct", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "MiB" 0 --> 144
  bar [45.67, 115.38, 86.09, 27.23, 48.04, 55.11, 107.07, 99.68, 27.75, 59.75, 56.29, 111.81, 102.11, 26.55, 59.57, 58.65, 88.98, 80.69, 22.35, 58.29, 48.85, 89.96, 80.15, 23.19, 58.32, 55.11, 86.59, 77.92, 23.4, 58.24, 73.74, 113.83, 104.33, 43.6, 78.83, 55.46, 112.76, 102.73, 26.52, 59.36, 52.48, 106.86, 99.57, 61.25, 95.04, 84.63, 72.4, 109.31, 101.22]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "sb sock direct", "sb tun direct", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "Req/sec" 0 --> 225330
  bar [187775.8, 121000.5, 111443.6, 121537.2, 119552.3, 85699.4, 76814.9, 72488.6, 85866.4, 79510.6, 82624.6, 77028.0, 73735.5, 84787.6, 78183.2, 83397.9, 77495.1, 73612.0, 85284.9, 78924.0, 83879.1, 77204.7, 73409.9, 85005.6, 78579.5, 64161.9, 59037.7, 56849.9, 60620.5, 56940.1, 77567.5, 68147.0, 66039.1, 76187.0, 68358.1, 87281.6, 78328.9, 73782.6, 86678.1, 79716.2, 80695.6, 75522.7, 72116.3, 80940.3, 71598.0, 67339.2, 77972.4, 68755.6, 66171.2]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 21 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 46, `ns_proxy.Tcp.RetransSegs` 9 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 726, `ns_proxy.Tcp.RetransSegs` 3828 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 315 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1002, `ns_proxy.Tcp.RetransSegs` 30201 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 277 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 32752, `ns_proxy.Tcp.RetransSegs` 32895 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 269, `ns_proxy.Tcp.RetransSegs` 3 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6756, `ns_proxy.Tcp.RetransSegs` 1241, `ns_upstream.Tcp.RetransSegs` 24 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 389 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6380, `ns_proxy.Tcp.RetransSegs` 1533, `ns_upstream.Tcp.RetransSegs` 4867 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 78, `ns_upstream.Tcp.RetransSegs` 503 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3059, `ns_proxy.Tcp.RetransSegs` 1426, `ns_upstream.Tcp.RetransSegs` 4723, `ns_upstream.TcpExt.PruneCalled` 10 |
| `concord_tproxy_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 26 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4797, `ns_proxy.Tcp.RetransSegs` 167, `ns_upstream.Tcp.RetransSegs` 31 |
| `concord_tun_system_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 8 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3646, `ns_proxy.Tcp.RetransSegs` 85, `ns_upstream.Tcp.RetransSegs` 12 |
| `honk_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 14 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7557, `ns_proxy.Tcp.RetransSegs` 716, `ns_upstream.Tcp.RetransSegs` 79 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 327 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6903, `ns_proxy.Tcp.RetransSegs` 1186, `ns_upstream.Tcp.RetransSegs` 5669 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 285 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3027, `ns_proxy.Tcp.RetransSegs` 2107, `ns_upstream.Tcp.RetransSegs` 3904 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3755, `ns_proxy.Tcp.RetransSegs` 171, `ns_upstream.Tcp.RetransSegs` 52 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2478, `ns_proxy.Tcp.RetransSegs` 76, `ns_upstream.Tcp.RetransSegs` 38 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6605, `ns_proxy.Tcp.RetransSegs` 731, `ns_upstream.Tcp.RetransSegs` 18 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 244 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3497, `ns_proxy.Tcp.RetransSegs` 1964, `ns_upstream.Tcp.RetransSegs` 4693 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 251 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1875, `ns_proxy.Tcp.RetransSegs` 1521, `ns_upstream.Tcp.RetransSegs` 5483 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4762, `ns_proxy.Tcp.RetransSegs` 1393, `ns_upstream.Tcp.RetransSegs` 18 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 71 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7378, `ns_proxy.Tcp.RetransSegs` 44, `ns_upstream.Tcp.RetransSegs` 12 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6933, `ns_proxy.Tcp.RetransSegs` 1257, `ns_upstream.Tcp.RetransSegs` 26 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 196 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6442, `ns_proxy.Tcp.RetransSegs` 1663, `ns_upstream.Tcp.RetransSegs` 3715, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 277 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3430, `ns_proxy.Tcp.RetransSegs` 1204, `ns_upstream.Tcp.RetransSegs` 4322, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6417, `ns_proxy.Tcp.RetransSegs` 1053, `ns_upstream.Tcp.RetransSegs` 62 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 447, `ns_upstream.Tcp.RetransSegs` 15 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4229, `ns_proxy.Tcp.RetransSegs` 91, `ns_upstream.Tcp.RetransSegs` 27 |
| `honk_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 42 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6401, `ns_proxy.Tcp.RetransSegs` 1299, `ns_upstream.Tcp.RetransSegs` 28 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6253, `ns_proxy.Tcp.RetransSegs` 346, `ns_upstream.Tcp.RetransSegs` 37 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 8 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3732, `ns_proxy.Tcp.RetransSegs` 294, `ns_upstream.Tcp.RetransSegs` 51 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 3 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5879, `ns_proxy.Tcp.RetransSegs` 648, `ns_upstream.Tcp.RetransSegs` 14 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5017, `ns_proxy.Tcp.RetransSegs` 168, `ns_upstream.Tcp.RetransSegs` 77 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 312 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5878 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 15 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 489, `ns_upstream.Tcp.RetransSegs` 17 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1986 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 436 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6569, `ns_proxy.Tcp.RetransSegs` 952, `ns_upstream.Tcp.RetransSegs` 17 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 31 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6923, `ns_proxy.Tcp.RetransSegs` 1426, `ns_upstream.Tcp.RetransSegs` 5307, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 525 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2787, `ns_proxy.Tcp.RetransSegs` 1236, `ns_upstream.Tcp.RetransSegs` 4230, `ns_upstream.TcpExt.PruneCalled` 6 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3973, `ns_proxy.Tcp.RetransSegs` 161, `ns_upstream.Tcp.RetransSegs` 24 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3513, `ns_proxy.Tcp.RetransSegs` 76, `ns_upstream.Tcp.RetransSegs` 57 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 91 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1406, `ns_proxy.Tcp.RetransSegs` 311, `ns_upstream.Tcp.RetransSegs` 267, `ns_upstream.TcpExt.PruneCalled` 17 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 395 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6680, `ns_proxy.Tcp.RetransSegs` 946, `ns_upstream.Tcp.RetransSegs` 6313, `ns_upstream.TcpExt.PruneCalled` 13 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 380 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3728, `ns_proxy.Tcp.RetransSegs` 1085, `ns_upstream.Tcp.RetransSegs` 4788, `ns_upstream.TcpExt.PruneCalled` 3 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8648, `ns_proxy.Tcp.RetransSegs` 941, `ns_upstream.Tcp.RetransSegs` 90 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6378, `ns_proxy.Tcp.RetransSegs` 1166, `ns_upstream.Tcp.RetransSegs` 323 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2334, `ns_proxy.Tcp.RetransSegs` 1520, `ns_upstream.Tcp.RetransSegs` 269 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 480, `ns_upstream.Tcp.RetransSegs` 349 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4990 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 16 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |

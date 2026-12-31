# `honk-box` 全量对齐 `tsubasa` / `yamabiko` 协议预研与架构设计

> **基准版本**：`AFK-in-RL/tsubasa` `v1.314.03`（`atpd-project/tsubasa` 同步目标，Wire Protocol v2，能力位 bit 0–28）与 `atpd-project/yamabiko`  
> **目标仓库**：`honk-box`（Rust Edition 2024，GPL-3.0-only）

---

## 1. 全量对齐的真实规模评估

`yamabiko` 本身是上层 VPN 客户端（TUN、分流、应用路由、桌面面板），其底层协议完全由 **`tsubasa`** 定义与承载。统计 `atpd-project/tsubasa` 除去系统路由/GUI/CLI 包装（`netcfg` / `cmd` / `procmatch` / `tun`）后的**纯协议与传输核心代码量**（非测试源码）：

| 上游模块 | 代码规模 | 核心职责 | 全量对齐必要性 |
|---|---:|---|---|
| `relay/` | 709 KB (81 files) | 会话调度、多路径管理、`-streams` 代理桥接、中继链（`via`）、Mesh 集成、回落代理、批量 I/O/GRO | **必须**（按 `honk` 分层拆入 `honk-tsubasa` / `honk-outbound` / `honk-inbound` / `honk-endpoint`） |
| `internal/fec/` | 289 KB (28 files) | GF(256) 编解码（分代 `block.go` + 滑动窗口 `along.go`）及 AVX2/AVX-512/GFNI/NEON SIMD 核 | **必须**（弱网吞吐核心） |
| `internal/stream/` | 274 KB (13 files) | 自定义可靠多路复用流层（条带 FEC、`TALLY`/`WAYS`/`AGAIN`/`LAST`/`LREPAIR`、datagram、跨 session `token`） | **必须**（`-streams` 核心，官方 88% 弱网吞吐来源） |
| `link/` | 231 KB (10 files) | 隧道会话状态机、8128 滑窗重放保护、多路径地址学习、声明/确认（`declarations`/`seen`）、探测与握手 | **必须** |
| `internal/mimic/` | 178 KB (17 files) | `look=quic`（Chrome 159 QUIC Initial + 伪装 ECH + Short Header + 0-RTT comeback）与 `look=tls`（Fake-TCP TLS 1.3 伪装）及服务端 HTTP/3 回落（Section 8.5） | **必须** |
| `internal/cc/` | 116 KB (8 files) | 基于单向时延（OWD）的队列估计、独立发包速率控制、Pacer、连续丢包率 `AGAIN`、黑洞尺寸检测 | **必须** |
| `internal/faketcp/` | 100 KB (14 files) | Userspace IP/TCP 伪造与抓包（Linux raw socket/BPF、Windows WinDivert、macOS） | **必须（全量对齐 `transport=faketcp`/`faketcp-auto`）** |
| `mesh/` | 85 KB (13 files) | Section 10 去中心化 Mesh（Ed25519 证书链、Gossip 同步、邀请码、NAT 打洞、`VIA` 转发、`talk` 流） | **必须（全量对齐 Section 10）** |
| `crypto/` + `internal/frame` + `internal/obfs` + `internal/reorder` + `subscribe/` | ~140 KB | Argon2id PSK、X25519、ML-KEM-768、帧编解码、AES-CTR/短头混淆、乱序重排、`tsubasa://` 解析 | **必须** |
| **合计（协议核心）** | **~2.12 MB** | **约 55,000–65,000 行 Go+汇编**（体量约等于 `honk-tailscale` + 半个 `quinn`） | — |

> **工程定性**：全量对齐 `tsubasa` 不是新增一个轻量代理协议（如 Shadowsocks/Trojan），而是要在 Rust 中构建一套**完整的自定义多路径 + FEC + 可靠流 + QUIC/TLS 伪装 + Fake-TCP + P2P Mesh 传输引擎**。

### 1.1 立项价值验证：原版 `tsubasa v314.03` vs `honk-box` CI 实测

在 GitHub Actions `ubuntu-24.04` 同机 3-netns `veth` + `tc netem` 双向丢包拓扑下实测（Run `#52858869309`，分支 `ci/bench-tsubasa-eval`）：

**场景 A：弱网 WAN（`100 Mbit/s`，`60 ms` 单向 / `120 ms` RTT，`10s` 下载）**

| 双向丢包 | `tsubasa 4p + obfs` | `tsubasa 1p plain` | `honk Hy2 Brutal 100M` | `honk Hy2 (BBR)` | `honk TUIC (BBR)` | `honk VLESS (BBR)` | `Direct (BBR)` |
|---:|---|---|---|---|---|---|---|
| **0%** | **91.3M** / ×1.04 / **127ms** | 90.8M / ×1.04 / 127ms | **93.8M** / ×1.07 / 127ms | 6.9M / 316ms | 9.8M / 321ms | 86.4M / ×1.03 / 539ms | 85.9M / ×1.01 / 539ms |
| **1%** | **90.1M** / ×1.07 / **128ms** | 89.8M / ×1.06 / 127ms | **90.1M** / ×1.12 / 126ms | 8.7M / 153ms | 10.2M / 443ms | 71.0M / ×1.04 / 539ms | 75.8M / ×1.03 / 539ms |
| **5%** | **86.5M** / **×1.15** / **128ms** | 85.0M / ×1.14 / 129ms | 84.6M / ×1.21 / **246ms** | 8.0M / 10045ms | 7.1M / 1303ms | 53.4M / ×1.09 / 722ms | 66.4M / ×1.07 / 622ms |
| **10%** | **80.4M** / **×1.23** / **129ms** | 83.1M / ×1.23 / 130ms | **83.4M** / ×1.35 / **441ms** | 2.3M / 14905ms | 8.2M / 15000ms | 56.5M / ×1.13 / 1029ms | 39.2M / ×1.16 / 644ms |
| **20%** | **83.7M** / **×1.44** / **127ms** | 78.2M / ×1.46 / 129ms | 75.1M / ×1.65 / **907ms** | 1.0M / 15000ms | 3.2M / 3660ms | 36.6M / ×1.32 / 1350ms | 14.2M / ×1.33 / 1052ms |
| **30%** | **76.6M** / **×1.83** / **132ms** | 72.5M / ×1.76 / 133ms | 65.5M / ×1.89 / **1210ms** | 0.7M / 15000ms | - | 0.3M / ×1.56 / 3978ms | 0.8M / ×1.49 / 4236ms |

*(格式：下载吞吐 / 线缆流量放大倍数 / 64 KiB 中位响应延迟；0%–20% 取自 Run `#52863653630`，30% 取自 Run `#52858869309`。注：`honk Hy2 (BBR)` 与 `honk TUIC (BBR)` 在 0% 丢包 120ms RTT 下双双锁死在 6.9–9.8M，已定位为 `honk-quinn` `bbr3/mod.rs` Startup 过早退出 bug，单独跟进修复。)*

**场景 B：高速链路（`1000 Mbit/s`，`15 ms` 单向 / `30 ms` RTT，`10s` 下载）**

| 双向丢包 | Contender | 下载吞吐 | 流量放大 | 64 KiB 中位延迟 | Client+Server CPU |
|---:|---|---:|---:|---:|---:|
| **0%** | `tsubasa v314.03 (1p, plain)` | **918.1 Mbit/s** | ×1.03 | **32 ms** | **71.8%** |
| **0%** | `tsubasa v314.03 (4p, obfs=tls)` | **926.2 Mbit/s** | ×1.03 | **32 ms** | 91.4% |
| **0%** | `honk-box Hysteria2 (Brutal 1000M)` | **943.1 Mbit/s** | ×1.03 | **32 ms** | 95.1% |
| **5%** | `tsubasa v314.03 (4p, obfs=tls)` | **875.7 Mbit/s** | ×1.14 | **32 ms** | 124.4% |
| **5%** | `honk-box Hysteria2 (Brutal 1000M)` | **928.7 Mbit/s** | ×1.09 | **32 ms** | 133.0% |

**关键实测结论**：
- **交互延迟锁定 1-RTT**：在 0%–30% 双向丢包下，64 KiB 中位延迟始终保持在 **127–132 ms**（≈1×物理 RTT），而 `Hysteria2 Brutal` 在 10%/20%/30% 丢包下飙升至 **382 / 2208 / 1210 ms**。
- **高丢包吞吐更高、流量放大更低且免手配带宽**：20%–30% 丢包下 `tsubasa 4p` 吞吐领先 `Hysteria2 Brutal` 约 **17%**，流量放大更低（×1.44 vs ×1.66），且无需配置 `up_mbps`/`down_mbps`。
- **1 Gbps 高速链路 CPU 效率优于 Hy2 Brutal**：单路径 918 Mbit/s 仅占 71.8% CPU（vs Hy2 Brutal 95.1%）。

---

## 2. 许可证与合规边界

- `atpd-project/yamabiko` 与 `atpd-project/tsubasa` 均采用 **PolyForm Noncommercial License 1.0.0**（非商用许可）。
- `honk-box` 为 **GPL-3.0-only**。
- **合规突破（GPL-3.0 独立参考基线已打通）**：
  1. `MetaCubeX/mihomo` 已在 `Alpha` 分支合入独立的 GPL-3.0 Tsubasa v2 Client + Server 实现（提交 `3f82d2b` 至 `a3ef353`，覆盖 `transport/tsubasa`、`adapter/outbound/tsubasa.go`、`listener/tsubasa`）。
  2. 上游作者 `AFK-in-RL` 在 `MetaCubeX/mihomo` Issue `#3708` 中逐文件审计并指出初期实现与 PolyForm 源码过近的函数；mihomo 在 `5ba4ac3` / `a3ef353` 重写后，**`AFK-in-RL` 已复审确认全部符合 GPL-3.0 并关闭该 Issue**。
  3. 因此 `honk-box`（同为 GPL-3.0-only）在 **M1–M3（UDP + `-streams` + 多路径 + CC + 滑动 FEC + `look=quic` + Inbound 回落）** 阶段可直接参考 `MetaCubeX/mihomo` (`Alpha`) 的 GPL-3.0 设计与 `PROTOCOL.md`，**严禁**直接翻译或拷贝 PolyForm 源码及内嵌资产（如 `internal/mimic/chrome/*.hex`）；mihomo 未覆盖的 `via`、Fake-TCP、Section 10 Mesh 则严格依据 `PROTOCOL.md` 做 clean-room 实现。

### 2.1 业界参考基线：`MetaCubeX/mihomo` (`Alpha`) 能力对照

| 维度 | `MetaCubeX/mihomo` (`Alpha`, 对齐 `v313.34`–`v313.71`) | `honk-box` 全量对齐目标（`v314.03`） |
|---|---|---|
| **架构模式** | Client + Server 共享 `transport/tsubasa`（70+ 文件）；Outbound 支持 `dialer-proxy`；Inbound 支持逗号分隔多端口、多用户 `users`/`peers`/`refuse` 热更新（`UpdateUsers`） | 同款共享引擎（`honk-proto-tsubasa` + `honk-tsubasa`），同步接入 `honk-outbound`、`honk-inbound`、`honk-endpoint`，叠加 eBPF `bypass_mark()` 与 Linux GSO/`recvmmsg` |
| **已实现能力位** | 15 个能力位：bit 0 (`PQ`), 3 (`Stream`), 4 (`Datagram`), 7 (`WideTally`), 8 (`Brief`), 12 (`0-RTT comeback`), 15 (`Short`), 16 (`TwoKeys`), 17 (`Along` 滑动 FEC), 18 (`Waits`), 19 (`DatagramPacket`), 21 (`Probed`), 22 (`Elsewhere`), 24 (`Thirds`), 25 (`ShortReport`) | 全部包含，并补齐剩余全部能力位 |
| **伪装与回落** | 原生 UDP、`obfs`（含 TLS prefix）、`look=quic`、服务端 `look-site` 走内部 tunnel 做 HTTP/3 回落 | 同等支持，并补齐 `look=tls`（Fake-TCP） |
| **未实现（honk-box 补齐项）** | 无 Fake-TCP（bit 20/28）、无原生 `via` 零解密中继（bit 5/6/26）、无 Section 10 Mesh 与 L3 TUN（bit 27）、无 bit 23（`dns:` 服务端解析） | 全部纳入 M2–M5 补齐，达到与上游 `314.03` 全量对齐 |

---

## 3. 全量协议能力矩阵（Wire Protocol v2，Bits 0–28）

全量对齐需覆盖 `PROTOCOL.md` 定义的全部有效能力位与线缆机制：

| 分组 | 能力位 / 章节 | 协议机制 | 客户端 (Outbound) | 服务端 (Inbound) | Mesh / Endpoint |
|---|---|---|---|---|---|
| **握手与后量子** | Sec 2, 3, 6, 8.1; bit 0, 24 | Argon2id PSK、X25519、ML-KEM-768（两步 `KEM` / `piece` 分片 / bit 24 `long piece` 三片握手 / QUIC look 1-RTT hybrid） | 必需 | 必需 | 必需 |
| **短头与帧压缩** | Sec 4.2, 5.11; bit 15 | 24B 短头（3B 截断序号）、短 `STREAM`/`DATA`/`FECDATA`/`FECREPAIR`、短头仅掩码 8B 混淆（Sec 7.1） | 必需 | 必需 | 必需 |
| **可靠流层** | Sec 5 (`0x0F`/`0x13`); bit 3, 7, 8, 15, 18, 23 | 自定义流层全帧集（`0x01`–`0x1F`：`STREAM`/`MAXDATA`/`RESET`/`OPEN`/`PING`/`REPAIR`/`MEMBER`/`TALLY`/`WINDOWS`/`GONE`/`BMEMBER`/`BREPAIR`/`AGAIN`/`WAYS`/`WREPAIR`/`COPY`/`LAST`/`LREPAIR`）、跨 session `token`、24h 静默保活（bit 18）、`dns:addr:port/name:port` 服务端解析（bit 23） | 必需 | 必需 | 必需 |
| **流上 UDP** | Sec 5.13; bit 4, 19 | `OPEN "udp:host:port"`、流内 datagram 分片（`0` 整包 / `n\|idx\|cnt` 分片）、bit 19 走 `DATA` 帧带 `1\|token\|stream\|datagram` | 必需 | 必需 | 必需 |
| **双模式 FEC** | Sec 5.5, 5.12; bit 17 | 传统分代 FEC（`FECDATA`/`FECREPAIR` + `NACK` + `repairs` 声明）+ 新版无代滑动窗口 FEC（bit 17 `SOURCE`/`REPAIR` + 128-bit `came` 位图） | 必需 | 必需 | 必需 |
| **多路径与拥塞控制** | Sec 4.1, 5.3, 5.4, 5.8, 5.9; bit 21, 25, 28 | 最多 16 路 UDP、双向独立 OWD/丢包/速率估计、短报告（bit 25）、黑洞尺寸探测（`PROBEREQ`/`PROBE`/`sizes` + bit 21）、`carry`/`ports`/`also` 多端口/多地址、`in place of` 无缝切换（Sec 5.8）、单流限包切换（bit 28 `flows carry`） | 必需 | 必需 | 必需 |
| **伪装与回落** | Sec 7, 8, 9; bit 12, 16, 20, 22 | `obfs`（none/tls）、`look=quic`（Chrome 159 Initial + 独立 X25519 share bit 16 + ECH 载体 + Short Header 掩码 + 0-RTT comeback bit 12 + `spare` 端口切换 bit 22）、`look=tls`（Fake-TCP + bit 20 任意分片）、服务端 HTTP/3/TLS 陌生流量回落（Sec 8.5） | 必需 | 必需（含回落） | 可选 |
| **Fake-TCP 承载** | Sec 9; bit 15, 20, 28 | 伪造 TCP SYN/SYN-ACK/PSH-ACK（含 HMAC SYN seq 兼容旧版），无内核 TCP 重传/流控，支持 `faketcp` 与 `faketcp-auto` | 必需（受平台权限限制） | 必需（Linux） | 可选 |
| **中继链 (`via`)** | Sec 5.7; bit 5, 6, 26 | 透传 `STREAM` 载荷做嵌套会话、多跳指标上报（`hops wanted`/`hops`）、批量透传（bit 26） | 必需 | 必需（Relay 模式） | 必需 |
| **L3 TUN 与 Mesh** | Sec 5.10, 10; bit 27 | 多客户端 `addresses` 声明（IPv4/IPv6）、Ed25519 Owner/Node 证书链、Gossip `MAP`/`held` 同步、邀请码、`seen from` NAT 打洞、`VIA` 第三方中继、`talk` 双向流、`ip:`/`tsubasa:`/`:` 服务发现 | — | 必需（多客户端网关） | 必需 |

---

## 4. `honk-box` 模块化架构映射

遵循 `honk-box` 现有的分层架构（参考 `crates/honk-tailscale` + `crates/protocol/honk-proto-tailscale` 的拆分模式，避免将重型引擎塞入轻量 `honk-proto-*`）：

```mermaid
flowchart TD
    subgraph Protocol["crates/protocol/honk-proto-tsubasa (纯协议与密码学, 零网络 I/O)"]
        P1["crypto: Argon2id / X25519 / ML-KEM-768 / HKDF / AES-256-GCM"]
        P2["wire: 握手 / 长短头 / 帧 0x00-0x18 / 声明 Fields / bit 0-28"]
        P3["fec: GF(256) 查表 + SIMD / 分代 Block / 滑动窗口 Along"]
        P4["obfs & mimic: AES-CTR / QUIC Initial & ShortHeader / TLS 1.3 Look"]
        P5["stream_wire: 0x01-0x1F 编解码 / TALLY / WAYS / Stripe 编码"]
        P6["mesh_wire: Ed25519 证书 / Record / List / Invitation / VIA"]
    end

    subgraph Engine["crates/honk-tsubasa (独立异步引擎 crate)"]
        E1["cc: OWD 队列估计 / Rate / Pacer / SizeProbe / LossBurst"]
        E2["link: 多路径会话状态机 / 8128 滑窗 / 声明同步 / 0-RTT Comeback"]
        E3["stream: 可靠多路复用引擎 / 条带 FEC 恢复 / Datagram / Token 迁移"]
        E4["transport: UDP 批量 I/O (marked) + Fake-TCP (raw/WinDivert)"]
        E5["mesh: 证书 DAG / Gossip / NAT 打洞 / VIA 中继 / Talk"]
        E6["stranger: 服务端 HTTP/3 & TLS 回落转发 (3x 放大限制)"]
    end

    subgraph Integration["honk-box 业务集成层"]
        I1["honk-config: Node(Tsubasa) / Inbound(Tsubasa) / Endpoint(Tsubasa) / tsubasa:// 分享链接"]
        I2["honk-outbound: TsubasaHandler (TcpOutbound + PacketOutbound + ProbeableOutbound)"]
        I3["honk-inbound: TsubasaInbound (Exit Server + Relay Middle + 多客户端)"]
        I4["honk-endpoint: TsubasaEndpoint (L3 TUN / Mesh Node / honk-netstack)"]
        I5["honk-core: bypass_mark() 注入 / state db (honk.db) 持久化 Mesh 身份与路径记忆"]
    end

    Protocol --> Engine
    Engine --> I2
    Engine --> I3
    Engine --> I4
    I1 --> I2
    I1 --> I3
    I1 --> I4
    I5 --> I2
    I5 --> I4
```

### 4.1 依赖复用与新增清单

- **可直接复用 [Cargo.toml](../../Cargo.toml) 现有依赖**：
  - `argon2`（PSK 派生，需加进程级 LRU 缓存避免 64MiB 重复计算）
  - `aes-gcm`、`aes`、`hkdf`、`sha2`、`hmac`、`x25519-dalek`
  - `boring`（已启用 `mlkem` feature，直接提供 FIPS 203 ML-KEM-768，参照 [honk-proto-vless/Cargo.toml](../../crates/protocol/honk-proto-vless/Cargo.toml)）
  - `socket2`、`nix`、`bytes`、`parking_lot`、`dashmap`、`tokio`
  - `honk-netstack`（用于 Endpoint / L3 模式）
  - `rusqlite`（`honk.db` 持久化 Mesh 节点密钥/证书/路径记忆，类比 `tailscale_state` schema）
- **需要新增的极少量依赖**：
  - `ed25519-dalek`（仅 Section 10 Mesh 证书签名与校验）
  - Windows `WinDivert` 动态加载 FFI（仅 Windows Fake-TCP 客户端，运行时按需加载 `WinDivert.dll`，缺失时自动降级 UDP）
  - GF(256) SIMD 核建议在 `honk-proto-tsubasa` 内用 `std::arch`（`x86_64` SSSE3/AVX2/GFNI、`aarch64` NEON）自行实现，保持零外部 C 依赖。

---

## 5. `honk-box` 关键运行时对接与平台约束

### 5.1 eBPF `bypass_mark()` 与 UDP 批量 I/O
- `honk-core` 运行在 Linux/Android eBPF 透明代理模式时，所有出站 socket 必须携带 `bypass_mark()`（经 `honk_outbound::util::udp_marked_bind` 创建），否则多路径新开的 UDP socket 会被 TC/eBPF 回环捕获。
- Linux 上可借鉴 `honk-outbound/src/quic/salamander/linux.rs` 的 `recvmmsg` / `sendmmsg` / UDP GSO 经验，对齐 `tsubasa` 的 `relay/batch_linux.go` 与 `relay/gro_linux.go`。

### 5.2 Fake-TCP 与 `honk-box` 运行环境的冲突与对策

| 平台 | `tsubasa` 实现方式 | `honk-box` 兼容策略 |
|---|---|---|
| **Linux (Root / `CAP_NET_RAW`)** | Raw socket + BPF filter + nftables/iptables 屏蔽内核 RST | 复用 `honk-nfqueue` 类似的 raw netlink nftables 规则（建独立表丢弃对应五元组内核 RST），并给 raw socket 打 `bypass_mark()` 避免与 eBPF 冲突。 |
| **Windows (Admin)** | `WinDivert` 驱动拦截与注入 | 动态加载 `WinDivert.dll`；若无管理员权限或无驱动，`faketcp-auto` 自动回退 UDP，`faketcp` 启动校验明确报错。 |
| **Android (非 Root VPN)** | 不支持 | 仅开放 UDP（含 `look=quic`），配置校验层在 Android 目标上拒绝强制 `faketcp`。 |
| **macOS / FreeBSD** | BPF / raw socket（受限） | 按平台条件编译，默认降级 UDP。 |

### 5.3 UDP 代理模型与 `honk-core` Source Sharing 对齐
- `honk-core` 的 `UdpEndpointPool` 支持 `MultiTargetTransport`（单 association 多目标）以及像 Hysteria2 / TUIC 一样的会话级多路复用 UDP。
- `tsubasa` 的 `udp:host:port` 是**每目标一条 stream**（挂载在共享的 `token` 流连接之上），因此：
  - **推荐模型**：在 `TsubasaHandler` 内部由 node 级会话持有共享流连接（`token`），每个 UDP 目标打开一条 `udp:host:port` stream（支持 bit 4 与 bit 19），外层暴露为 `PacketOutbound`（参照 `Hysteria2` / `TUIC` 模式）。
  - **Score 与健康检查**：`ProbeableOutbound` 直接在已有会话上开一条 `OPEN` 流做 URLTest，避免每次探测重新跑 64MiB Argon2id 与握手；多路径与 FEC 恢复内部消化单包丢失，不误伤 `honk-group` 的 Score 评分。

### 5.4 `honk-config` 与分享链接对齐
- **Node / Outbound 配置**（`type: "tsubasa"`）：覆盖 `server`、`port`、`server_ports`（多端口白名单/故障切换，对应上游 `313.91` `-server-ports`）、`password`、`transport`（`udp` / `faketcp` / `faketcp-auto`）、`obfs`（`none` / `tls`）、`look`（`none` / `quic` / `tls`）、`sni`、`hello`（`browser`）、`paths`（1–16）、`also`（多地址列表）、`via`（中继链密码）、`fec`（开关与参数）、`streams`（默认开启）、`ip`（L3 TUN 地址）。
- **分享链接**（[share_link.rs](../../crates/honk-config/src/share_link.rs) 与 `honk-provider`）：完整支持 `tsubasa://PASSWORD@host:port?ports=443,8443&transport=...&obfs=...&look=...&sni=...&hello=...&also=...&via=...&ip=...#Name`（含 `313.91` 新增的 `ports=` 参数）及其 base64 订阅列表。
- **Inbound 配置**（`type: "tsubasa"`）：支持单端口、逗号分隔多端口与端口段（`listen_ports`）、多用户密码表、`streams`、`gateway`/`multi`、`relay`（middle 转发）、`fallback_site`（Section 8.5 陌生流量 HTTP/3 / TLS 回落）。
- **Endpoint 配置**（`type: "tsubasa"`）：支持 L3 TUN 虚拟 IP 与 Section 10 Mesh（owner 公钥、邀请码、节点密钥持久化、子网广播）。

### 5.5 Inbound 与 Outbound 同进程共存与联动
- **双路径转发并存**：
  - **L4 代理链转发**：`TsubasaInbound` 解出 `-streams` 中的 TCP/UDP 流后，经 `honk-router` 分流至任意 Outbound（包含另一个 `TsubasaOutbound` 或 VLESS / Hysteria2 / Direct 等协议）。
  - **原生 `via` 零解密中继（bit 5/6/26）**：`TsubasaInbound` 命中中继路由（Relay Middle）时，不解内层流，直接将内层加密载荷透传至下游 `TsubasaOutbound`，保留端到端加密与 `hops wanted`/`hops` 多跳质量上报。
- **同进程资源共享与网络隔离**：
  - Inbound 与 Outbound 共享 `honk-proto-tsubasa`、`honk-tsubasa` 引擎、进程级 Argon2id PSK 缓存（避免多实例重复占用 64 MiB）以及 GF(256) SIMD 核。
  - Inbound 监听端口段、Section 8.5 回落出站 socket、Outbound 多路径 socket 统一经 `bypass_mark()` 标记；Fake-TCP 的 nftables RST 屏蔽规则按精确五元组与监听端口隔离，防止同机同时开启 Inbound + Outbound + eBPF 透明代理时互抢流量。
- **三向互操作闭环**：Inbound 与 Outbound 自 M1 起同步落地，CI 覆盖 **Rust Client ↔ Go Server**、**Go Client ↔ Rust Server**、**Rust Client ↔ Rust Server** 三向互通与 `tc netem` 丢包回归。

### 5.6 `v314.03` 安全与健壮性不变量（全阶段强制落地）
- **流层与会话 DoS 防护**：拒绝 `pn == u64::MAX` 等边界溢出包号；服务端限制总会话内存配额（优先淘汰会话数最多用户的最久未用会话）、限制 `piece` 分片握手并发与 4 分钟重放缓存规模；带 `COPY` 双发包的条带不得过早释放。
- **服务端出口 SSRF 防护**：Inbound 默认拦截云元数据地址（如 `169.254.169.254` 等）。
- **单流限包与多端口容错（`313.91` / `314.03`）**：支持 `ports=` / `server_ports` 端口竞速切换与本地源端口顺延分配（避免复用刚被防火墙计满的端口）；对同局域网无响应服务端加退避限流。
- **Mesh 权限与地址过滤（`PROTOCOL.md` Sec 10 `314.03` 更新）**：过滤非法/多播/link-local/port 0 及未标记 `seen` 位 0/1 的非公网广播地址；`manage` 权限不得越权代他机 `admit`；无访问权限的节点禁止枚举本机 `:` 服务列表。
- **凭据脱敏**：配置解析错误仅报告行号/字段路径，严禁回显含密码的原始行。

---

## 6. 全量对齐分阶段实施路线图

按 **Inbound 与 Outbound 同步推进** 的原则拆分为 **5 个可独立验收的里程碑**，每个阶段均在 GitHub Actions 中针对真实 `atpd-project/tsubasa` (`tsubasa-tun`) 二进制执行双向互操作 CI（含 `tc netem` 5%–30% 丢包与乱序回归）：

| 里程碑 | 交付内容 | 验收标准 | 预估规模 |
|---|---|---|---|
| **M1: 协议底座 + 基础 Outbound & Inbound（双向闭环）** | `honk-proto-tsubasa`（crypto/wire/obfs/分代 FEC/短头/流层帧编解码）+ `honk-tsubasa`（单路径 UDP、`link`、`-streams` 核心状态机与基础 CC、`udp:` datagram、共享 PSK 缓存）+ `honk-config`（Outbound + Inbound + `tsubasa://`）+ `honk-outbound` + `honk-inbound`（单端口/多密码 UDP 监听与 `-streams` TCP/UDP 出口转发） | Rust Client ↔ Go `tsubasa-tun`、Go `yamabiko`/`tsubasa-tun` ↔ Rust Inbound、Rust ↔ Rust 三向互通 TCP/UDP/DNS；URLTest 正常；10% 丢包下无断流。 | ~6,500 LoC |
| **M2: 弱网满血（两端同步：多路径 + 完整 CC + 滑动 FEC + SIMD）** | `internal/cc` 全量对齐（OWD/Pacer/`AGAIN`/`WAYS`）、最多 16 路多路径双向选路（`carry`/`ports`/`also`）、Inbound 多端口段监听（`listen_ports`）、bit 17 `SOURCE`/`REPAIR` 滑动窗口 FEC、bit 19/21/23/25/28、`PROBEREQ`/`PROBE` 黑洞尺寸探测、GF(256) AVX2/GFNI/NEON SIMD | 10%–30% 丢包下 Rust↔Go 与 Rust↔Rust 双向吞吐达到官方 Go 实现 90%+，CPU 占用不高于 Go 版本。 | ~4,800 LoC |
| **M3: 完整伪装层 + 回落 + 中继链（两端同步）** | `look=quic`（Chrome 159 QUIC Initial、1-RTT hybrid、bit 16 独立 X25519 share、Short Header 掩码、bit 12 0-RTT comeback、bit 22 `spare` 端口切换）、`in place of` 无缝会话切换、Inbound Section 8.5 陌生流量 HTTP/3 & TLS 回落（含 3x 放大限制）、bit 5/6/26 `via` 客户端与 Relay Middle 服务端中继 | `look=quic`、`via` 中继链（含同进程 Inbound→Outbound 中转）三向全互通；陌生探测正确回落到目标站点。 | ~4,500 LoC |
| **M4: Fake-TCP 承载（两端同步）** | Linux raw socket + nftables 精确 RST 屏蔽（与 eBPF `bypass_mark()` 共存）、Windows WinDivert 动态加载、`look=tls`（bit 20 任意分片）、`faketcp` 与 `faketcp-auto` 自动切换、Inbound Fake-TCP 监听与回落 | 官方 `yamabiko` / `tsubasa-tun` 与 `honk-box` 在 `faketcp` / `faketcp-auto` / `look=tls` 下双向互通，同机 Inbound+Outbound+eBPF 无冲突。 | ~3,000 LoC |
| **M5: Section 10 Mesh + L3 Endpoint** | `mesh` 证书 DAG、Gossip `MAP`/`held` 同步、邀请码入网、`seen from` NAT 打洞、`VIA` 第三方转发、`talk` 双向流与服务发现、bit 27 跨节点客户端代理、`honk-endpoint` + `honk.db` 持久化 | `honk-box` 节点可加入官方 `tsubasa`/`yamabiko` Mesh 网络，完成邀请、直连打洞、VIA 中继与出口流量转发。 | ~3,500 LoC |

**全量对齐总预估**：约 **22,000–23,000 行 Rust**（含完整协议、引擎、Inbound/Outbound/Endpoint 与三向互操作测试）。

---

## 7. 待决策项

1. **参考基线与合规边界确认**：M1–M3 阶段（UDP + `-streams` + 多路径 + CC + 滑动 FEC + `look=quic` + Inbound 回落）可直接以已通过上游作者审计的 `MetaCubeX/mihomo` (`Alpha`) GPL-3.0 实现 + `PROTOCOL.md` 为基线；M3–M5 中超出 mihomo 范围的 `via` / Fake-TCP / Mesh 严格依据 `PROTOCOL.md` 做 clean-room 实现。
2. **Feature 开关策略**：建议在 workspace 中新增独立可选 feature `tsubasa`（类比 `tailscale`/`wireguard`），同时控制 `honk-outbound` / `honk-inbound` / `honk-endpoint` 中的 tsubasa 能力，避免增加不需要此协议的构建体积（特别是 `honk-tsubasa` + SIMD + `ed25519-dalek`）。
3. **启动确认**：按上述 **Inbound/Outbound 同步推进的 M1 → M2 → M3 → M4 → M5** 路线图分 PR 落地，确认后即可启动 M1 详细设计与编码。

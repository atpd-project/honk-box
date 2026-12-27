# honk-box 单引擎统一实施计划（对齐 `sing-box` 单 `Box` + `ebpf` Inbound 模型）

- Status date: 2026-12-27
- Baseline: `testing` @ `dcb203ad6`（PR #345 分支基线；`origin/main` @ `0b632da7a`）
- Reference: 本地 `sing-box` `testing-ebpf`（`box.go`、`include/ebpf.go`、`include/ebpf_stub.go`、`protocol/ebpf/`、`experimental/clashapi/ebpf.go`）与 `sing-ebpf`（`ARCHITECTURE.md`）
- Risk Class (`honk-change`): **High**（跨平台运行时编排、入站路由合一、API 单轨化与顶层入口收口；零内核 eBPF ABI / NFQUEUE 状态机变更）

---

## 0. 架构路线对比：为什么采用 `sing-box`「单 `BoxRuntime` + `EbpfInbound` 组件」模型

同分支根目录保留 `single-engine-unification-design-v3.md`（以将 9 万行 `ControlPlane` 通过 `cfg` 编译岛移植到 Windows 为核心，并引入 `--engine` 双引擎过渡期）。对照本地 `sing-box` `testing-ebpf` 实测实现后，本计划采用**反向解耦路线（`sing-box` 原生模型）**：

| 维度 | `v3` 路线（`ControlPlane` 跨平台化） | 本计划路线（`sing-box` 单 `BoxRuntime` + `EbpfInbound`） |
| :--- | :--- | :--- |
| **谁是唯一引擎底座** | 把 160 文件 / 90,192 行的 Unix `ControlPlane` 打 `cfg` 岛搬上 Windows | 提炼跨平台 **`EngineCore` + `BoxRuntime`**（对标 `sing-box/box.go`）为唯一底座；`ControlPlane` 瘦身为 Unix 专属 **`EbpfInboundComponent`**（对标 `protocol/ebpf`） |
| **非 eBPF 平台编译边界** | Windows 与 Linux 纯服务端必须编译 `ControlPlane` 主干 | 非 eBPF 构建只编译 20 行 `ebpf_stub`（对标 `include/ebpf_stub.go`，配置含 `type: "ebpf"` 时报错拒绝），Windows 零 Unix 控制面负担 |
| **`check-arch-limits.py` 预算** | 吸收 userspace 期间 `honk-core` prod LOC 逼近 55,000 硬上限（现行 51,916，soft cap 50,000 已告警） | **PR 1 即净删 ~1,000+ 行生产代码**（直接移除 `crates/honk-core/src/inbound.rs` 1,183 行与 `userspace` 重复拨号路径），全程单调下降至 `< 50,000` |
| **过渡期复杂度** | 引入 `--engine` / `HONK_ENGINE` 双引擎同包过渡一个 beta 周期 | **无双引擎开关债务**：按「入站路由合一 → 核心状态与 `EbpfInbound` 组件化 → API 单轨化 → 入口合一」4 个独立 PR 单向演进，每步行为等价或修复已知分歧 |
| **API 诊断解耦** | 预定义四层大型抽象 trait | 对标 `sing-box/experimental/clashapi/ebpf.go` 的 `ebpfDiagnosticsProvider`：API 只对接唯一 `EngineCore`，通过窄 `DatapathCapability` trait 动态探测 eBPF 诊断与内核专属 MCP 工具 |

### 吸收 `v3` 已确认的关键约束

1. **架构行数门禁（`ci/check-arch-limits.py`）**：单文件生产代码（首个 `#[cfg(test)]` 之前）严格 `< 1,500` 行；每阶段 PR 报告 `honk-core` prod LOC，禁止静默上调 cap。
2. **`S1` 直指单节点/Endpoint 规则**：无 eBPF 入站时 `FlowRouter` 原生直指 `Node` / `Group` / `Endpoint`；有 eBPF 入站时，在 `EbpfInboundComponent` 路由编译（prepare）阶段为被直指的单 `Node`/`Endpoint` 分配保留段合成隐式单成员槽位（对 API 隐藏、跨世代按目标名稳定复用、超限 fail-closed 报 `S1_SYNTHETIC_GROUP_LIMIT`），不做 per-packet 用户态 punt。
3. **`S4/S5` 安全默认与无特权启动**：非 loopback 监听 + 空密码/匿名一律启动拒绝；`>= 8` 字节密钥掩码回写拒绝；MCP 输出脱敏全覆盖，非 eBPF 数据面下内核专属工具返回结构化 `{ "supported": false, "datapath": "tun" | "userspace" | "none" }`；无 eBPF 入站且未显式开启 `dns.bind` 时，普通用户无特权启动成功，绝不尝试创建 `daens` 或绑定 `:53`。

---

## 1. 对标 `sing-box` 时必须保留的两项 `honk` 核心优势（禁止退化）

1. **原地两阶段事务热重载（禁止退化为 `sing-box` 的整盒销毁重建）**
   - `sing-box` 的 `cmd/sing-box/cmd_run.go` 在收到 `SIGHUP` 或 `ReloadChan` 时执行 `instance.Close()` + `box.New()`，会断开已有连接并重挂 TC/cgroup。
   - `honk` 必须完整保留零断连原地热重载与 BPF map 代际原子回滚（`crates/honk-core/src/control/reload/transaction.rs`，受 `reload_tests.rs` 5,883 行测试保护）。`BoxRuntime` 采用两阶段 `Reloadable`（`prepare` → `commit` / `rollback`）：`EbpfInboundComponent` 在 `prepare` 阶段编译并预发布新世代 BPF 状态，失败即回滚且不触碰现行内存 `EngineCore` 快照。
2. **原生 BPF 路由策略与 NFQUEUE 320 / `ModeState` 协同**
   - `sing-box` 的 `protocol/ebpf/inbound_policy.go` 仅向内核下发 `bypass_rule_set` CIDR 集合；`honk` 将完整路由子集编译进 BPF 并与 NFQUEUE 320 token 状态机、`ModeState` 标志位实时同步。
   - `crates/honk-ebpf/`、`crates/honk-ebpf-common/`、`crates/honk-nfqueue/`、`crates/honk-ebpf-runtime/` 以及 `crates/honk-core/src/control/udp_endpoint/` 的 ABI、`#[repr(C)]` 布局、锁序与代际围栏在本计划全周期内**一行不改（Deliberately Left Alone）**。

---

## 2. 现存双引擎实测缺陷（`testing` @ `dcb203ad6`，由 PR 1 直接消除）

在 `dcb203ad6` 上逐行审计 `CoreInboundRouter`（`crates/honk-core/src/inbound.rs`，1,183 行）与 `UserspaceRouter`（`crates/honk-core/src/userspace.rs`，2,739 行 + 子模块），确认以下由双轨实现直接导致的线上缺陷：

1. **Gateway 服务端入站忽略 Clash `Global` / `Direct` 模式覆盖**：`CoreInboundRouter` 调用的 `honk_provider::download_route::Outbounds::decide_with_inbound`（`crates/honk-provider/src/download_route.rs:413`）只执行 `router.route_action(&info)`，未调用 `ModeState::override_outbound`（对比 `crates/honk-core/src/userspace/decide.rs:48`）。网关开启 `mixed`/`socks`/`vless` 入站时，切换 Clash 模式至 `Global` 或 `Direct` 对服务端入站完全无效。
2. **Gateway 服务端入站泄漏无标记 `tokio::net::lookup_host`（libc NSS）**：`CoreInboundRouter` 在 `Direct`、`Endpoint` 与 `Proxy::dial_udp` 遇到域名目标时直接调用 `tokio::net::lookup_host`（`crates/honk-core/src/inbound.rs:321,365,483,511,536`），绕过已配置的 `DnsService`（`cfg.dns`），且违反 `.agents/rules/datapath.md` 禁止在网关内发起无 `SO_MARK` libc NSS 解析的硬性不变量（会回环进入 TC WAN egress）。
3. **Userspace UDP 入站在匹配域名规则前无条件抢先做本地 DNS 解析**：`UserspaceRouter::open_udp_internal`（`crates/honk-core/src/userspace.rs:1251`）在 `decide_with_meta` 之前无条件执行 `Self::first_target_addr`。哪怕首条规则是 `domain: "blocked.invalid" -> "block"` 或直发远端代理，SOCKS5/mixed 的域名 UDP 流量仍会先向本地 DNS 发起解析，不仅泄漏 DNS，且在本地无法解析时误报 `AddrNotAvailable` 而非按规则阻断或远端解析。

---

## 3. 四阶段独立可合入 PR 路线图（经独立 Second-Mind 审查校准）

> **排序校准说明**：独立审查指出，若在合并 `UserspaceState` 与 `PreparedControlPlane` 之前先合并 `honk-native-api`，会被迫为两套状态机编写约 2,000 行临时兼容适配层再在下一阶段删掉。因此固定顺序为：**PR 1（统一 `FlowRouter`）→ PR 2（统一 `EngineCore` + `EbpfInboundComponent`）→ PR 3（统一 Clash/Native API）→ PR 4（统一 `honk-box` 入口与退役 `core` feature）**。注：`userspace_native_api` feature 已在 `6d4f6a2c3` 先行统一进 `native_api`。

| 阶段 | 核心交付物 | 关键删除项与 LOC 影响 | 准出门禁 |
| :--- | :--- | :--- | :--- |
| **PR 1** | 新建跨平台 `crates/honk-core/src/flow_router.rs`（`#[cfg(feature = "userspace")]`，`< 900` prod 行）；`UserspaceRouter` 与 `gateway.rs` 统一走 `FlowRouter`；修复 §2 全部 3 项线上缺陷 | 删除 `crates/honk-core/src/inbound.rs`（-1,183 行）、`crates/honk-core/src/userspace/failover.rs`、`userspace.rs` 重复拨号代码及 `honk-provider` 的 `server` 垫片；`honk-core` prod LOC 净降 | `ci.yml` 全具名 lane（含 `ebpf` VM、`windows`、`features`、`android-lint`、`ci-ok`）全绿 + `check-arch-limits.py --strict-files` 0 违规 |
| **PR 2** | 合并 `UserspaceState::build` 与 `PreparedControlPlane::prepare` 的跨平台状态为 `EngineCore`（含跨平台 `observe`、`honk-platform` Windows/Unix 对等 `secure_fs`）；`BoxRuntime` 支持两阶段 `Reloadable`；`ControlPlane` 收敛为 Unix `EbpfInboundComponent` + 非 eBPF 20 行 stub；落地 `S1` 合成槽位与无特权启动测试 | 消除双份状态装配（DNS/Group/Alive/RuntimeRegistry/Probers/Subscriptions/NTP 只留一套） | `ci-ok` 全绿 + Linux Server / Windows 无特权启动单测 + eBPF VM reload 回归全绿 |
| **PR 3** | 在单一 `EngineCore` + 可选 `DatapathCapability` trait 之上合并 `honk-clash-api` 与 `honk-native-api`；将 `honk-native-api/Cargo.toml` 中 15 个可移植依赖提至顶层；MCP 43 个共享工具统一路由，内核专属工具在非 eBPF 下返回结构化 `supported: false` | 删除 `crates/honk-clash-api/src/userspace.rs`（-971 行）与 `crates/honk-native-api/src/userspace.rs` 及子模块（-1,700+ 行） | Linux + Windows Native/Clash API 安全与契约单测双绿 + MCP 工具计数断言绿 |
| **PR 4** | 合并 `crates/honk-box/src/main.rs` 双入口；`--tun`（`crates/honk-box/src/tun.rs`）收敛为合成 `InboundConfig::Tun`；切断 `server`/`rprx`/`dns_syslog` 对 `core` 的依赖并退役 `honk-box/core` feature；合并 Windows 单包（旧 zip 资产名保留一版兼容）；更新三语文档与 `AGENTS.md` | 删除 `crates/honk-box/src/core_entry.rs`、`userspace_entry`、`crates/honk-box/src/tun.rs` 及 `core` feature 分叉；`honk-core` prod LOC `<= 50,000` | 全发行包 `BUILD_INFO` 与组合 e2e 门禁 + AWS 20G `stress-compare.yml`（`>= 3` 次中位数无超噪声带回归）+ `docs` lychee 全绿 |

---

## 4. PR 1 可执行详细实施计划：统一 `FlowRouter` 与移除 `CoreInboundRouter`

### 4.1 全局约束（已纳入 Second-Mind 审查全部 7 项修正）

1. **精确 Feature 门禁**：`flow_router` 在 `crates/honk-core/src/lib.rs` 中必须挂 `#[cfg(feature = "userspace")]`（`honk-inbound`、`honk-endpoint` 与 `mod flow_sniff` 仅在 `userspace` feature 下启用，确保 `--no-default-features --features ebpf,native_api,rprx` 编译通过）。
2. **禁止在用户态流量上误用 `try_probe_runtime` / `GuardedStream`**：`try_probe_runtime` 在会话池冷启动（0 活跃会话）时会为每条流创建一次性临时 runtime 并在流结束时销毁整个 QUIC/TLS/Noise 隧道，导致连接池永远无法预热。`FlowRouter` 所有 `Node` TCP 拨号必须统一走 `ProxyRegistry::dial_ref(Arc::clone(&snapshot.runtimes), target.dial_ref(), ...)`（与 `ControlPlane` 数据面及现行 `UserspaceRouter` 一致）。
3. **两阶段按需路由前域名解析（兼容 `action: "resolve"` 与防 DNS 泄漏）**：
   - 当 `router.has_resolve_rules()` 为 `true` 时：**仅**由 `run_resolve_rules` 按匹配的 `resolve` 规则执行解析（保留 `userspace::resolve::tests::ip_rules_below_a_resolve_rule_match_what_it_found` 既有契约，不做隐式预解析，也不在 `resolve` 规则未命中时误触发 `unchecked_ip_rules` 拒连）。
   - 当 `!router.has_resolve_rules()` 时：先以 `dst_ip = 0.0.0.0` 执行一次初筛 `router.route_action(&info)`；**仅当** `needs_destination_ip(&router, prelim_matched.as_ref().map(|h| h.rule_id))` 为 `true`（即命中位置或上方存在 `DestinationIp` / `IpVersion` / `RuleSet` 谓词）时，才通过 `dns_service` 解析域名并重跑 `route_action`。若解析无结果且最终落向无代理跳的 `Direct` 或 `Bridge`，必须 fail-closed 报错 `"did not resolve, so the IP rules before its direct route could not be checked"`。
4. **严禁无标记 `tokio::net::lookup_host` 回退**：当 `dns_service` 为 `None`、`os_dns_fallback` 为 `true` 或返回 `PlanError::MissingOriginalDestination`（`as_is`）时，统一回退到 `honk_transport::bootstrap::resolve_with(honk_transport::bootstrap::global(), host)`（Unix 下走带 `SO_MARK` 的 `/etc/hosts` + `/etc/resolv.conf` 直连查询，Windows TUN 下走 `nameservers_beside_tun()` 防环，仅无 TUN 的 Windows 走系统解析）。
5. **终端成帧跳（Terminal Framing Hop）域名/IP 判定与自定义 `direct` 节点保留**：
   - 仅当 `node.id == DIRECT_NODE_ID && route.is_none()` 时走裸 `Direct` 拨号；用户自定义的 `type: "direct"` 节点（带 `bind_interface` / `inet4_bind_address` / `routing_mark` / `netns` / `detour`）具有独立 `node.id`，必须保留在 `Node` 路径经 `ProxyRegistry` 拨号。
   - 检查路由链的终端成帧节点：当终端协议为 `Direct`、`Bridge`（TCP 保留全部解析出的 IP 供顺序回退）、`Tailscale`、`WireGuard`、`Masque` 或 `Socks5`（`SocksVersion::V4`）时，拨号前必须经 `dns_service` 解析出 IP；其余支持域名成帧的代理由远端解析。
6. **Direct UDP 绑定防环、Score 上下文与 `ConnectionTracker` 组 ID 对齐**：
   - Direct UDP 统一通过 `honk_transport::dialer::OutboundDialer::default().bind_udp_to(resolved)` 绑定（兼顾 Windows `off_tun` 绕过与无 `connect` 的多目标/BSD 兼容）。
   - 组选路构造完整 `ScoreSelectionContext`（携带 `ScoreTarget::domain` / `SocketAddr` 与 `target_family`），保留 `target.collapse = entry.collapse`，使用 `plan.health_family` 上报 `report_tcp_dial` / `report_udp_dial_failure` / `other_members`，并在 `target.uses_route_evidence()` 为真时上报 `RouteHealthRevision::admit()` 结果。
   - `ConnectionTracker` 统一使用 `captured_groups` 记录组标识（当 `native` 为 `None` 时为组 UUID），同步更新 `UserspaceRouter::interrupt_flows_on_change` 按组 UUID（及组名兼容）中断连接，保证 Gateway 与 Userspace 的 `interrupt_connections` 行为完全一致。

### 4.2 Review Focus（5 项核心边界与对应必测用例）

1. **Gateway 服务端入站在 Clash `Global` / `Direct` 模式下的覆盖与 `must`/`block` 终局性** → `clash_mode_override_honours_global_direct_and_must_rules`
2. **仅存在于 `cfg.dns`（`hosts`/上游）而系统 DNS 未知的域名在 `Direct` / `Endpoint` / `Tailscale` / `WireGuard` / UDP 代理下的解析** → `configured_dns_resolves_direct_and_ip_only_outbounds_without_os_resolver`
3. **排在 IP 规则之前的域名 `block` 或远端代理规则接收无法解析域名的 UDP 流量时不触发本地 DNS 查询** → `udp_domain_matched_before_ip_rules_skips_local_dns_lookup`
4. **无 `resolve` 规则时未解析域名滑过前置 `ip_cidr` 规则落向 `direct`（TCP 与 UDP 双栈 fail-closed），且不破坏含 `action: "resolve"` 时的 `ip_rules_below_a_resolve_rule_match_what_it_found`** → `an_unresolved_domain_goes_direct_only_when_no_ip_rule_was_skipped`
5. **`action: "resolve"` 异步查询期间发生配置热重载（`policy_fingerprint()` 变化）时安全中止当次建连** → `resolve_rule_aborts_when_policy_fingerprint_changes_mid_lookup`

---

### Task 1：在 `honk-group` 补齐 `report_udp_dial_failure` 并新建跨平台 `crates/honk-core/src/flow_router.rs`

**Files:**
- Modify: `crates/honk-group/src/group/alternatives.rs`
- Create: `crates/honk-core/src/flow_router.rs`（生产代码严格控制在 `< 900` 行）
- Modify: `crates/honk-core/src/lib.rs`（新增 `#[cfg(feature = "userspace")] pub mod flow_router;`）

**Interfaces:**
- `crates/honk-group/src/group/alternatives.rs`：
  - `pub fn report_udp_dial_failure(&self, target: &OwnedTarget, error: &anyhow::Error, family: IpVersion)`（与同文件 `report_tcp_dial` 失败分支对称，使用 `ProbeDomain::DataUdp`，跳过 `uses_route_evidence()` 与 `NodeProtocol::Tailscale`）。
- `crates/honk-core/src/flow_router.rs`：
  - `pub type ProcessLookupFn = Arc<dyn Fn(SocketAddr, bool) -> Option<String> + Send + Sync>;`
  - `pub(crate) struct FlowSnapshot`：持有 `config: Arc<Config>`、`router: honk_router::Router`（内部切片已为 `Arc`）、`groups: Arc<GroupManager>`、`runtimes: Arc<OutboundRuntimeRegistry>`、`endpoints: Arc<EndpointManager>`、`bridges: Arc<crate::bridged::Bridges>`、`dns_service: Option<honk_dns::DnsService>`、`reverse_dns: Option<honk_dns::ReverseMapping>`、`mode: crate::mode::ModeState`、`os_dns_fallback: bool`、`os_resolver: Option<IpAddr>`、`outbound_override: Option<String>`、`needs_process_lookup: bool`、`connect_timeout: Duration`。
  - `#[async_trait] pub(crate) trait FlowStateSource: Send + Sync + 'static`：
    - `async fn snapshot(&self) -> FlowSnapshot;`
    - `fn bridges(&self) -> Option<Arc<[honk_inbound::BridgeVia]>> { None }`（同步热路径，供 `InboundRouter::bridges` 直接调用）
    - `fn supports_dns(&self) -> bool { false }`（同步接口，供 `InboundRouter::supports_dns` 直接调用）
  - `pub struct FlowRouter`：实现 `honk_inbound::InboundRouter`（含 `open_tcp`、`open_tcp_with_sniff`、`open_udp`、`open_udp_with_sniff`、`bridges`、`bridge_flow`、`inbound_started`、`supports_dns`、`handle_dns`）及 `pub fn inbounds(&self) -> Vec<Arc<honk_inbound::InboundStatus>>`。

**Steps:**
- [ ] **Step 1**：在 `crates/honk-group/src/group/alternatives.rs` 实现 `GroupManager::report_udp_dial_failure` 并补充单测。
- [ ] **Step 2**：新建 `crates/honk-core/src/flow_router.rs`，按 §4.1 全部 6 条约束实现 `FlowRouter`（直接复用 `crate::bridged::{Bridges, refuse_host, sniff_first, via}` 实现 `bridges` 与 `bridge_flow`，使 Gateway 下的 `tun` 入站自动获得与 Userspace 一致的 `bridge` 能力），并写入 §4.2 的 5 项测试及从 `inbound.rs` 迁移的全部单测（`inbound_udp_crosses_every_hop_of_its_outbound`、`resolve_rules_route_and_dial_what_they_found`、`an_address_is_routed_by_the_name_dns_answered_it_for`、`proxy_sniff_tests!`）。
- [ ] **Step 3**：执行 `cargo fmt --all -- --check` 与 `python3 ci/check-arch-limits.py --strict-files` 确认单文件行数与格式合规。
- [ ] **Step 4**：提交 `TZ=Asia/Tokyo git commit -m "feat(core): add unified cross-platform FlowRouter for inbounds"`。

---

### Task 2：将 `UserspaceRouter` 切换至 `FlowRouter` 并清理重复拨号/回退代码

**Files:**
- Modify: `crates/honk-core/src/userspace.rs`
- Modify: `crates/honk-core/src/userspace/bridge.rs`
- Modify: `crates/honk-core/src/userspace/inspect.rs`
- Modify: `crates/honk-core/src/userspace/resolve.rs`
- Delete: `crates/honk-core/src/userspace/failover.rs`

**Steps:**
- [ ] **Step 1**：在 `UserspaceState` 中将 `bridges` 字段存储为 `Arc<crate::bridged::Bridges>`；为内部 `UserspaceFlowSource` 实现 `FlowStateSource`（同步实现 `bridges()` 与 `supports_dns() -> true`），并在 `UserspaceRouter` 内持有 `flow_router: FlowRouter`。
- [ ] **Step 2**：更新 `UserspaceRouter::interrupt_flows_on_change`：通过当前 `group_configs` 将传入的组名映射为组 UUID（`group.id.to_string()`）调用 `self.tracker.snapshot_group`，与 `FlowRouter` 的 `captured_groups` 完全对齐。
- [ ] **Step 3**：将 `impl InboundRouter for UserspaceRouter` 与 `UserspaceRouter::inbounds(&self)` 全部委托给 `self.flow_router`；删除 `crates/honk-core/src/userspace/failover.rs` 以及 `userspace.rs` / `userspace/bridge.rs` 中已被 `FlowRouter` 接管的 `dial_node`、`connect_tcp`、`open_udp_internal`、`grant_bridge`、`within_setup_limit`、`inbounds` 互斥锁（保留 `UserspaceRouter::resolve_domain_addrs` 薄封装或同步更新 `userspace.rs` 内直调它的 3 处单测）。
- [ ] **Step 4**：在 `crates/honk-core/src/userspace.rs` 新增回归断言：验证 `UserspaceRouter::open_udp` 访问被前置域名规则 `block` 的不可解析域名时直接返回 `PermissionDenied`，且 `userspace::resolve::tests::ip_rules_below_a_resolve_rule_match_what_it_found` 保持全绿。
- [ ] **Step 5**：执行 `cargo fmt --all -- --check` 与 `python3 ci/check-arch-limits.py --strict-files`，提交 `TZ=Asia/Tokyo git commit -m "refactor(userspace): route InboundRouter flows through unified FlowRouter"`。

---

### Task 3：将 `gateway.rs` 切换至 `FlowRouter`、删除 `crates/honk-core/src/inbound.rs` 并清理 `honk-provider`

**Files:**
- Modify: `crates/honk-core/src/runtime/gateway.rs`
- Modify: `crates/honk-core/src/lib.rs`
- Delete: `crates/honk-core/src/inbound.rs`
- Modify: `crates/honk-core/src/userspace/tailscale.rs`
- Modify: `crates/honk-provider/src/download_route.rs`
- Modify: `crates/honk-provider/Cargo.toml`
- Modify: `crates/honk-core/Cargo.toml`

**Steps:**
- [ ] **Step 1**：在 `crates/honk-core/src/runtime/gateway.rs` 中，将 `mode_state` 的构造与 `control_plane.set_mode_state(mode_state.clone())` 提到 `let box_rt = ...` 之前；同时更新 `abort_startup` 接收并关闭 `Option<box_runtime::BoxRuntime>`，确保后续启动步骤失败时已启动的 `box_rt` 被可靠回滚关闭。
- [ ] **Step 2**：在 `gateway.rs`（`#[cfg(feature = "server")]`）中实现 `GatewayFlowSource`（桥接 `control_plane.traffic_router()`、`config_handle`、`control_plane.group_manager()`、`control_plane.runtime_registry()`、`control_plane.dns_service()`、`ep_mgr` 与 `mode_state`，同步计算 `Bridges`），用 `FlowRouter::new(...)` 替换 `inbound::CoreInboundRouter::new(...)`。
- [ ] **Step 3**：删除 `crates/honk-core/src/inbound.rs` 并移除 `crates/honk-core/src/lib.rs` 中的 `pub mod inbound;`。
- [ ] **Step 4**：将 `crates/honk-core/src/userspace/tailscale.rs:238` 对 `decision.unwrap().outbound_tag == "block"` 的测试断言改为 `matches!(decision.unwrap().route, honk_provider::download_route::Route::Block)`；随后从 `crates/honk-provider/src/download_route.rs` 移除仅服务于旧 `inbound.rs` 的 `InboundRoutingContext`、`inbound_sniff_plan`、`resolve_inbound`、`decide_inbound`、`DownloadProxy::report_dial`、`DownloadProxy::alternatives`、`struct Resolved`、`fn needs_destination_ip` 及对应未使用导入，并从 `crates/honk-provider/Cargo.toml` 与 `crates/honk-core/Cargo.toml` 移除 `honk-provider/server` feature。
- [ ] **Step 5**：执行 `cargo fmt --all -- --check`、`python3 ci/check-arch-limits.py --strict-files` 以及 `! git grep -n "CoreInboundRouter\|honk-provider/server" crates/`，提交 `TZ=Asia/Tokyo git commit -m "refactor(core): replace CoreInboundRouter with unified FlowRouter"`。

---

### Task 4：补充 Changelog 片段并执行 GitHub Actions 全量 CI 验收

**Files:**
- Create: `changes/single-engine-phase1-flow-router.md`

**Steps:**
- [ ] **Step 1**：按 `changes/README.md` 规范新增 `changes/single-engine-phase1-flow-router.md`（`Fixed` 分类，记录网关服务端入站 Clash 模式覆盖与配置 DNS 解析修复、以及用户态 UDP 域名路由前免泄漏解析修复），本地运行 `python3 .github/ci/changelog.py render >/dev/null`。
- [ ] **Step 2**：提交 `TZ=Asia/Tokyo git commit -m "docs(changelog): record unified FlowRouter fixes"`，运行 `git log --oneline --first-parent -n 6` 核对线性历史（零 merge commit）。
- [ ] **Step 3**：遵循 `AGENTS.md` CI-first 规范（不在受限宿主机本地跑全量 `cargo test` / `nextest` / VM），推送分支至 GitHub：先等待 PR fast gate（`docs`、`scripts`、`lint`、`test`、`windows`）转绿，再加 `ci:full` 标签并执行单次 `gh run rerun <run-id>` 跑通重型门禁（`features`、`smoke`、`aarch64`、`android-lint`、`ebpf-build`、`ebpf` 真实内核 VM），在 PR 描述中记录精确 workflow run URL、各 job 结论与 `check-arch-limits.py` 的 `honk-core` prod LOC 净降数值。

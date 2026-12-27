# honk-box 单引擎统一实施计划（对齐 `sing-box` 单 `Box` + `ebpf` Inbound 模型）

- Status date: 2026-12-28（Rev 5：PR 1 已于 PR #347 `c1ffa60ce` 全量落地并通过 20/20 `ci:full`；新增 §4 落地 PR 2 §2.2 全部 9 项派工前深化规格与 Tasks 1–6，提交 Claude Code 复审）
- Baseline: `refactor/single-engine-phase1-flow-router` @ `c1ffa60ce`（`testing` @ `ef6b470c8`，`origin/main` @ `0b632da7a`；`honk-core` 当前实测 `prod_lines()` = `51,011`，较基线 `51,916` 净降 `-905` 行）
- Reference: 本地 `sing-box` `testing-ebpf`（`box.go`、`include/ebpf.go`、`include/ebpf_stub.go`、`protocol/ebpf/`、`experimental/clashapi/ebpf.go`）与 `sing-ebpf`（`ARCHITECTURE.md`）
- Governance & Review Decision:
  - **路线裁决**：采用 `sing-box`「单 `BoxRuntime` + 跨平台 `EngineCore`/`FlowRouter` + Unix `EbpfInboundComponent`」路线；原 `single-engine-unification-design-v3.md` 已退役移除。
  - **执行状态**：**PR 1（PR #347 `c1ffa60ce`）已完成并 20/20 `ci:full` 全绿**；**PR 2 已在 §4 完成 §2.2 全部 9 项精确签名与锁序深化（本地独立架构预审 `9/9 PASS`），待 Claude Code 复审签发 `GO` 后按 Subagent-driven 派工**；PR 3–4 设派工前深化门禁。
  - **Risk Class (`honk-change`)**：**High**（零内核 eBPF ABI / NFQUEUE 状态机变更）。

---

## 0. 实测 `prod_lines()` 基线与架构路线决议

### 0.1 严格按 `ci/check-arch-limits.py` 实测的生产代码行数口径

`ci/check-arch-limits.py` 仅统计 `crates/honk-core/src/**/*.rs`（跳过路径含 `tests`、`*_tests.rs`、`tests.rs` 的文件），并在每个文件首个行首 `#[cfg(test)]` 处截断。`dcb203ad6` 实测基线：

| 目标路径 | `prod_lines()` | 文件总行数 | 核算说明 |
| :--- | ---: | ---: | :--- |
| **`crates/honk-core` 全库合计** | **51,916** | — | soft cap = `50,000`（已 WARN），hard cap = `55,000` |
| `crates/honk-core/src/inbound.rs` | **740** | 1,183 | 末尾 `443` 行为 `#[cfg(test)]`，删除贡献为 **`-740` prod 行** |
| `crates/honk-core/src/userspace.rs` | **1,463** | 2,739 | 距单文件 `1,500` prod 行红线仅差 **37 行**；可移除重复入站拨号约 `540` prod 行（保留 `decide`/`decide_with_meta`/`build_conn_info`/`resolve_outbound_name`/`is_known_resolver`/`effective_outbound` 供 API 检查路径使用） |
| `crates/honk-core/src/userspace/failover.rs` | **40** | 40 | PR 1 全文件删除（`-40` prod 行） |
| `crates/honk-core/src/userspace/bridge.rs` | **83** | 214 | PR 1 迁入 `flow_router/` 后删除重复实现 |
| `crates/honk-core/src/userspace/resolve.rs` | **134** | 334 | PR 1 迁入 `flow_router/` 后收敛 |
| `crates/honk-core/src/bridged.rs` | **136** | 136 | 既有 `pub(crate) struct Bridges` 公共模块，PR 1 直接复用 |
| `crates/honk-core/src/runtime/gateway.rs` | **24**（失真） | 1,674 | 第 25 行顶层 `#[cfg(test)] pub(crate) use ...` 导致计数器提前截断；`GatewayFlowSource` 必须独立放在 `flow_router/gateway.rs` |
| `crates/honk-provider/src/download_route.rs` | **1,134** | 1,180 | 不计入 `honk-core`；其中约 `200` prod 行 `#[cfg(feature = "server")]` 逻辑迁回 `flow_router/` 后从 `honk-provider` 删除 |

**PR 1 硬门禁核算**：
- `honk-core` 毛删约 `1,300+` prod 行（已删文件 `780` + `userspace.rs`/`bridge.rs` 约 `540`），新增 `crates/honk-core/src/flow_router/` 约 `950 ~ 1,100` prod 行（`tests.rs` 计 `0` prod 行；**`flow_router/mod.rs` 中 `#[cfg(test)] mod tests;` 必须置于文件末尾最后一行**，严禁放在文件头部截断计数）。
- 注意 `check-arch-limits.py --strict-files` 在 `55,000` 才报错退出，因此 Task 3 必须显式运行脚本断言 **`honk-core prod LOC <= 51,916`（零净增或净降）且 0 文件 `> 1,500` prod 行**。跌破 `50,000` soft cap 在 PR 2 合并双份状态装配时兑现。

### 0.2 已锁定的全局架构决策（对标 `sing-box` `testing-ebpf`）

1. **单一跨平台底座（`EngineCore` + `BoxRuntime`）**：不把 9 万行 Unix `ControlPlane` 移植到 Windows，不设 `--engine` 双引擎开关。`ControlPlane` 瘦身为 Unix `EbpfInboundComponent`（对标 `sing-box/protocol/ebpf`），非 eBPF 构建仅注册 20 行 stub（对标 `sing-box/include/ebpf_stub.go`）。
2. **保留两项超越 `sing-box` 的能力**：`BoxRuntime` 采用原地两阶段 `Reloadable`（`prepare` → `commit` / `rollback`），完整保留 `crates/honk-core/src/control/reload/transaction.rs` 零断连代际切换；`crates/honk-ebpf*`、`crates/honk-nfqueue` 及 `crates/honk-core/src/control/udp_endpoint/` **一行不改**。
3. **跨阶段契约（`S1` / `S4` / `S5`）**：无 eBPF 时原生直指 `Node`/`Group`/`Endpoint`，有 eBPF 时在 PR 2 `prepare` 阶段生成保留段合成隐式槽位（超限报 `S1_SYNTHETIC_GROUP_LIMIT`）；非 loopback 匿名必拒、密钥掩码回写必拒、非 eBPF 内核工具返回结构化 `supported: false`、无数据面普通用户无特权启动成功。

---

## 1. 现存双引擎实测缺陷（`testing` @ `dcb203ad6`，由 PR 1 直接修复）

1. **Gateway 服务端入站忽略 Clash 与 Native 模式覆盖**：`CoreInboundRouter` 经 `crates/honk-provider/src/download_route.rs:413` 仅调 `router.route_action(&info)`，既未调用 Clash `ModeState::override_outbound`，也未处理 Native API 启用时的 `ModeState::native_override`（`crates/honk-core/src/control/connection/handoff.rs:866-905`）。
2. **Gateway 服务端入站泄漏无标记 `tokio::net::lookup_host`（libc NSS）**：`crates/honk-core/src/inbound.rs:321,365,483,511,536` 在 `Direct`、`Endpoint` 与 `Proxy::dial_udp` 域名目标上直调 `tokio::net::lookup_host`，绕过 `cfg.dns` 且违反 `.agents/rules/datapath.md` 的 `SO_MARK` 防环不变量。
3. **Userspace UDP 入站在匹配域名规则前无条件抢先解析本地 DNS**：`crates/honk-core/src/userspace.rs:1251` 在 `decide_with_meta` 前无条件调 `Self::first_target_addr`，导致被前置域名规则 `block` 或送往远端代理的域名 UDP 流量泄漏本地 DNS 并在无法解析时误报 `AddrNotAvailable`。

---

## 2. 四阶段路线图与 PR 2 派工前深化门禁

### 2.1 四阶段总览

| 阶段 | 核心交付物 | 关键删除项与 LOC 目标 | 准出门禁 |
| :--- | :--- | :--- | :--- |
| **PR 1（已批准，Subagent-driven）** | 新建模块目录 `crates/honk-core/src/flow_router/`（`#[cfg(feature = "userspace")]`）；固化 `FlowDns` 与全链路 DNS 后重取世代快照契约；兼容 Clash 与 Native 双模式覆盖；修复 §1 全部缺陷 | 删 `crates/honk-core/src/inbound.rs`（`-740` prod）、`userspace/failover.rs`（`-40` prod）、`userspace` 重复拨号代码及 `honk-provider/server` 全部 15 处垫片；**`honk-core` prod LOC `<= 51,916`** | `ci.yml` 全具名 lane（含 `ebpf` VM、`windows`、`features`、`android-lint`、`ci-ok`）全绿 + `check-arch-limits.py --strict-files` 0 违规 |
| **PR 2（派工前须过 §2.2 全部 9 项深化门禁）** | 合并 `UserspaceState` 与 `PreparedControlPlane` 用户态部分为 `EngineCore`；`BoxRuntime` 落地两阶段 `Reloadable`；`ControlPlane` 收敛为 Unix `EbpfInboundComponent` + 20 行 stub；落地 `S1` 合成槽位与 `secure_fs` | 消除双份状态装配与双份健康检查/NTP/订阅调度；**`honk-core` prod LOC `<= 50,000`** | `ci-ok` 全绿 + Linux Server / Windows 无特权启动单测 + eBPF VM reload 回归全绿 |
| **PR 3（基于 PR 2 深化）** | 在单一 `EngineCore` + 可选 `DatapathCapability` trait 上合并 `honk-clash-api` 与 `honk-native-api`；`honk-native-api/Cargo.toml` 15 个可移植依赖提至顶层；43 个共享 MCP 工具统一路由 | 删 `crates/honk-clash-api/src/userspace.rs` 与 `crates/honk-native-api/src/userspace.rs` 及子模块 | Linux + Windows Native/Clash API 安全与契约单测双绿 + MCP 工具数代码断言绿 |
| **PR 4（收口）** | 合并 `crates/honk-box/src/main.rs` 双入口；`--tun` 收敛为合成 `InboundConfig::Tun`；切断 `server`/`rprx`/`dns_syslog` 对 `core` 依赖并退役 `honk-box/core` feature；合并 Windows 单包；更新三语文档与 `AGENTS.md` | 删 `crates/honk-box/src/core_entry.rs`、`userspace_entry`、`crates/honk-box/src/tun.rs` 及 `core` feature | 全发行包 `BUILD_INFO` 与组合 e2e + AWS 20G `stress-compare.yml`（`>= 3` 次中位数）+ `docs` lychee 全绿 |

### 2.2 PR 2 派工前深化清单（9 项必过门禁）

PR 1 合入后，必须先将以下 **9 项**深化为精确类型签名与顺序契约并通过独立复审，才允许派发 PR 2 实现子代理：

1. **`EngineCore` 与 `EbpfInboundComponent` 无环字段切分表**：逐字段对照 `PreparedControlPlane` 与 `UserspaceState`，钉死 `ResourceBudget`、连接池、`UpstreamPool`、`AliveDialerSet`、`StateDb` 的唯一所有权与 DAG 构造顺序。
2. **`BoxRuntime` 两阶段 `Reloadable` 与 `transaction.rs` 锁序映射**：对齐 `transaction.rs:716-735` 写锁发布顺序，明确用户态 `InboundServer` 热重载策略。
3. **`S1` 合成隐式单节点槽位规格书**：对照保留槽位 `0 Direct | 1 Block | 2+ user groups | 0xFC..0xFF` 钉死保留段编号、跨世代目标名复用算法、容量上限与 `S1_SYNTHETIC_GROUP_LIMIT` 诊断格式。
4. **跨平台 `observe` 与 `honk-platform` `secure_fs` 拆分**：将 `honk_ebpf_runtime::kernel` 隔离至 `native_api_ebpf`；明确 Windows SID DACL / Reparse-point 拒绝 / `LockFileEx` / `ReplaceFileW` 与 Unix 对等契约及作用域 `data_dir` 实例锁。
5. **`gateway.rs` 第 25 行 `#[cfg(test)]` 掩蔽解除与 `< 1,500` 行拆分计划**。
6. **单一 Mode 所有权契约**：统一 Native catalog 身份（`ModeState::native` / `Selection::Target`）与 Clash `SharedModeState` 的跨平台状态机，消除双套模式写入入口。
7. **DNS 运行时与 `EndpointManager` 世代所有权**：明确 DNS generation leases、`ReverseMapping` 跨重载保留语义、各平台默认 DNS（含 Android `223.5.5.5` vs Linux/Windows `Local`）以及 `EndpointManager` 热重载重建/差异更新所有者（现行 `gateway.rs` 仅启动时构造一次）。
8. **Reload 与 Subscription 更新的唯一串行化规则**：统一 `Activation` 队列、`SubscriptionSupervisor` 与用户态 `Sources` 互斥锁，杜绝并发覆盖订阅节点。
9. **`BoxRuntime` 与 `EbpfInboundComponent`（`ControlPlane`）的精确启动、中止回滚（abort）与关闭（drain -> retire -> close）顺序契约**。

---

## 3. PR 1 可执行详细实施计划（Rev 3 定稿，Subagent-Driven）

### 3.1 模块目录结构与可见性锁定（B7 修正）

建立 **`crates/honk-core/src/flow_router/` 模块目录**（在 `crates/honk-core/src/lib.rs` 以 `#[cfg(feature = "userspace")] pub mod flow_router;` 导出）。
**可见性铁律（修复 B7 `private_interfaces` 编译错误）**：由于 `crate::bridged::Bridges`、`crate::observe::Observation` 等内部类型为 `pub(crate)`，除对外暴露给 `honk-box` / `gateway.rs` 的 **`pub struct FlowRouter`** 与 **`pub type ProcessLookupFn`** 外，`FlowSnapshot`、`GenerationStamp`、`FlowStateSource`、`FlowDns`、`SystemDnsFallback`、`SystemResolver` 及其字段一律声明为 **`pub(crate)`**！

```text
crates/honk-core/src/flow_router/
├── mod.rs       # FlowRouter (pub)、ProcessLookupFn (pub)、impl InboundRouter、within_setup_limit；末尾最后一行声明 #[cfg(test)] mod tests;
├── dns.rs       # pub(crate) SystemDnsFallback、SystemResolver seam、FlowDns（B3 Android 修复版）
├── source.rs    # pub(crate) GenerationStamp、FlowSnapshot（含 native_catalog）、FlowStateSource trait
├── decide.rs    # needs_destination_ip、run_resolve_rules、Clash + Native 双模式覆盖（B1）、两阶段按需解析（B2）、Score 选路、bridge_flow
├── dial.rs      # 终端成帧跳判定（含 TrustTunnel/PacketAddr UDP，B4）、Direct（TCP + off-TUN UDP）、Endpoint、ProxyRegistry::dial_ref / dial_udp_*、other_members 回退
├── gateway.rs   # #[cfg(all(unix, feature = "server"))] pub(crate) struct GatewayFlowSource（四锁一致快照 + native_catalog 同步捕获）
└── tests.rs     # #[cfg(test)] 单测集（check-arch-limits.py 自动计 0 prod 行；Unix test_support 用例显式标 #[cfg(unix)]，B8）
```

### 3.2 先行锁定的两大核心契约（Rev 3 修正版）

#### 契约 A：解析器抽象 `FlowDns`（`flow_router/dns.rs`，修复 B3 Android 回归）

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SystemDnsFallback {
    /// 严禁调用无标记 tokio::net::lookup_host（libc NSS）；
    /// 统一走 honk_transport::bootstrap::resolve_with(bootstrap::global(), host)。
    /// Gateway 模式强制使用此项（遵循 .agents/rules/datapath.md）。
    MarkedBootstrap,
    /// 纯用户态模式（无 eBPF 钩子）：
    /// 在默认实现中，当 honk_transport::system_dns::nameservers_beside_tun().is_some() 为真时，
    /// 必须通过显式构造并递归调用 SystemDnsFallback::MarkedBootstrap 分支来委托防环（N2 修复：
    /// 确保无 server feature 的 Windows 构建在 -D warnings 下同样构造 MarkedBootstrap 变体，消除 dead_code 告警）；
    /// 无该列表时调用 tokio::net::lookup_host。
    UserspaceHostOrBesideTun,
}

#[async_trait::async_trait]
pub(crate) trait SystemResolver: Send + Sync + 'static {
    async fn resolve_system(&self, mode: SystemDnsFallback, host: &str) -> std::io::Result<Vec<IpAddr>>;
}

#[derive(Clone)]
pub(crate) struct FlowDns {
    pub(crate) service: Option<honk_dns::DnsService>,
    pub(crate) reverse: Option<honk_dns::ReverseMapping>,
    /// 纯用户态在 cfg.dns == DnsConfig::default() 时为 true；Gateway 恒为 false。
    pub(crate) default_dns_fallback: bool,
    pub(crate) system_fallback: SystemDnsFallback,
    pub(crate) system_resolver: Arc<dyn SystemResolver>,
}
```

**`FlowDns::resolve_for_source(&self, host: &str, src_addr: SocketAddr)` 精确求值顺序（B3 修复）**：
1. 若 `host` 为字面量 IP（含 `[ipv6]`），直接返回，不发网络请求。
2. **当 `self.service` 为 `Some(svc)` 时，永远先查询 `svc.resolve_name_for_source(host, src_addr).await`**（绝不可因 `default_dns_fallback == true` 而跳过 `svc`！在 Android 上，`DnsConfig::default()` 会配置 `223.5.5.5` 为默认上游以规避系统解析器回环进 53 端口拦截，而 `nameservers_beside_tun()` 在 Android 恒返回 `None`；先问 `svc` 才能保证 Android 默认走 `223.5.5.5`）：
   - `Ok(ans)` → 非空返回 `ans.into_addrs()`，空返回 `ErrorKind::AddrNotAvailable`；
   - `Err(err)` 且 **`self.default_dns_fallback || matches!(err.downcast_ref(), Some(PlanError::MissingOriginalDestination))`** → 调用 `self.system_resolver.resolve_system(self.system_fallback, host).await`（N4 说明：桌面默认 `DnsConfig::default()` 自带 `Local` 服务器，由 `DnsService` 内部直接读 hosts + 系统 nameserver，不会返回 `MissingOriginalDestination`——单测不得对默认配置断言 `MissingOriginalDestination`；仅当 `servers` 为空被 `servable_dns` 改写为 `AsIs`、显式配置 `as_is`、或默认配置下 `Local` 失败且 `default_dns_fallback == true` 时落入此回退分支）；
   - 其他 `Err(err)`（即用户显式配置了 `cfg.dns` 且被 `reject` 或上游失败）→ 立即 fail-closed 返回 `io::Error::other(format!("configured DNS failed: {err:#}"))`，**严禁回退 `system_resolver`**。
3. 当 `self.service` 为 `None`（无 DNS 的单测夹具）时：调用 `self.system_resolver.resolve_system(self.system_fallback, host).await`。
4. **注意**：`UserspaceFlowSource` 构造 `FlowDns` 时必须传 `reverse: Some(self.dns_names.clone())`（因为 `UserspaceRouter` 的 `DnsService` 自身内部 mapping 默认未开启，反向映射由跨重载持久化的 `self.dns_names` 持有）；`GatewayFlowSource` 传 `reverse: Some(dns_service.reverse.clone())`。

#### 契约 B：世代一致快照 `FlowSnapshot`、Native Catalog 同步捕获与全 DNS 后重取规则（修复 B1、B2、B7）

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GenerationStamp {
    pub(crate) policy_fingerprint: [u8; 32],
    pub(crate) mode_id: u8,
}

pub(crate) struct FlowSnapshot {
    pub(crate) stamp: GenerationStamp,
    pub(crate) config: Arc<honk_config::Config>,
    pub(crate) router: honk_router::Router,
    pub(crate) groups: Arc<honk_group::group::GroupManager>,
    pub(crate) runtimes: Arc<honk_outbound::runtime::OutboundRuntimeRegistry>,
    pub(crate) endpoints: Arc<honk_endpoint::EndpointManager>,
    pub(crate) bridges: Arc<crate::bridged::Bridges>,
    pub(crate) dns: FlowDns,
    pub(crate) mode: crate::mode::ModeState,
    #[cfg(feature = "native_api")]
    pub(crate) native_catalog: Option<Arc<crate::observe::catalog::CatalogIdentity>>,
    pub(crate) os_resolver: Option<IpAddr>,
    pub(crate) outbound_override: Option<String>,
    pub(crate) needs_process_lookup: bool,
    pub(crate) connect_timeout: Duration,
}
```

**锁序与全链路跨 `await` 重取规则（B1 & B2 修复）**：
1. **`GatewayFlowSource::snapshot()` 同时持锁捕获 `mode` 与 `native_catalog`（B1）**：
   - 严格按 `crates/honk-core/src/control/reload/transaction.rs:722-735` 顺序获取 `router_guard = self.router.read().await` → `config_guard = self.config.read().await`；
   - **在持有 `router_guard` 与 `config_guard` 期间**（同步操作、零 `.await`）：一并读取 `group_manager.read()`、`runtime_registry.read()`、`self.mode.read().clone()` 以及 `#[cfg(feature = "native_api")] self.native.as_ref().map(|n| n.catalog.snapshot())`（与 `handoff.rs:865-875` 一致，确保 `ModeState::Target` 中的节点/组身份与当前 `config` 严格同代），刷新/读取预填充的 `bridges_cache` 后逆序释放锁。
   - **防死锁纪律**：任何调用方严禁在已持有 `router` 或 `config` 读锁的情况下再调用 `source.snapshot().await`。
2. **所有 DNS `.await` 之后的世代重取铁律（B2 修复）**：
   - 热重载提交会立即对旧 `OutboundRuntimeRegistry` 调用 `begin_retirement()` 置 `terminal = true`（`honk-outbound/src/runtime.rs:1426`），此后在旧快照上拨号会直接报 `"outbound runtime generation is shut down"`。因此：
   - **入口时机**：嗅探（`sniff_plan` 仅用一次短快照即释放）与 `process_lookup` 完成后，再取建连入口 `snapshot`。
   - **显式 `action: "resolve"` 查询后**：只要发起了 `>= 1` 次异步 DNS 查询，返回后立即重取 `latest = self.source.snapshot().await`；校验 `latest.stamp == initial.stamp`（同时比对 `policy_fingerprint` **与** `mode_id`），不一致则中止报错 `"the routing rules changed while '<host>' was being looked up"`，一致则切换至 `latest` 继续选路与拨号。
   - **隐式路由前域名解析后**（`!has_resolve_rules()` 且初筛命中 `needs_destination_ip`）：解析 `.await` 返回后，立即重取 `latest = self.source.snapshot().await`，在 `latest` 上填入解析所得 IP 执行最终 `route_action` 与出站选路（若重载后 `latest.router.has_resolve_rules()` 变为 `true`，则在 `latest` 上转入 `run_resolve_rules` 流程一次）。
   - **终端成帧跳域名解析后**（选定 `Direct` / `Bridge` / `Endpoint` / IP-only `Node` 后发起的拨号前 DNS `.await`，N3 修复）：解析返回后**无条件重取 `latest = self.source.snapshot().await`**（不能仅靠 `snapshot.runtimes.is_shutdown()` 触发，因为 `UserspaceRouter::reload` 替换快照时不会对旧 `OutboundRuntimeRegistry` 置 `terminal`）；若 `!Arc::ptr_eq(&latest.runtimes, &snapshot.runtimes) || latest.stamp != snapshot.stamp`：
     - 若此前已携带显式 `action: "resolve"` 结果且 `latest.stamp != snapshot.stamp`，按显式 `resolve` 规则中止报错 `"the routing rules changed while '<host>' was being looked up"`；
     - 否则在 `latest` 上使用已解析地址重新求值选路与拨号，确保 Userspace 与 Gateway 两端在终端跳 DNS 等待期间发生重载时均遵循新世代规则与 `runtimes`。
   - **`tracker.reloads()` 采样点**：在最终用于实际拨号的那个 `FlowSnapshot` 确定前读取 `reloads = tracker.reloads()`（对齐 `userspace.rs:1249`）。

### 3.3 模式覆盖、终端成帧跳与路由拨号细则（B1、B4 与 P2 修正）

1. **Clash + Native 双模式覆盖（`flow_router/decide.rs`，B1 修复）**：
   - 先由 `action` 计算 `base_target`（`!matched` 时应用 `outbound_override`）。若 `action.must || base_target == "block"`，直接保持不变。
   - **当 `#[cfg(feature = "native_api")]` 且 `snapshot.mode.is_native()` 为真时**：
     - 读取 `snapshot.native_catalog`（若为 `None` 则 fail-closed 返回 `Block`）；
     - 匹配 `snapshot.mode.native_override(base_target, action.must, &snapshot.config, &catalog.groups)`：
       - `ModeOverride::Unchanged` → 按 `base_target` 正常解析；
       - `ModeOverride::Direct` → `Direct`；
       - `ModeOverride::Block` → `Block`；
       - `ModeOverride::Group(group_name)` → 按组 `group_name` 走 `GroupManager::dial_plan_for_target`；
       - `ModeOverride::Node(node_id)` → 直接在 `snapshot.config.nodes()` 中按类型化 `node.id == node_id` 取出节点构造 `OwnedTarget::node(node)`（绝不退化为调用会将 `Selection::Target` 强行判成 `"block"` 的 `ModeState::override_outbound`！）。
   - **非 Native 模式时**：调用 `snapshot.mode.override_outbound(base_target, action.must, selection_resolvable)`。
   - **`captured_groups` 统一**：直接使用 `snapshot.native_catalog.as_ref().map(|c| &c.groups)` 传入 `crate::connection_tracker::captured_groups(&selection_chain, &leaf_name, &snapshot.config, native_ids)`，无需在 `FlowRouter` 再单独持有一份 `Observation` 或二次加锁读 `config`。
2. **共享连接池与 Score 选择语义**：
   - 所有 `Node` TCP 拨号统一走 `ProxyRegistry::dial_ref`（禁止 `try_probe_runtime` / `GuardedStream`）。
   - 组选路构造带 `ScoreTarget` 的 `ScoreSelectionContext` 调用 `dial_plan_for_target(&group, &context, None)`，保留 `target.collapse = entry.collapse`，使用 `plan.health_family` 调用 `report_tcp_dial` / `report_udp_dial_failure` / `other_members`。PR 1 明确保持现行两套入站路由一致的 **selection-only Score 语义**（不对裸 TCP/UDP 流调用未配对结算的 `RouteHealthRevision::admit()`）。
3. **终端成帧跳（Terminal Framing Hop）域名预解析表（B4 修复 + `ShadowTLS` 核实）**：
   - 仅当 `node.id == DIRECT_NODE_ID && target.route().is_none()` 时走裸 `Direct`；用户配置的 `type: "direct"` 节点保留在 `Node` 路径经 `ProxyRegistry` 拨号。
   - 终端成帧节点提取规则：若有 `target.route()` 取 `&route.exit`；若为 `Chain` 节点取 `node.chain_hops().last()`；其余（含带 `detour` 的节点）取 `&target.node` 自身。
   - **TCP 需预先经 `snapshot.dns.resolve_for_source` 解析 IP 的终端协议**：`Direct`、`Bridge`（保留全部 IP 顺序尝试，并调 `bridged::refuse_host`）、`Tailscale`、`WireGuard`、`Masque`、`Socks5`（仅 `SocksVersion::V4`）。（注：已核实 `honk-proto-shadowtls/src/lib.rs:81-84`，`ShadowTLS` 为纯 TLS 握手传输封装，不编码目标地址，无需预解析。）
   - **UDP 需预先经 `snapshot.dns.resolve_for_source` 解析 IP（并传 `domain_opt = None`）的终端协议**：上述全部协议 **外加** **`TrustTunnel`**（`_udp2` 帧只编码 IP，不预解析会漏向 `bootstrap::resolve` 绕过 `cfg.dns` `reject`/`hosts`，`honk-outbound/src/proxy/trusttunnel.rs:177-190`）、以及 `packet_encoding == "packetaddr"` 的 **`VLess`**（`VlessUdpEncoding::PacketAddr`）和 **`VMess`**。
4. **TCP + UDP 拨号健康上报过滤与 Tailnet 归属豁免（N5 修复）**：
   - **已退役世代与目标侧拒绝过滤（`flow_router/dial.rs`）**：无论 TCP 还是 UDP，仅在 `!snapshot.runtimes.is_shutdown()` 时上报拨号结果；当拨号失败且 `matches!(dial_failure_scope(error.as_ref()), DialFailureScope::Target | DialFailureScope::LocalRejection)` 时，**严禁调用 `report_tcp_dial` 或 `report_udp_dial_failure`**（目标拒绝连接或本地策略拒绝不代表代理节点故障）。
   - **TCP 与 UDP 统一按 `failure_owner` 检查 Tailnet 豁免（`crates/honk-group/src/group/alternatives.rs`）**：在 `GroupManager` 上新增私有辅助 `fn is_tailscale_node(&self, id: uuid::Uuid) -> bool { self.nodes.get(&id).is_some_and(|n| n.protocol() == NodeProtocol::Tailscale) }`，并在 **`report_tcp_dial`（替换原先仅检查终端 leaf 的逻辑）与 `report_udp_dial_failure`** 的失败分支中统一在取得 `owner = target.failure_owner(error)` 后若 `self.is_tailscale_node(owner)` 为真即直接豁免返回，防止经由 Tailnet 转发的多跳 TCP/UDP 链路误把该 Tailnet 标死。

### 3.4 核心必测用例清单與归属（B1、B2、B4、B8 校准）

- **Task 1（`flow_router/tests.rs`）**：
  1. `flow_dns_asks_service_before_default_fallback_and_never_leaks_on_reject`（B3：断言 `default_dns_fallback: true` 时仍先问 `DnsService` 保护 Android `223.5.5.5`，且 `default_dns_fallback: false` 下 `reject` 绝不漏向 `SystemResolver`）。
  2. `clash_and_native_mode_override_honours_global_direct_and_must_rules`（B1：同时覆盖 Clash `Global`/`Direct` 与 `#[cfg(feature = "native_api")]` Native `Global -> Node(id)`、`Global -> Group`、`Direct` 及 `must`/`block` 终局性）。
  3. `reload_during_implicit_or_terminal_dns_lookup_dials_live_generation`（B2：在隐式路由前 DNS 查询与终端跳 DNS 查询期间触发旧 `OutboundRuntimeRegistry::begin_retirement()` 并切换新快照，断言建连自动升级至新世代成功而非报 `shut down`）。
  4. `resolve_rule_aborts_when_policy_fingerprint_or_mode_changes_mid_lookup`（契约 B：断言 `policy_fingerprint` 或 `mode_id` 变化时安全中止）。
  5. `configured_dns_resolves_ip_only_outbounds_and_blocks_trusttunnel_udp_on_reject`（B4：覆盖 `Direct` / IP-only 出站解析，以及 `TrustTunnel` UDP 在 `cfg.dns` `reject` 规则下 fail-closed 不漏向 `bootstrap::resolve`）。
  6. `udp_domain_matched_before_ip_rules_skips_local_dns_lookup` & `an_unresolved_domain_goes_direct_only_when_no_ip_rule_was_skipped`（TCP + UDP 双栈）。
  7. 迁移自 `inbound.rs` 的 `resolve_rules_route_and_dial_what_they_found`、`an_address_is_routed_by_the_name_dns_answered_it_for`、`proxy_sniff_tests!`，以及 **显式标注 `#[cfg(unix)]`** 的 `inbound_udp_crosses_every_hop_of_its_outbound`（B8：因其依赖 `#[cfg(unix)]` 的 `crate::test_support::routed_udp`，保证 Windows 测试编译全绿）。
- **Task 3（`flow_router/gateway.rs` `#[cfg(test)]`）**：
  8. `concurrent_reload_never_yields_torn_flow_snapshot`（B8：直接针对真实的 `GatewayFlowSource` 四锁实现并发跑 `reload` 写锁切换与 `snapshot()` 读任务，断言永不出现跨世代混配）。

---

### Task 1：新建 `crates/honk-core/src/flow_router/`（不含 `gateway.rs`）与 `GroupManager::report_udp_dial_failure`

**Files:**
- Modify: `crates/honk-group/src/group/alternatives.rs`
- Create: `crates/honk-core/src/flow_router/mod.rs`
- Create: `crates/honk-core/src/flow_router/dns.rs`
- Create: `crates/honk-core/src/flow_router/source.rs`
- Create: `crates/honk-core/src/flow_router/decide.rs`
- Create: `crates/honk-core/src/flow_router/dial.rs`
- Create: `crates/honk-core/src/flow_router/tests.rs`
- Modify: `crates/honk-core/src/lib.rs`（新增 `#[cfg(feature = "userspace")] pub mod flow_router;`）

**Steps:**
- [ ] **Step 1**：在 `crates/honk-group/src/group/alternatives.rs` 新增 `GroupManager::is_tailscale_node` 与 `GroupManager::report_udp_dial_failure`，并同步更新 `report_tcp_dial` 失败分支改按 `failure_owner` 检查 `is_tailscale_node(owner)`（N5）。
- [ ] **Step 2**：在 `flow_router/dns.rs` 与 `flow_router/source.rs` 实现 §3.1/§3.2 的 `pub(crate)` `FlowDns`（`UserspaceHostOrBesideTun` 在有 TUN 时显式构造 `SystemDnsFallback::MarkedBootstrap` 递归委托，N2）与 `FlowSnapshot` / `FlowStateSource`（含 `#[cfg(feature = "native_api")] native_catalog`）。
- [ ] **Step 3**：在 `flow_router/decide.rs`、`flow_router/dial.rs`、`flow_router/mod.rs` 实现完整 `FlowRouter`（含终端跳 DNS 后无条件重取 `latest` 比对 `ptr_eq(&runtimes)` 与 `stamp` N3，以及 `!runtimes.is_shutdown()` + 非 `Target`/`LocalRejection` 健康上报过滤 N5；每文件 `< 400` prod 行，`#[cfg(test)] mod tests;` 置于 `mod.rs` 最后一行）。
- [ ] **Step 4**：在 `flow_router/tests.rs` 实现 §3.4 的用例 1–7（`inbound_udp_crosses_every_hop_of_its_outbound` 及其 `test_support` 导入加 `#[cfg(unix)]`）。
- [ ] **Step 5**：执行 `cargo fmt --all -- --check && python3 ci/check-arch-limits.py --strict-files`，通过独立 Task Reviewer 子代理审查后提交：`TZ=Asia/Tokyo git commit -m "feat(core): add unified FlowRouter module with FlowDns and coherent snapshots"`。

---

### Task 2：将 `UserspaceRouter`（含 `userspace/tailscale.rs` 单测）切换至 `FlowRouter`

**Files:**
- Modify: `crates/honk-core/src/userspace.rs`
- Modify: `crates/honk-core/src/userspace/bridge.rs`
- Modify: `crates/honk-core/src/userspace/inspect.rs`
- Modify: `crates/honk-core/src/userspace/reload.rs`
- Modify: `crates/honk-core/src/userspace/resolve.rs`
- Modify: `crates/honk-core/src/userspace/tailscale.rs`（B6 修复）
- Delete: `crates/honk-core/src/userspace/failover.rs`

**Steps:**
- [ ] **Step 1**：在 `UserspaceState` 中保存 `bridges: Arc<crate::bridged::Bridges>`；实现 `UserspaceFlowSource`（传 `reverse: Some(self.dns_names.clone())`、`default_dns_fallback: state.os_dns_fallback`、`SystemDnsFallback::UserspaceHostOrBesideTun`），在 `UserspaceRouter` 内装配 `flow_router: FlowRouter`。
- [ ] **Step 2**：修改 `UserspaceRouter::interrupt_flows_on_change(&self, groups: &GroupManager, group_configs: &[Group])`，显式接收目标状态的 `group_configs`（因为在 `userspace/reload.rs:85` 中该函数在新 `state` 写入锁之前调用！），将组名映射为 `group.id.to_string()` 调 `self.tracker.snapshot_group`。（已全仓核实：`snapshot_group` 是 `ConnectionTracker` `owner.groups` 的唯一消费者。）
- [ ] **Step 3**：将 `impl InboundRouter for UserspaceRouter` 与 `UserspaceRouter::inbounds(&self)` 委托给 `self.flow_router`；删除 `crates/honk-core/src/userspace/failover.rs` 及 `userspace.rs` / `bridge.rs` 中重复的 `dial_node`、`connect_tcp`、`open_udp_internal`、`grant_bridge`、`within_setup_limit`、`inbounds` 字段（保留 `decide`/`decide_with_meta`/`build_conn_info`/`resolve_outbound_name`/`is_known_resolver`/`effective_outbound` 供 API 检查使用；`userspace.rs` 内 3 处 `resolve_domain_addrs` 单测改走 `FlowDns`）。
- [ ] **Step 4（B6 修复）**：将 `crates/honk-core/src/userspace/tailscale.rs:280-299` 的 `a_failed_dial_does_not_mark_the_tailnet_dead` 从直调已删除的 `router.dial_node(...)` 迁移为通过 `router.open_tcp(&meta, &TargetAddr::Ip(peer)).await` 经 `FlowRouter` 触发 5 次失败拨号并断言 `alive_set` 状态不变；同时在 `userspace.rs` 新增前置域名 `block` 规则下 UDP 零本地 DNS 查询回归单测。
- [ ] **Step 5**：执行 `cargo fmt --all -- --check && python3 ci/check-arch-limits.py --strict-files`（核实 `userspace.rs` prod 行数降至 `~1,000` 左右），通过独立 Task Reviewer 子代理审查后提交：`TZ=Asia/Tokyo git commit -m "refactor(userspace): delegate InboundRouter to unified FlowRouter"`。

---

### Task 3：新建 `flow_router/gateway.rs`、切换 `gateway.rs`、删除 `inbound.rs` 并彻底清理 `honk-provider/server`（B5 & B8 修复）

**Files:**
- Create: `crates/honk-core/src/flow_router/gateway.rs`
- Modify: `crates/honk-core/src/flow_router/mod.rs`
- Modify: `crates/honk-core/src/runtime/gateway.rs`
- Modify: `crates/honk-core/src/lib.rs`
- Delete: `crates/honk-core/src/inbound.rs`
- Modify: `crates/honk-core/src/userspace/tailscale.rs`
- Modify: `crates/honk-provider/src/download_route.rs`
- Modify: `crates/honk-provider/Cargo.toml`
- Modify: `crates/honk-core/Cargo.toml`

**Steps:**
- [ ] **Step 1**：新建 `crates/honk-core/src/flow_router/gateway.rs`（`#[cfg(all(unix, feature = "server"))]`），实现 `GatewayFlowSource`（四锁同时持有期间一并捕获 `mode` 与 `#[cfg(feature = "native_api")] native_catalog`，预填充指针绑定的 `Bridges` 缓存），并在同文件 `#[cfg(test)]` 落地 §3.4 用例 8 `concurrent_reload_never_yields_torn_flow_snapshot`（B8）。
- [ ] **Step 2**：在 `crates/honk-core/src/runtime/gateway.rs` 中将 `mode_state` 初始化与 `control_plane.set_mode_state(mode_state.clone())` 移至 `let box_rt = ...` 之前；扩展 `abort_startup` 接收并关闭 `Option<box_runtime::BoxRuntime>`，并将 `box_rt.start()` 之后到主循环前所有可能提前失败的路径（含 `start_datapath_flags_coordinator`、Native API listener 启动及 Clash API `component.start` 错误分支，约 `gateway.rs:1375-1475`）统一走 `abort_startup` 回滚关闭 `box_rt`；用 `FlowRouter` + `GatewayFlowSource` 替换 `inbound::CoreInboundRouter::new(...)`。
- [ ] **Step 3**：删除 `crates/honk-core/src/inbound.rs` 并移除 `crates/honk-core/src/lib.rs` 中的 `pub mod inbound;`。
- [ ] **Step 4（B5 完整清理清单）**：
  - 将 `crates/honk-core/src/userspace/tailscale.rs:238` 的 `decision.unwrap().outbound_tag == "block"` 改为 `matches!(decision.unwrap().route, honk_provider::download_route::Route::Block)`；
  - 在 `crates/honk-provider/src/download_route.rs` 中完整删除全部 15 处 `feature = "server"` 相关项：`DownloadProxy` 的 `manager` 与 `family` 字段及构造赋值、`Decision` 的 `selection_chain`/`outbound_tag`/`rule_desc`/`dial_addrs` 字段、`InboundRoutingContext` 及其 `impl`、`struct Resolved`、`fn needs_destination_ip`、`Outbounds::inbound_sniff_plan`、`Outbounds::inbound_outbound`、`Outbounds::resolve_inbound`、`Outbounds::decide_inbound`、`DownloadProxy::report_dial`、`DownloadProxy::alternatives`；收拢 `Outbounds::decide_with_inbound` 签名移除 `inbound_ctx` 参数；将 `Tunnel::dial_with_guard` 的门禁由 `#[cfg(any(feature = "tailscale", feature = "server"))]` 改为 `#[cfg(feature = "tailscale")]`（保留供 `crates/honk-core/src/tailscale/mod.rs:262` 调用）；清理失效导入；
  - 从 `crates/honk-provider/Cargo.toml` 移除 `server = []`，从 `crates/honk-core/Cargo.toml` 移除 `"honk-provider/server"`。
- [ ] **Step 5（含显式 `<= 51,916` 校验与零残留 `server` cfg 门禁，N1 修复全 `&&` 串联）**：执行：
  ```bash
  cargo fmt --all -- --check && \
    out=$(python3 ci/check-arch-limits.py --strict-files) && \
    printf '%s\n' "$out" && \
    loc=$(printf '%s\n' "$out" | sed -n 's/^honk-core prod LOC: \([0-9]*\).*/\1/p') && \
    test -n "$loc" && test "$loc" -le 51916 && \
    ! git grep -n 'CoreInboundRouter\|honk-provider/server' crates/ && \
    ! git grep -n 'feature = "server"' crates/honk-provider/
  ```
  通过独立 Task Reviewer 子代理审查后提交：`TZ=Asia/Tokyo git commit -m "refactor(core): replace CoreInboundRouter with unified FlowRouter"`。

---

### Task 4：补充 Changelog 片段、整分支终审与 GitHub Actions 全量 CI 验收

**Files:**
- Create: `changes/single-engine-phase1-flow-router.md`

**Steps:**
- [ ] **Step 1**：新增 `changes/single-engine-phase1-flow-router.md`（`Fixed` 分类：记录网关服务端入站支持 Clash/Native 模式覆盖与配置 DNS 解析、`TrustTunnel`/`PacketAddr` UDP 遵守配置 DNS 规则、以及用户态 UDP 域名路由前免泄漏解析），验证 `python3 .github/ci/changelog.py render >/dev/null && cargo fmt --all -- --check`。
- [ ] **Step 2**：提交 `TZ=Asia/Tokyo git commit -m "docs(changelog): record unified FlowRouter fixes"`，核实 `git log --oneline --first-parent -n 6` 线性历史与 GPG 签名。
- [ ] **Step 3**：派发独立 Whole-Branch Reviewer 子代理按 `.agents/rules/review.md` 对整个 PR 1 diff 终审。
- [ ] **Step 4**：推送分支并在 `.github/workflows/ci.yml` 执行全量验证（先等 PR fast gate 全绿，再加 `ci:full` 标签做单次 `gh run rerun <run-id>` 覆盖 `features`、`windows`、`android-lint`、`smoke`、`aarch64` 与 `ebpf` 真实内核 VM，禁止后台轮询），在 PR 描述记录精确 run URL、各具名 lane 结论及 `honk-core` prod LOC 净降实测值。

---

## 4. PR 2 可执行深化规格与实施计划（基于 `c1ffa60ce`，§2.2 九项必过门禁全量落地）

### 4.0 全局硬约束（绑定 PR 2 全部任务）

1. **零 §2 内核/ABI/NFQUEUE/UDP 端点变更**：`crates/honk-ebpf/`、`crates/honk-ebpf-common/`、`crates/honk-ebpf-runtime/`、`crates/honk-nfqueue/` 与 `crates/honk-core/src/control/udp_endpoint/` **必须保持 100% 零改动**（每任务显式执行 `git diff --exit-code` 校验此 5 个路径）。
2. **零新增第三方依赖**：仅在 `crates/honk-platform/Cargo.toml` 既有 `windows-sys = "0.61"`（`Cargo.lock` 已锁定 `0.61.2`）上启用 `"Win32_Storage_FileSystem"`、`"Win32_Security"`、`"Win32_Security_Authorization"`、`"Win32_System_IO"` 四个内置 feature。
3. **诚实解除双掩蔽并严格压降至 `<= 50,000` prod LOC**：同时解除 `crates/honk-core/src/runtime/gateway.rs`（第 25、55 行）与 `crates/honk-core/src/userspace.rs`（第 45、52 行）顶层 `#[cfg(test)]` 计数截断；最终 `python3 ci/check-arch-limits.py --strict-files` 必须满足 **`honk-core prod LOC <= 50,000`（消除 `WARN:`）且全仓 0 文件 `> 1,500` prod 行**（特别保证 `crates/honk-router/src/lib.rs` 维持在 `1,449 <= 1,500` 行）。

---

### 4.1 §2.2 九项必过门禁精确规格

#### 门禁 1：`EngineCore` 与 `EbpfInboundComponent` 无环字段切分表及 9 步 DAG 构造顺序

**跨平台依赖前提（修复非 `userspace` feature 构建边界）**：
- 在 `crates/honk-core/Cargo.toml` 中将 `honk-inbound = { workspace = true, default-features = false }`、`honk-endpoint.workspace = true` 与 `jiff.workspace = true` 提升为顶层无条件 `[dependencies]`（保留 `userspace = ["honk-service/ssmapi"]` 兼容至 PR 4），并在 `crates/honk-core/src/lib.rs` 解除 `flow_router`、`bridged`、`flow_sniff` 的 `userspace` 条件门禁，确保 `ci.yml` 的 `features-boundaries`（`--no-default-features --features dns_syslog`）与 `features-check`（`--no-default-features --features ebpf,native_api_ebpf,rprx`）均可无条件编译 `EngineCore`。
- 在 `crates/honk-core/src/engine/budget.rs` 定义跨平台预算常量（`MAX_UDP_CLIENT_QUERIES = 1536`、`MAX_ENDPOINTS`、`MAX_REPLY_SOCKETS_PER_ENDPOINT`，并在 `#[cfg(all(unix, test))]` 下用 `const` 断言与 `control::{dns_control, udp_endpoint}` 完全相等）；将 `StateTick`/`init_cache_db`（`control/cache.rs`）与 `QuicScoreProbeTarget::new`（`control/probers.rs`）通过可选回调 `DegradationReporter = Arc<dyn Fn(&'static str, String) + Send + Sync>` 与 `honk_ebpf_runtime::degradations` 解耦。

| 资源 / 字段 | 唯一所有者 | 精确 Rust 类型 | 所有权与线程安全说明 |
| :--- | :--- | :--- | :--- |
| `resource_budget` / `dns_socket_budget` | `EngineCore` | `ResourceBudget`, `honk_dns::transport::DnsSocketBudget` | Unix 调 `raise_nofile_rlimit()`；Windows 默认按 `8192` FD 等效预算与主机内存计算。 |
| `state_db` / `cache_db` / `mode_db` / `state_tick` | `EngineCore` | `Option<Arc<StateDb>>`, `Option<Arc<CacheDb>>`, `Option<Arc<CacheDb>>`, `parking_lot::Mutex<Option<StateTick>>` | 统一由 `honk_platform::secure_fs` 保护 `<data_dir>/state/honk.db`。 |
| `reload_lock` | `EngineCore` | `tokio::sync::Mutex<()>` | 配置重载、订阅合并、远程规则集刷新、网络变更与运行时 Mode 写入的**唯一异步串行锁**。 |
| `router` / `config` / `started_config` | `EngineCore` | `Arc<tokio::sync::RwLock<Router>>`, `Arc<tokio::sync::RwLock<Arc<Config>>>`, `Arc<Config>` | 锁序固定为 `router -> config`，对齐 `transaction.rs:722-723`。 |
| `group_manager` / `runtime_registry` / `endpoints` | `EngineCore` | `SharedGroupManager`, `SharedRuntimeRegistry`, `SharedEndpointManager`（`Arc<parking_lot::RwLock<Arc<EndpointManager>>>`） | 位于 `router -> config` 下游，同步锁内禁止 `.await`。 |
| `published_view` | `EngineCore` | `parking_lot::RwLock<Arc<PublishedEngineView>>` | **同步一致性读视图**：聚合 `(Arc<Config>, Router, Arc<GroupManager>, Arc<OutboundRuntimeRegistry>, Arc<EndpointManager>, Arc<Bridges>, [u8; 32], u64)`，在 Phase-3 持写锁期间同步原子替换，供 `UserspaceRouter` 兼容外观在 Tokio 异步上下文中 `O(1)` 同步无 panic 读取。 |
| `proxy_registry` / `connection_pool` / `connection_tracker` / `stats` | `EngineCore` | `Arc<ProxyRegistry>`, `Arc<ConnectionPool>`, `Arc<ConnectionTracker>`, `Arc<StatsManager>` | 进程级存活；重载提交后 `ConnectionPool::retire_generation` 淘汰旧世代。 |
| `alive_set` / `quic_score_target` | `EngineCore` | `Arc<AliveDialerSet>`, `Option<Arc<QuicScoreProbeTarget>>` | 一次性绑定读取 `EngineCore` 活锁的跨平台 `ProxyHttpProber` 与 `ProxyUdpProber`（删除 `userspace/health.rs`）。 |
| `dns_provider` / `dns_service` / `dns_cache` / `dns_resolver` | `EngineCore` | `Arc<DnsServiceProvider>`, `DnsService`, `Arc<tokio::sync::Mutex<DnsCache>>`, `Arc<DnsResolver>` | 全平台统一采用 `DnsService::with_provider`；`dns_service.reverse` 为跨重载唯一 `ReverseMapping`。 |
| `mode_controller` | `EngineCore` | `Arc<ModeController>` | 单一异步 Mode 状态机，与 `DatapathFlagsHandle` 及 Clash API 共享同一 `SharedModeState`（`Arc::ptr_eq`）。 |
| `authorizations` / `diagnostics` | `EngineCore` | `Arc<parking_lot::Mutex<SubscriptionAuthorizations>>`, `SharedDiagnostics` | 跨重载 `(Uuid, u64)` 订阅版本围栏（门禁 8）。 |
| `native` / `configuration` | `EngineCore` | `Option<Arc<crate::observe::Observation>>`, `#[cfg(feature = "native_api")] Option<Arc<AcceptedSources>>` | `native_api` 启用时全平台共享同一 `Observation` 与 `Catalog`。 |
| `tailscale` | `EngineCore` | `#[cfg(feature = "tailscale")] parking_lot::RwLock<Option<Arc<TailscaleManager>>>` | 进程级存活（`tailscale` 配置变更保持 restart-required）。 |
| `flow_router` | `EngineCore` | `FlowRouter`（内部持有 `Arc<EngineFlowSource>`） | 统一替代 `GatewayFlowSource` 与 `UserspaceFlowSource`。 |
| `ebpf`, `udp_pool`, `sniffer_pool`, `tcp_sniff_neg_cache`, `tcp_flow_pins`, `drain_tracker`, `janitor_telemetry`, `retirement`, `concurrency_limit`, `udp_concurrency_limit`, `outbound_id_map`, `active_routing_plan`, `datapath_flags`, `pending_udp_verdicts`, `nfqueue_prebind`, `iface_watcher`, `vpn_watcher`, `dns_controller`, `dns_audit`, `udp_warm_*`, `selector_warm_*`, `degradations` | `EbpfInboundComponent`（Unix `ControlPlane`） | `ControlPlane { core: Arc<EngineCore>, ... }` | `ControlPlane` 通过 `self.core` 访问全部可移植状态，彻底删除双份 `Arc<RwLock<...>>` 字段。 |

**9 步无环 DAG 构造顺序（`EngineCore::build`）**：
1. `ResourceBudget` + `DnsSocketBudget`；
2. `StateDb`（`honk_platform::secure_fs` + `open_state_db_with_reporter` / `claim_state`）+ `SubscriptionStore`；
3. `SubscriptionSupervisor::prepare(&mut cfg)` → `cfg.assemble(resolve_group_filters)` → `prepare_remote_rule_sets(&mut cfg)`；
4. `SharedMatchers` → `Router` → `ProxyRegistry` → `DnsCache` → `DnsRouter` → `UpstreamPool`（运行时/组/路由槽初始未绑定）→ `DnsForwarder`；
5. `AliveDialerSet` → `GroupManager::with_alive_set` → 回填 `alive_set.set_score_feedback_factory` 与 `install_url_member_resolver`（打破 `AliveDialerSet <-> GroupManager` 环）；
6. `OutboundRuntimeRegistry::build_reusing_with_dial_ceiling` → `bind_transport_quality` → `activate_background_dial_admission` → 回填 `UpstreamPool`（`set_runtime_generation`、`set_group_manager`、`set_traffic_router`）；
7. `DnsRuntime` → `DnsServiceProvider` → `DnsService::with_provider`（`reverse.set_enabled(cfg.dns.reverse_mapping)`）→ `DnsResolver` → 回填 `alive_set.set_resolver`、`urltest::set_urltest_resolver`、`bootstrap::set_node_host_resolver`；
8. `ConnectionPool`、`ConnectionTracker`、`StatsManager`、`EndpointManager`、`CacheDb`/`StateTick`（恢复 Selector 选择与测速样本）、`Observation`（`Catalog`）、`ModeController`、初始 `PublishedEngineView`、`ProxyHttpProber` + `ProxyUdpProber`、断流与节点死亡回调；
9. `EngineFlowSource`（持有内部 `Arc<EngineStateHandles>`，避免 `EngineCore <-> FlowRouter` `Arc` 自环）→ `FlowRouter`。

---

#### 门禁 2：`BoxRuntime` 两阶段 `Reloadable`、`transaction.rs:722-735` 锁序映射与 `InboundServer` 热重载策略

**两阶段热重载 Trait 契约（`crates/honk-adapter/src/lib.rs`）**：
```rust
pub type PostCommitTask = std::pin::Pin<Box<dyn Future<Output = ()> + Send + 'static>>;

#[async_trait::async_trait]
pub trait PreparedReload: Send {
    /// Phase 3 写锁内同步无失败指针切换（严禁 .await）；返回可选的 Phase 4 锁外异步清理/同端口重绑任务。
    fn commit(self: Box<Self>) -> Option<PostCommitTask>;

    /// 重载被拒绝或中止时，异步回滚销毁 Phase 1 预创建的监听套接字与端点任务。
    async fn rollback(self: Box<Self>);
}

#[async_trait::async_trait]
pub trait Reloadable: Lifecycle {
    async fn prepare_reload(
        &self,
        current: &honk_config::Config,
        next: &honk_config::Config,
    ) -> anyhow::Result<Option<Box<dyn PreparedReload>>>;
}
```

**Prepare → Fence → Commit 11 把锁严格拓扑序 → Post-Commit / Rollback**：
1. **外层串行化**：`let _guard = core.reload_lock.lock().await;`
2. **Phase 1（无写锁 `prepare`）**：校验候选配置与统一跨平台 `restart_required_fields`（覆盖 `inbounds.tun`、`certificate_providers` 及非 `api`/`mcp` `services`）；构建新 `Router`、`GroupManager`、`OutboundRuntimeRegistry`、`DnsForwarder`/`UpstreamPool`/`DnsRuntime`（若 Tailscale 已启用则同步 `new_upstream_pool.sync_tailscale_handles(...)`）、可选 eBPF `RoutingPushPlan`（含 `S1` 槽位），并调用 `box_rt.prepare_reload(&current_cfg, &next_cfg).await?`（若第 `i` 个组件失败，`BoxRuntime` 立即逆序 `i-1..=0` 执行 `rollback().await` 并返回 `Rejected`，现役世代零抖动）。
3. **Phase 2（Unix eBPF 数据面围栏）**：`fence_nfqueue` → `drain.start_rejecting()` → 排空挂起 UDP 裁决与初始化器；失败则调 `prepared_box.rollback().await` + `restore_datapath_flags_after_rejected_reload`。
4. **Phase 3（原子提交——严格对齐 `transaction.rs:722-735` 自顶向下加锁序）**：
   1) `router_guard = core.router.write().await`（`tokio::sync::RwLock`）
   2) `config_guard = core.config.write().await`（`tokio::sync::RwLock`）
   3) `mode_pub = core.mode_controller.prepare_publication(replaces_sources).await`
   4) *(仅 Unix eBPF)* `ebpf_guard = cp.ebpf.write().await`
   5) *(仅 Unix eBPF)* `proj_pub = cp.dns_controller.prepare_projection_publication()`
   6) `group_guard = core.group_manager.write()`（`parking_lot::RwLock`，`!Send`，此行以下严禁 `.await`！）
   7) *(仅 Unix eBPF)* `outbound_guard = cp.outbound_id_map.write()`（`parking_lot::RwLock`）
   8) *(仅 Unix eBPF)* `plan_guard = cp.active_routing_plan.write()`（`parking_lot::RwLock`）
   9) `runtime_guard = core.runtime_registry.write()`（`parking_lot::RwLock`）
   10) `endpoints_guard = core.endpoints.write()`（`parking_lot::RwLock`）
   11) `published_guard = core.published_view.write()`（`parking_lot::RwLock`）
   - 最后一个可失败步骤：*(仅 Unix eBPF)* `open_group_connectivity` + `ebpf_guard.publish_routing_plan`（`transaction.rs:797`）。若失败：逆序释锁、执行 `prepared_box.rollback().await` 并恢复数据面标志返回 `Rejected`。
   - 锁内无失败同步切换：提交 `dns_provider` 新世代，替换 `runtime_guard`、`group_guard`、`endpoints_guard`、`router_guard`、`config_guard`、`*published_guard = Arc::new(next_view)`、`policy_fingerprint`、`authorizations.publish`、`diagnostics`、`mode_pub.commit()`，并调用 `let post_box_tasks = prepared_box.commit()`；随后按 `11..=1` 逆序释放全部写锁。
   - `EngineFlowSource::snapshot(&self)` 严格按前缀顺序获取读锁：`router.read().await` → `config.read().await` → `{ group_manager.read(), runtime_registry.read(), endpoints.read(), mode_controller.snapshot(), native_catalog, bridges_cache }`，彻底杜绝锁序反转。
5. **Phase 4（锁外退役与恢复）**：执行 `post_box_tasks`（关闭被移除的入站监听/端点、完成同端口监听平滑换绑）、`connection_tracker.close_after_reload`、`old_registry.begin_retirement()`、`connection_pool.retire_generation` 并重开 NFQUEUE / `DrainTracker`。

**用户态 `InboundServer` 按条目差异热重载策略（`honk-inbound` + `InboundComponent`）**：
- `InboundConfig::Tun` 与 `InboundConfig::Ebpf` 的增删改统一由 `restart_required_changes` 拒绝（报 `inbounds.tun` / `inbounds`）。
- `InboundComponent` 在 `start` 与 `prepare_reload` 入口均先调用共享辅助函数 `resolve_inbound_certificate_providers(&next.inbounds, &cert_providers)` 解析 TLS 证书路径。
- 非 TUN、非 eBPF 入站在 `InboundServer` 内拆分为独立条目 `RunningInbound { config: InboundConfig, listen: SocketAddr, netns: Option<Arc<str>>, tasks: Vec<JoinHandle<()>>, shutdown_tx: watch::Sender<bool> }`：
  - **配置未变（`old == new`）**：原位保留监听，零端口重绑、零断流；
  - **新增或改绑到空闲 `(listen, netns)`**：在 Phase 1 `prepare_reload` 直接完成端口绑定与启动（端口占用或证书错误立即回滚拒绝重载，不影响现役监听）；
  - **在原条目腾出的同一 `(listen, netns)` 上修改认证/协议参数**：Phase 1 完成配置与 TLS 证书校验，Phase 4 `PostCommitTask` 先中止并等待旧 accept 任务释放套接字后立即绑定新监听（已建立连接运行在独立 relay task 上不断连）；
  - **移除条目**：在 Phase 4 `PostCommitTask` 中止并等待任务退出。

---

#### 门禁 3：`S1` 合成隐式单节点 BPF 槽位规格书

1. **BPF `u8` 槽位分区（`crates/honk-ebpf-common/src/lib.rs:367-402`，`honk-ebpf*` 零改动）**：
   - `0x00`：`Direct`；`0x01`：`Block`；
   - `0x02 .. 0x02 + G`（`G = config.group_count()`）：用户显式声明的出站组（保持声明顺序）；
   - `0x02 + G .. 0x02 + G + S`：`S1` 合成单节点槽位，按需分配给 `routing.rules[*].outbound` 或 `routing.default_outbound` 直接引用的去重裸 `Node` 名称（排除 `direct`、`block`、`Tailscale` 与 `Bridge`；`config.endpoints` 中的 `Endpoint` tag 在 `compile_routing_plan` 中映射为 `OutboundIndex::ControlPlaneRouting = 0xFD`，与 `Tailscale` 对齐）；
   - `0xFC..=0xFF`：`MustRules (0xFC)`、`ControlPlaneRouting (0xFD)`、`LogicalOr (0xFE)`、`LogicalAnd (0xFF)`。
2. **容量上限与脱敏 `S1_SYNTHETIC_GROUP_LIMIT` 诊断契约**：
   - 硬容量上限：`USER_SLOTS = 250`（`0xFC - 2`），要求 **`G + S <= 250`**。
   - 当 `config.has_ebpf_inbound()` 为真且 `G + S > 250` 时，`Config::validate_references_detailed`（`crates/honk-config/src/config/validate.rs`）与 `compile_routing_plan_with_previous` 均通过 `config_validation_error`（强制 `SafeValue::Redacted`，绝不在 `DetailedDiagnostic.value` 回显原始目标名，严守 `detailed_diagnostics.rs:132` 脱敏不变量）报错：
     `code = "S1_SYNTHETIC_GROUP_LIMIT"`，`setting = "<routing.rules[i].outbound|routing.fallback>"`，`message = "eBPF routing slot limit exceeded: <G> groups + <S> direct-node targets exceed maximum 250 slots (2..=251)"`。
   - 离线校验 `crates/honk-native-api/src/gateway/offline/admission.rs:31` 仅在 `config.has_ebpf_inbound()` 为真时调用 `ControlPlane::compile_routing_plan`，确保纯用户态配置不受 250 槽位上限限制；同步更新 `crates/honk-config/src/config.rs:1588` 既有 `test_validate_rejects_bare_node_outbounds` 单测。
3. **紧凑索引与跨世代槽位复用算法（`compile_routing_plan_with_previous` & `plan_matches_effective_slots`）**：
   - `honk-ebpf-runtime` 的 `RoutingPushPlan::group_name(slot)` 与 `ActiveRoutingPlan` 均按 `index = usize::from(slot - 2)` 对 `plan.group_slots` 做 `0`-based 紧凑索引，因此 `plan.group_slots` 必须保持紧凑长度 `G + S`（`slot == 2 + index`）。
   - 当上一世代 `prev_plan` 的显式组数 `prev_G == G` 时，所有在新世代仍被引用的 `S1` 目标名若其旧索引 `idx` 满足 `G <= idx < G + S`，**原位保留同一 `idx`（`slot = 2 + idx`）**；新增 `S1` 目标名按规则首次引用顺序确定性填入 `G .. G + S` 空缺槽位。槽位易主或收缩时，既有 `ActiveRoutingPlan::publish` 自动推进 `slot.owner_since` 与 `slot.minimum = generation` 围栏旧世代冷 UDP 包。
   - 在 `transaction.rs:306` 以 `honk-core` 辅助函数 `plan_matches_effective_slots(&old_plan, &new_config)` 替代只比对显式组的 `old_plan.matches_group_slots(&new_config_groups)`，确保 `S > 0` 时无变更重载仍走 `ReloadOutcome::Noop` 快速路径（`transaction.rs:337`）与路由状态复用（`transaction.rs:489`）。
4. **用户态 6 类消费点全覆盖（零污染 `Config.groups` / `GroupManager`，零改动 `honk-ebpf*`）**：
   - `compile_routing_plan_with_previous`（`control/mod.rs`）：产出紧凑 `plan.group_slots`（`G + S`）；仅在调用 `KernelTraceDictionary::prepare` / `fits` 时构造附加了 1 节点合成 `Group` 描述的临时 `Cow<Config>`，使内核流追踪无需修改 `honk-ebpf-runtime/src/kernel.rs` 即可解码 `S1` 槽位名；
   - `outbound_index_to_name`（`handoff.rs:778`）、`pin_tcp_dns_route`（`connection/tcp.rs:68`）与 `probe_unavailable_group`（`connection/tcp.rs:57`）：统一通过 `active_routing_plan.read().plan.group_name(slot)` 反查名称，允许 `S1` 裸节点经 `resolve_outbound_plan_for_target` 产出单节点拨号计划，并在不可达时触发 `alive_set.notify_check_tcp(node.id)`；
   - `check_udp_group`（`handoff.rs:96`）、`committed_udp_slot_owner`（`handoff.rs:587` 及 `udp_ingress.rs:460`）与 `staged_udp_outbound`（`handoff.rs:647-677`）：同时认可 `GroupManager` 与 `active_routing_plan` 中的 `S1` 裸节点（修复 `must` UDP/53 走 `S1` 槽位被丢弃的问题，并在 `staged_udp_outbound` 中优先返回 `S1` 槽位而非短路退回 `0xFD`）；
   - `connection/udp.rs:290,331,469` 与 `control/reload/mod.rs:141,188`：在 `OutboundConstraint::Group` 下放行 `active_routing_plan` 登记的 `S1` 裸节点（避免冷/分阶段 UDP 误判 `PacketRejection::Cancelled`），并在 `resolve_outbound_plan_for_target` 中为 `S1` 裸节点保留与单叶组一致的 sole-TCP-leaf 恢复拨号例外；
   - `transaction.rs:747,878`、`lifecycle.rs:1331`、`reload/connectivity.rs` 与 `OutboundHealthPublisher::publish`（`control/runtime.rs:199`）：将 `transition_group_count` 修正为 `plan_guard.plan.group_slots.len().max(new_plan.group_slots.len())`；`group_connectivity_snapshot` 改收 `&RoutingPushPlan`，将 `S1` 裸节点纳入 `health_registrations` 与 `OutboundHealthIndex`，并向 `OUTBOUND_CONNECTIVITY_MAP` 发布其 6 维 `(TCP/DnsUdp/DataUdp x IPv4/IPv6)` 连通性位。

---

#### 门禁 4：跨平台 `observe`、`native_api_ebpf` 拆分与 `honk-platform::secure_fs` 契约

1. **兼容全量 CI 矩阵的 `native_api` / `native_api_ebpf` 拆分**：
   - `crates/honk-ebpf-runtime/` 保持 **0 改动**；
   - `crates/honk-core/Cargo.toml`：`native_api` 仅保留跨平台依赖（`honk-dns/native_api`、`honk-provider/native_api`、`honk-group/{flow_observation,owned_tasks}`、`honk-outbound/{flow_observation,owned_tasks}`、`honk-router/native_api`），新增 `native_api_ebpf = ["native_api", "honk-ebpf-runtime/native_api"]` 并纳入 `default`；
   - `crates/honk-native-api/Cargo.toml:16`：`gateway = ["honk-core/native_api", "honk-core/native_api_ebpf"]`；
   - `crates/honk-box/Cargo.toml:34`：`native_api = ["dep:honk-native-api", "honk-core/native_api"]`，新增 `native_api_ebpf = ["honk-core/native_api_ebpf"]`（由于 `core` 激活 `"honk-native-api?/gateway"`，`smoke`、`ci/build-android.sh`、`build.yml` 与 `Justfile` 的 `--features core,ebpf,...,native_api` 自动获得 `honk-core/native_api_ebpf`，零命令破坏）；
   - `.github/workflows/ci.yml`（`features-check` 直接测 `-p honk-core --no-default-features` 处改为 `ebpf,native_api_ebpf` 并新增 `--features userspace,native_api,rprx` 跨平台编译检查；`windows` lane 为 `honk-core` 增加 `native_api`）与 `.github/ci/prepare-kernel-test-bins.sh:13` 同步更新；
   - 移除 `crates/honk-core/src/observe.rs:13` 零调用的 `pub use honk_ebpf_runtime::kernel;`，解除 `crates/honk-core/src/lib.rs:18` `pub mod configuration;` 的 `#[cfg(unix)]`，将 `control/` 内 `KernelTraceDictionary` / `CapturedKernelRoute` 调用点收拢至 `#[cfg(all(unix, feature = "native_api_ebpf"))]`。
2. **`crates/honk-platform/src/secure_fs/`（`mod.rs`、`unix.rs`、`windows.rs`）跨平台安全文件原语**：
   - **Symlink / Reparse-point 拒绝**：Unix 全路径/子项 `O_NOFOLLOW`；Windows 以 `CreateFileW(..., FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS, ...)` 打开并经 `GetFileInformationByHandle` 拒绝 `dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0`。
   - **语言无关保护态 SID DACL**：Windows 严禁使用本地化账户字符串（如 `"Administrators"`），统一通过 `OpenProcessToken` + `GetTokenInformation(TokenUser)` 与 `CreateWellKnownSid(WinLocalSystemSid / WinBuiltinAdministratorsSid)` 构造 SID，设置 `PROTECTED_DACL_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION` 切断 `%TEMP%`/`ProgramData` 继承，仅授予该 3 个 SID `GENERIC_ALL`（目录含 `OBJECT_INHERIT_ACE | CONTAINER_INHERIT_ACE`）；`GetSecurityInfo` 校验拒绝任何外部 SID ACE（支持与 Unix `0o700`/`0o600` 对等的 `tighten` 收紧）。
   - **打开后身份与重解析点复核（`FileIdentity`）**：Unix 比对 `(st_dev, st_ino)`；Windows 比对 `(dwVolumeSerialNumber, file_index)` 并强制复核 `!FILE_ATTRIBUTE_REPARSE_POINT`（显式弥补 SQLite Windows VFS 忽略 `SQLITE_OPEN_NOFOLLOW` 的缺口）。
   - **高偏移哨兵 `FileLock`（解决 Windows 强制字节锁冲突）**：Unix 使用 `Flock<File>`；Windows 以 `FILE_SHARE_READ | FILE_SHARE_WRITE`（不含 `FILE_SHARE_DELETE`）打开 `<dir>/.honk.lock` 或 `<data_dir>/run/honk-userspace.lock`，对高偏移哨兵字节 `0xFFFF_FFFF_0000_0000`（长度 `1`）调用 `LockFileEx(LOCKFILE_FAIL_IMMEDIATELY [| LOCKFILE_EXCLUSIVE_LOCK])`，在互斥并发锁获取的同时保留偏移 `0..64` 无强制读锁，供其他进程读取持有者 PID。
   - **原子替换与防覆盖创建**：Unix 写同目录 `0o600` 临时文件 + 权限继承 + `fsync` + `renameat` / `renameat2(RENAME_NOREPLACE)` + 目录 `fsync`；Windows 写保护态 DACL 临时文件 + `FlushFileBuffers` + `ReplaceFileW(..., REPLACEFILE_IGNORE_MERGE_ERRORS)`（保留目标文件既有 DACL；目标不存在时回退 `MoveFileExW(..., MOVEFILE_REPLACE_EXISTING)`），防覆盖创建走 `MoveFileExW(..., 0)`。
   - **统一 `StateDb` 与 `SubscriptionSupervisor`**：将 `crates/honk-provider/src/state.rs` 与 `state/startup.rs` 统一至 `secure_fs`，将 `state/import.rs`（`LegacyFile`）与 `subscription/store.rs`（`LegacySubscriptionStore`）的旧版迁移器标为 `#[cfg(unix)]`（非 Unix 提供空桩），删除 `crates/honk-provider/src/state/non_unix.rs`；同时移除 `crates/honk-provider/src/subscription.rs` 中全部 5 处 `unix` 门禁（`mod network` 与 `new_owned`/`SubscriptionHttp::Owned` 改为 `#[cfg(feature = "native_api")]`；`pause_network`、`persist_content`、`fetch_and_store*`、`route::{failure_code, failure_stage}`、`store`/`supervisor` 改为无条件导出，删除重复的 `#[cfg(not(unix))] pub fn prune_bodies`）。

---

#### 门禁 5：`gateway.rs` 与 `userspace.rs` 掩蔽解除、`< 1,500` 行拆分及 `<= 50,000` LOC 实测台账

- **双文件顶层 `#[cfg(test)]` 掩蔽彻底解除**：
  - `crates/honk-core/src/runtime/gateway.rs`：移除第 25–28 行（`RotatingLogFile`）与第 55–56 行（`open_state_db`）两处顶层 `#[cfg(test)]`（统一改为无条件 `pub(crate) use`），并将 `gateway.rs`（真实 1,730 行）拆分为 `engine/build.rs`、`runtime/ebpf_component.rs`、`box_runtime.rs` 与 `~850` 行的 `runtime/gateway.rs`（`< 1,500` 行）。
  - `crates/honk-core/src/userspace.rs`：将第 45 行 `#[cfg(test)] mod bridge;` 与第 52 行 `#[cfg(test)] mod resolve;` 移至文件最末尾（避免精简后的 `~320` 行兼容外观被截断为 44 行）。
- **无环叶模块归位与 `ci/check-arch-limits.py` 精确行数预算台账**：

| 变更项 | 计入 `prod_lines()` 变化 | 累计行数 |
| :--- | ---: | ---: |
| 当前基线（PR #347 `c1ffa60ce`） | — | `51,011` |
| 解除 `runtime/gateway.rs`（第 25、55 行）与 `userspace.rs`（第 45、52 行，精简为 ~320 行外观）掩蔽 | `+1,982` | `52,993` |
| 将无状态协议嗅探 `sniffing.rs` [399] + `control/{quic [501], packet_sniffer [685], tcp_sniff [188]}` 下沉至 `crates/honk-router/src/sniff/`（`honk-router/src/lib.rs` 仅加一行 `pub mod sniff;` 保持 `1,449 <= 1,500`；`bridged.rs` 与 `flow_sniff.rs` 留在 `honk-core` 以保持 `honk-dns -> honk-router` 无环），`honk-core` 原路径 `pub use` 重导出 | `-1,758` | `51,235` |
| 将零反向依赖的 `stats/{mod [293], udp [587], outbound [181], warm [133]}` [1,194] 与 `ntp.rs` [244] 下沉至 `crates/honk-provider/`（在 `honk-adapter` 新增 3 行 `BarePoolProbe` trait 解耦 `ConnectionPool`，并将 `update_udp_nfqueue_*_stats` 改为原始整数参数），`honk-core` 原路径 `pub use` 重导出 | `-1,430` | `49,805` |
| 将 `runtime/process.rs` 实例锁辅助与 `prepare_runtime_data_dir` 收拢至 `honk-platform::secure_fs` | `-120` | `49,685` |
| 将 `experimental/mode.rs` 内联测试（第 353 行辅助与第 729–1152 行 `#[cfg(all(unix, test))]`）移至文件末尾 `#[cfg(test)] mod tests`（计入 `ModeController` 新增后净值） | `-260` | `49,425` |
| 删除 `flow_router/gateway.rs` [-135]、`userspace/{health,reload,reload_check,tailscale}.rs` [-539]、`control/bootstrap.rs` 重复 `PreparedControlPlane`/`ControlPlane::new` [-250]、`box_runtime.rs` 旧 `SubscriptionRefresh`/`HealthCheck`/`Tailscale` 组件 [-230] | `-1,154` | `48,271` |
| 新增 `engine/{mod,budget,build,reload,flow_source}.rs` [+720]、`BoxRuntime` `Reloadable` + `ebpf_component.rs` + `ebpf_stub.rs` [+220]、`S1` 控制面接线 [+160] | `+1,100` | **`~49,371` (`<= 50,000`)** |

---

#### 门禁 6：单一 Mode 所有权契约（异步 `ModeController`）

- `ModeController`（`crates/honk-core/src/experimental/mode.rs`）是 `SharedModeState` 的**唯一所有者与写入入口**（与 Unix `DatapathFlagsHandle` 及 Clash API 共享同一 `SharedModeState` `Arc`）：
  - **启动初始化**：当 `cfg!(feature = "native_api") && config.experimental.native_api.enabled` 时，在**全平台**统一初始化 `ModeState::native(modes)`（`Rule`、`Selection::Target(None)`、`ModeSource::Config`）并挂载 `Observation.catalog`；否则从 `mode_db`（`CacheDb`）恢复 `clash_mode` 与 `clash_global`，构造时立即调用 `honk_adapter::publish_mode_id(mode_id)`。
  - **异步串行写入（统一在 `EngineCore.reload_lock` 保护下执行）**：
    1) `pub async fn apply_clash_mode(&self, mode: &str, cfg: &Config, endpoints: &EndpointManager) -> Result<ModeState, ModeMutationError>`：大小写不敏感匹配 `modes`；Native 模式下切入 `"Global"` 时若目标为空则自动选取首个 catalog 组或首个节点，仍不可用返回 `ModeMutationError::Unavailable`（`503`）；等待可选 Unix `DatapathFlagsHandle` 写 BPF map（失败回滚）；更新 `SharedModeState` + `publish_mode_id`；非 Native 模式持久化 `CacheDb`；挂载 `Observation` 时发布 `"runtime.updated"` SSE 事件。
    2) `pub async fn apply_global_selection(&self, selection: String, cfg: &Config, endpoints: &EndpointManager) -> Result<ModeState, ModeMutationError>`：未重名遮蔽时规范化 `"DIRECT" -> "direct"`、`"REJECT" -> "block"`；校验 `groups ∪ nodes ∪ endpoints ∪ builtins`；同步更新可选 `DatapathFlagsHandle`（`Global + direct` 切换 `DATAPATH_FLAG_OFFLOAD_ALL`）、`SharedModeState`、`publish_mode_id`、`CacheDb` 与 `"runtime.updated"` 事件。
    3) `pub async fn prepare_publication(&self, replaces_sources: bool) -> PreparedModePublication`：在配置源激活重载（`replaces_sources && is_native()`）的 Phase-3 提交中全平台原子重置回 `ModeState::native(modes)`；订阅合并（`replaces_sources == false`）保持现役运行模式。

---

#### 门禁 7：DNS 运行时与 `EndpointManager` 世代所有权

- **DNS 运行时（全平台统一 `DnsServiceProvider` 世代租约）**：
  - `EngineCore` 持有单一跨重载 `Arc<tokio::sync::Mutex<DnsCache>>`、`Arc<DnsServiceProvider>` 与 `DnsService::with_provider(...)`（`dns_service.reverse` 为跨重载唯一 `ReverseMapping`，退役 `UserspaceRouter.dns_names`）。
  - 重载构建 `new_upstream_pool` 时自动同步活跃 `TailscaleManager` 句柄（`sync_tailscale_handles`），提交时将旧 `DnsRuntime` 迁入 `Draining`（`MAX_RETIRED_RUNTIMES = 4`，`30s` 租约排空上限）并完整保留 `DnsCache`。
  - 平台默认 DNS：`DnsConfig::default()` 在 Android 保持 `223.5.5.5:53`，在 Linux/Windows/macOS 保持 `Local`；无 `ebpf` 入站时应用 `servable_dns` + `FlowDns { default_dns_fallback: cfg.dns == DnsConfig::default(), system_fallback: UserspaceHostOrBesideTun }`，有 `ebpf` 入站时使用 `FlowDns { default_dns_fallback: false, system_fallback: MarkedBootstrap }`。
- **`EndpointManager`（`SharedEndpointManager` + `EndpointComponent` `Reloadable`）**：
  - 非 Tailscale 端点（`WireGuard`、`Masque`）按 tag 差异热重载：未变 tag 直接复用 `Arc<dyn Endpoint>`；新增/变更 tag 在 Phase 1 跑完 4 阶段启动（失败回滚关闭），Phase 3 写入 `EngineCore.endpoints` 与 `published_view`，Phase 4 关闭移除/替换端点，同时跨重载完整保留进程级 `TailscaleEndpoint` 条目。

---

#### 门禁 8：Reload 与 Subscription 更新的唯一串行化规则

- 彻底删除 `UserspaceRouter::sources: parking_lot::Mutex<Sources>` 与 `box_runtime::SubscriptionRefreshComponent`（消除旧用户态刷新在重载改 URL 期间无版本围栏回写覆盖新配置的竞态）。
- 全平台统一由 `SubscriptionSupervisor` 并发拉取（`MAX_ACTIVE_FETCHES = 4`，无锁 HTTP 请求携带 `(subscription_id: Uuid, revision: u64)`），所有配置重载与订阅合并统一获取 `EngineCore.reload_lock`：重载调用 `rebase_subscription_nodes` 并经 `authorizations.publish` 仅对新增/变更订阅递增 `revision`，合并调用 `authorizations.authorizes(subscription_id, revision)` 拦截丢弃跨重载过期拉取结果。

---

#### 门禁 9：`BoxRuntime`、`EngineCore` 与 `EbpfInboundComponent` 的启动、中止回滚与关闭（`drain -> retire -> close`）顺序契约

1. **启动顺序**：
   1) 获取实例锁（`has_ebpf_inbound() && !mock_ebpf` 取宿主 `/run/honk-core.lock`；其余取作用域 `<data_dir>/run/honk-userspace.lock`）；
   2) 加载并准入 `Config`，`secure_fs` 准备私有 `data_dir`，`ensure_builtin_nodes()`，初始化日志/证书根/netns/bypass mark；
   3) 打开 `StateDb` → `SubscriptionSupervisor::prepare` → `Config::assemble` → `prepare_remote_rule_sets`；
   4) 按 9 步 DAG 构建 `EngineCore` + 启动 `TailscaleManager`（若配置）；
   5) 构建 `BoxRuntime::from_config` 并按固定正向依赖序注册组件：`[0] NtpComponent`（若配置 NTP）→ `[1] EndpointComponent` → `[2] InboundComponent` → `[3] EbpfInboundComponent`（仅当 `has_ebpf_inbound()` 为真：Unix `ebpf`/mock 注册真实数据面组件，非 eBPF 构建注册 20 行 `EbpfInboundStub` 在 `Initialize` 报错 `"eBPF inbound is not included in this build"`；未配置 `ebpf` 入站时零注册，保障普通用户无特权启动 `S5`）→ `[4] EngineBackgroundComponent`（健康检查、`SubscriptionSupervisor`、`rule_set_remote`）；
   6) 执行 `box_rt.start().await`（若 `start()` 任一阶段失败，除 `BoxRuntime` 自身逆序 `close()` 外，外层**必须**继续调用 `abort_startup` 执行 `engine_core.shutdown().await`、`tailscale_manager.shutdown().await` 与 `subscription_supervisor.shutdown().await`，防止泄漏 `StateTick` 与 `DnsCache` 持久化任务），随后启动 API 监听与信号处理。
2. **中止回滚（`abort_startup`）**：关闭已启动 API 监听及 `Option<BoxRuntime>::close()` → `control_plane.abort_startup()`（卸载内核钩子并清理 BPF pin）→ `subscription_supervisor.shutdown()` → `tailscale_manager.shutdown()` → `engine_core.shutdown()` → 释放 `StateDb` 锁与实例锁。
3. **优雅关闭（`drain -> retire -> close`）**：
   - **Drain**：停止 API/配置变更准入；若启用 `EbpfInboundComponent`，执行 `fence_runtime()` → `quiesce_udp_epoch()` → 停止网卡/VPN watcher → `ebpf.detach_hooks()`；停止健康探测、后台更新器及用户态 `InboundComponent` accept 循环；若 `shutdown_wait_connections` 为真，等待最多 5s 连接排空；
   - **Retire**：`engine_core.retire_generations().await`（`runtime_registry.begin_retirement()`、`connection_tracker.close_all()`、停止 epoch 维护/NFQUEUE、`runtime_registry.shutdown()` [10s]、`connection_pool.clear()`、`dns_provider` 全世代排空退役 [10s]）；
   - **Close**：`box_rt.close().await`（逆序关闭 TUN 设备/路由、端点、NTP、系统服务、Provider、证书提供者及 `ebpf.cleanup()`）→ `tailscale_manager.shutdown().await` → `engine_core.finalize_persistence().await`（`state_tick.stop_and_join()` 与 `dns_cache` 落盘）→ 释放 `StateDb` 与实例锁。

---

### 4.2 PR 2 分任务实施清单（Subagent-Driven，Tasks 1–6）

- **Task 1：跨平台 `honk_platform::secure_fs`、统一 `StateDb`/`SubscriptionSupervisor`、`native_api_ebpf` 拆分与无环叶模块下沉（`sniff`/`stats`/`ntp`）**
  - 实现 `crates/honk-platform/src/secure_fs/{mod,unix,windows}.rs` 及跨平台单测（含重解析点/软链拒绝、高偏移锁互斥且允许读 PID、共享/排他锁、`ReplaceFileW` 原子替换与防覆盖创建）；
  - 将 `crates/honk-provider/src/state.rs`、`state/startup.rs`、`subscription.rs`（解除全部 5 处 `unix` 门禁）统一为全平台编译，删除 `state/non_unix.rs`；
  - 完成 `honk-core`、`honk-native-api`、`honk-box` 与 `ci.yml`/`prepare-kernel-test-bins.sh` 的 `native_api_ebpf` 接线及 `honk-inbound`/`honk-endpoint` 顶层依赖提升；
  - 将无状态嗅探迁入 `crates/honk-router/src/sniff/`（`honk-router/src/lib.rs` 仅增 1 行保持 `1,449 <= 1,500`），通过 `honk_adapter::BarePoolProbe` 与原始整数 NFQUEUE 统计参数将 `stats/` 与 `ntp.rs` 无环迁入 `crates/honk-provider/` 并在 `honk-core` 原路径重导出。
  - 提交：`feat(platform,core): add cross-platform secure_fs, unified StateDb, and portable observe`。
- **Task 2：异步 `ModeController` 与 `BoxRuntime` 原地两阶段 `Reloadable`（`InboundComponent` & `EndpointComponent` 差异重载）**
  - 将 `experimental/mode.rs` 内联测试移至文件末尾 `#[cfg(test)] mod tests` 并实现跨平台异步 `ModeController`；
  - 在 `honk-adapter` 定义 `PreparedReload`/`Reloadable`，将 `honk-inbound::InboundServer` 改造为按条目 `RunningInbound` 差异热重载，在 `InboundComponent`（含 `certificate_provider` 路径解析）、`EndpointComponent`（保留 `TailscaleEndpoint`）与 `BoxRuntime` 实现两阶段重载及失败逆序回滚，并统一跨平台 `restart_required_fields`。
  - 提交：`feat(core,inbound): add two-phase BoxRuntime Reloadable and unified ModeController`。
- **Task 3：`S1` 合成隐式单节点 BPF 槽位（`S1_SYNTHETIC_GROUP_LIMIT` 全链路闭环）**
  - 更新 `honk-config/src/config/validate.rs`（放行裸 `Node`/`Endpoint` 路由目标，eBPF 下 `G + S > 250` 以 `SafeValue::Redacted` 报 `S1_SYNTHETIC_GROUP_LIMIT`）、`config.rs:1588` 单测与 `honk-native-api/src/gateway/offline/admission.rs:31`；
  - 实现 `compile_routing_plan_with_previous` 与 `plan_matches_effective_slots` 跨重载槽位复用，打通 `handoff.rs`、`udp_ingress.rs`、`connection/{tcp,udp}.rs`、`control/reload/{mod,connectivity,transaction}.rs` 与 `control/runtime.rs` 全部 6 类消费点，验证 `honk-ebpf*`/`honk-nfqueue`/`udp_endpoint` 零 diff。
  - 提交：`feat(core,config): support S1 synthetic single-node BPF slots with cross-reload reuse`。
- **Task 4：跨平台 `EngineCore`、`PublishedEngineView`、`EngineFlowSource` 与 `UserspaceRouter` 兼容外观精简**
  - 建立 `crates/honk-core/src/engine/{mod,budget,build,reload,flow_source}.rs` 与 `EngineBackgroundComponent`，落地 9 步无环 DAG、全平台 `DnsServiceProvider` + `ReverseMapping` 保留、`PublishedEngineView` 与 `(Uuid, revision)` 订阅围栏；
  - 将 `userspace.rs` 顶层 `#[cfg(test)]` 移至文件末尾，删除 `userspace/{health,reload,reload_check,tailscale}.rs` 及 `box_runtime.rs` 旧后台组件，将 `UserspaceRouter` 精简为委托 `Arc<EngineCore>` 的薄外观（`reload`/`set_mode` 升级为 `async fn` 并更新 `honk-clash-api`/`honk-native-api`/`honk-box` 4 处异步调用点）。
  - 提交：`refactor(core): introduce cross-platform EngineCore and slim UserspaceRouter facade`。
- **Task 5：`ControlPlane` 收敛为 Unix `EbpfInboundComponent` + 20 行 stub、解除 `gateway.rs` 双掩蔽并校验 `honk-core` LOC `<= 50,000`**
  - 新建 `box_runtime/ebpf_stub.rs`（20 行）与 `runtime/ebpf_component.rs`，让 `ControlPlane` 内嵌 `Arc<EngineCore>` 消除全部重复字段，切换 `gateway.rs` 至 `EngineFlowSource` 并删除 `flow_router/gateway.rs`，在 `transaction.rs` 接入 `BoxRuntime` 两阶段 `Reloadable`；
  - 解除 `runtime/gateway.rs` 第 25、55 行 `#[cfg(test)]` 掩蔽，统一 `abort_startup` 与 `drain -> retire -> close` 关闭序列，新增 `S5` 无特权启动与 stub 拒绝单测，并硬性断言 `honk-core prod LOC <= 50,000`（无 `WARN:`）且 0 文件 `> 1,500` 行。
  - 提交：`refactor(core): unify ControlPlane on EngineCore, unmask gateway.rs, and enforce <=50k LOC`。
- **Task 6：Changelog 片段、整分支独立终审与 GitHub Actions `ci:full` 20/20 全矩阵验收**
  - 新增 `changes/single-engine-phase2-engine-core.md`，通过 Whole-Branch Deep Review（`.agents/rules/review.md`）后推送并在 GitHub Actions 完成 `ci:full` 全具名 lane 全绿验收。

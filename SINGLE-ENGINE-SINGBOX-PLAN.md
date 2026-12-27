# honk-box 单引擎统一实施计划（对齐 `sing-box` 单 `Box` + `ebpf` Inbound 模型）

- Status date: 2026-12-28（Rev 6：已 rebase 至 `testing` @ `2439bba4b` [#347 合入后基线]，并在 §4 全量闭环 Claude Code Rev 5 评审 `#345#pullrequestreview-6523301775` 的 B1–B4 与 N1–N11）
- Baseline: `testing` @ `2439bba4b`（含已合入的 PR #347 `c1ffa60ce` 与 `v0.1.0-beta.21`，`git diff c1ffa60ce..2439bba4b -- crates/` 为 0 行；`honk-core` 当前实测 `prod_lines()` = `51,011`，较初始 `51,916` 净降 `-905` 行）
- Reference: 本地 `sing-box` `testing-ebpf`（`box.go`、`include/ebpf.go`、`include/ebpf_stub.go`、`protocol/ebpf/`、`experimental/clashapi/ebpf.go`）与 `sing-ebpf`（`ARCHITECTURE.md`）
- Governance & Review Decision:
  - **路线裁决**：采用 `sing-box`「单 `BoxRuntime` + 跨平台 `EngineCore`/`FlowRouter` + Unix `EbpfInboundComponent`」路线；原 `single-engine-unification-design-v3.md` 已退役移除。
  - **执行状态**：**PR 1（PR #347）已合入 `testing` @ `2439bba4b`**；**PR 2 已在 §4 完成 §2.2 全部 9 项深化并合入 Claude Code Rev 5 审查的 B1–B4 与 N1–N11 修正，待 Claude Code Rev 6 复审签发 `GO` 后按 Subagent-driven 派工**；PR 3–4 设派工前深化门禁。
  - **Risk Class (`honk-change`) & `CONTRIBUTING.md` §2/§11 Origination (N10)**：**High**。内核 `crates/honk-ebpf*`、`crates/honk-nfqueue` 与 `control/udp_endpoint/` 零改动；PR 2 触及的 §2 区域（`control/reload/transaction.rs`、锁序新增 `endpoints_guard`/`published_guard`、失败降级路径及 `honk-platform::secure_fs::windows` 中的 Win32 FFI `unsafe`）均由仓库维护者（`debiansid`）依据 **`CONTRIBUTING.md` §11 领域专家例外（Domain-expert exception）** 在本计划中预先锁定逐行不变量并授权生成，合并前须经维护者逐行人工审阅（§4）、PR 正文 AI 披露（§5）与锁定首尾 SHA 的对抗式深度审查（§6）。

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

## 4. PR 2 可执行深化规格与实施计划（基于 `testing` @ `2439bba4b`，Rev 6 闭环 B1–B4 与 N1–N11）

### 4.0 全局硬约束与 `CONTRIBUTING.md` §2/§11 起源备案（N10 & N11）

1. **基线锁定（N11）**：统一对齐已合入 PR #347 的 `origin/testing` @ `2439bba4b`（经实测 `git diff c1ffa60ce..2439bba4b -- crates/` 为空，代码行号与 `51,011` prod LOC 完全一致）。
2. **零内核/ABI/NFQUEUE/UDP 端点变更**：`crates/honk-ebpf/`、`crates/honk-ebpf-common/`、`crates/honk-ebpf-runtime/`、`crates/honk-nfqueue/` 与 `crates/honk-core/src/control/udp_endpoint/` **保持 100% 零改动**（每任务执行 `git diff --exit-code` 校验此 5 个路径）。
3. **零新增第三方依赖**：仅在 `crates/honk-platform/Cargo.toml` 既有 `windows-sys = "0.61"`（`0.61.2`）上启用 `"Win32_Storage_FileSystem"`、`"Win32_Security"`、`"Win32_Security_Authorization"`、`"Win32_System_IO"`。
4. **`CONTRIBUTING.md` §2 / §11 分任务起源与责任备案表（N10）**：

| 任务 | 触及的 `CONTRIBUTING.md` §2 范围 | 起源授权与强制门禁 |
| :--- | :--- | :--- |
| **Task 1** | `honk-platform::secure_fs`（Windows Win32 DACL/`LockFileEx`/`ReplaceFileW` `unsafe` FFI，及 Unix `flock`/`openat` 封装） | 维护者 `debiansid` 依据 **§11 领域专家例外** 起源设计并把关不变量；Windows CI 优先单测验证 + 人工逐行审阅 `unsafe` 块 + §5 披露 + §6 深审 |
| **Task 2** | `BoxRuntime` / `InboundComponent` / `EndpointComponent` 锁外两阶段交接与 Phase-4 失败降级恢复（`CommittedDegraded`） | 维护者 `debiansid` 依据 **§11 领域专家例外** 授权；§4 人工审阅 + §5 披露 + §6 深审 |
| **Task 3** | `control/reload/transaction.rs`、`connectivity.rs` 与 `s1_slot_fences` 冷 UDP 世代围栏 | 维护者 `debiansid` 依据 **§11 领域专家例外** 授权；§4 人工审阅 + §5 披露 + §6 深审 |
| **Task 4** | `EngineCore` 守护任务化重载事务（`B1`）、`reload_lock` 串行化与 `published_view` 锁边 | 维护者 `debiansid` 依据 **§11 领域专家例外** 授权；§4 人工审阅 + §5 披露 + §6 深审 |
| **Task 5** | `transaction.rs` 11 锁集成、`RAII` 回滚守卫（`N3`）与 `drain -> retire -> close` 关闭边界 | 维护者 `debiansid` 依据 **§11 领域专家例外** 授权；§4 人工审阅 + §5 披露 + §6 深审 |
| **Task 6** | 非 §2 范围（`changes/` 片段、整分支 §6 对抗深审与全量 CI） | `CONTRIBUTING.md` §3/§5/§6 标准门禁 |

---

### 4.1 §2.2 九项必过门禁精确规格（Rev 6）

#### 门禁 1：`EngineCore` 与 `EbpfInboundComponent` 无环字段切分表及 9 步 DAG 构造顺序（含 N1、N2）

**跨平台依赖前提（B2 & N2）**：
- `crates/honk-core/Cargo.toml`：将 `honk-inbound = { workspace = true, default-features = false }`、`honk-endpoint.workspace = true`、`jiff.workspace = true`、`tokio-util.workspace = true`（提供 `TaskTracker`）提升至顶层 `[dependencies]`；在 `crates/honk-core/src/lib.rs` 解除 `flow_router`、`bridged`、`flow_sniff` 的 `userspace` 条件门禁。
- **叶模块迁移依赖完备清单（N2）**：
  - `crates/honk-router/Cargo.toml`：新增 `aes-gcm`、`bytes`、`hkdf`、`tokio` 工作区依赖；在 `crates/honk-router/src/sniff/quic.rs` 直接内联 14 行纯 RFC 8446 `hkdf_expand_label`（仅依赖 `hkdf::Hkdf<sha2::Sha256>`，不引入 `honk-transport` 依赖边，保持 `honk-router` 底层叶地位）。
  - `crates/honk-provider/Cargo.toml`：新增 `dashmap.workspace = true` 与 `honk-ebpf-common.workspace = true`；将 `StatsManager` 内部 `pub(crate)` 方法、`TcpFlowGuard` 与 `OutboundKind::routed`（`stats/outbound.rs:17`）拓宽为 `pub`；在 `crates/honk-adapter/src/lib.rs` 新增 `pub trait BarePoolProbe { fn has_live_bare_entry(&self, addr: &str) -> bool; }` 解耦 `ConnectionPool`，并将 `update_udp_nfqueue_{local,service}_stats` 参数改为原始整数（更新 `crates/honk-core/src/control/nfqueue_runtime.rs:650,657` 唯一两处调用点）。
- `crates/honk-core/src/engine/budget.rs` 定义跨平台预算常量（`#[cfg(all(unix, test))]` 下 `const` 断言与 `control::{dns_control, udp_endpoint}` 一致）；`StateTick`/`init_cache_db` 与 `QuicScoreProbeTarget::new` 通过可选 `DegradationReporter` 回调解耦 `honk_ebpf_runtime::degradations`。

| 资源 / 字段 | 唯一所有者 | 精确 Rust 类型 | 所有权与一致性契约 |
| :--- | :--- | :--- | :--- |
| `resource_budget` / `dns_socket_budget` | `EngineCore` | `ResourceBudget`, `honk_dns::transport::DnsSocketBudget` | Unix `raise_nofile_rlimit()`；Windows 默认 `8192` FD 等效预算。 |
| `state_db` / `cache_db` / `mode_db` / `state_tick` | `EngineCore` | `Option<Arc<StateDb>>`, `Option<Arc<CacheDb>>`, `Option<Arc<CacheDb>>`, `parking_lot::Mutex<Option<StateTick>>` | `<data_dir>/state/honk.db`，由 `honk_platform::secure_fs` 保护。 |
| `reload_lock` / `inflight_mutations` | `EngineCore` | `tokio::sync::Mutex<()>`, `tokio_util::task::TaskTracker` | **B1 修复**：所有重载/订阅合并/Mode 变更均在 `inflight_mutations.spawn(...)` 守护任务中串行跑完 Phases 1–4，调用方仅通过 `oneshot::Receiver` 等待结果，客户端断连绝不中止事务。 |
| `router` / `config` / `started_config` | `EngineCore` | `Arc<tokio::sync::RwLock<Router>>`, `Arc<tokio::sync::RwLock<Arc<Config>>>`, `Arc<Config>` | 锁序固定 `router -> config`（`transaction.rs:722-723`）。 |
| `group_manager` / `runtime_registry` / `endpoints` | `EngineCore` | `SharedGroupManager`, `SharedRuntimeRegistry`, `SharedEndpointManager` | 位于 `router -> config` 下游，同步锁内零 `.await`。 |
| `published_view` | `EngineCore` | `parking_lot::RwLock<Arc<PublishedEngineView>>` | **N1 修复**：严禁分散直接写 `*config_guard` / `*group_guard`；**所有**配置或组状态变更出口——含 Phase-3 正常提交、`ReloadOutcome::Noop` 源元数据替换（`transaction.rs:402-405`）及 `reload_group_manager`（`reload/connectivity.rs:396-397`）——统一经唯一函数 `EngineCore::publish_sync_view(...)` 同步刷新 `published_view`，杜绝读视图陈旧。 |
| `proxy_registry` / `connection_pool` / `connection_tracker` / `stats` | `EngineCore` | `Arc<ProxyRegistry>`, `Arc<ConnectionPool>`, `Arc<ConnectionTracker>`, `Arc<StatsManager>` | 进程级共享；提交后淘汰旧世代连接池。 |
| `alive_set` / `quic_score_target` | `EngineCore` | `Arc<AliveDialerSet>`, `Option<Arc<QuicScoreProbeTarget>>` | 绑定跨平台 `ProxyHttpProber` 与 `ProxyUdpProber`。 |
| `dns_provider` / `dns_service` / `dns_cache` / `dns_resolver` | `EngineCore` | `Arc<DnsServiceProvider>`, `DnsService`, `Arc<tokio::sync::Mutex<DnsCache>>`, `Arc<DnsResolver>` | 全平台统一 `DnsService::with_provider`；`dns_service.reverse` 为跨重载唯一 `ReverseMapping`。 |
| `mode_controller` | `EngineCore` | `Arc<ModeController>` | 单一异步 Mode 所有者，与 `DatapathFlagsHandle` 及 Clash API 共享 `SharedModeState`。 |
| `authorizations` / `diagnostics` | `EngineCore` | `Arc<parking_lot::Mutex<SubscriptionAuthorizations>>`, `SharedDiagnostics` | `(Uuid, u64)` 订阅版本围栏与活跃诊断桶。 |
| `native` / `configuration` / `tailscale` / `flow_router` | `EngineCore` | `Option<Arc<Observation>>`, `Option<Arc<AcceptedSources>>`, `RwLock<Option<Arc<TailscaleManager>>>`, `FlowRouter` | `FlowRouter` 绑定 `EngineFlowSource`；`TailscaleManager` 由 `TailscaleComponent` 在 `PostStart` 填入（`N8`）。 |
| `ebpf`, `udp_pool`, `sniffer_pool`, `tcp_sniff_neg_cache`, `tcp_flow_pins`, `drain_tracker`, `janitor_telemetry`, `retirement`, `concurrency_limit`, `udp_concurrency_limit`, `outbound_id_map`, `active_routing_plan`, `s1_slot_fences`, `datapath_flags`, `pending_udp_verdicts`, `nfqueue_prebind`, `iface_watcher`, `vpn_watcher`, `dns_controller`, `dns_audit`, `udp_warm_*`, `selector_warm_*`, `degradations` | `EbpfInboundComponent`（Unix `ControlPlane`） | `ControlPlane { core: Arc<EngineCore>, ... }` | `ControlPlane` 独占内核 eBPF、NFQUEUE、无上限 `join_retirement_owner` 与 `s1_slot_fences: parking_lot::RwLock<[u64; 250]>`（`B3` & `N9`）。 |

**9 步无环 DAG 构造顺序（`EngineCore::build`）**：
1) `ResourceBudget` + `DnsSocketBudget` → 2) `StateDb` + `SubscriptionStore` → 3) `SubscriptionSupervisor::prepare` + `Config::assemble` + `prepare_remote_rule_sets` → 4) `SharedMatchers` + `Router` + `ProxyRegistry` + `DnsCache` + `DnsRouter` + `UpstreamPool`（未绑槽）+ `DnsForwarder` → 5) `AliveDialerSet` + `GroupManager`（回填 `score_feedback_factory` 与 `url_member_resolver` 破环）→ 6) `OutboundRuntimeRegistry` + 回填 `UpstreamPool` → 7) `DnsRuntime` + `DnsServiceProvider` + `DnsService` + 回填解析钩子 → 8) `ConnectionPool` + `ConnectionTracker` + `StatsManager` + `EndpointManager` + `CacheDb`/`StateTick` + `Observation` + `ModeController` + `publish_sync_view` + Probers → 9) `EngineFlowSource`（持内部 `Arc<EngineStateHandles>` 无自环）+ `FlowRouter`。

---

#### 门禁 2：守护任务化重载事务（B1）、两阶段 `Reloadable`、全集合地址重叠交接（B2）与 11 锁映射（N3）

1. **守护任务化事务所有权（修复 B1 调用方断连半途遗弃）**：
   - 遵循 `.agents/rules/security.md:10`（已接受操作跨 HTTP 取消保持守护进程所有权）：`EngineCore::reload_config`、`merge_authorized_subscription`、`set_clash_mode`、`set_clash_global_selection` 统一向 `self.inflight_mutations.spawn(...)` 提交完整守护任务（在守护任务内部获取 `reload_lock` 并完整跑完 Phase 1 → Phase 2 → Phase 3 → Phase 4 或 `rollback().await`），外部调用方仅 `.await` 一个 `oneshot::Receiver`。
   - 调用方（HTTP 客户端断连、CLI 超时等）在任一阶段丢弃外层 Future 仅断开 `oneshot::Receiver`：守护任务**必将完整执行完 `rollback().await` 或 Phase-3 提交 + Phase-4 旧端口释放与延迟重绑**，绝不泄漏半绑定套接字或跳过 Phase 4。
   - **完整异步调用点清单（B1 校准）**：**5 处 `reload` 调用点**（`crates/honk-clash-api/src/userspace.rs:350`、`crates/honk-native-api/src/userspace/config.rs:255,380,387`、`crates/honk-box/src/main.rs:372`，移除原 `userspace/config.rs:268` 临时 `spawn_blocking` 包装并直接委托守护任务）+ **3 处 Mode 写入调用点**（`crates/honk-clash-api/src/userspace.rs:308,568`、`crates/honk-native-api/src/userspace/control.rs:32`）。

2. **带降级汇报的两阶段 `Reloadable` Trait 与 RAII 回滚守卫（修复 B2 & N3）**：
   ```rust
   #[derive(Debug, Default)]
   pub struct PostCommitReport {
       /// (degradation_code, safe_redacted_message)；非空时将本次重载结果降级为 ReloadOutcome::CommittedDegraded。
       pub degradations: Vec<(&'static str, String)>,
   }

   pub type PostCommitTask = std::pin::Pin<Box<dyn Future<Output = PostCommitReport> + Send + 'static>>;

   #[async_trait::async_trait]
   pub trait PreparedReload: Send {
       /// Phase 3 写锁内同步无失败指针切换（零 .await）；返回可选的 Phase 4 锁外旧资源关闭与重叠端口延迟重绑任务。
       fn commit(self: Box<Self>) -> Option<PostCommitTask>;
       /// 重载被拒绝时，异步销毁 Phase 1 已启动的非重叠新监听/新端点。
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
   - **全路径拒绝回滚铁律（N3 修复）**：Phase 3 锁内存在多处可拒绝分支——`configuration.can_accept(prepared)`（`transaction.rs:738-745`）、`installed_group_connectivity`（`:753`）、`open_group_connectivity`（`:776`）与 `ebpf.publish_routing_plan`（`:797`）；此外 `mode.reset_for_activation`（`:817-822`）在路由发布后失败会置 `mode_reset_failed = true` 并在 Phase 4 产出 `ReloadOutcome::CommittedDegraded`（`:1020`）。因此：
     - `PreparedBoxReload` 封装在状态机枚举中：**凡在 `prepare_reload` 成功后返回 `ReloadOutcome::Rejected` 的任何分支（无一例外），在释锁后必须执行 `prepared_box.rollback().await`**（`Drop` 中 `debug_assert!` 校验已消费，杜绝遗漏）；
     - `PreparedModePublication::commit` 返回 `Result<(), anyhow::Error>`，失败时置 `mode_reset_failed = true` 汇入 `ReloadOutcome::CommittedDegraded`。

3. **Phase 3 11 把锁严格拓扑序**：
   `1. router.write().await` → `2. config.write().await` → `3. mode_controller.prepare_publication(replaces_sources).await` → `4. [Unix eBPF] ebpf.write().await` → `5. [Unix eBPF] dns_controller.prepare_projection_publication()` → `6. group_manager.write()`（以下同步锁零 `.await`）→ `7. [Unix eBPF] outbound_id_map.write()` → `8. [Unix eBPF] active_routing_plan.write()`（同步更新 `s1_slot_fences`）→ `9. runtime_registry.write()` → `10. endpoints.write()` → `11. published_view.write()`（经 `publish_sync_view` 统一写入）→ 逆序 `11..=1` 释锁。

4. **入站与端点统一的「全集合地址重叠检测 + Phase 4 排空交接 + 失败回退恢复」契约（修复 B2 全部 5 项子问题）**：
   - **全集合重叠判定谓词 `binds_overlap(a, b)`（同时覆盖 `InboundComponent` 与 `EndpointComponent`）**：
     - 提取每个非 TUN/eBPF `InboundConfig` 及每个非 Tailscale `EndpointConfig`（`WireGuard` 当 `listen_port.unwrap_or(0) != 0` 时提取 UDP `listen_addr`；`Masque` 提取其监听 UDP `SocketAddr`；临时端口 `:0` 永不重叠）的绑定描述符 `(netns: Option<&str>, proto: BindProto { Tcp, Udp, TcpAndUdp }, addr: SocketAddr)`。
     - 判定重叠：`a.netns == b.netns && a.proto.overlaps(b.proto) && a.addr.port() != 0 && a.addr.port() == b.addr.port() && ip_overlaps(a.addr.ip(), b.addr.ip())`——其中 `ip_overlaps` 覆盖精确相等、`0.0.0.0` 与任意 IPv4、`::` 与任意 IPv6（及未设 `IPV6_V6ONLY` 时 `::` 与任意 IPv4）。从而完整捕获 `0.0.0.0:1080 <-> 127.0.0.1:1080`、双入站互换端口 `A:1080,B:1081 -> A:1081,B:1080` 以及固定端口 `WireGuard`/`Masque` 仅改密钥/Peer 的场景！
   - **两桶分流交接流程（入站与端点完全对称）**：
     - **未变更条目（经 `resolve_inbound_certificate_providers` 后 `old_cfg == new_cfg`）**：原位保留运行（并在 `FlowRouter` 中保持其 `InboundStatus`），零重绑、零会话中断。
     - **非重叠新增/修改条目**（与**整个旧活跃集合**均无 `binds_overlap`）：在 **Phase 1 `prepare_reload`** 直接完成端口绑定与完整启动（`Initialize -> Start [-> PostStart -> Started]`）；任何绑定失败直接回滚并拒绝重载，现役服务零影响。
     - **与任一旧条目（待移除或待修改）发生 `binds_overlap` 的修改/换绑条目**：
       1) **Phase 1** 仅执行无绑定预校验（`Initialize`：`cfg.validate()`、TLS 证书与私钥解析加载、`WireGuard` 私钥与 Peer 列表解析、`Masque` 池配置校验）；
       2) **Phase 3** 提交配置与路由世代（对于延迟重绑的 `Endpoint`，先置入待交接槽或保留旧句柄直至 Phase 4 切换）；
       3) **Phase 4 `PostCommitTask`** 严格按顺序执行：**① 先关闭全部被移除及被替换的旧入站/旧端点并等待其底层套接字彻底释放**（同时从 `FlowRouter` 移除旧 tag 的 `InboundStatus`）→ **② 绑定并启动延迟的重叠新入站/新端点**（成功后发布新 `InboundStatus` / 更新 `EngineCore.endpoints` & `publish_sync_view`）→ **③ 若 Phase 4 绑定失败**：记录结构化错误日志，**立即尝试按原已验证的 `old_cfg` 最佳努力恢复绑定旧监听/旧端点**，写入降级项 `"inbound_reload_degraded"` / `"endpoint_reload_degraded"` 并返回非空 `PostCommitReport`，使本次重载如实返回 **`ReloadOutcome::CommittedDegraded`**（绝不静默报 `Committed`）！
   - **QUIC（`Hysteria2` / `TUIC` 入站与 `Masque` 端点）套接字确定性释放**：
     - 针对 `quinn::Endpoint` 在尚有活跃连接时会持续持有 UDP 套接字驱动（`quinn/src/endpoint.rs:385`）的机制：将每条目独立的 `InboundShutdown` 传入 `hysteria2::spawn`（`honk-inbound/src/hysteria2.rs:179`）与 `tuic::spawn`（`tuic.rs:259`），并在 `masque.rs:313` 监听 `cancel_rx`；收到关闭信号时在 accept 循环内显式调用 **`endpoint.close(0u32.into(), b"reload")` + `tokio::time::timeout(Duration::from_secs(2), endpoint.wait_idle()).await`** 后退出任务（而非直接 `task.abort()` 悬空 driver），确保 `close().await` 返回前 UDP 端口已被内核回收！
   - **各协议热替换时的存量会话语义明示表**：
     - **配置未变的入站与端点**：TCP / UDP / QUIC 全部存量会话 **100% 保持不断流**；
     - **发生配置变更或移除的条目**：
       - 独立派生流的 TCP/UDP 入站（`Mixed`、`Socks`、`Http`、`Ss`/`Ss2022`、`Vless`、`Vmess`、`Trojan`、`AnyTls`、`Snell`、`ShadowTls`、`TProxy`、`Direct`、`Cloudflared`）：仅关闭监听套接字，已建立的 TCP 转发流继续在其独立任务上运行直至自然结束或被 `ConnectionTracker` 组策略打断；
       - 订阅 `InboundShutdown` 信号的入站（`Naive`、`TrustTunnel`、`Redirect`）及独占单 UDP 套接字的 QUIC/隧道组件（`Hysteria2`、`TUIC`、`WireGuard`、`Masque`）：**该被替换条目上的存量会话在 Phase 4 释放套接字时显式终止**，客户端重连即接入新配置。

---

#### 门禁 3：`S1` 合成隐式单节点 BPF 槽位、冷 UDP 跨节点复用围栏（B3）与订阅节点目标三态规则（B4 & N4）

1. **BPF `u8` 槽位分区与 `S1_SYNTHETIC_GROUP_LIMIT` 脱敏诊断（N4 修复）**：
   - `0x00 Direct | 0x01 Block | 0x02..0x02+G 显式用户组 | 0x02+G..0x02+G+S S1 裸节点合成槽位 | 0xFC..=0xFF 保留`（`Endpoint` tag 映射为 `0xFD ControlPlaneRouting`；硬上限 **`G + S <= 250`**）。
   - 超限时通过 `config_validation_error`（`SafeValue::Redacted`）报 `code = "S1_SYNTHETIC_GROUP_LIMIT"`。
   - **N4 修复**：在 `crates/honk-native-api/src/gateway/offline/admission.rs:31` 中，仅当 `config.has_ebpf_inbound()` 为真时调用 `ControlPlane::compile_routing_plan`；且若返回的错误可 `downcast` 为 `DetailedConfigError`（含 `S1_SYNTHETIC_GROUP_LIMIT`），**原样透传该 `DetailedConfigError` 诊断码**，禁止被外层 `map_err` 覆盖为 `"invalid-routing-config"`！

2. **`S1` 槽位易主时的冷 UDP 世代围栏 `s1_slot_fences`（修复 B3 跨节点误投递）**：
   - **根因核实**：`honk-ebpf-runtime/src/routing_matcher.rs:329-335` 中 `ActiveRoutingPlan::publish` 仅在 `minimum != 0 || after`（`after = group_can_compose_udp(name)` 对裸节点乃至裸 `Chain` 节点恒为 `false`）时才推进 `slot.minimum`；当某 `S1` 槽位从节点 `A` 改派给节点 `B`（或同名节点 `derive_id()` 改变）时，`slot.minimum` 仍停留在 `0`，导致旧世代冷 UDP 包通过 `cold_udp_group` 被误送往 `B`（违反 `.agents/rules/datapath.md:38`）。
   - **零 `honk-ebpf-runtime` 改动的精确围栏机制**：
     - 在 `ControlPlane` 上维护 `s1_slot_fences: parking_lot::RwLock<[u64; 250]>`（启动初始化为 `[0; 250]`，在 Phase-3 持 `plan_guard` 期间同步更新）；
     - 同时记录每个槽位当前绑定的目标身份 `s1_slot_owners: [Option<(String, Option<uuid::Uuid>)>; 250]`（显式组记录 `(group_name, None)`，`S1` 裸节点记录 `(node.name, Some(node.id))`）；
     - 在每次路由计划发布（分配新 `routing_generation: u64`）时，对 `idx in 0..250`：凡 `old_owner != new_owner` 且（旧或新所有者为 `S1` 裸节点，即 `old_owner` 或 `new_owner` 的 `Option<Uuid>` 为 `Some`），立即置 **`s1_slot_fences[idx] = new_routing_generation`**！
     - 在 `check_udp_group(slot, supplied_generation)`（`handoff.rs:96`）中：除调用 `routing.cold_udp_group(slot, supplied_generation)` 外，**强制校验 `supplied_generation >= s1_slot_fences.read()[usize::from(slot - 2)]`**；凡低于围栏世代的旧冷 UDP 包一律拒绝（返回 `None` -> `PacketRejection::Cancelled`），完整保护普通裸节点与裸 `Chain` 节点！

3. **订阅提供裸节点作为路由目标的三态契约（修复 B4 未拉取/刷新移除/跨订阅迁移及合并后超限）**：
   - 不删除原 `crates/honk-core/src/userspace/reload_check.rs:10-47` 的 `awaiting` 语义，而是将其提炼为双数据面共享的路由目标准入契约：
     1) **态 1——存在尚未完成首次拉取且无缓存体的启用订阅（`awaiting == true`）**：静态校验与重载预检对未匹配 `builtins ∪ groups ∪ nodes ∪ endpoints ∪ tailscales ∪ bridges` 的路由目标**暂予放行**，产出一项非终局告警诊断（`Severity::Warning`，`code = "unresolved-routing-target-awaiting-subscription"`，`SafeValue::Redacted`），并在当前世代将其编译为 **fail-closed `OutboundIndex::Block (1)` / `Route::Block`** 直至订阅拉取送达该节点；（当 `awaiting == false` 时，静态配置或操作员重载引用未知目标仍硬拒绝报 `"unknown-routing-target"`）。
     2) **态 2——后续订阅刷新移除了已被路由引用的裸节点**：在 `merge_authorized_subscription`（及保留订阅重基）路径中，`compile_routing_plan_with_previous` 对缺失的路由目标名**绝不令 `RoutingPushPlan::compile` 报 `"unknown outbound"` 阻塞整次订阅更新**，而是将该规则目标编译为 **fail-closed `OutboundIndex::Block (1)`**，并在该订阅的诊断桶写入告警 `"missing-subscription-routing-target"`（`SafeValue::Redacted`），使其他刷新节点正常生效且匹配缺失目标的流量安全阻断不漏 `Direct`。
     3) **态 3——裸节点在两个订阅间迁移或刷新后 `node.id`（`derive_id`）改变**：按 `Config::assemble` 确定性优先级绑定新 `node.id`；若同名 `S1` 槽位的 `node.id` 发生变化，`s1_slot_owners` 检测到 `(name, Some(old_id)) != (name, Some(new_id))` 自动推进 `s1_slot_fences[idx] = new_routing_generation` 围栏旧冷 UDP 包。
     4) **订阅合并后的 `250` 槽位复核**：`G + S <= 250`（`S1_SYNTHETIC_GROUP_LIMIT`）在静态校验**以及**每次 `SubscriptionSupervisor::prepare` / `merge_authorized_subscription` 组装完成后均执行校验；若订阅送达新节点使原先处于 `Block` 占位的 `awaiting` 目标转为真实 `S1` 槽位并令 `G + S > 250`，该次合并 fail-closed 拒绝并写入 `S1_SYNTHETIC_GROUP_LIMIT` 诊断，保留现役世代继续服务。

4. **用户态消费点精确引用校准（N4 修复）**：
   - 启动期连通性消费点校准为 `crates/honk-core/src/control/bootstrap.rs:62-63,283` 与 `crates/honk-core/src/control/lifecycle.rs:528`（非测试行 `1331`），重载期为 `transaction.rs:747,878`、`reload/connectivity.rs:217` 与 `control/runtime.rs:199`；
   - 将 `crates/honk-core/src/control/connection/handoff.rs:587` 的 `committed_udp_group` 扩展/替换为返回类型化枚举 `pub(in crate::control) enum CommittedUdpOwner<'a> { Group(&'a Group), BareNode(&'a str) }` 的 `committed_udp_owner`，供 `crates/honk-core/src/control/udp_ingress.rs:460` 转发 `must` UDP/53；
   - `handoff.rs:778`（`outbound_index_to_name`）、`handoff.rs:96`（`check_udp_group` + `s1_slot_fences`）、`handoff.rs:647`（`staged_udp_outbound` 优先查 `S1` 槽位）、`connection/tcp.rs:57,68`（`probe_unavailable_group` + `pin_tcp_dns_route`）、`connection/udp.rs:290,331,469` 与 `control/reload/mod.rs:141,188`（`OutboundConstraint::Group` 放行 `S1` 裸节点并保留 TCP sole-leaf 恢复拨号）全量闭环。

---

#### 门禁 4：跨平台 `observe`、`honk-platform::secure_fs` 与 `.agents/rules/native-api.md` 同步（含 N5）

- `native_api` vs `native_api_ebpf` Cargo 特性接线与 `honk-platform::secure_fs`（`CreateWellKnownSid` 语言无关保护态 SID DACL、`FILE_ATTRIBUTE_REPARSE_POINT` + 打开后 `file_identity` 复核弥补 SQLite Windows VFS 无 `NOFOLLOW`、`0xFFFF_FFFF_0000_0000` 高偏移哨兵 `LockFileEx`、`ReplaceFileW`）保持 §4.1 Rev 5 规格；Task 1 在 Windows CI 上直接跑通 `secure_fs` 与 `StateDb` 并发锁/重解析点/原子替换实测用例以实证上述 Win32 行为。
- **`crates/honk-provider/src/subscription.rs` 解封项精确具名清单（N5 修复，替代原数字表述）**：移除该文件中围绕以下具名项的 `unix` 条件编译限制（保留 `#[cfg(all(unix, test))]` 仅用于 Unix 专属测试）：`mod store`、`mod supervisor`、`mod network`（改为 `#[cfg(feature = "native_api")]`）、`SubscriptionStore`/`SubscriptionSupervisor*`/`AuthorizedSubscription`/`SubscriptionAuthorizations`/`prune_bodies` 导出（同时删除 `#[cfg(not(unix))] pub fn prune_bodies` 空桩）、`route::{failure_code, failure_stage}`、`SubscriptionHttp::Owned` 与 `new_owned`（改为 `#[cfg(feature = "native_api")]`）、`pause_network`、`fetch_and_store`、`fetch_and_store_with_Conditional` / `persist_content`。
- **规则文档同步（N5 修复）**：在 Task 1 同步更新 `.agents/rules/native-api.md:10`，删除 `"honk_core::observe with native_api is Unix-only"` 的过时描述，记录 `honk_core::observe` 现为全平台可用而内核追踪字典隔离在 `native_api_ebpf` 下（同时消除 CI 机械审查的文档同步提醒）。

---

#### 门禁 5：双文件掩蔽解除、`< 1,500` 行拆分与含冗余缓冲的 `<= 50,000` LOC 台账（N6 修复）

- **单独列示 `userspace.rs` 真实生产代码去向与 B1–B4 增量缓冲（N6 修复）**：
  - `crates/honk-core/src/userspace.rs` 当前计 `44` prod 行（总 2,309 行，第 45 行 `#[cfg(test)] mod bridge;`，第 989 行才是真正的 `#[cfg(test)] mod tests`，即第 `1..=988` 行为 **988 行真实生产代码**）。解除第 45、52 行掩蔽（`+944` 行）后，删除其中由 `EngineCore` 接管的 `UserspaceState`、`build_dns`、`Sources`、`UserspaceFlowSource` 等约 **`-668` 行**，仅保留 `~320` 行薄外观（较基线 `44` 行净计 **`+276` 行**）。
  - 为覆盖 B1–B4 新增逻辑（守护重载任务、重叠端口 Phase-4 交接、`s1_slot_fences`、订阅 `awaiting` 三态）预留充足余量，将新增代码估算上调至 **`+1,320` 行**，并同时将零内部依赖（仅引用 `QUIET_TARGET` 字符串常量）的 `crates/honk-core/src/clash_log.rs`（**`-244` prod 行**）一并迁入 `crates/honk-provider/src/clash_log.rs`（在 `honk-core` 原路径 `pub use` 重导出），使预算落点保持 **`~49,347 <= 50,000`**（留出 **`~650+` 行硬缓冲**）：

| 变更项 | 计入 `prod_lines()` 变化 | 累计行数 |
| :--- | ---: | ---: |
| 当前基线（`testing` @ `2439bba4b`） | — | `51,011` |
| `runtime/gateway.rs` 解除第 25、55 行 `#[cfg(test)]` 掩蔽（`24 -> 1,730`） | `+1,706` | `52,717` |
| `userspace.rs` 解除第 45、52 行掩蔽（`+944`）并删除 `UserspaceState`/`build_dns`/`Sources`（`-668`，保留 ~320 行外观） | `+276` | `52,993` |
| 下沉 `sniffing.rs` [399] + `control/{quic [501], packet_sniffer [685], tcp_sniff [188]}` → `honk-router/src/sniff/`（`honk-router/src/lib.rs == 1,449 <= 1,500`） | `-1,758` | `51,235` |
| 下沉 `stats/` [1,194] + `ntp.rs` [244] + `clash_log.rs` [244] → `honk-provider/`（`honk-core` 原路径重导出） | `-1,674` | `49,561` |
| 收拢 `runtime/process.rs` 锁辅助与 `prepare_runtime_data_dir` → `honk-platform::secure_fs` | `-120` | `49,441` |
| `experimental/mode.rs` 内联测试（`lines 353, 729..=1152`）移至末尾 `#[cfg(test)]`（计入 `ModeController` 后净值） | `-260` | `49,181` |
| 删除 `flow_router/gateway.rs` [-135]、`userspace/{health,reload,reload_check,tailscale}.rs` [-539]、`control/bootstrap.rs` 重复装配 [-250]、`box_runtime.rs` 旧 `SubscriptionRefresh`/`HealthCheck` 组件 [-190] | `-1,114` | `48,067` |
| 新增 `engine/{mod,budget,build,reload,flow_source}.rs` [+820]、`BoxRuntime` `Reloadable` + 重叠交接 + `ebpf_component.rs` + `ebpf_stub.rs` [+300]、`S1` `s1_slot_fences` + `awaiting` 三态 [+200] | `+1,320` | **`~49,387` (`<= 50,000`)** |

---

#### 门禁 6：单一 Mode 所有权契约（异步 `ModeController`，含 N7 端点目标与持久化规则）

- **Native vs 非 Native 下 `Endpoint` 目标精确边界（N7 修复）**：
  - Native 模式下（`ModeState::is_native()`），`ModeTarget` 严格保持 `Node { id, name } | Group { id, name }` 二元身份（与 Native API `/api/v1/nodes` 及 `/api/v1/groups` 目录模型一一对应）；此时若通过 Clash `PUT /proxies/GLOBAL` 选择一个 `Endpoint` tag，`ModeController::apply_global_selection` 明确拒绝并返回 `ModeMutationError::Unsupported`（HTTP `400 "unknown proxy name"`），绝不静默落入 `Block`；
  - 非 Native Clash 模式下（`Selection::Name`），继续允许 `groups ∪ nodes ∪ endpoints ∪ builtins` 作为 `GLOBAL` 目标供 `FlowRouter` 拨号。
- **启用 `native_api.enabled` 时既有 `CacheDb` Clash 模式的处理（N7 修复）**：当实例配置 `experimental.native_api.enabled = true` 启动时，`ModeController::new` 忽略 `CacheDb` 中已持久化的 `clash_mode` / `clash_global` 行（强制以 `ModeState::native(modes)` = `"Rule"`、`Selection::Target(None)` 启动，且运行期不覆写 `CacheDb` 的这两行），但**不删除**磁盘上的既有缓存行（与现行 `gateway.rs:1154-1199` 一致，后续若关闭 `native_api` 重启仍可恢复原 Clash 模式）。

---

#### 门禁 7：DNS 运行时世代租约与 `EndpointComponent` 重叠端口交接

- DNS 部分保持全平台统一 `DnsServiceProvider`（2,048 并发查询租约、`MAX_RETIRED_RUNTIMES = 4`、30s 排空、跨重载保留 `DnsCache` 与唯一 `dns_service.reverse: ReverseMapping`，重载时调用 `new_upstream_pool.sync_tailscale_handles(...)`）；
- `EndpointComponent` 部分完全采用**门禁 2 第 4 条**的全集合 `binds_overlap` 检测 + Phase 4 先关旧套接字（含 `Masque` 显式 `endpoint.close(...)` + `wait_idle()`）后绑新固定端口 + 失败最佳努力回退恢复并返回 `ReloadOutcome::CommittedDegraded` 契约，同时跨重载保留进程级 `TailscaleEndpoint`。

---

#### 门禁 8：Reload 与 Subscription 更新的唯一串行化规则

- 所有操作员重载与 `SubscriptionSupervisor`（`(Uuid, revision)` 授权版本）合并请求统一提交至 `EngineCore.inflight_mutations` 守护任务（`B1`）并在任务内获取 `EngineCore.reload_lock` 串行执行，彻底消除客户端取消半途遗弃与跨重载过期订阅覆盖。

---

#### 门禁 9：精确组件注册序（`Tailscale` `PostStart` N8）与关闭所有权边界（N9）

1. **正向注册顺序（同时满足 TUN -> Tailscale `PostStart` 依赖 N8 与逆序 `ebpf.cleanup()` 置后 N9）**：
   - 在 `BoxRuntime` 中按以下精确索引顺序注册：
     - `[0] NtpComponent`（若配置 NTP：`Initialize` 启动并等待最多 3s 首包对时）
     - `[1] EbpfInboundComponent`（仅当 `has_ebpf_inbound()` 为真：Unix `ebpf`/mock 在 `Initialize`/`Start` 挂载钩子与 TPROXY 监听，在 `Started` 开放准入；非 eBPF 构建注册 20 行 `EbpfInboundStub` 在 `Initialize` 报错 `"eBPF inbound is not included in this build"`）
     - `[2] InboundComponent`（`Start` 打开 TUN 设备/路由与全部非 eBPF 用户态监听）
     - **`[3] TailscaleComponent`（N8 修复：保留在 `BoxRuntime` 内于 `StartStage::PostStart` 启动 `TailscaleManager`！** 此时 `[2]` 的 TUN 已在 `Start` 完成地址与路由配置，`TailscaleEngine` 绑定底层套接字时可正确感知 TUN 地址避免 Windows `auto_route` 回环；启动后写入 `EngineCore.tailscale`、向 `EngineCore.endpoints` 中的 `TailscaleEndpoint` 挂载句柄并同步 `UpstreamPool`）
     - `[4] EndpointComponent`（`WireGuard` / `Masque` / 已挂载句柄的 `TailscaleEndpoint`）
     - `[5] EngineBackgroundComponent`（`Started` 启动健康检查、`SubscriptionSupervisor` 与 `rule_set_remote`）
2. **组件运行期致命错误上报通道（N9 修复）**：
   - `EbpfInboundComponent` 构造时产出一对 `(fatal_tx, fatal_rx): oneshot::channel<anyhow::Error>()`；主进程顶层事件循环在 `tokio::select!` 中同时监听 `SIGINT`/`SIGTERM` 与 `fatal_rx`——当 NFQUEUE 或 BPF janitor 发生准入后致命错误时，通过 `fatal_tx` 唤醒主循环立即进入带 `fatal = Some(err)` 的关闭流程并以非零退出码退出（完整保留 `gateway.rs:1692,1724` 语义）。
3. **关闭阶段明确所有者与无超时上限的内核退役等待（N9 修复）**：
   - **Step 1 — Drain & Kernel Retire（位于 `BoxRuntime::close()` 的 10s 单组件限时之外！）**：
     - **API / 配置协调器所有者**：停止接受新配置写操作，等待 `EngineCore.inflight_mutations` 当前已接受事务收尾；
     - **`EbpfInboundComponent` 独占步骤**（若已启用）：调用 `ebpf_component.drain_and_retire(fatal.is_some()).await`——依次执行 `fence_runtime()`（`fence_nfqueue` → `set_datapath_ready(false)` → `drain_tracker.start_rejecting()`）→ `quiesce_udp_epoch()` → 停止 `iface_watcher`/`vpn_watcher` → **`ebpf.detach_hooks()`** → 停止健康探测 → 若无致命错误且 `shutdown_wait_connections` 为真则等待最多 5s `drain_tracker.drain()` → 停止 `DnsListener`/epoch 维护/NFQUEUE 服务 → **无 10s 截断地等待 `join_retirement_owner`（完整走完所有已准入内核清理批次，遵循 `.agents/rules/datapath.md`）**；
     - **`EngineCore` 所有者**：调用 `engine_core.retire_generations().await`（`runtime_registry.begin_retirement()`、`connection_tracker.close_all()`、`runtime_registry.shutdown()` [10s]、`connection_pool.clear()`、`dns_provider` 世代排空退役 [10s]）。
   - **Step 2 — Reverse `BoxRuntime::close()`（按 `[5] -> [4] -> [3] -> [2] -> [1] -> [0]` 逆序关闭）**：
     - `[5] EngineBackgroundComponent`（停止 `SubscriptionSupervisor` 与 `rule_set_remote`）→ `[4] EndpointComponent`（关闭 WireGuard/Masque）→ `[3] TailscaleComponent`（`TailscaleManager::shutdown`）→ `[2] InboundComponent`（关闭用户态监听与 TUN 设备/路由）→ **`[1] EbpfInboundComponent`（在所有入站、端点、Tailscale 均关闭后执行 `dns_controller.shutdown`、`dns_audit.shutdown` 与最终 `ebpf.cleanup()`！）** → `[0] NtpComponent` → `services` → `providers` → `certificate_providers`。
   - **Step 3 — Persistence Finalize**：`engine_core.finalize_persistence().await`（`state_tick.stop_and_join()` 与 `dns_cache` 落盘）→ 释放 `StateDb` 锁与实例锁。

---

### 4.2 PR 2 分任务实施清单（Subagent-Driven，Tasks 1–6）

- **Task 1（`§11` 维护者授权）：跨平台 `honk_platform::secure_fs`、统一 `StateDb`/`SubscriptionSupervisor`、`native_api_ebpf` 拆分、无环叶模块下沉（`sniff`/`stats`/`ntp`/`clash_log`）及 `.agents/rules/native-api.md` 同步**
  - 实现 `crates/honk-platform/src/secure_fs/{mod,unix,windows}.rs` 及跨平台实测用例（重解析点拒绝、高偏移锁互斥且允许读 PID、共享/排他锁、`ReplaceFileW` DACL 保留与 SQLite 并发打开）；
  - 统一 `crates/honk-provider/src/{state.rs,state/startup.rs}`，按 §4.1 门禁 4 具名清单解封 `subscription.rs` 的 `unix` 项，删除 `state/non_unix.rs`；
  - 完成 `native_api_ebpf` 接线、`honk-inbound`/`honk-endpoint`/`tokio-util` 顶层依赖提升，更新 `.agents/rules/native-api.md`；
  - 内联 `hkdf_expand_label` 将无状态嗅探迁入 `honk-router/src/sniff/`（`lib.rs == 1,449 <= 1,500`），通过 `honk_adapter::BarePoolProbe` 与原始整数 NFQUEUE 统计参数将 `stats/`、`ntp.rs`、`clash_log.rs` 无环迁入 `honk-provider/` 并在 `honk-core` 重导出。
  - 提交：`feat(platform,core): add cross-platform secure_fs, unified StateDb, and portable observe`。
- **Task 2（`§11` 维护者授权）：异步 `ModeController`（含 N7）与 `BoxRuntime` 两阶段 `Reloadable`（全集合重叠检测、QUIC 显式释放与 `CommittedDegraded` 恢复，B2）**
  - 将 `experimental/mode.rs` 内联测试移至末尾 `#[cfg(test)]` 并实现异步 `ModeController`（Native 下拒绝 `Endpoint` Global 目标、保留磁盘 `CacheDb` Clash 行）；
  - 实现 `PostCommitReport`/`PreparedReload`/`Reloadable`、`binds_overlap` 全集合重叠判定、`Hysteria2`/`TUIC`/`Masque` 显式 `endpoint.close` + `wait_idle` 释放套接字、Phase-4 先关后绑及失败回退旧配置 + `ReloadOutcome::CommittedDegraded` 汇报，并在重载时按 tag 同步刷新 `FlowRouter` `InboundStatus`。
  - 提交：`feat(core,inbound): add overlap-safe two-phase BoxRuntime Reloadable and ModeController`。
- **Task 3（`§11` 维护者授权）：`S1` 合成单节点 BPF 槽位、`s1_slot_fences` 冷 UDP 围栏（B3）与订阅路由目标三态规则（B4 & N4）**
  - 在 `honk-config` 与 `honk-core` 落地订阅路由目标三态规则（`awaiting` 告警暂编译为 `Block`、刷新移除编译为 `Block` + 告警、跨订阅/变 ID 推进围栏、合并前后双检 `S1_SYNTHETIC_GROUP_LIMIT`），并在 `offline/admission.rs:31` 原样透传 `DetailedConfigError`；
  - 实现 `compile_routing_plan_with_previous`、`plan_matches_effective_slots`、`s1_slot_fences`（普通节点与 `Chain` 节点 `A -> B` 槽位复用冷 UDP 围栏单测）、`CommittedUdpOwner` 及全部 TCP/UDP/53-must/连通性消费点，`honk-ebpf*`/`honk-nfqueue`/`udp_endpoint` 零 diff。
  - 提交：`feat(core,config): add S1 synthetic BPF slots with cold-UDP fences and subscription target states`。
- **Task 4（`§11` 维护者授权）：跨平台 `EngineCore`、守护任务化重载事务（B1）、唯一 `publish_sync_view`（N1）与 `UserspaceRouter` 薄外观**
  - 实现 `crates/honk-core/src/engine/{mod,budget,build,reload,flow_source}.rs`：所有重载/订阅合并/Mode 变更运行于 `inflight_mutations` 守护任务（新增各阶段断连丢弃调用方 Future 的回归单测），所有配置/组变更出口统一走 `publish_sync_view`；
  - 保留 `TailscaleComponent` 在 `BoxRuntime` `PostStart` 启动（N8），精简 `UserspaceRouter` 为薄外观并更新全部 **5 处 `reload`** 与 **3 处 Mode 写入**异步调用点。
  - 提交：`refactor(core): introduce daemon-owned EngineCore transactions and slim UserspaceRouter facade`。
- **Task 5（`§11` 维护者授权）：`ControlPlane` 收敛为 `[1] EbpfInboundComponent` + 20 行 stub、`RAII` 全分支回滚（N3）、解除 `gateway.rs` 双掩蔽并校验 `<= 50,000` LOC**
  - 新建 `box_runtime/ebpf_stub.rs`（20 行）与 `runtime/ebpf_component.rs`（含 `fatal_rx` 通道与位于 `BoxRuntime` 10s 限时外的 `drain_and_retire` 无上限 `join_retirement_owner`，N9），按 `[0..=5]` 顺序注册组件确保 `ebpf.cleanup()` 在入站/端点/Tailscale 关闭后执行；
  - `ControlPlane` 内嵌 `Arc<EngineCore>`，删除 `flow_router/gateway.rs`，在 `transaction.rs` 以状态机守卫保证**所有** `Rejected` 分支执行 `prepared_box.rollback().await`（N3）；解除 `gateway.rs` 第 25、55 行掩蔽并硬性断言 `honk-core prod LOC <= 50,000`（无 `WARN:`）且 0 文件 `> 1,500` 行。
  - 提交：`refactor(core): unify ControlPlane on EngineCore, unmask gateway.rs, and enforce <=50k LOC`。
- **Task 6（非 `§2`）：Changelog 片段、整分支 `CONTRIBUTING.md` §6 对抗深审与 GitHub Actions `ci:full` 20/20 验收**
  - 新增 `changes/single-engine-phase2-engine-core.md`，完成锁定首尾 SHA 的 §6 对抗深审与维护者人工审阅，推送并在 GitHub Actions 完成 `ci:full`（含 Task 1 Windows `secure_fs`/`StateDb` 实测与 eBPF 真实内核 VM）全绿验收。

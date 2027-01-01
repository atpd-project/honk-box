# honk-box 单引擎统一实施计划（对齐 `sing-box` 单 `Box` + `ebpf` Inbound 模型）

- Status date: 2026-12-28（Rev 8：Claude Code Rev 7 评审 `#345#pullrequestreview-6523513767` 已签发 `GO`，并在 §4 同步固化任务简报注记 D1–D4）
- Baseline: `testing` @ `2439bba4b`（含已合入的 PR #347 `c1ffa60ce` 与 `v0.1.0-beta.21`，`git diff c1ffa60ce..2439bba4b -- crates/` 为 0 行；`honk-core` 当前实测 `prod_lines()` = `51,011`，较初始 `51,916` 净降 `-905` 行）
- Reference: 本地 `sing-box` `testing-ebpf`（`box.go`、`include/ebpf.go`、`include/ebpf_stub.go`、`protocol/ebpf/`、`experimental/clashapi/ebpf.go`）与 `sing-ebpf`（`ARCHITECTURE.md`）
- Governance & Review Decision:
  - **路线裁决**：采用 `sing-box`「单 `BoxRuntime` + 跨平台 `EngineCore`/`FlowRouter` + Unix `EbpfInboundComponent`」路线；原 `single-engine-unification-design-v3.md` 已退役移除。
  - **执行状态**：**PR 1（PR #347）已合入 `testing` @ `2439bba4b`**；**PR 2 已获 Claude Code `GO` 签核（`#345#pullrequestreview-6523513767`）并合入 D1–D4 注记，待维护者确认 §11 起源授权后立即按 Subagent-driven 派工**；PR 3–4 设派工前深化门禁。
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

## 4. PR 2 可执行深化规格与实施计划（基于 `testing` @ `2439bba4b`，Rev 7 自包含完整版：闭环 B1–B5、N1–N11 与 C1–C5）

### 4.0 全局硬约束与 `CONTRIBUTING.md` §2/§11 起源备案（N10 & N11）

1. **基线锁定（N11）**：统一对齐已合入 PR #347 的 `origin/testing` @ `2439bba4b`（实测 `git diff c1ffa60ce..2439bba4b -- crates/` 为空，代码行号与 `51,011` prod LOC 完全一致）。本节（§4）为 **100% 自包含规格**，子代理无需回查任何历史修订（修复 `B5`）。
2. **零内核/ABI/NFQUEUE/UDP 端点变更**：`crates/honk-ebpf/`、`crates/honk-ebpf-common/`、`crates/honk-ebpf-runtime/`、`crates/honk-nfqueue/` 与 `crates/honk-core/src/control/udp_endpoint/` **必须保持 100% 零改动**（每任务显式执行 `git diff --exit-code` 校验此 5 个路径）。
3. **零新增第三方依赖**：仅在 `crates/honk-platform/Cargo.toml` 既有 `windows-sys = "0.61"`（`Cargo.lock` 已锁定 `0.61.2`）上启用 `"Win32_Storage_FileSystem"`、`"Win32_Security"`、`"Win32_Security_Authorization"`、`"Win32_System_IO"` 四个内置 feature。
4. **诚实解除双掩蔽并严格压降至 `<= 50,000` prod LOC**：同时解除 `crates/honk-core/src/runtime/gateway.rs`（第 25、55 行）与 `crates/honk-core/src/userspace.rs`（第 45、52 行）顶层 `#[cfg(test)]` 计数截断；最终 `python3 ci/check-arch-limits.py --strict-files` 必须满足 **`honk-core prod LOC <= 50,000`（消除 `WARN:`）且全仓 0 文件 `> 1,500` prod 行**（`crates/honk-router/src/lib.rs` 维持在 `1,449 <= 1,500` 行）。
5. **`CONTRIBUTING.md` §2 / §11 分任务起源与责任备案表（N10）**（注：本表仅作计划备案；按 §11 规定，实际合入前必须由维护者本人逐行审阅确认理解并承担全部工程责任）：

| 任务 | 触及的 `CONTRIBUTING.md` §2 范围 | 起源授权与强制门禁 |
| :--- | :--- | :--- |
| **Task 1** | `honk-platform::secure_fs`（Windows Win32 DACL/`LockFileEx`/`ReplaceFileW` `unsafe` FFI，及 Unix `flock`/`openat` 封装） | 维护者 `debiansid` 依据 **§11 领域专家例外** 起源设计并把关不变量；Windows CI 优先单测验证 + 维护者逐行人工审阅 `unsafe` 块 + §5 披露 + §6 深审 |
| **Task 2** | `BoxRuntime` / `InboundComponent` / `EndpointComponent` 锁外两阶段交接、套接字排空重试与 Phase-4 失败降级恢复（`CommittedDegraded`） | 维护者 `debiansid` 依据 **§11 领域专家例外** 授权；§4 维护者人工审阅 + §5 披露 + §6 深审 |
| **Task 3** | `control/reload/transaction.rs`、`connectivity.rs` 与 `s1_slot_fences` 冷 UDP 世代围栏 | 维护者 `debiansid` 依据 **§11 领域专家例外** 授权；§4 维护者人工审阅 + §5 披露 + §6 深审 |
| **Task 4** | `EngineCore` 守护任务化重载/落盘事务（`B1`）、`ControlPlane` 命令循环分发（`C4`）、`reload_lock` 串行化与 `published_view` 锁边 | 维护者 `debiansid` 依据 **§11 领域专家例外** 授权；§4 维护者人工审阅 + §5 披露 + §6 深审 |
| **Task 5** | `transaction.rs` 11 锁集成、`RAII` 回滚守卫（`N3`）、启动失败回滚（`B5`）与 `drain -> retire -> close` 关闭边界 | 维护者 `debiansid` 依据 **§11 领域专家例外** 授权；§4 维护者人工审阅 + §5 披露 + §6 深审 |
| **Task 6** | 非 §2 范围（`changes/` 片段、整分支 §6 对抗深审与全量 CI） | `CONTRIBUTING.md` §3/§5/§6 标准门禁 |

---

### 4.1 §2.2 九项必过门禁自包含精确规格（Rev 7）

#### 门禁 1：`EngineCore` 与 `EbpfInboundComponent` 无环字段切分表、执行器通道（C4）及 9 步 DAG 构造顺序（含 N1、N2、C5）

**跨平台依赖与叶模块迁移前提（B2、N2、C5）**：
- `crates/honk-core/Cargo.toml`：将 `honk-inbound = { workspace = true, default-features = false }`、`honk-endpoint.workspace = true`、`jiff.workspace = true`、`tokio-util.workspace = true`（提供 `TaskTracker`）提升为顶层无条件 `[dependencies]`（保留 `userspace = ["honk-service/ssmapi"]` 兼容至 PR 4）；在 `crates/honk-core/src/lib.rs` 解除 `flow_router`、`bridged`、`flow_sniff` 的 `userspace` 条件门禁，确保 `ci.yml` 的 `features-boundaries`（`--no-default-features --features dns_syslog`）与 `features-check`（`--no-default-features --features ebpf,native_api_ebpf,rprx`）均可无条件编译 `EngineCore`。
- **叶模块迁移依赖完备清单（N2 & C5）**：
  - `crates/honk-router/Cargo.toml`：新增 `aes-gcm`、`bytes`、`hkdf`、`tokio` 工作区依赖；在 `crates/honk-router/src/sniff/quic.rs` 直接内联 14 行纯 RFC 8446 `hkdf_expand_label`（仅依赖 `hkdf::Hkdf<sha2::Sha256>`，不引入 `honk-transport` 依赖边，保持 `honk-router` 底层叶地位）。
  - `crates/honk-provider/Cargo.toml`：新增 `dashmap.workspace = true`、`honk-ebpf-common.workspace = true` 及可选 `tracing-subscriber = { workspace = true, optional = true }`（直接扩展 `honk-provider` 既有的空 `clash_api` feature 为 `clash_api = ["dep:tracing-subscriber"]`，`honk-core/clash_api` 已有转发，修复 `C5`）；将 `pub const QUIET_TARGET: &str = "quinn::endpoint";`（原 `crates/honk-core/src/lib.rs:80`）随 `clash_log.rs` 迁入 `honk-provider`（无条件 `pub const` 导出）并在 `crates/honk-core/src/lib.rs` 保留 `pub use honk_provider::QUIET_TARGET;` 重导出以兼容 `honk-native-api` 调用方（`C5`）；将 `StatsManager` 内部 `pub(crate)` 方法、`TcpFlowGuard` 与 `OutboundKind::routed`（`stats/outbound.rs:17`）拓宽为 `pub`；在 `crates/honk-adapter/src/lib.rs` 新增 `pub trait BarePoolProbe { fn has_live_bare_entry(&self, addr: &str) -> bool; }` 解耦 `ConnectionPool`，并将 `update_udp_nfqueue_{local,service}_stats` 参数改为原始整数（同步更新 `crates/honk-core/src/control/nfqueue_runtime.rs:650,657` 唯一两处调用点）。
- 在 `crates/honk-core/src/engine/budget.rs` 定义跨平台预算常量（`MAX_UDP_CLIENT_QUERIES = 1536`、`MAX_ENDPOINTS`、`MAX_REPLY_SOCKETS_PER_ENDPOINT`，并在 `#[cfg(all(unix, test))]` 下用 `const` 断言与 `control::{dns_control, udp_endpoint}` 完全相等）；将 `StateTick`/`init_cache_db`（`control/cache.rs`）与 `QuicScoreProbeTarget::new`（`control/probers.rs`）通过可选回调 `DegradationReporter = Arc<dyn Fn(&'static str, String) + Send + Sync>` 与 `honk_ebpf_runtime::degradations` 解耦。

| 资源 / 字段 | 唯一所有者 | 精确 Rust 类型 | 所有权、跨平台与线程安全契约 |
| :--- | :--- | :--- | :--- |
| `resource_budget` / `dns_socket_budget` | `EngineCore` | `ResourceBudget`, `honk_dns::transport::DnsSocketBudget` | Unix 调 `raise_nofile_rlimit()`；Windows 默认按 `8192` FD 等效预算与主机内存计算。 |
| `state_db` / `cache_db` / `mode_db` / `state_tick` | `EngineCore` | `Option<Arc<StateDb>>`, `Option<Arc<CacheDb>>`, `Option<Arc<CacheDb>>`, `parking_lot::Mutex<Option<StateTick>>` | 统一由 `honk_platform::secure_fs` 保护 `<data_dir>/state/honk.db`。 |
| `reload_lock` / `inflight_mutations` / `datapath_executor` | `EngineCore` | `tokio::sync::Mutex<()>`, `tokio_util::task::TaskTracker`, `parking_lot::RwLock<Option<mpsc::Sender<ControlMutationCommand>>>` | **B1 & C4 修复**：当 `EbpfInboundComponent` 激活时，重载/订阅合并/Mode 变更通过 `datapath_executor` 发送命令给独占 `&mut ControlPlane` 的守护命令循环 `ControlPlane::run()`（`control/runtime.rs:353`）执行；纯用户态（`datapath_executor == None`）直接在 `inflight_mutations.spawn(...)` 守护任务中获取 `reload_lock` 执行；外层多步文件替换事务（如 `userspace/config.rs`）亦跑在 `inflight_mutations.spawn(...)` 中，调用方仅 `.await` 一个 `oneshot::Receiver`。 |
| `router` / `config` / `started_config` | `EngineCore` | `Arc<tokio::sync::RwLock<Router>>`, `Arc<tokio::sync::RwLock<Arc<Config>>>`, `Arc<Config>` | 锁序固定为 `router -> config`（对齐 `transaction.rs:722-723`）。 |
| `group_manager` / `runtime_registry` / `endpoints` | `EngineCore` | `SharedGroupManager`, `SharedRuntimeRegistry`, `SharedEndpointManager`（`Arc<parking_lot::RwLock<Arc<EndpointManager>>>`） | 位于 `router -> config` 下游，同步锁内严禁 `.await`。 |
| `published_view` | `EngineCore` | `parking_lot::RwLock<Arc<PublishedEngineView>>` | **N1 修复**：聚合 `(Arc<Config>, Router, Arc<GroupManager>, Arc<OutboundRuntimeRegistry>, Arc<EndpointManager>, Arc<Bridges>, [u8; 32], u64)`；严禁分散直接写 `*config_guard` / `*group_guard`，**所有**配置或组状态变更出口——含 Phase-3 正常提交、`ReloadOutcome::Noop` 源元数据替换（`transaction.rs:402-405`）、`reload_group_manager`（`reload/connectivity.rs:396-397`）及 Phase-4 延迟 `Endpoint` 激活——统一经唯一函数 `EngineCore::publish_sync_view(...)` 同步刷新 `published_view`。 |
| `proxy_registry` / `connection_pool` / `connection_tracker` / `stats` | `EngineCore` | `Arc<ProxyRegistry>`, `Arc<ConnectionPool>`, `Arc<ConnectionTracker>`, `Arc<StatsManager>` | 进程级存活；重载提交后 `ConnectionPool::retire_generation` 淘汰旧世代。 |
| `alive_set` / `quic_score_target` | `EngineCore` | `Arc<AliveDialerSet>`, `Option<Arc<QuicScoreProbeTarget>>` | 一次性绑定读取 `EngineCore` 活锁的跨平台 `ProxyHttpProber` 与 `ProxyUdpProber`（删除 `userspace/health.rs`）。 |
| `dns_provider` / `dns_service` / `dns_cache` / `dns_resolver` | `EngineCore` | `Arc<DnsServiceProvider>`, `DnsService`, `Arc<tokio::sync::Mutex<DnsCache>>`, `Arc<DnsResolver>` | 全平台统一采用 `DnsService::with_provider`；`dns_service.reverse` 为跨重载唯一 `ReverseMapping`。 |
| `mode_controller` | `EngineCore` | `Arc<ModeController>` | 单一异步 Mode 所有者，与 `DatapathFlagsHandle` 及 Clash API 共享同一 `SharedModeState`（`Arc::ptr_eq`）。 |
| `authorizations` / `diagnostics` | `EngineCore` | `Arc<parking_lot::Mutex<SubscriptionAuthorizations>>`, `SharedDiagnostics` | 跨重载 `(Uuid, u64)` 订阅版本围栏与活跃诊断桶（门禁 8）。 |
| `native` / `configuration` | `EngineCore` | `Option<Arc<crate::observe::Observation>>`, `#[cfg(feature = "native_api")] Option<Arc<AcceptedSources>>` | `native_api` 启用时全平台共享同一 `Observation` 与 `Catalog`。 |
| `tailscale` | `EngineCore` | `#[cfg(feature = "tailscale")] parking_lot::RwLock<Option<Arc<TailscaleManager>>>` | 进程级存活（`tailscale` 配置变更保持 restart-required），由 `TailscaleComponent` 在 `PostStart` 填入（`N8`）。 |
| `flow_router` | `EngineCore` | `FlowRouter`（内部持有 `Arc<EngineFlowSource>`） | 统一替代 `GatewayFlowSource` 与 `UserspaceFlowSource`。 |
| `ebpf`, `udp_pool`, `sniffer_pool`, `tcp_sniff_neg_cache`, `tcp_flow_pins`, `drain_tracker`, `janitor_telemetry`, `retirement`, `concurrency_limit`, `udp_concurrency_limit`, `outbound_id_map`, `active_routing_plan`, `s1_slot_fences`, `s1_slot_owners`, `datapath_flags`, `pending_udp_verdicts`, `nfqueue_prebind`, `iface_watcher`, `vpn_watcher`, `dns_controller`, `dns_audit`, `udp_warm_*`, `selector_warm_*`, `degradations` | `EbpfInboundComponent`（Unix `ControlPlane`） | `ControlPlane { core: Arc<EngineCore>, ... }` | `ControlPlane` 通过 `self.core` 访问全部可移植状态，独占内核 eBPF、NFQUEUE、无上限 `join_retirement_owner` 与 `s1_slot_fences: parking_lot::RwLock<[u64; 250]>`（`B3` & `N9`）。 |

**9 步无环 DAG 构造顺序（`EngineCore::build`）**：
1. `ResourceBudget` + `DnsSocketBudget`；
2. `StateDb`（`honk_platform::secure_fs` + `open_state_db_with_reporter` / `claim_state`）+ `SubscriptionStore`；
3. `SubscriptionSupervisor::prepare(&mut cfg)` → `cfg.assemble(resolve_group_filters)` → 启动合并后路由目标校验（仍缺失的订阅目标按门禁 3 编译为 `Block (1)` + 诊断而非中止启动，`B4`）→ `prepare_remote_rule_sets(&mut cfg)`；
4. `SharedMatchers` → `Router` → `ProxyRegistry` → `DnsCache` → `DnsRouter` → `UpstreamPool`（运行时/组/路由槽初始未绑定）→ `DnsForwarder`；
5. `AliveDialerSet` → `GroupManager::with_alive_set` → 回填 `alive_set.set_score_feedback_factory` 与 `install_url_member_resolver`（打破 `AliveDialerSet <-> GroupManager` 环）；
6. `OutboundRuntimeRegistry::build_reusing_with_dial_ceiling` → `bind_transport_quality` → `activate_background_dial_admission` → 回填 `UpstreamPool`（`set_runtime_generation`、`set_group_manager`、`set_traffic_router`）；
7. `DnsRuntime` → `DnsServiceProvider` → `DnsService::with_provider`（`reverse.set_enabled(cfg.dns.reverse_mapping)`）→ `DnsResolver` → 回填 `alive_set.set_resolver`、`urltest::set_urltest_resolver`、`bootstrap::set_node_host_resolver`；
8. `ConnectionPool`、`ConnectionTracker`、`StatsManager`、`EndpointManager`、`CacheDb`/`StateTick`（恢复 Selector 选择与测速样本）、`Observation`（`Catalog`）、`ModeController`、初始 `publish_sync_view`、`ProxyHttpProber` + `ProxyUdpProber`、断流与节点死亡回调；
9. `EngineFlowSource`（持有内部 `Arc<EngineStateHandles>`，避免 `EngineCore <-> FlowRouter` `Arc` 自环）→ `FlowRouter`。

---

#### 门禁 2：守护任务化重载与编辑落盘事务（B1 & C4）、两阶段 `Reloadable`、11 锁映射（N3 & B5）与全集合重叠交接（B2、C1、C2）

1. **守护任务化事务所有权与 `ControlPlane::run()` 分发契约（完整闭环 B1 落盘缺口 & C4）**：
   - **引擎层守护执行器（C4 明确 `&mut ControlPlane` 所有权路径）**：
     - 当 Unix `EbpfInboundComponent` 启用时，`ControlPlane::run()`（`crates/honk-core/src/control/runtime.rs:353`）在其长生命周期守护循环中独占 `&mut self`（天然与任何外部 HTTP/CLI 请求生命周期解耦）；`EngineCore` 的 `reload_config`、`merge_authorized_subscription`、`set_clash_mode`、`set_clash_global_selection` 将携带 `oneshot::Sender` 的命令投递至 `datapath_executor` 通道，由 `ControlPlane::run()` 获取 `core.reload_lock` 串行跑完 Phases 1–4；
     - 当 `EbpfInboundComponent` 未启用（纯用户态）时，`datapath_executor` 为 `None`，`EngineCore` 将同一事务闭包直接投入 `self.inflight_mutations.spawn(...)` 守护任务，在任务内获取 `core.reload_lock` 跑完 Phases 1–4；
     - 同时，`EngineCore` 提供通用守护事务辅助 `pub async fn run_daemon_mutation<T, F>(&self, fut: F) -> Result<T, MutationCancelled>`（内部执行 `self.inflight_mutations.spawn(...)` 并通过 `oneshot::Receiver` 等待返回，关闭期 `inflight_mutations` 会被完整排空等待）。
   - **编辑并落盘全序列守护所有权（修复 B1 `userspace/config.rs` 断连不一致缺口）**：
     - 核实 `crates/honk-native-api/src/userspace/config.rs:254-274, 332, 348-352, 368-397`：移除第 268 行 `spawn_blocking` 时，**严禁仅将单次 `reload()` 放入守护任务而把外层文件替换留在可被客户端断连取消的 HTTP handler Future 中**！
     - 必须将 `config_lock` 升级为 `Arc<tokio::sync::Mutex<()>>`（支持 `lock_owned().await` 移入 `'static` 守护任务），并将以下两个完整序列整体提交至 `engine.userspace.run_daemon_mutation(...)`：
       1) **`replace_source` 的完整 `commit` 序列（`config.rs:348-352, 368-397`）**：在同一个守护任务内持有 `OwnedMutexGuard`（`config_lock`），依次执行 `unchanged(engine, expected)` → `engine.userspace.reload(config).await` → `staged.replace(&path)` → **若 `staged.replace` 失败则立即在同一守护任务内执行补偿回滚 `engine.userspace.reload(&previous).await`** → 释放 `config_lock`；即使 HTTP 客户端在 `reload(config).await` 提交成功与 `staged.replace(&path)` 之间的任意时刻断连，守护任务仍继续持有 `config_lock` 直至原子替换（或失败补偿回滚）彻底完成，严格兑现 `"Either both happen or neither"`，绝不出现内存运行新配置而磁盘残留旧配置或提前释放 `config_lock`！
       2) **`reload_file` 完整序列（`config.rs:248-274`）**：在同一个守护任务内持有 `OwnedMutexGuard`（`config_lock`）完成磁盘读取校验与 `engine.userspace.reload(&config).await`。
   - **完整异步调用点清单**：**5 处 `reload` 调用点**（`crates/honk-clash-api/src/userspace.rs:350`、`crates/honk-native-api/src/userspace/config.rs:255,380,387` [后两处位于同一 `run_daemon_mutation` 守护任务内]、`crates/honk-box/src/main.rs:372`）+ **3 处 Mode 写入调用点**（`crates/honk-clash-api/src/userspace.rs:308,568`、`crates/honk-native-api/src/userspace/control.rs:32`）。

2. **带降级汇报的两阶段 `Reloadable` Trait 与 RAII 全分支回滚守卫（B2、N3、C2）**：
   ```rust
   #[derive(Debug, Default)]
   pub struct PostCommitReport {
       /// (degradation_code, safe_redacted_message)；非空时将本次重载结果降级为 ReloadOutcome::CommittedDegraded。
       pub degradations: Vec<(&'static str, String)>,
   }

   pub type PostCommitTask = std::pin::Pin<Box<dyn Future<Output = PostCommitReport> + Send + 'static>>;

   #[async_trait::async_trait]
   pub trait PreparedReload: Send {
       /// Phase 3 写锁内同步无失败指针切换（严禁 .await）；返回可选的 Phase 4 锁外异步旧资源关闭与重叠端口延迟重绑任务。
       fn commit(self: Box<Self>) -> Option<PostCommitTask>;
       /// 重载被拒绝或中止时，异步销毁 Phase 1 已启动的非重叠新监听与新端点。
       async fn rollback(self: Box<Self>);
   }

   #[async_trait::async_trait]
   pub trait Reloadable: Lifecycle {
       async fn prepare_reload(
           &self,
           current: &honk_config::Config,
           next: &honk_config::Config,
       ) -> anyhow::Result<Option<Box<dyn PreparedReload>>>;

       /// C2：当前组件是否存在上次 Phase 4 延迟绑定失败尚未恢复的降级态（为 true 时禁止外层重载走 Noop 快路径）。
       fn has_reload_degradation(&self) -> bool {
           false
       }
   }
   ```
   - **全路径拒绝回滚铁律（N3 修复）**：Phase 3 锁内存在多处可拒绝分支——`configuration.can_accept(prepared)`（`transaction.rs:738-745`）、`installed_group_connectivity`（`:753`）、`open_group_connectivity`（`:776`）与 `ebpf.publish_routing_plan`（`:797`）；此外 `mode.reset_for_activation`（`:817-822`）在路由发布后失败会置 `mode_reset_failed = true` 并在 Phase 4 产出 `ReloadOutcome::CommittedDegraded`（`:1020`）。因此：
     - `PreparedBoxReload` 封装在状态机守卫中：**凡在 `prepare_reload` 成功后返回 `ReloadOutcome::Rejected` 的任何分支（无一例外），在释锁后必须执行 `prepared_box.rollback().await`**（若组件队列中第 `i` 个组件在 `prepare_reload` 阶段失败，`BoxRuntime` 立即逆序 `i-1..=0` 调用已就绪组件的 `rollback().await`）；
     - `PreparedModePublication::commit` 返回 `Result<(), anyhow::Error>`，失败时置 `mode_reset_failed = true` 汇入 `ReloadOutcome::CommittedDegraded`。

3. **Prepare → Fence → Commit 11 把锁严格拓扑序 → Post-Commit 及读锁前缀顺序（恢复 B5 完整规格）**：
   1) **外层串行化**：`let _guard = core.reload_lock.lock().await;`
   2) **Phase 1（无写锁 `prepare`）**：
      - 校验候选配置与**统一跨平台 `restart_required_fields`**（覆盖 `InboundConfig::Tun` 增删改报 `inbounds.tun`、`InboundConfig::Ebpf` 增删改报 `inbounds`、`certificate_providers`、非 `api`/`mcp` `services` 以及 `tailscale`）；
      - **跳过 `Noop` 降级自愈条件（修复 C2）**：在 `transaction.rs:337-342` 及 `EngineCore` 重载入口，当 `box_rt.has_reload_degradation()` 为 `true` 时，**强制跳过 `ReloadOutcome::Noop` 快速路径**，继续进入 `prepare_reload` 重试修复处于降级态的入站监听或端点；
      - 构建新 `Router`、`GroupManager`、`OutboundRuntimeRegistry`、`DnsForwarder`/`UpstreamPool`/`DnsRuntime`（若 Tailscale 已启用则同步调用 `new_upstream_pool.sync_tailscale_handles(...)`）、可选 eBPF `RoutingPushPlan`（含 `S1` 槽位），并调用 `box_rt.prepare_reload(&current_cfg, &next_cfg).await?`。
   3) **Phase 2（仅 Unix eBPF 数据面围栏）**：`fence_nfqueue` → `drain.start_rejecting()` → 排空挂起 UDP 裁决与初始化器；若失败则执行 `prepared_box.rollback().await` + `restore_datapath_flags_after_rejected_reload`。
   4) **Phase 3（原子提交——严格对齐 `transaction.rs:722-735` 自顶向下加锁序）**：
      1. `router_guard = core.router.write().await`（`tokio::sync::RwLock`）
      2. `config_guard = core.config.write().await`（`tokio::sync::RwLock`）
      3. `mode_pub = core.mode_controller.prepare_publication(replaces_sources).await`
      4. *(仅 Unix eBPF)* `ebpf_guard = cp.ebpf.write().await`
      5. *(仅 Unix eBPF)* `proj_pub = cp.dns_controller.prepare_projection_publication()`
      6. `group_guard = core.group_manager.write()`（`parking_lot::RwLock`，`!Send`，**此行以下严禁任何 `.await`**！）
      7. *(仅 Unix eBPF)* `outbound_guard = cp.outbound_id_map.write()`（`parking_lot::RwLock`）
      8. *(仅 Unix eBPF)* `plan_guard = cp.active_routing_plan.write()`（`parking_lot::RwLock`，同步更新 `s1_slot_fences` 与 `s1_slot_owners`）
      9. `runtime_guard = core.runtime_registry.write()`（`parking_lot::RwLock`）
      10. `endpoints_guard = core.endpoints.write()`（`parking_lot::RwLock`）
      11. `published_guard = core.published_view.write()`（`parking_lot::RwLock`）
      - 锁内可失败准入（`can_accept`、`installed_group_connectivity`、`open_group_connectivity`、`publish_routing_plan`）任一失败：逆序 `11..=1` 释锁，执行 `prepared_box.rollback().await` 并恢复数据面标志返回 `Rejected`。
      - 锁内无失败切换：提交 `dns_provider` 新世代，经 `publish_sync_view` 原子替换 `runtime_guard`、`group_guard`、`endpoints_guard`、`router_guard`、`config_guard`、`*published_guard`、`policy_fingerprint`、`authorizations.publish`、`diagnostics`、`mode_pub.commit()`，调用 `let post_box_tasks = prepared_box.commit()`，按 `11..=1` 逆序释放全部写锁。
   5) **`EngineFlowSource::snapshot(&self)` 读锁前缀不变量（恢复 B5）**：严格按前缀顺序获取 `router.read().await` → `config.read().await` → `{ group_manager.read(), runtime_registry.read(), endpoints.read(), mode_controller.snapshot(), native_catalog, bridges_cache }`（同步零 `.await`），逆序释锁，彻底杜绝锁序反转。
   6) **Phase 4（锁外退役、延迟重绑与降级汇总）**：执行 `post_box_tasks`（收集 `PostCommitReport`）、`connection_tracker.close_after_reload`、`old_registry.begin_retirement()`、`connection_pool.retire_generation` 并重开 NFQUEUE / `DrainTracker`；若 `mode_reset_failed || !post_report.degradations.is_empty()`，返回 `ReloadOutcome::CommittedDegraded`。

4. **入站与端点统一的「基于实跑集合的 `binds_overlap` 检测（C2）+ 任务跟踪与有界重绑重试（C1）+ 失败回退恢复（B2）」契约**：
   - **针对实际运行集合求差（修复 C2 降级后可重试自愈）**：
     - `InboundComponent` 在 `start` 与 `prepare_reload` 入口均先调用 `resolve_inbound_certificate_providers(&next.inbounds, &cert_providers)` 解析 TLS 证书路径；
     - **`InboundComponent::prepare_reload` 与 `EndpointComponent::prepare_reload` 严禁拿 `current: &Config` 求差，必须直接针对当前实际存活的运行条目集合（`RunningInbound.config` / 活跃 `RunningEndpoint.config`）与 `next` 求差**！若上次重载 Phase 4 延迟绑定失败（条目处于回退旧配置或未绑定降级态，`degraded == true`），则其存活配置与已接受的 `next` 不同，再次对同一配置文件触发重载时既跳过外层 `Noop` 又在组件内识别出差异重新执行绑定并在成功后清除 `degraded` 标志。
   - **全集合重叠判定谓词 `binds_overlap(a, b)`（同时覆盖 `InboundComponent` 与 `EndpointComponent`）**：
     - 提取每个非 TUN/eBPF `InboundConfig` 及每个非 Tailscale `EndpointConfig`（`WireGuard` 当 `listen_port.unwrap_or(0) != 0` 时提取 UDP `listen_addr`；`Masque` 提取监听 UDP `SocketAddr`；临时端口 `:0` 永不重叠）的绑定描述符 `(netns: Option<&str>, proto: BindProto { Tcp, Udp, TcpAndUdp }, addr: SocketAddr)`；
     - 判定重叠：`a.netns == b.netns && a.proto.overlaps(b.proto) && a.addr.port() != 0 && a.addr.port() == b.addr.port() && ip_overlaps(a.addr.ip(), b.addr.ip())`（`ip_overlaps` 覆盖精确相等、`0.0.0.0` 与任意 IPv4、`::` 与任意 IPv6 及未设 `IPV6_V6ONLY` 时 `::` 与任意 IPv4，完整捕获通配收窄/放宽、双入站端口互换及固定端口 `WireGuard`/`Masque` 参数更新）。
   - **两桶分流交接流程**：
     - **与实跑条目配置完全一致（`live_cfg == next_cfg`）**：原位保留运行（`FlowRouter` 保持其 `InboundStatus`），零重绑、零断流；
     - **与整个实跑旧集合均无 `binds_overlap` 的新增/改绑条目**：在 **Phase 1 `prepare_reload`** 直接完成端口绑定与启动；失败立即回滚拒绝重载；
     - **与任一实跑旧条目发生 `binds_overlap` 的修改/换绑条目**：Phase 1 执行无绑定预校验（`Initialize`：`validate()`、TLS 证书/私钥加载、`WireGuard` 密钥/Peer 解析、`Masque` 校验）；Phase 4 `PostCommitTask` 按顺序执行：**① 先关闭被移除及被替换的旧入站/旧端点并等待套接字释放（从 `FlowRouter` 移除旧 tag `InboundStatus`）→ ② 带 `AddrInUse` 有界重试绑定新入站/新端点（成功后发布新 `InboundStatus` / 更新 `EngineCore.endpoints` & `publish_sync_view` 并清除降级标志）→ ③ 若新绑定失败：置组件 `degraded = true`，带同样有界重试按原已验证的 `live_old_cfg` 最佳努力恢复旧监听/旧端点，写入 `"inbound_reload_degraded"` / `"endpoint_reload_degraded"` 返回非空 `PostCommitReport` -> `ReloadOutcome::CommittedDegraded`**。
   - **QUIC 与 UDP 入站/端点套接字克隆确定性排空 + 有界 `AddrInUse` 重试（修复 C1）**：
     - **根因应对**：在锁定版 `quinn` 中，每个派生的 `Connection` 状态均持有一份底层 UDP 套接字句柄（`quinn/src/connection.rs:1056`），且 endpoint driver 需在最后一个句柄 drop 后的下一次轮询才退出（`quinn/src/endpoint.rs:385`）；同时 UDP 入站回包任务（`honk-inbound/src/{direct.rs,ss.rs:830}`）亦持有监听 `Arc<UdpSocket>` 克隆，而 `udp_sessions.rs:18-20` 在 `Drop` 时仅 `abort()` 未等待任务退出。
     - **双重保障机制**：
       1) **每条目 `TaskTracker` 递归跟踪全部嵌套子任务与汇合（修复 C1 & D4）**：为每个 `RunningInbound` 与每个非 Tailscale `RunningEndpoint` 配备独立的 `InboundShutdown` / `cancel_rx` 与 `tokio_util::task::TaskTracker`，不仅跟踪 accept 循环与顶层 QUIC 连接处理任务，**还必须将 `TaskTracker` 向下传入连接处理函数内部，使用 `tracker.spawn(...)`（替代裸 `tokio::spawn`）跟踪所有下层单向/双向流处理、认证看门狗与数据报转发子任务**（`hysteria2.rs:239-283`、`tuic.rs:333-483`、`masque.rs:434-436`）以及持有监听 `Arc<UdpSocket>` 克隆的 UDP 会话回包任务（`direct.rs`、`ss.rs:830`）；关闭条目时先发关闭信号（QUIC 显式调用 `endpoint.close(0u32.into(), b"reload")` + `wait_idle()`），再调 `tracker.close()` 并执行有界等待 `tokio::time::timeout(Duration::from_secs(2), tracker.wait()).await`，确保所有嵌套子任务持有的 `Connection`/流句柄与套接字克隆均被彻底释放；
       2) **新绑定与失败恢复绑定双路径有界 `AddrInUse` 重试**：Phase 4 中无论是绑定新监听/新端点还是失败后按 `live_old_cfg` 恢复旧监听/旧端点，遇到 `io::ErrorKind::AddrInUse` 时均执行有界退避重试（最多 `10` 次，退避 `10ms -> 20ms -> 50ms -> 100ms` 封顶，总计 `<= 500ms`），彻底消除 driver 末次 poll 时序抖动导致的重绑假失败；Task 2 单测必须在**持有活跃传输中的 QUIC/UDP 会话**状态下触发同端口热重载实测验证！
   - **各协议热替换时的存量会话语义明示表**：
     - **未变更条目**：TCP / UDP / QUIC 存量会话 100% 不断流；
     - **被替换或移除条目**：独立派生 TCP 流的入站（`Mixed`、`Socks`、`Http`、`Ss`/`Ss2022`、`Vless`、`Vmess`、`Trojan`、`AnyTls`、`Snell`、`ShadowTls`、`TProxy`、`Direct`、`Cloudflared` TCP）仅关闭监听套接字，已建立 TCP 流继续运行；共享监听 UDP 套接字的 UDP 会话、订阅 `InboundShutdown` 的入站（`Naive`、`TrustTunnel`、`Redirect`）及 QUIC/隧道组件（`Hysteria2`、`TUIC`、`WireGuard`、`Masque`）在该条目被替换时显式终止存量会话以释放 UDP 端口。

---

#### 门禁 3：`S1` 合成单节点 BPF 槽位、跨世代槽位复用（B5）、冷 UDP 围栏（B3 & C3）与订阅路由目标全生命周期契约（B4 & N4）

1. **BPF `u8` 槽位分区与 `S1_SYNTHETIC_GROUP_LIMIT` 脱敏诊断契约（恢复 B5 & N4）**：
   - 槽位布局（`crates/honk-ebpf-common/src/lib.rs:367-402`，`honk-ebpf*` 零改动）：
     - `0x00`：`Direct`；`0x01`：`Block`；
     - `0x02 .. 0x02 + G`（`G = config.group_count()`）：用户显式声明的出站组（保持声明顺序）；
     - `0x02 + G .. 0x02 + G + S`：`S1` 合成单节点槽位，按需分配给 `routing.rules[*].outbound` 或 `routing.default_outbound` 直接引用的去重已解析裸 `Node` 名称（排除 `direct`、`block`、`Tailscale` 与 `Bridge`；`config.endpoints` 中的 `Endpoint` tag 映射为 `OutboundIndex::ControlPlaneRouting = 0xFD`，与 `Tailscale` 对齐）；
     - `0xFC..=0xFF`：`MustRules (0xFC)`、`ControlPlaneRouting (0xFD)`、`LogicalOr (0xFE)`、`LogicalAnd (0xFF)`。
   - 容量上限：`USER_SLOTS = 250`（`0xFC - 2`），要求 **`G + S <= 250`**。当 `config.has_ebpf_inbound()` 为真且 `G + S > 250` 时，静态校验与组装后校验均经 `config_validation_error`（强制 `SafeValue::Redacted`，绝不在 `DetailedDiagnostic.value` 回显原始目标名，严守 `detailed_diagnostics.rs:132`）报错：`code = "S1_SYNTHETIC_GROUP_LIMIT"`，`setting = "<routing.rules[i].outbound|routing.fallback>"`，`message = "eBPF routing slot limit exceeded: <G> groups + <S> direct-node targets exceed maximum 250 slots (2..=251)"`。
   - 离线校验 `crates/honk-native-api/src/gateway/offline/admission.rs:31`：仅当 `config.has_ebpf_inbound()` 为真时调用 `ControlPlane::compile_routing_plan`（纯用户态配置不受 250 槽位限制）；且若返回错误可 `downcast` 为 `DetailedConfigError`（含 `S1_SYNTHETIC_GROUP_LIMIT`），**原样透传该 `DetailedConfigError`**，禁止被外层 `map_err` 覆盖为 `"invalid-routing-config"`（`N4`）。同步更新 `crates/honk-config/src/config.rs:1588` 单测。

2. **紧凑索引与跨世代槽位复用算法（恢复 B5 完整规格）**：
   - `honk-ebpf-runtime` 的 `RoutingPushPlan::group_name(slot)` 与 `ActiveRoutingPlan` 均按 `index = usize::from(slot - 2)` 对 `plan.group_slots` 做 `0`-based 紧凑索引，因此 `plan.group_slots` 必须保持紧凑长度 `G + S`（`slot == 2 + index`）。
   - **跨世代原位复用算法（`compile_routing_plan_with_previous`）**：当上一世代 `prev_plan` 的显式组数 `prev_G == G` 时，所有在新世代仍被引用的 `S1` 目标名若其旧索引 `idx` 满足 `G <= idx < G + S`，**原位保留同一 `idx`（`slot = 2 + idx`）**；新增 `S1` 目标名按规则首次引用顺序确定性填入 `G .. G + S` 空缺索引（若剩余待填目标多于空缺则依序追加在尾部，始终保持 `0 .. G + S` 无空洞紧凑数组）。
   - 在 `transaction.rs:306` 以 `plan_matches_effective_slots(&old_plan, &new_config)` 替代仅比对显式组的 `old_plan.matches_group_slots(&new_config_groups)`，确保 `S > 0` 且无降级（`!box_rt.has_reload_degradation()`）时无变更重载仍走 `ReloadOutcome::Noop`（`transaction.rs:337-342`）与路由状态复用（`transaction.rs:489`）。
   - **内核流追踪字典兼容（恢复 B5）**：`compile_routing_plan_with_previous` 绝不污染运行时 `Config.groups` 或 `GroupManager`；仅在调用 `#[cfg(all(unix, feature = "native_api_ebpf"))]` `KernelTraceDictionary::prepare` / `fits` 时构造附加了 1 节点合成 `Group` 描述的临时 `Cow<Config>`，使内核流追踪无需修改 `honk-ebpf-runtime/src/kernel.rs` 即可解码 `S1` 槽位名。

3. **`S1` 槽位易主（含同名人仅 `node.id` 变更，C3）的冷 UDP 世代围栏 `s1_slot_fences`（修复 B3 & C3）**：
   - **根因**：`honk-ebpf-runtime/src/routing_matcher.rs:329-335` 中 `ActiveRoutingPlan::publish` 仅在 `minimum != 0 || group_can_compose_udp(name)` 时推进 `slot.minimum`，对普通裸节点及裸 `Chain` 节点恒不推进；且 `plan.group_slots` 仅存名称字符串，当某 `S1` 裸节点名称未变但凭据/`derive_id()`（`node.id`）改变时，`RoutingPushPlan::semantically_eq` 仍可为 `true` 导致不触发 `publish_routing_plan`、不分配新路由世代（`transaction.rs:766-775`，`C3`）。
   - **零 `honk-ebpf-runtime` 改动的完整闭环机制**：
     - 在 `ControlPlane` 上维护 `s1_slot_fences: parking_lot::RwLock<[u64; 250]>`（启动初值为 `[0; 250]`）与 `s1_slot_owners: parking_lot::RwLock<[Option<(String, Option<uuid::Uuid>)>; 250]>`（显式组记录 `(group_name, None)`，`S1` 裸节点记录 `(node.name, Some(node.id))`；**D3 修复：在 `ControlPlane` 启动构造完成初始路由计划时，必须立即按 `initial_routing_plan` 与启动 `config` 填充初始 `s1_slot_owners`**，避免首次正常重载误判 `s1_owners_changed = true` 而发生无谓的路由重发与围栏抬升）；
     - **C3 修复**：在 `transaction.rs:766` 计算 `s1_owners_changed = *cp.s1_slot_owners.read() != next_s1_slot_owners`，并将 **`|| s1_owners_changed` 纳入 `routing_publication_needed`**！从而即使仅 `S1` 裸节点的 `node.id` 改变（名称与规则不变），也必定执行 `publish_routing_plan` 分配新 `new_routing_generation`；
     - 在 Phase-3 持 `plan_guard` 发布新 `new_routing_generation` 时，对 `idx in 0..250`：凡 `old_owner != new_owner` 且（`old_owner` 或 `new_owner` 的 `Option<Uuid>` 为 `Some`），立即置 **`s1_slot_fences[idx] = new_routing_generation`** 并更新 `s1_slot_owners`；
     - 在 `check_udp_group(slot, supplied_generation)`（`handoff.rs:96`）中强制校验 **`supplied_generation >= s1_slot_fences.read()[usize::from(slot - 2)]`**，低于围栏世代的旧冷 UDP 包一律拒绝（返回 `None` -> `PacketRejection::Cancelled`）。

4. **订阅提供裸节点作为路由目标的全生命周期规则（修复 B4 启动重启缺口：缓存体存在与刷新移除后重启）**：
   - **根因核实（B4 剩余缺口）**：网关启动在合并缓存订阅体（`gateway.rs:825,970` `SubscriptionSupervisor::prepare`）**之前**先对原始配置文件执行静态校验（`gateway.rs:485,494` `load_operator_config` → `configuration/operator.rs:34` `validate_detailed`），合并后又执行 `config.validate_assembled()`（`control/bootstrap.rs:42`）。若一旦有了磁盘缓存体就令静态校验拒绝未合并名称，第二次启动会在合并前直接报错失败；若订阅刷新移除了某节点，下次重启合并后仍缺失该节点也会被 `validate_assembled` 拦死无法启动。
   - **分阶段一致性准入契约（对齐 `crates/honk-config/src/config/strict.rs:409-429`）**：
     1) **合并前静态校验（`Config::validate_references_detailed` / `load_operator_config`）**：只要配置中**存在任一启用的订阅**（`self.subscriptions.iter().any(|s| s.enabled)`，不论磁盘是否已有缓存体），对未匹配 `builtins ∪ static_groups ∪ static_nodes ∪ endpoints ∪ tailscales ∪ bridges` 的裸路由目标名**一律不报硬错误**，仅产出非终局告警（`Severity::Warning`，`code = "unresolved-routing-target-awaiting-subscription"`，`SafeValue::Redacted`），将最终判定留到订阅合并之后；仅当**零启用订阅**时，未知路由目标直接硬拒绝报 `"unknown-routing-target"`。
     2) **合并后启动期（`SubscriptionSupervisor::prepare` + `Config::assemble` 之后，含冷启动未拉取、已有磁盘缓存体启动、以及上游刷新移除节点后的再次重启）**：
        - 若缓存体已提供该节点：正常解析并分配 `S1` 槽位（校验 `G + S <= 250`）；
        - 若启用订阅尚未完成首次拉取或**此前某次订阅刷新已移除该节点**导致合并后目标仍缺失：**启动期的 `validate_assembled` 与 `compile_routing_plan_with_previous` 绝不拒绝启动**，而是统一应用 fail-closed 降级——将该规则目标编译为 **`OutboundIndex::Block (1)` / `Route::Block`**，并在 `SharedDiagnostics` 写入告警（未拉取时为 `"unresolved-routing-target-awaiting-subscription"`，已有缓存体仍缺失时为 `"missing-subscription-routing-target"`，`SafeValue::Redacted`），确保进程在重启后始终可正常拉起且缺失目标流量安全阻断不漏 `Direct`！
     3) **运行期订阅刷新合并（`merge_authorized_subscription`）**：若刷新移除了已被路由引用的裸节点，同样将该目标编译为 **fail-closed `OutboundIndex::Block (1)` / `Route::Block`** 并写入 `"missing-subscription-routing-target"` 告警，不阻塞其余刷新节点生效；若刷新送达新节点使 `G + S > 250`，则 fail-closed 拒绝该次合并、写入 `"S1_SYNTHETIC_GROUP_LIMIT"` 诊断并保留现役世代。
     4) **运行期操作员主动重载（`SIGHUP` / API 配置重载，在 `rebase_subscription_nodes` 合并已缓存订阅节点之后判定）**：当所有启用订阅均已具备有效体（`!awaiting`）时，若操作员提交的新配置引入了合并后仍不存在的未知路由目标名，**硬拒绝该次操作员重载**报 `"unknown-routing-target"`（若仍存在尚未完成首次拉取且无缓存体的新启用订阅 `awaiting == true`，则按告警 + 临时编译为 `Block (1)` 放行）。
     5) **跨订阅迁移或 `node.id` 变化**：按 `Config::assemble` 确定性优先级绑定新 `node.id`，由上述第 3 条 `s1_owners_changed` 自动触发新路由世代与 `s1_slot_fences` 围栏。

5. **用户态全部消费点精确接线（恢复 B5 & N4）**：
   - `handoff.rs:778`（`outbound_index_to_name`）、`connection/tcp.rs:68`（`pin_tcp_dns_route`）与 `connection/tcp.rs:57`（`probe_unavailable_group`）：统一经 `active_routing_plan.read().plan.group_name(slot)` 反查名称，允许 `S1` 裸节点产出单节点拨号计划并在不可达时触发 `alive_set.notify_check_tcp(node.id)`；
   - `handoff.rs:587` 引入 `pub(in crate::control) enum CommittedUdpOwner<'a> { Group(&'a Group), BareNode(&'a str) }`（`committed_udp_owner`）供 `udp_ingress.rs:460` 转发 `must` UDP/53；`handoff.rs:96`（`check_udp_group` + `s1_slot_fences`）与 `handoff.rs:647`（`staged_udp_outbound` 优先返回 `S1` 槽位而非短路退回 `0xFD`）同步闭环；
   - `connection/udp.rs:290,331,469` 与 `control/reload/mod.rs:141,188`：在 `OutboundConstraint::Group` 下放行 `active_routing_plan` 登记的 `S1` 裸节点，并在 `resolve_outbound_plan_for_target` 中保留与单叶组一致的 sole-TCP-leaf 恢复拨号例外；
   - 启动期 `control/bootstrap.rs:62-63,283`、`control/lifecycle.rs:528` 与重载期 `transaction.rs:747,878`、`reload/connectivity.rs:217`、`control/runtime.rs:199`（`OutboundHealthPublisher::publish`）：将 `transition_group_count` 设为 `plan_guard.plan.group_slots.len().max(new_plan.group_slots.len())`；`group_connectivity_snapshot` 接收 `&RoutingPushPlan`，将 `S1` 裸节点纳入 `health_registrations` 与 `OutboundHealthIndex`，向 `OUTBOUND_CONNECTIVITY_MAP` 发布 6 维 `(TCP/DnsUdp/DataUdp x IPv4/IPv6)` 连通性位。

---

#### 门禁 4：跨平台 `observe`、`native_api_ebpf` 完整接线、`honk-platform::secure_fs` Win32/Unix 完整规格与 `.agents/rules/native-api.md` 同步（恢复 B5 & N5）

1. **兼容全量 CI 矩阵的 `native_api` / `native_api_ebpf` Cargo 特性拆分（完整内联恢复 B5）**：
   - `crates/honk-ebpf-runtime/` 保持 **0 改动**；
   - `crates/honk-core/Cargo.toml`：`native_api` 仅保留跨平台可移植依赖（`honk-dns/native_api`、`honk-provider/native_api`、`honk-group/{flow_observation,owned_tasks}`、`honk-outbound/{flow_observation,owned_tasks}`、`honk-router/native_api`）；新增 `native_api_ebpf = ["native_api", "honk-ebpf-runtime/native_api"]` 并纳入 `default`；
   - `crates/honk-native-api/Cargo.toml:16`：`gateway = ["honk-core/native_api", "honk-core/native_api_ebpf"]`；
   - `crates/honk-box/Cargo.toml:34`：`native_api = ["dep:honk-native-api", "honk-core/native_api"]`，新增 `native_api_ebpf = ["honk-core/native_api_ebpf"]`（因 `core` 激活 `"honk-native-api?/gateway"`，既有 `smoke`、`ci/build-android.sh`、`build.yml` 与 `Justfile` 的 `--features core,ebpf,...,native_api` 自动获得 `honk-core/native_api_ebpf`，零命令破坏）；
   - `.github/workflows/ci.yml`（`features-check` 中 `-p honk-core --no-default-features` 处改为 `--features ebpf,native_api_ebpf` 并新增 `--features userspace,native_api,rprx` 跨平台检查；`windows` lane 为 `honk-core` 增加 `native_api`）与 `.github/ci/prepare-kernel-test-bins.sh:13` 同步更新；
   - 移除 `crates/honk-core/src/observe.rs:13` 零调用的 `pub use honk_ebpf_runtime::kernel;`，解除 `crates/honk-core/src/lib.rs:18` `pub mod configuration;` 的 `#[cfg(unix)]`，将 `control/` 内 `KernelTraceDictionary` / `CapturedKernelRoute` 调用点收拢至 `#[cfg(all(unix, feature = "native_api_ebpf"))]`；同步更新 `.agents/rules/native-api.md:10`（删除 `"honk_core::observe with native_api is Unix-only"`，记录 `honk_core::observe` 现全平台可用而内核追踪字典隔离在 `native_api_ebpf` 下，`N5`）。

2. **`crates/honk-platform/src/secure_fs/{mod,unix,windows}.rs` 跨平台安全文件原语完整契约（完整内联恢复 B5）**：
   - **Symlink / Reparse-point 拒绝**：Unix 全路径/子项使用 `O_NOFOLLOW`；Windows 以 `CreateFileW(..., FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS, ...)` 打开并经 `GetFileInformationByHandle` 拒绝 `dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0`。
   - **语言无关保护态 SID DACL**：Windows 严禁使用本地化账户字符串（如 `"Administrators"`），统一经 `OpenProcessToken` + `GetTokenInformation(TokenUser)` 获取当前进程用户 SID，并经 `CreateWellKnownSid(WinLocalSystemSid / WinBuiltinAdministratorsSid)` 构造 `SYSTEM` 与内置管理员组 SID；设置 `PROTECTED_DACL_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION` 切断 `%TEMP%`/`ProgramData` 父目录继承，仅授予该 3 个 SID `GENERIC_ALL`（目录附加 `OBJECT_INHERIT_ACE | CONTAINER_INHERIT_ACE`）；`GetSecurityInfo` 校验拒绝任何外部 SID ACE（支持与 Unix `0o700`/`0o600` 对等的 `tighten` 权限收紧）。
   - **打开后身份与重解析点复核（`FileIdentity`）**：Unix 比对 `(st_dev, st_ino)`；Windows 比对 `(dwVolumeSerialNumber, file_index)` 并强制复核 `!FILE_ATTRIBUTE_REPARSE_POINT`（显式弥补 SQLite Windows VFS 忽略 `SQLITE_OPEN_NOFOLLOW` 的缺口）。
   - **高偏移哨兵 `FileLock`（解决 Windows 强制字节锁与读 PID 冲突）**：Unix 使用 `Flock<File>`；Windows 以共享模式 `FILE_SHARE_READ | FILE_SHARE_WRITE`（**显式省略 `FILE_SHARE_DELETE`** 防止锁文件被移走）打开 `<dir>/.honk.lock` 或 `<data_dir>/run/honk-userspace.lock`，对高偏移哨兵字节 `0xFFFF_FFFF_0000_0000`（长度 `1`）调用 `LockFileEx(LOCKFILE_FAIL_IMMEDIATELY [| LOCKFILE_EXCLUSIVE_LOCK])`，在互斥并发锁持有的同时保留文件头部偏移 `0..64` 无强制字节锁，供其他进程正常读取持有者 PID。
   - **原子替换与防覆盖创建**：Unix 写同目录 `0o600` 临时文件 + 权限继承 + `fsync` + `renameat` / `renameat2(RENAME_NOREPLACE)` + 目录 `fsync`；Windows 写保护态 DACL 临时文件 + `FlushFileBuffers` + `ReplaceFileW(..., REPLACEFILE_IGNORE_MERGE_ERRORS)`（保留目标文件既有 DACL；当目标尚不存在报 `ERROR_FILE_NOT_FOUND` 时回退 `MoveFileExW(..., MOVEFILE_REPLACE_EXISTING)`），防覆盖创建走 `MoveFileExW(..., 0)`。Task 1 在 Windows CI 上直接运行上述 DACL/重解析点/高偏移锁/原子替换/SQLite 并发锁实测用例验证。

3. **统一 `StateDb` 与 `SubscriptionSupervisor` 具名解封清单（N5）**：
   - 将 `crates/honk-provider/src/{state.rs,state/startup.rs}` 统一至 `secure_fs`，将旧版迁移器 `state/import.rs`（`LegacyFile`）与 `subscription/store.rs`（`LegacySubscriptionStore`）标为 `#[cfg(unix)]`（非 Unix 提供空桩），删除 `crates/honk-provider/src/state/non_unix.rs`；
   - 在 `crates/honk-provider/src/subscription.rs` 中精确解除以下具名项的 `unix` 门禁（保留 `#[cfg(all(unix, test))]` 仅用于 Unix 专属测试）：`mod store`、`mod supervisor`、`mod network`（改为 `#[cfg(feature = "native_api")]`）、`SubscriptionStore`/`SubscriptionSupervisor*`/`AuthorizedSubscription`/`SubscriptionAuthorizations`/`prune_bodies` 导出（同时删除 `#[cfg(not(unix))] pub fn prune_bodies` 空桩）、`route::{failure_code, failure_stage}`、`SubscriptionHttp::Owned` 与 `new_owned`（改为 `#[cfg(feature = "native_api")]`）、`pause_network`、`fetch_and_store`、`fetch_and_store_with_conditional`、`persist_content`。

---

#### 门禁 5：双文件掩蔽解除、`< 1,500` 行拆分与精确 `<= 50,000` LOC 台账（N6 & C5 校准）

- **双文件顶层 `#[cfg(test)]` 掩蔽彻底解除**：
  - `crates/honk-core/src/runtime/gateway.rs`：移除第 25–28 行（`RotatingLogFile`）与第 55–56 行（`open_state_db`）两处顶层 `#[cfg(test)]`（改为无条件 `pub(crate) use`），并将 `gateway.rs`（真实 1,730 行）拆分为 `engine/build.rs`、`runtime/ebpf_component.rs`、`box_runtime.rs` 与 `~850` 行的 `runtime/gateway.rs`（`< 1,500` 行）。
  - `crates/honk-core/src/userspace.rs`：当前计 `44` prod 行（总 2,309 行，第 45 行 `#[cfg(test)] mod bridge;`，第 989 行才是 `#[cfg(test)] mod tests`，即第 `1..=988` 行为 **988 行真实生产代码**）。将第 45、52 行 `#[cfg(test)]` 移至文件末尾解除掩蔽（`+944` 行），并删除其中迁入 `EngineCore` 的 `UserspaceState`/`build_dns`/`Sources`/`UserspaceFlowSource`（约 `-668` 行），仅保留 `~320` 行薄外观（较基线 `44` 行净计 **`+276` 行**）。
- **C5 数字精确对齐**：将 `stats/`（`1,194` 行）、`ntp.rs`（`244` 行）与 `clash_log.rs`（`244` 行，连同 `QUIET_TARGET` 重导出与 `honk-provider/clash_api` `tracing-subscriber` 依赖，扣除 `honk-core` 重导出行后净减 `-1,674` 行）迁入 `honk-provider/`，并为 B1–B5/C1–C4 新增逻辑预留 `+1,320` 行后，预算总计精确为 **`~49,387 <= 50,000`**，留有 **`613` 行**硬余量：

| 变更项 | 计入 `prod_lines()` 变化 | 累计行数 |
| :--- | ---: | ---: |
| 当前基线（`testing` @ `2439bba4b`） | — | `51,011` |
| `runtime/gateway.rs` 解除第 25、55 行 `#[cfg(test)]` 掩蔽（`24 -> 1,730`） | `+1,706` | `52,717` |
| `userspace.rs` 解除第 45、52 行掩蔽（`+944`）并删除 `UserspaceState`/`build_dns`/`Sources`（`-668`，保留 ~320 行外观） | `+276` | `52,993` |
| 下沉 `sniffing.rs` [399] + `control/{quic [501], packet_sniffer [685], tcp_sniff [188]}` → `honk-router/src/sniff/`（`honk-router/src/lib.rs == 1,449 <= 1,500`；`bridged.rs` 与 `flow_sniff.rs` 留 `honk-core` 保无环） | `-1,758` | `51,235` |
| 下沉 `stats/` [1,194] + `ntp.rs` [244] + `clash_log.rs` [244]（含 `QUIET_TARGET` 重导出）→ `honk-provider/` | `-1,674` | `49,561` |
| 收拢 `runtime/process.rs` 锁辅助与 `prepare_runtime_data_dir` → `honk-platform::secure_fs` | `-120` | `49,441` |
| `experimental/mode.rs` 内联测试（`lines 353, 729..=1152`）移至末尾 `#[cfg(test)]`（计入 `ModeController` 后净值） | `-260` | `49,181` |
| 删除 `flow_router/gateway.rs` [-135]、`userspace/{health,reload,reload_check,tailscale}.rs` [-539]、`control/bootstrap.rs` 重复装配 [-250]、`box_runtime.rs` 旧 `SubscriptionRefresh`/`HealthCheck` 组件 [-190] | `-1,114` | `48,067` |
| 新增 `engine/{mod,budget,build,reload,flow_source}.rs` [+820]、`BoxRuntime` `Reloadable` + 重叠排空重试 + `ebpf_component.rs` + `ebpf_stub.rs` [+300]、`S1` `s1_slot_fences` + 订阅目标全生命周期 [+200] | `+1,320` | **`~49,387` (`<= 50,000`，余量 `613` 行)** |

---

#### 门禁 6：单一 Mode 所有权契约（异步 `ModeController` 完整规格，恢复 B5 & N7）

- `ModeController`（`crates/honk-core/src/experimental/mode.rs`）是 `SharedModeState` 的**唯一所有者与写入入口**（与 Unix `DatapathFlagsHandle` 及 Clash API 共享同一 `SharedModeState` `Arc`）：
  1. **启动初始化与 `CacheDb` 保留语义（B5 & N7）**：
     - 当 `cfg!(feature = "native_api") && config.experimental.native_api.enabled` 时，在全平台强制以 `ModeState::native(modes)`（`"Rule"`、`Selection::Target(None)`、`ModeSource::Config`）启动并挂载 `Observation.catalog`，忽略但**不删除**磁盘 `CacheDb` 中已有的 `clash_mode` / `clash_global` 行（运行期亦不覆写这两行，关闭 `native_api` 重启仍可恢复）；
     - 否则从 `mode_db`（`CacheDb`）恢复 `clash_mode` 与 `clash_global`；
     - 构造完成时**立即调用 `honk_adapter::publish_mode_id(mode_id)`**。
  2. **`apply_clash_mode(&self, mode: &str, cfg: &Config, endpoints: &EndpointManager) -> Result<ModeState, ModeMutationError>`（在守护事务串行锁下执行）**：
     - 大小写不敏感匹配 `modes`；Native 模式下切入 `"Global"` 且当前目标为空时，自动选取首个 catalog 组或首个节点，仍无可用目标则返回 `ModeMutationError::Unavailable`（HTTP `503`）；
     - 同步更新可选 Unix `DatapathFlagsHandle` 写 BPF map（失败立即回滚返回错误）；更新 `SharedModeState` 并调用 **`honk_adapter::publish_mode_id(mode_id)`**；非 Native 模式下持久化 `CacheDb`；挂载 `Observation` 时发布 **`"runtime.updated"`** SSE 事件。
  3. **`apply_global_selection(&self, selection: String, cfg: &Config, endpoints: &EndpointManager) -> Result<ModeState, ModeMutationError>`（B5 & N7）**：
     - 未重名遮蔽时规范化 `"DIRECT" -> "direct"`、`"REJECT" -> "block"`；
     - **Native vs 非 Native `Endpoint` 边界（N7）**：Native 模式下（`ModeState::is_native()`）`ModeTarget` 严格保持 `Node { id, name } | Group { id, name }`，选择 `Endpoint` tag 明确拒绝返回 `ModeMutationError::Unsupported`（HTTP `400`）；非 Native 模式下（`Selection::Name`）允许 `groups ∪ nodes ∪ endpoints ∪ builtins`；
     - 同步更新可选 `DatapathFlagsHandle`（`Global + direct` 切换 `DATAPATH_FLAG_OFFLOAD_ALL`）、`SharedModeState`、**`honk_adapter::publish_mode_id`**、`CacheDb`（仅非 Native）与 **`"runtime.updated"`** SSE 事件。
  4. **`prepare_publication(&self, replaces_sources: bool) -> PreparedModePublication`（B5 & N3）**：
     - 在配置源激活重载（`replaces_sources && is_native()`）的 Phase-3 提交中全平台原子重置回 `ModeState::native(modes)`（同步刷新 `publish_mode_id` 与 `"runtime.updated"`）；订阅合并（`replaces_sources == false`）保持现役运行模式；`commit()` 返回 `anyhow::Result<()>`，失败置 `mode_reset_failed = true` 映射为 `ReloadOutcome::CommittedDegraded`。

---

#### 门禁 7：DNS 运行时世代租约、各平台默认 DNS / `servable_dns` / `FlowDns` 规则（恢复 B5）与 `EndpointComponent` 交接

1. **DNS 运行时世代租约与 `ReverseMapping` 保留**：
   - `EngineCore` 持有单一跨重载 `Arc<tokio::sync::Mutex<DnsCache>>`、`Arc<DnsServiceProvider>` 与 `DnsService::with_provider(...)`（`dns_service.reverse` 为跨重载唯一 `ReverseMapping`，退役 `UserspaceRouter.dns_names`）。
   - 重载构建 `new_upstream_pool` 时自动调用 `new_upstream_pool.sync_tailscale_handles(...)` 同步活跃 `TailscaleManager` 句柄；Phase-3 提交时将旧 `DnsRuntime` 迁入 `Draining`（`2,048` 并发查询租约预算、`MAX_RETIRED_RUNTIMES = 4`、`30s` 租约排空上限）并完整保留 `DnsCache`。
2. **平台默认 DNS、`servable_dns` 与 `FlowDns` 回退规则（完整内联恢复 B5）**：
   - `DnsConfig::default()` 在 **Android 保持 `223.5.5.5:53`**（避免回环进 53 端口拦截），在 **Linux / Windows / macOS 保持 `Local`**（读系统 hosts 与 nameservers）；
   - **当 `!config.has_ebpf_inbound()`（纯用户态 / TUN / Server 模式）时**：对运行时 DNS 配置应用 `servable_dns`（当 `!dns.has_upstreams() && dns.fallback == Upstream("default")` 时改写 fallback 为 `AsIs`），并装配 `FlowDns { service: Some(dns_service), reverse: Some(dns_service.reverse), default_dns_fallback: raw_cfg.dns == DnsConfig::default(), system_fallback: SystemDnsFallback::UserspaceHostOrBesideTun }`；
   - **当 `config.has_ebpf_inbound()`（Unix eBPF 网关模式）时**：不改写 `AsIs`，装配 `FlowDns { service: Some(dns_service), reverse: Some(dns_service.reverse), default_dns_fallback: false, system_fallback: SystemDnsFallback::MarkedBootstrap }`（严守 `.agents/rules/datapath.md` 防环纪律）。
3. **`EndpointComponent` 热重载**：完全执行**门禁 2 第 4 条**契约（针对实跑 `RunningEndpoint.config` 求差 `C2`、全集合 `binds_overlap`、每条目 `TaskTracker` + `Masque` 显式 `endpoint.close` + `wait_idle` + 2s `tracker.wait()` + 双路径 500ms `AddrInUse` 有界重试 `C1`、Phase-4 失败回退旧配置并汇报 `ReloadOutcome::CommittedDegraded` `B2`，同时跨重载保留进程级 `TailscaleEndpoint`）。

---

#### 门禁 8：Reload 与 Subscription 更新的唯一串行化及 `rebase_subscription_nodes` 契约（恢复 B5 & C4）

- 彻底删除 `UserspaceRouter::sources: parking_lot::Mutex<Sources>` 与 `box_runtime::SubscriptionRefreshComponent`。
- 全平台统一由 `SubscriptionSupervisor` 并发拉取（`MAX_ACTIVE_FETCHES = 4`，无锁 HTTP 请求携带 `(subscription_id: Uuid, revision: u64)`），所有操作员重载与订阅合并统一经门禁 2 的守护执行器（eBPF 激活时为 `ControlPlane::run()` 命令循环，纯用户态为 `EngineCore.inflight_mutations`，均持 `EngineCore.reload_lock`，`B1 & C4`）串行执行：
  1) **操作员配置重载（D1 修复：保持现行 `same_worker_spec` 修订号规则）**：先调用 **`rebase_subscription_nodes(&current_cfg, &mut next_cfg)`**——对满足 `same_subscription_fetch_identity` 的订阅保留其既有 `subscription_id` 及当前已准入的内存订阅节点，随后执行 `next_cfg.assemble(...)`；Phase-3 提交时**原样复用 `SubscriptionAuthorizations::publish(&current_cfg.subscriptions, &next_cfg.subscriptions)`**（`crates/honk-provider/src/subscription/supervisor.rs:91-147`，按覆盖 `override_dialer`、`enabled`、`update_interval`、`download_detour` 等完整字段的 **`same_worker_spec`** 判定是否递增 `revision`，绝不缩窄为 `same_subscription_fetch_identity`，防止 `override_dialer` 变更前发起的在途拉取携带旧拨号器生成的节点混入新配置），并通知 `supervisor_handle.reconcile(authorized)`；
  2) **后台订阅拉取合并（`merge_authorized_subscription`）**：在 `reload_lock` 下首先校验 **`authorizations.authorizes(subscription_id, revision)`**，若重载已推进或移除该订阅的 `(Uuid, revision)` 则直接丢弃过期拉取结果，彻底杜绝并发覆盖。

---

#### 门禁 9：启动前置序列与双实例锁、组件注册序（N8）、失败启动回滚 `abort_startup`（修复 B5）与优雅关闭（N9）

1. **完整前置启动序列与双实例锁契约（完整内联恢复 B5）**：
   1) **获取实例锁**：当 `config.has_ebpf_inbound() && !mock_ebpf` 为真时，获取宿主全局排他锁 `/run/honk-core.lock`（支持最多 `240s` systemd 重启交接等待）；其余所有场景（纯用户态、Windows、Linux Server、`--mock-ebpf`）统一通过 `secure_fs::acquire_data_dir_instance_lock` 获取作用域排他锁 `<data_dir>/run/honk-userspace.lock`（零触碰 `/run` 或全局 BPF 路径，保障普通用户无特权启动 `S5`）；
   2) **配置加载与环境准备**：加载原始配置（启用订阅时未知裸路由目标仅产告警，`B4`），经 `secure_fs` 准备私有 `data_dir`，调用 `ensure_builtin_nodes()`，初始化日志、CA 证书根、netns 与 bypass mark；
   3) **持久化与订阅/规则集组装**：打开 `StateDb`（`claim_state`）→ `SubscriptionSupervisor::prepare(&mut cfg)`（合并磁盘缓存订阅体）→ `cfg.assemble(resolve_group_filters)` → 启动期合并后路由目标准入（仍缺失的订阅节点目标编译为 fail-closed `Block (1)` + 告警诊断，不阻断重启，`B4`；有 eBPF 时校验 `G + S <= 250`）→ `prepare_remote_rule_sets(&mut cfg)`；
   4) **构建核心状态**：按门禁 1 的 9 步 DAG 构建 `EngineCore`；若 `has_ebpf_inbound()` 在 Unix 下启用，构建内嵌 `Arc<EngineCore>` 的 `ControlPlane`、创建 `(fatal_tx, fatal_rx): oneshot::channel<anyhow::Error>()` 并向 `EngineCore.datapath_executor` 注册命令发送端（`C4`）；
   5) **按精确正向顺序 `[0..=5]` 注册 `BoxRuntime` 组件（同时满足 TUN -> Tailscale `PostStart` 依赖 N8 与逆序 `ebpf.cleanup()` 置后 N9）**：
      - `[0] NtpComponent`（若配置 NTP：`Initialize` 启动并等待最多 3s 首包对时）
      - `[1] EbpfInboundComponent`（仅当 `has_ebpf_inbound()` 为真：Unix `ebpf`/mock 在 `Initialize`/`Start` 挂载钩子与 TPROXY 监听、在 `Started` 开放准入；非 eBPF 构建注册 20 行 `EbpfInboundStub` 在 `Initialize` 报错 `"eBPF inbound is not included in this build"`；未配置 `ebpf` 入站时零注册）
      - `[2] InboundComponent`（`Start` 打开 TUN 设备/路由与全部非 eBPF 用户态监听）
      - `[3] TailscaleComponent`（`N8`：在 `StartStage::PostStart` 启动 `TailscaleManager`——此时 `[2]` 的 TUN 已完成地址与路由配置，避免 Windows `auto_route` 绑定回环；启动后写入 `EngineCore.tailscale`、挂载 `TailscaleEndpoint` 句柄并同步 `UpstreamPool`）
      - `[4] EndpointComponent`（`WireGuard` / `Masque` / 已挂载句柄的 `TailscaleEndpoint`）
      - `[5] EngineBackgroundComponent`（`Started` 启动健康检查、`SubscriptionSupervisor` 与 `rule_set_remote`）
   6) **启动运行与顶层监控**：执行 `box_rt.start().await` → 启动 Clash / Native API 监听 → 进入顶层 `tokio::select!`，同时监听 `SIGINT`/`SIGTERM`、`SIGHUP` 与 `fatal_rx`（当 NFQUEUE 或 BPF janitor 发生准入后致命错误时，通过 `fatal_tx` 立即触发带 `fatal = Some(err)` 的关闭并以非零退出码退出，`N9`）。

2. **启动失败中止回滚契约（`abort_startup`——修复 B5 `BoxRuntime::start` 失败跳过 `drain_and_retire` 缺口）**：
   - **关键修复（`crates/honk-core/src/box_runtime.rs:137-146`）**：现行 `BoxRuntime::start()` 在任一后续组件阶段失败时会直接内部调用 `self.close().await`（受 10s `close_within_limit` 截断），若不先跑 `drain_and_retire` 就会在未做 NFQUEUE 围栏和无上限 `join_retirement_owner` 排空的情况下直接掉进 `[1] EbpfInboundComponent::close()` 的 `ebpf.cleanup()`！
   - 因此，在 `BoxRuntime` 上注册可选前置排空钩子 `pre_close_drain: Option<Box<dyn FnOnce() -> BoxFuture<'static, ()> + Send>>`（或将 `BoxRuntime::start()` 失败时的内部清理改为统一委托 `abort_startup`）：**无论是在 `BoxRuntime::start()` 的任一阶段（`Initialize` / `Start` / `PostStart` / `Started`）中途失败，还是在 `box_rt.start()` 成功后启动 Clash / Native API 监听失败，`abort_startup` 都必须严格按以下顺序回滚**：
     1) 关闭任何已启动的 API 监听，停止新变更并等待 `EngineCore.inflight_mutations` 收尾；
     2) **D2 修复：只要 `ControlPlane` 实例已经构造完成（因 `control/bootstrap.rs:280` 在构造期即已向 eBPF backend 发布初始路由计划与连通性，不论 `BoxRuntime` 是否已跑到 `[1] EbpfInboundComponent` 或甚至在注册组件前失败），都必须在 `BoxRuntime` 的 10s 单组件限时之外执行 `control_plane.drain_and_retire(true).await`**（`fence_runtime` → `quiesce_udp_epoch` → 停 watcher → `ebpf.detach_hooks()` → 停 DNS/epoch/NFQUEUE → **无 10s 截断等待 `join_retirement_owner` 跑完所有内核退役批次**）；
     3) 执行 `engine_core.retire_generations().await`；
     4) 若 `BoxRuntime` 已构造则执行逆序 `box_rt.close().await`（`[5] -> [4] -> [3] -> [2] -> [1] -> [0]`，确保在 `[4] Endpoint`、`[3] Tailscale`、`[2] Inbound/TUN` 全部关闭后由 `[1]` 执行 `dns_controller.shutdown`、`dns_audit.shutdown` 与 `ebpf.cleanup()`）；**若在 `[1] EbpfInboundComponent` 注册进 `BoxRuntime` 之前即失败，则在 `abort_startup` 中直接对 `ControlPlane` 执行等价的 `dns_controller.shutdown`、`dns_audit.shutdown` 与 `ebpf.cleanup()`**（`D2`）；
     5) 确保尚未移交或残留的 `subscription_supervisor`、`tailscale_manager` 与 `engine_core.finalize_persistence().await`（停止 `StateTick` 与 `DnsCache` 落盘任务）全部关闭，最后释放 `StateDb` 锁与实例锁。

3. **正常优雅关闭序列（`Step 1 Drain & Retire -> Step 2 Reverse Close -> Step 3 Persistence Finalize`，N9）**：
   - **Step 1（10s 单组件限时之外）**：停止 API 写准入并排空 `EngineCore.inflight_mutations` → 若启用 `EbpfInboundComponent` 则执行 `ebpf_component.drain_and_retire(fatal.is_some()).await`（无致命错误且 `shutdown_wait_connections` 为真时含最多 5s `drain_tracker.drain()`，随后无时间上限等待 `join_retirement_owner`）→ `engine_core.retire_generations().await`；
   - **Step 2（逆序 `BoxRuntime::close()` `[5]..=[0]`）**：`[5] EngineBackground` → `[4] Endpoint` → `[3] Tailscale` → `[2] Inbound/TUN` → `[1] EbpfInboundComponent`（最终 `ebpf.cleanup()`）→ `[0] Ntp` → `services` → `providers` → `certificate_providers`；
   - **Step 3**：`engine_core.finalize_persistence().await`（`state_tick.stop_and_join()` 与 `dns_cache` 落盘）→ 释放 `StateDb` 锁与实例锁。

---

### 4.2 PR 2 分任务实施清单（Subagent-Driven，Tasks 1–6）

- **Task 1（`§11` 维护者授权）：跨平台 `honk_platform::secure_fs`、统一 `StateDb`/`SubscriptionSupervisor`、`native_api_ebpf` 拆分、无环叶模块下沉（`sniff`/`stats`/`ntp`/`clash_log` + `QUIET_TARGET`）及 `.agents/rules/native-api.md` 同步**
  - 实现 `crates/honk-platform/src/secure_fs/{mod,unix,windows}.rs`（§4.1 门禁 4 完整 Win32 SID DACL / 重解析点拒绝 + `FileIdentity` / 无 `FILE_SHARE_DELETE` 高偏移 `0xFFFF_FFFF_0000_0000` `LockFileEx` / `ReplaceFileW`）及跨平台实测用例；
  - 统一 `crates/honk-provider/src/{state.rs,state/startup.rs}`，按门禁 4 具名清单解封 `subscription.rs`，删除 `state/non_unix.rs`；
  - 完成 `native_api_ebpf` Cargo/CI 接线、`honk-inbound`/`honk-endpoint`/`tokio-util` 顶层依赖提升，更新 `.agents/rules/native-api.md:10`；
  - 内联 `hkdf_expand_label` 将无状态嗅探迁入 `honk-router/src/sniff/`（`lib.rs == 1,449 <= 1,500`）；通过 `honk_adapter::BarePoolProbe`、原始整数 NFQUEUE 统计参数、可选 `tracing-subscriber`（`honk-provider/clash_api`，`C5`）与 `QUIET_TARGET` 重导出（`C5`），将 `stats/`、`ntp.rs`、`clash_log.rs` 无环迁入 `honk-provider/` 并在 `honk-core` 重导出。
  - 提交：`feat(platform,core): add cross-platform secure_fs, unified StateDb, and portable observe`。
- **Task 2（`§11` 维护者授权）：异步 `ModeController`（B5 & N7）与 `BoxRuntime` 两阶段 `Reloadable`（实跑集合求差 C2、`binds_overlap`、嵌套子任务全跟踪 `TaskTracker` + 有界重绑重试 C1/D4 与 `CommittedDegraded` B2）**
  - 将 `experimental/mode.rs` 内联测试移至末尾 `#[cfg(test)]` 并实现完整异步 `ModeController`（`publish_mode_id`、`"runtime.updated"`、Native 下拒绝 `Endpoint` Global 目标、保留磁盘 `CacheDb` Clash 行）；
  - 实现 `PostCommitReport`/`PreparedReload`/`Reloadable`（含 `has_reload_degradation` `C2`）、基于实跑 `RunningInbound.config` / `RunningEndpoint.config` 求差（`C2`）、`binds_overlap` 全集合重叠判定、每条目 `TaskTracker` **向下透传跟踪全部嵌套 QUIC 单/双向流、看门狗与数据报子任务**（`hysteria2.rs:239-283`、`tuic.rs:333-483`、`masque.rs:434-436`，`D4`）及 UDP 回包任务 + 显式 `endpoint.close` + `wait_idle` + 2s `tracker.wait()` + 新旧双路径 500ms `AddrInUse` 有界重试（`C1`）、Phase-4 失败回退旧配置 + `ReloadOutcome::CommittedDegraded`（`B2`），并新增**带活跃 QUIC/UDP 会话的同端口热重载单测**及**降级后重刷同配置跳过 `Noop` 自愈单测**。
  - 提交：`feat(core,inbound): add overlap-safe two-phase BoxRuntime Reloadable and ModeController`。
- **Task 3（`§11` 维护者授权）：`S1` 合成单节点 BPF 槽位、启动初始化 `s1_slot_owners`（D3）与 `s1_slot_fences`（B3 & C3）、订阅路由目标全生命周期（B4 & N4）**
  - 在 `honk-config` 与 `honk-core` 落地门禁 3 订阅路由目标全生命周期规则（启用订阅时合并前静态校验仅产告警；启动合并后及刷新移除后缺失目标编译为 fail-closed `Block (1)` + 诊断不阻断重启；操作员重载在 `!awaiting` 下拒绝未知目标；合并前后双检 `S1_SYNTHETIC_GROUP_LIMIT`），并在 `offline/admission.rs:31` 原样透传 `DetailedConfigError`；
  - 实现 `compile_routing_plan_with_previous`（含 `KernelTraceDictionary` 临时 `Cow<Config>`）、`plan_matches_effective_slots`、**在 `ControlPlane` 启动构造期由 `initial_routing_plan` 填充初始 `s1_slot_owners`（`D3`）**、`s1_slot_fences` + `s1_owners_changed` 纳入 `routing_publication_needed`（`C3`）、`CommittedUdpOwner` 及全部消费点；新增普通/`Chain`/仅变 UUID 的 `S1` 冷 UDP 围栏单测，以及**带已缓存订阅体重启**和**订阅刷新移除节点后重启**两项重启回归单测（`B4`）。
  - 提交：`feat(core,config): add S1 synthetic BPF slots with cold-UDP fences and subscription target states`。
- **Task 4（`§11` 维护者授权）：跨平台 `EngineCore`、守护任务与 `ControlPlane` 命令分发（B1 & C4）、`userspace/config.rs` 全序列守护落盘（B1）、原样保持 `same_worker_spec` 修订规则（D1）、唯一 `publish_sync_view`（N1）与 `UserspaceRouter` 薄外观**
  - 实现 `crates/honk-core/src/engine/{mod,budget,build,reload,flow_source}.rs`：对接 `datapath_executor`（eBPF `ControlPlane::run()`）与 `inflight_mutations`（纯用户态）（`C4`），**原样调用 `SubscriptionAuthorizations::publish(&current.subscriptions, &next.subscriptions)` 保持 `same_worker_spec`（覆盖 `override_dialer` 等全字段）递增 `revision`（`D1`）**，将 `honk-native-api/src/userspace/config.rs` 的 `replace_source`/`commit`（持 `OwnedMutexGuard` 跨 `reload` -> `staged.replace` -> 失败回滚 `reload`）与 `reload_file` 整体封装入 `run_daemon_mutation`（`B1`），新增**在 `reload` 提交后、`staged.replace` 前断连丢弃调用方 Future** 的回归单测；
  - 所有配置/组变更出口统一走 `publish_sync_view`（`N1`），跳过 `has_reload_degradation()` 时的 `Noop`（`C2`），保留 `TailscaleComponent` 在 `PostStart`（`N8`），精简 `UserspaceRouter` 为薄外观并更新全部 **5 处 `reload`** 与 **3 处 Mode 写入**调用点。
  - 提交：`refactor(core): introduce daemon-owned EngineCore transactions and slim UserspaceRouter facade`。
- **Task 5（`§11` 维护者授权）：`ControlPlane` 收敛为 `[1] EbpfInboundComponent` + 20 行 stub、凡 `ControlPlane` 已构造即执行 `drain_and_retire` + `cleanup` 回滚（B5、N9、D2）、全分支 `RAII` 回滚（N3）、解除 `gateway.rs` 双掩蔽并校验 `<= 50,000` LOC**
  - 新建 `box_runtime/ebpf_stub.rs`（20 行）与 `runtime/ebpf_component.rs`（含 `fatal_rx` 与 10s 限时外的 `drain_and_retire` 无上限 `join_retirement_owner`），确保**只要 `ControlPlane` 已构造（含组件尚未注册进 `BoxRuntime` 前的启动失败、`BoxRuntime::start` 任一阶段失败、API 监听失败或正常关闭），均先在 10s 限时外执行 `drain_and_retire` 再执行逆序 `close()` / `ebpf.cleanup()`**（`B5`、`N9`、`D2`）；
  - `ControlPlane` 内嵌 `Arc<EngineCore>`，删除 `flow_router/gateway.rs`，在 `transaction.rs` 以状态机守卫保证所有 `Rejected` 分支执行 `prepared_box.rollback().await`（`N3`）并在 `has_reload_degradation()` 时跳过 `Noop`（`C2`）；解除 `gateway.rs` 第 25、55 行掩蔽并硬性断言 `honk-core prod LOC <= 50,000`（无 `WARN:`）且 0 文件 `> 1,500` 行。
  - 提交：`refactor(core): unify ControlPlane on EngineCore, unmask gateway.rs, and enforce <=50k LOC`。
- **Task 6（非 `§2`）：Changelog 片段、整分支 `CONTRIBUTING.md` §6 对抗深审与 GitHub Actions `ci:full` 20/20 验收**
  - 新增 `changes/single-engine-phase2-engine-core.md`，完成锁定首尾 SHA 的 §6 对抗深审与维护者逐行人工审阅，推送并在 GitHub Actions 完成 `ci:full`（含 Task 1 Windows `secure_fs`/`StateDb` 实测与 eBPF 真实内核 VM）全绿验收。

# honk-box 单引擎统一实施计划（对齐 `sing-box` 单 `Box` + `ebpf` Inbound 模型）

- Status date: 2026-12-27（Rev 4 Final：Claude Code Rev 3 复审已签发 `GO`，并合入 N1–N5 全部任务级补丁）
- Baseline: `testing` @ `dcb203ad6` / `ef6b470c8`（`origin/main` @ `0b632da7a`）
- Reference: 本地 `sing-box` `testing-ebpf`（`box.go`、`include/ebpf.go`、`include/ebpf_stub.go`、`protocol/ebpf/`、`experimental/clashapi/ebpf.go`）与 `sing-ebpf`（`ARCHITECTURE.md`）
- Governance & Review Decision:
  - **路线裁决**：采用 `sing-box`「单 `BoxRuntime` + 跨平台 `EngineCore`/`FlowRouter` + Unix `EbpfInboundComponent`」路线；原 `single-engine-unification-design-v3.md` 已退役移除。
  - **执行状态**：**PR 1 已获最终 `GO` 签发，按 Subagent-driven 模式派工**（B1–B8 与 N1–N5 已全部闭环）；**PR 2–4 设派工前深化门禁（§2.2 全部 9 项）**。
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

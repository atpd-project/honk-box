# honk-box 单引擎统一实施计划（对齐 `sing-box` 单 `Box` + `ebpf` Inbound 模型）

- Status date: 2026-12-27（Rev 2：纳入肉嘟嘟 + 青栀联合复审决议）
- Baseline: `testing` @ `dcb203ad6` / `ef6b470c8`（`origin/main` @ `0b632da7a`）
- Reference: 本地 `sing-box` `testing-ebpf`（`box.go`、`include/ebpf.go`、`include/ebpf_stub.go`、`protocol/ebpf/`、`experimental/clashapi/ebpf.go`）与 `sing-ebpf`（`ARCHITECTURE.md`）
- Governance & Review Decision:
  - **路线裁决**：确认采用 `sing-box`「单 `BoxRuntime` + 跨平台 `EngineCore`/`FlowRouter` + Unix `EbpfInboundComponent`」路线；原 `single-engine-unification-design-v3.md`（9 万行 `ControlPlane` 移植 Windows 路线）正式退役并自仓库根目录移除。
  - **执行状态**：**PR 1 已批准派工，采用 Subagent-driven 模式**（逐 Task 独立实现 + 独立审查门禁）；**PR 2–4 设有派工前深化门禁**（PR 1 合入后先将 PR 2 深化至完整签名级 Task 计划并复审，再启动派工）。
  - **Risk Class (`honk-change`)**：**High**（零内核 eBPF ABI / NFQUEUE 状态机变更）。

---

## 0. 实测 `prod_lines()` 基线与架构路线决议

### 0.1 严格按 `ci/check-arch-limits.py` 实测的生产代码行数口径（修正版）

`ci/check-arch-limits.py` 的统计规则为：仅统计 `crates/honk-core/src/**/*.rs`（跳过路径含 `tests`、`*_tests.rs`、`tests.rs` 的文件），且每个文件在首个行首 `#[cfg(test)]` 处截断。`dcb203ad6` 实测基线如下：

| 目标路径 | `prod_lines()` | 文件总行数 | 备注（影响 PR 1 LOC 核算的关键事实） |
| :--- | ---: | ---: | :--- |
| **`crates/honk-core` 全库合计** | **51,916** | — | soft cap = `50,000`（当前已 WARN），hard cap = `55,000` |
| `crates/honk-core/src/inbound.rs` | **740** | 1,183 | 末尾 `443` 行为 `#[cfg(test)]`，删除它对 `honk-core` prod LOC 贡献为 **`-740`**（非 `-1,183`） |
| `crates/honk-core/src/userspace.rs` | **1,463** | 2,739 | 距单文件 `1,500` prod 行红线仅差 **37 行**，严禁继续往内塞代码 |
| `crates/honk-core/src/userspace/failover.rs` | **40** | 40 | PR 1 全文件删除（`-40` prod） |
| `crates/honk-core/src/userspace/bridge.rs` | **83** | 214 | PR 1 迁入 `flow_router/` 后删除重复实现 |
| `crates/honk-core/src/userspace/resolve.rs` | **134** | 334 | PR 1 迁入 `flow_router/` 后仅留薄测试/兼容入口或一并收敛 |
| `crates/honk-core/src/bridged.rs` | **136** | 136 | 已抽出的跨路由器公共 `Bridges` 辅助模块，PR 1 直接复用 |
| `crates/honk-core/src/runtime/gateway.rs` | **24**（失真） | 1,674 | 第 25 行存在顶层 `#[cfg(test)] pub(crate) use ...` 导致脚本提前截断；真实体量已超 1,600 行，**严禁把 `GatewayFlowSource` 塞进 `gateway.rs`** |
| `crates/honk-provider/src/download_route.rs` | **1,134** | 1,180 | 位于 `honk-provider`（**不计入** `honk-core` prod LOC）；其中约 `200` prod 行为 `#[cfg(feature = "server")]` 入站路由外包逻辑 |

**PR 1 真实 LOC 预算与硬门禁**：
- `honk-core` 内部毛删：`inbound.rs`（`-740`）+ `failover.rs`（`-40`）+ `userspace.rs` / `bridge.rs` / `resolve.rs` 重复拨号与入站实现（约 `-420 ~ -480`）= **约 `-1,200 ~ -1,260` prod 行**。
- `honk-core` 内部新增：`crates/honk-core/src/flow_router/` 模块目录（承接原 `inbound.rs` + `userspace` 入站路径 + 从 `honk-provider` 迁回的约 `200` prod 行入站判定 + `GatewayFlowSource`）= **约 `+900 ~ +1,080` prod 行**（单测独立放在 `flow_router/tests.rs`，按规则计 `0` prod 行）。
- **PR 1 核算结论**：`honk-core` prod LOC **净变化约 `-120 ~ -350` 行（硬门禁：PR 1 合入后 `honk-core` prod LOC 必须 `<= 51,916`，即零净增或净降）**；`userspace.rs` 从 `1,463` 降至 `~1,050` prod 行（解除单文件触顶风险）；`honk-provider` 同步额外净删约 `200` prod 行。`honk-core` 跌破 `50,000` soft cap 的主降幅在 **PR 2**（合并 `UserspaceState` 与 `PreparedControlPlane` 双份状态装配）兑现。

### 0.2 已锁定的全局架构决策（对标 `sing-box` `testing-ebpf`）

1. **单一跨平台底座（`EngineCore` + `BoxRuntime`）**：不把 9 万行 Unix `ControlPlane` 搬上 Windows，也不设 `--engine` 双引擎同包过渡开关。`ControlPlane` 瘦身为 Unix 专属 `EbpfInboundComponent`（对标 `sing-box/protocol/ebpf`），非 eBPF 构建仅注册 20 行 stub（对标 `sing-box/include/ebpf_stub.go`）。
2. **两项超越 `sing-box` 的能力禁止退化**：
   - **原地两阶段事务热重载**：`BoxRuntime` 采用 `Reloadable`（`prepare` → `commit` / `rollback`），完整保留 `crates/honk-core/src/control/reload/transaction.rs` 的零断连 BPF 代际切换与回滚（不退化为 `sing-box` `cmd_run.go` 的 `Close() + New()`）。
   - **内核 BPF 路由与零 §2 ABI 改动**：`crates/honk-ebpf*`、`crates/honk-nfqueue` 及 `crates/honk-core/src/control/udp_endpoint/` 的 ABI、锁序、NFQUEUE 320 围栏**一行不改**。
3. **跨阶段契约（`S1` / `S4` / `S5`）**：
   - `S1`：无 eBPF 入站时 `FlowRouter` 原生直指 `Node`/`Group`/`Endpoint`；有 eBPF 入站时在 PR 2 `prepare` 阶段为被直指的单 `Node`/`Endpoint` 分配保留段合成隐式槽位（API 隐藏、跨世代稳定复用、超限 fail-closed 报 `S1_SYNTHETIC_GROUP_LIMIT`）。
   - `S4/S5`：非 loopback + 匿名/空密码启动必拒；`>= 8` 字节密钥掩码回写必拒；非 eBPF 下内核专属 MCP 工具返回结构化 `{ "supported": false, "datapath": "tun" | "userspace" | "none" }`；无 eBPF 且未配 `dns.bind` 时无特权启动成功（不绑 `:53`、不建 `daens`）。

---

## 1. 现存双引擎实测缺陷（`testing` @ `dcb203ad6`，由 PR 1 直接修复）

1. **Gateway 服务端入站忽略 Clash `Global` / `Direct` 模式覆盖**：`CoreInboundRouter` 经 `crates/honk-provider/src/download_route.rs:413` 仅调 `router.route_action(&info)`，漏掉 `ModeState::override_outbound`（对比 `crates/honk-core/src/userspace/decide.rs:48`）。
2. **Gateway 服务端入站泄漏无标记 `tokio::net::lookup_host`（libc NSS）**：`crates/honk-core/src/inbound.rs:321,365,483,511,536` 在 `Direct`、`Endpoint` 与 `Proxy::dial_udp` 域名目标上直调 `tokio::net::lookup_host`，绕过 `cfg.dns` 且违反 `.agents/rules/datapath.md` 的 `SO_MARK` 防环不变量。
3. **Userspace UDP 入站在匹配域名规则前无条件抢先解析本地 DNS**：`crates/honk-core/src/userspace.rs:1251` 在 `decide_with_meta` 前无条件执行 `Self::first_target_addr`，导致被前置域名规则 `block` 或送往远端代理的域名 UDP 流量泄漏本地 DNS 并在无法解析时误报 `AddrNotAvailable`。

---

## 2. 四阶段路线图与 PR 2 派工前深化门禁

### 2.1 四阶段总览

| 阶段 | 核心交付物 | 关键删除项与 LOC 目标 | 准出门禁 |
| :--- | :--- | :--- | :--- |
| **PR 1（已批准，Subagent-driven）** | 新建模块目录 `crates/honk-core/src/flow_router/`（`#[cfg(feature = "userspace")]`）；固化 `FlowDns` 解析抽象与世代一致 `FlowSnapshot`；`UserspaceRouter` 与 `gateway.rs` 统一走 `FlowRouter`；修复 §1 全部 3 项缺陷 | 删 `crates/honk-core/src/inbound.rs`（`-740` prod）、`userspace/failover.rs`（`-40` prod）、`userspace` 重复拨号代码及 `honk-provider/server` 垫片；**`honk-core` prod LOC `<= 51,916` 且单文件全部 `< 1,500` prod 行** | `ci.yml` 全具名 lane（含 `ebpf` VM、`windows`、`features`、`android-lint`、`ci-ok`）全绿 + `check-arch-limits.py --strict-files` 0 违规 |
| **PR 2（派工前须过 §2.2 深化门禁）** | 合并 `UserspaceState` 与 `PreparedControlPlane` 用户态部分为跨平台 `EngineCore`（含跨平台 `observe`、`honk-platform` Windows/Unix `secure_fs` 与作用域实例锁）；`BoxRuntime` 落地两阶段 `Reloadable`；`ControlPlane` 收敛为 Unix `EbpfInboundComponent` + 非 eBPF 20 行 stub；落地 `S1` 合成槽位 | 消除双份状态装配与双份健康检查/NTP/订阅调度；**`honk-core` prod LOC 降至 `<= 50,000`（soft cap 以下）** | `ci-ok` 全绿 + Linux Server / Windows 无特权启动单测 + eBPF VM reload 回归全绿 |
| **PR 3（派工前基于 PR 2 深化）** | 在单一 `EngineCore` + 可选 `DatapathCapability` trait 上合并 `honk-clash-api` 与 `honk-native-api`；`honk-native-api/Cargo.toml` 中 15 个可移植依赖提至顶层；MCP 43 个共享工具统一路由 | 删 `crates/honk-clash-api/src/userspace.rs` 与 `crates/honk-native-api/src/userspace.rs` 及子模块 | Linux + Windows Native/Clash API 安全与契约单测双绿 + MCP 工具数代码断言绿 |
| **PR 4（收口）** | 合并 `crates/honk-box/src/main.rs` 双入口；`--tun`（`crates/honk-box/src/tun.rs`）收敛为合成 `InboundConfig::Tun`；切断 `server`/`rprx`/`dns_syslog` 对 `core` 的依赖并退役 `honk-box/core` feature；合并 Windows 单包（旧资产名保留一版）；更新三语文档与 `AGENTS.md` | 删 `crates/honk-box/src/core_entry.rs`、`userspace_entry`、`crates/honk-box/src/tun.rs` 及 `core` feature | 全发行包 `BUILD_INFO` 与组合 e2e + AWS 20G `stress-compare.yml`（`>= 3` 次中位数）+ `docs` lychee 全绿 |

### 2.2 PR 2 派工前深化清单（Pre-Dispatch Deepening Gate）

**硬规则**：PR 1 合入前及合入后，未完成以下 5 项精确到类型签名与锁序的子设计并通过复审前，**禁止对 PR 2 派发实现子代理**：

1. **`EngineCore` 与 `EbpfInboundComponent` 精确字段切分表**：逐字段对照 `PreparedControlPlane`（`crates/honk-core/src/control/bootstrap.rs`）与 `UserspaceState`（`crates/honk-core/src/userspace.rs`），明确 `ResourceBudget`、连接池、`UpstreamPool`、`AliveDialerSet`、`SubscriptionSupervisor`、`StateDb` 的唯一所有权与无环构造顺序（禁止双向 `Arc` 环）。
2. **`BoxRuntime` 两阶段 `Reloadable` 与 `transaction.rs` 锁序映射**：对齐 `crates/honk-core/src/control/reload/transaction.rs:716-728` 的写锁发布顺序，明确 `EndpointManager` 与用户态 `InboundServer` 在热重载时的行为（热差异更新 vs `restart_required_fields` 判定）。
3. **`S1` 合成隐式单节点槽位规格书**：对照保留槽位 `0 Direct | 1 Block | 2+ user groups | 0xFC..0xFF`，钉死保留段编号区间、跨世代按目标名稳定复用算法、BPF `group_slots` 容量上限常量及 `S1_SYNTHETIC_GROUP_LIMIT` 诊断输出格式。
4. **跨平台 `observe` 与 `honk-platform` `secure_fs` 拆分设计**：将 `honk_core::observe` 中 `honk_ebpf_runtime::kernel` 隔离至 `native_api_ebpf` 子门禁；单独列出 Windows SID DACL / Reparse-point 拒绝 / `LockFileEx` / `ReplaceFileW` 与 Unix `O_NOFOLLOW` / `flock` / `renameat` 的对等接口与测试矩阵。
5. **`gateway.rs` 历史掩蔽清理与文件拆分计划**：移除 `gateway.rs:25` 导致 `check-arch-limits.py` 提前截断的顶层 `#[cfg(test)] use`，将 `gateway.rs`（1,674 行）按职责拆至 `< 1,500` prod 行后再接入 `BoxRuntime`。

---

## 3. PR 1 可执行详细实施计划（Subagent-Driven 版）

### 3.1 模块目录结构锁定（拒绝单一大文件）

从 Task 1 起直接建立 **`crates/honk-core/src/flow_router/` 模块目录**（在 `crates/honk-core/src/lib.rs` 以 `#[cfg(feature = "userspace")] pub mod flow_router;` 导出），每个生产文件严格控制在 `120 ~ 380` prod 行：

```text
crates/honk-core/src/flow_router/
├── mod.rs       # FlowRouter 主结构、Builder、impl InboundRouter、within_setup_limit、ConnectionTracker 包装
├── dns.rs       # 先行锁定的解析器抽象：SystemDnsFallback、SystemResolver seam、FlowDns
├── source.rs    # GenerationStamp、世代一致 FlowSnapshot、FlowStateSource trait
├── decide.rs    # needs_destination_ip、run_resolve_rules（含世代指纹校验）、两阶段按需解析、ModeState 覆盖、Score 选路、bridge_flow
├── dial.rs      # 终端成帧跳判定、Direct（TCP + off-TUN UDP）、Endpoint、ProxyRegistry::dial_ref / dial_udp_*、other_members 回退与健康上报
├── gateway.rs   # #[cfg(all(unix, feature = "server"))] GatewayFlowSource（严格按 transaction.rs 锁序一次性取快照；不塞入 gateway.rs）
└── tests.rs     # #[cfg(test)] 单元测试与迁移自 inbound.rs 的回归测试（check-arch-limits.py 自动豁免 tests.rs）
```

### 3.2 先行锁定的两大核心契约（Task 1 编码前钉死，禁止实现期自由发挥）

#### 契约 A：解析器抽象 `FlowDns`（`crates/honk-core/src/flow_router/dns.rs`）

区分「有透明劫持/TUN 防环要求」与「纯用户态无劫持」两类系统回退语义，彻底封死 Gateway 回环与配置 DNS 拒绝后静默漏向系统 DNS 的漏洞：

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SystemDnsFallback {
    /// 严禁调用无标记 tokio::net::lookup_host（libc NSS）；
    /// 统一走 honk_transport::bootstrap::resolve_with(bootstrap::global(), host)
    /// （Unix 下使用带 SO_MARK 的 /etc/hosts + 数字 /etc/resolv.conf；Windows TUN 下走 nameservers_beside_tun()）。
    /// Gateway 模式强制使用此项（遵循 .agents/rules/datapath.md）。
    MarkedBootstrap,
    /// 纯用户态模式（无 eBPF 钩子）：
    /// 若 honk_transport::system_dns::nameservers_beside_tun().is_some()（已启动 TUN），自动退化为 MarkedBootstrap 防环；
    /// 仅在无 TUN 注册时调用 tokio::net::lookup_host 查询宿主系统解析器（保持 Docker/nsswitch/localhost 兼容）。
    UserspaceHostOrBesideTun,
}

/// 供单元测试确定性拦截系统回退调用、无需依赖宿主 /etc/resolv.conf 的内部 seam。
#[async_trait::async_trait]
pub(crate) trait SystemResolver: Send + Sync + 'static {
    async fn resolve_system(&self, mode: SystemDnsFallback, host: &str) -> std::io::Result<Vec<IpAddr>>;
}

#[derive(Clone)]
pub struct FlowDns {
    pub service: Option<honk_dns::DnsService>,
    pub reverse: Option<honk_dns::ReverseMapping>,
    /// 仅纯用户态在 cfg.dns == DnsConfig::default() 时为 true；Gateway 恒为 false。
    pub default_dns_fallback: bool,
    pub system_fallback: SystemDnsFallback,
    pub(crate) system_resolver: Arc<dyn SystemResolver>,
}
```

**`FlowDns` 行为铁律**：
1. **`resolve_for_source(&self, host: &str, src_addr: SocketAddr) -> io::Result<Vec<IpAddr>>`**：
   - 若 `host` 本身是字面量 IP（含 `[ipv6]`），直接返回，不发任何查询；
   - 若 `default_dns_fallback` 为 `true`，直接调 `system_resolver.resolve_system(system_fallback, host)`；
   - 若 `service` 为 `Some(svc)`：调用 `svc.resolve_name_for_source(host, src_addr).await`：
     - `Ok(ans)` → 非空则返回 `ans.into_addrs()`，空则返回 `ErrorKind::AddrNotAvailable`；
     - `Err(err)` 且 `matches!(err.downcast_ref(), Some(PlanError::MissingOriginalDestination))`（即命中 `as_is` 规则）→ 调 `system_resolver.resolve_system(system_fallback, host)`；
     - **其他任何 `Err(err)`（如 DNS `reject` 规则或上游失败）→ 立即 fail-closed 返回错误，严禁回退到 `system_resolver`**（保证 `userspace.rs` 既有 `os_dns_answers_only_for_default_or_as_is_dns` 100% 不退化）。
   - 若 `service` 为 `None`（未挂 DNS 的纯单测夹具）：调 `system_resolver.resolve_system(system_fallback, host)`。
2. **`resolve_through(&self, host: &str, server: &str) -> io::Result<Vec<IpAddr>>`**：用于指定了 `server` 的 `action: "resolve"` 规则；只走 `service` 的 `resolve_name_through(host, server)`，`service` 为 `None` 或查询失败/为空一律报错中止建连，不回退系统 DNS。
3. **`answer_client(&self, query: &[u8], src_addr: SocketAddr, stream: bool) -> Option<Vec<u8>>`**：调 `service?.answer_client(...)`，成功后写入 `reverse`（若存在）。
4. **`enrich_sniffed(&self, sniffed: Sniffed, target: &TargetAddr) -> Sniffed`**：若 `reverse` 存在则调 `or_dns_name(sniffed, reverse, target)`。

#### 契约 B：世代一致快照 `FlowSnapshot`（`crates/honk-core/src/flow_router/source.rs` & `gateway.rs`）

杜绝并发热重载期间读到「Gen N 的 `Router` + Gen N+1 的 `Config`/`GroupManager`/已关闭 `OutboundRuntimeRegistry`」撕裂状态：

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GenerationStamp {
    /// 当前世代 Arc<Config> 的指针身份（用于诊断与测试断言同一世代）。
    pub config_ptr: usize,
    /// Router::policy_fingerprint()，用于校验异步 resolve 期间路由策略是否发生变更。
    pub policy_fingerprint: [u8; 32],
}

pub struct FlowSnapshot {
    pub stamp: GenerationStamp,
    pub config: Arc<honk_config::Config>,
    pub router: honk_router::Router,
    pub groups: Arc<honk_group::group::GroupManager>,
    pub runtimes: Arc<honk_outbound::runtime::OutboundRuntimeRegistry>,
    pub endpoints: Arc<honk_endpoint::EndpointManager>,
    pub bridges: Arc<crate::bridged::Bridges>,
    pub dns: FlowDns,
    pub mode: crate::mode::ModeState,
    pub os_resolver: Option<IpAddr>,
    pub outbound_override: Option<String>,
    pub needs_process_lookup: bool,
    pub connect_timeout: Duration,
}

#[async_trait::async_trait]
pub trait FlowStateSource: Send + Sync + 'static {
    /// 一次性返回同一配置世代的自洽快照（禁止跨锁分步释放导致跨世代撕裂）。
    async fn snapshot(&self) -> FlowSnapshot;
    /// 同步热路径（供 TUN 每包查询 InboundRouter::bridges）。
    fn bridges(&self) -> Option<Arc<[honk_inbound::BridgeVia]>> {
        None
    }
    /// 同步接口（供 InboundRouter::supports_dns）。
    fn supports_dns(&self) -> bool {
        false
    }
}
```

**两端世代一致性实现规范**：
1. **`GatewayFlowSource::snapshot()`（`flow_router/gateway.rs`）严格锁序**：
   - 对照 `crates/honk-core/src/control/reload/transaction.rs:718-728`，热重载发布时**同时持有** `router.write()` → `config.write()` → `group_manager.write()` → `runtime_registry.write()` 四把写锁完成切换。
   - 因此 `GatewayFlowSource::snapshot()` 必须**按完全相同的锁序同时持有四把读锁**完成克隆后释放：
     ```rust
     let router_guard = self.router.read().await;
     let config_guard = self.config.read().await;
     // 以下两把为 parking_lot 同步读锁：持有期间严禁任何 .await！
     let router = router_guard.clone();
     let config = Arc::clone(&config_guard);
     let (groups, runtimes) = {
         let group_guard = self.group_manager.read();
         let runtime_guard = self.runtime_registry.read();
         (Arc::clone(&group_guard), Arc::clone(&runtime_guard))
     };
     drop(config_guard);
     drop(router_guard);
     ```
   - `GatewayFlowSource` 内部持有 `bridges_cache: parking_lot::Mutex<(std::sync::Weak<Config>, Arc<Bridges>)>`，**在构造时即用初始 `Arc<Config>` 预填充**（消除首包冷启动未命中）；`snapshot()` 中拿到上述同一世代 `config` 后按 `std::ptr::eq` 同步刷新/复用 `Arc<Bridges>`；同步 `fn bridges(&self)` 使用 `self.config.try_read()` 尝试刷新（若恰逢写锁持有则安全返回上一已提交世代缓存）。
2. **`UserspaceFlowSource::snapshot()`**：一次读取 `let state = Arc::clone(&self.state.read());`，所有字段均取自同一个不可变 `UserspaceState` 实例，天然单世代一致。
3. **`action: "resolve"` 跨 `await` 世代交接规则**：
   - 无 `resolve` 规则或未发起 `resolve` 异步查询时：全程使用入口处取得的**同一个 `FlowSnapshot`** 完成匹配与拨号。
   - 当 `run_resolve_rules` 实际发起了异步 DNS 查询时：查询返回后重新获取一次 `let latest = self.source.snapshot().await;`：
     - 若 `latest.stamp.policy_fingerprint != initial.stamp.policy_fingerprint` → 立即报错中止 `"the routing rules changed while '<host>' was being looked up"`（绝不把旧规则下标的解析结果套用到新规则上）；
     - 若 `policy_fingerprint` 一致（例如仅订阅节点/runtime 刷新而路由规则未变）→ 切换到 `latest` 继续选路与拨号，确保拨号使用的是最新未关闭的 `latest.runtimes`。

### 3.3 其余拨号与路由行为约束

1. **禁止使用 `try_probe_runtime` / `GuardedStream`**：所有 `Node` TCP 拨号统一走 `ProxyRegistry::dial_ref(Arc::clone(&snapshot.runtimes), target.dial_ref(), ...)`，确保 `Hysteria2` / `Tuic` / `AnyTLS` / `VLess` XHTTP & mux / `WireGuard` / `Masque` 共享连接池正常预热并产出 `transport_quality`。
2. **两阶段按需路由前解析**：
   - `snapshot.router.has_resolve_rules() == true` 时：仅执行 `run_resolve_rules`，不做隐式路由前解析，不触发 `unchecked_ip_rules`（保持 `ip_rules_below_a_resolve_rule_match_what_it_found` 通过）。
   - `snapshot.router.has_resolve_rules() == false` 时：先以 `dst_ip = 0.0.0.0` 初筛 `router.route_action(&info)`；仅当 `needs_destination_ip(&snapshot.router, prelim_matched.as_ref().map(|h| h.rule_id))` 为真时才调 `snapshot.dns.resolve_for_source` 并重跑 `route_action`；若解析失败且最终落向无代理跳的 `Direct`/`Bridge`，fail-closed 报错 `"did not resolve, so the IP rules before its direct route could not be checked"`。
3. **终端成帧跳与自定义 `direct` 节点**：仅 `node.id == DIRECT_NODE_ID && route.is_none()` 走裸 `Direct`；用户配置的 `type: "direct"` 节点（带 `bind_interface`/`netns`/`routing_mark`/`detour`）保留在 `Node` 路径经 `ProxyRegistry` 拨号。当终端成帧协议为 `Direct`、`Bridge`（TCP 保留全部 IP 顺序回退）、`Tailscale`、`WireGuard`、`Masque` 或 `Socks5`（`SocksVersion::V4`）时，拨号前经 `snapshot.dns.resolve_for_source` 解析 IP。
4. **Direct UDP 防环、Score 反馈与组中断 UUID**：Direct UDP 走 `OutboundDialer::default().bind_udp_to(resolved)`；组选路使用带 `ScoreTarget` 的 `ScoreSelectionContext`，保留 `entry.collapse`、`plan.health_family` 与 `RouteHealthRevision::admit()`；`ConnectionTracker` 统一用 `captured_groups`（无 `native` 时存组 UUID），`UserspaceRouter::interrupt_flows_on_change` 同步按组 UUID 中断连接。

### 3.4 Review Focus（6 项核心必测用例，全部落入 `flow_router/tests.rs`）

1. `concurrent_reload_never_yields_torn_flow_snapshot` — 模拟并发锁切换世代，断言 `FlowSnapshot` 内 `config_ptr`、`router`、`groups`、`runtimes` 永远来自同一世代，绝不出现跨代混配。
2. `flow_dns_enforces_marked_vs_host_fallback_and_never_leaks_on_reject` — 使用 mock `SystemResolver` 断言：配置 DNS `reject` 时绝不触发 `SystemResolver`；`MarkedBootstrap` 在 `as_is` 时走 bootstrap 而非无标记 `lookup_host`。
3. `clash_mode_override_honours_global_direct_and_must_rules` — 验证 `Global`/`Direct` 覆盖与 `must_direct`/`block` 终局性。
4. `configured_dns_resolves_direct_and_ip_only_outbounds_without_os_resolver` — 验证仅存在于 `cfg.dns` `hosts` 的 `.invalid` 域名在 `Direct` / IP-only 出站与 UDP 代理下无需系统 DNS 即可建连。
5. `udp_domain_matched_before_ip_rules_skips_local_dns_lookup` & `an_unresolved_domain_goes_direct_only_when_no_ip_rule_was_skipped` — 验证前置域名规则零本地 DNS 泄漏，以及滑过前置 `ip_cidr` 规则落向 `direct` 时 TCP/UDP 双栈 fail-closed。
6. `resolve_rule_aborts_when_policy_fingerprint_changes_mid_lookup` — 验证 `action: "resolve"` 查询期间策略指纹变化时安全中止，策略指纹不变而世代刷新时自动升级到新世代 `runtimes`。

---

### Task 1：新建 `crates/honk-core/src/flow_router/` 模块目录（不含 `gateway.rs` 接线）与 `GroupManager::report_udp_dial_failure`

**Subagent Scope:** 独立实现并自证 `flow_router/{mod,dns,source,decide,dial,tests}.rs` + `honk-group`，暂不改动 `userspace.rs` 与 `gateway.rs`。

**Files:**
- Modify: `crates/honk-group/src/group/alternatives.rs`（新增 `pub fn report_udp_dial_failure`）
- Create: `crates/honk-core/src/flow_router/mod.rs`
- Create: `crates/honk-core/src/flow_router/dns.rs`
- Create: `crates/honk-core/src/flow_router/source.rs`
- Create: `crates/honk-core/src/flow_router/decide.rs`
- Create: `crates/honk-core/src/flow_router/dial.rs`
- Create: `crates/honk-core/src/flow_router/tests.rs`
- Modify: `crates/honk-core/src/lib.rs`（新增 `#[cfg(feature = "userspace")] pub mod flow_router;`）

**Steps:**
- [ ] **Step 1**：在 `crates/honk-group/src/group/alternatives.rs` 新增 `GroupManager::report_udp_dial_failure(&self, target: &OwnedTarget, error: &anyhow::Error, family: IpVersion)`（与 `report_tcp_dial` 失败路径对称，使用 `ProbeDomain::DataUdp`）。
- [ ] **Step 2**：在 `flow_router/dns.rs` 与 `flow_router/source.rs` 先行落定 §3.2 契约 A（`SystemDnsFallback`、`SystemResolver`、`FlowDns`）与契约 B（`GenerationStamp`、`FlowSnapshot`、`FlowStateSource`）。
- [ ] **Step 3**：在 `flow_router/decide.rs`、`flow_router/dial.rs`、`flow_router/mod.rs` 实现完整 `FlowRouter`（复用 `crate::bridged` 实现 `bridges` 与 `bridge_flow`），每个文件生产代码严格 `< 400` 行。
- [ ] **Step 4**：在 `flow_router/tests.rs` 实现 §3.4 全部 6 项测试及从 `inbound.rs` 迁移的 `inbound_udp_crosses_every_hop_of_its_outbound`、`resolve_rules_route_and_dial_what_they_found`、`an_address_is_routed_by_the_name_dns_answered_it_for` 与 `proxy_sniff_tests!`。
- [ ] **Step 5**：本地门禁检查：`cargo fmt --all -- --check && python3 ci/check-arch-limits.py --strict-files`（记录此时 `honk-core` prod LOC 中间值），经独立 Reviewer 子代理审查通过后提交：`TZ=Asia/Tokyo git commit -m "feat(core): add unified FlowRouter module with FlowDns and coherent snapshots"`。

---

### Task 2：将 `UserspaceRouter` 切换至 `FlowRouter` 并清理重复入站拨号代码

**Subagent Scope:** 将 `UserspaceRouter` 的 `InboundRouter` 流量切至 `FlowRouter`，把 `userspace.rs` 从 `1,463` prod 行降回安全水位。

**Files:**
- Modify: `crates/honk-core/src/userspace.rs`
- Modify: `crates/honk-core/src/userspace/bridge.rs`
- Modify: `crates/honk-core/src/userspace/inspect.rs`
- Modify: `crates/honk-core/src/userspace/resolve.rs`
- Delete: `crates/honk-core/src/userspace/failover.rs`

**Steps:**
- [ ] **Step 1**：在 `UserspaceState` 中保存 `bridges: Arc<crate::bridged::Bridges>`；实现 `UserspaceFlowSource`（`FlowDns` 使用 `SystemDnsFallback::UserspaceHostOrBesideTun`，`default_dns_fallback: state.os_dns_fallback`，单次克隆 `Arc<UserspaceState>` 产出 `FlowSnapshot`），在 `UserspaceRouter` 中装配 `flow_router: FlowRouter`。
- [ ] **Step 2**：更新 `UserspaceRouter::interrupt_flows_on_change`：通过当前 `group_configs` 将组名映射为组 UUID（`group.id.to_string()`）调用 `self.tracker.snapshot_group`，对齐 `captured_groups`。
- [ ] **Step 3**：将 `impl InboundRouter for UserspaceRouter` 与 `UserspaceRouter::inbounds(&self)` 委托给 `self.flow_router`；删除 `crates/honk-core/src/userspace/failover.rs` 及 `userspace.rs` / `bridge.rs` 中重复的 `dial_node`、`connect_tcp`、`open_udp_internal`、`grant_bridge`、`within_setup_limit`、`inbounds` 字段（`userspace.rs` 内 3 处直调 `resolve_domain_addrs` 的单测改调 `FlowDns::resolve_for_source` 薄辅助函数）。
- [ ] **Step 4**：新增回归单测断言 `UserspaceRouter::open_udp` 命中前置域名 `block` 规则时零本地 DNS 解析即返回 `PermissionDenied`，且确认 `ip_rules_below_a_resolve_rule_match_what_it_found` 与 `os_dns_answers_only_for_default_or_as_is_dns` 保持语义一致。
- [ ] **Step 5**：运行 `cargo fmt --all -- --check && python3 ci/check-arch-limits.py --strict-files`（确认 `userspace.rs` prod 行数显著下降），经独立 Reviewer 子代理审查通过后提交：`TZ=Asia/Tokyo git commit -m "refactor(userspace): delegate InboundRouter to unified FlowRouter"`。

---

### Task 3：新建 `flow_router/gateway.rs`、切换 `gateway.rs`、删除 `inbound.rs` 并清理 `honk-provider`

**Subagent Scope:** 接通 Gateway 服务端入站，删除 `crates/honk-core/src/inbound.rs` 与 `honk-provider/server` 外包垫片，兑现 `honk-core` prod LOC `<= 51,916` 硬门禁。

**Files:**
- Create: `crates/honk-core/src/flow_router/gateway.rs`
- Modify: `crates/honk-core/src/flow_router/mod.rs`（导出 `#[cfg(all(unix, feature = "server"))] pub mod gateway;`）
- Modify: `crates/honk-core/src/runtime/gateway.rs`
- Modify: `crates/honk-core/src/lib.rs`（移除 `pub mod inbound;`）
- Delete: `crates/honk-core/src/inbound.rs`
- Modify: `crates/honk-core/src/userspace/tailscale.rs`
- Modify: `crates/honk-provider/src/download_route.rs`
- Modify: `crates/honk-provider/Cargo.toml`
- Modify: `crates/honk-core/Cargo.toml`

**Steps:**
- [ ] **Step 1**：在 `crates/honk-core/src/flow_router/gateway.rs`（`#[cfg(all(unix, feature = "server"))]`）实现 `GatewayFlowSource`：严格遵循 §3.2 契约 B 的四锁顺序（`router` → `config` → `group_manager` → `runtime_registry`）一次性构建世代一致 `FlowSnapshot`，启动时预填充 `(Weak<Config>, Arc<Bridges>)` 缓存，`FlowDns` 固定使用 `default_dns_fallback: false` + `SystemDnsFallback::MarkedBootstrap`。
- [ ] **Step 2**：在 `crates/honk-core/src/runtime/gateway.rs` 中将 `mode_state` 初始化与 `control_plane.set_mode_state(mode_state.clone())` 提至 `let box_rt = ...` 之前，更新 `abort_startup` 接收并关闭 `Option<box_runtime::BoxRuntime>`，并用 `FlowRouter` + `GatewayFlowSource` 替换 `inbound::CoreInboundRouter::new(...)`（`gateway.rs` 本身代码行数净减）。
- [ ] **Step 3**：删除 `crates/honk-core/src/inbound.rs` 及 `crates/honk-core/src/lib.rs` 的 `pub mod inbound;`。
- [ ] **Step 4**：将 `crates/honk-core/src/userspace/tailscale.rs:238` 的 `decision.unwrap().outbound_tag == "block"` 改为 `matches!(decision.unwrap().route, honk_provider::download_route::Route::Block)`；从 `crates/honk-provider/src/download_route.rs` 删除 `InboundRoutingContext`、`inbound_sniff_plan`、`resolve_inbound`、`decide_inbound`、`DownloadProxy::report_dial`、`DownloadProxy::alternatives`、`struct Resolved`、`fn needs_destination_ip` 及无用导入；移除 `honk-provider/Cargo.toml` 的 `server = []` 与 `honk-core/Cargo.toml` 的 `"honk-provider/server"`。
- [ ] **Step 5**：执行硬门禁校验：`cargo fmt --all -- --check && python3 ci/check-arch-limits.py --strict-files && ! git grep -n "CoreInboundRouter\|honk-provider/server" crates/`，核实 **`honk-core prod LOC <= 51,916` 且 0 文件超 `1,500` prod 行**；经独立 Reviewer 子代理审查通过后提交：`TZ=Asia/Tokyo git commit -m "refactor(core): replace CoreInboundRouter with unified FlowRouter"`。

---

### Task 4：补充 Changelog 片段、整分支终审与 GitHub Actions 全量 CI 验收

**Files:**
- Create: `changes/single-engine-phase1-flow-router.md`

**Steps:**
- [ ] **Step 1**：按 `changes/README.md` 新增 `changes/single-engine-phase1-flow-router.md`（`Fixed` 分类），运行 `python3 .github/ci/changelog.py render >/dev/null && cargo fmt --all -- --check`。
- [ ] **Step 2**：提交 `TZ=Asia/Tokyo git commit -m "docs(changelog): record unified FlowRouter fixes"`，检查 `git log --oneline --first-parent -n 6` 确认零 merge commit 且全部 GPG 签名完整。
- [ ] **Step 3**：派发独立 Whole-Branch Reviewer 子代理对整个 PR 1 diff 执行 `.agents/rules/review.md` 终审。
- [ ] **Step 4**：推送分支并在 `.github/workflows/ci.yml` 执行 CI-first 全套验证（先跑通 PR fast gate，再加 `ci:full` 标签执行单次 `gh run rerun <run-id>` 覆盖 `features`、`windows`、`android-lint`、`smoke`、`aarch64` 与 `ebpf` 真实内核 VM 门禁，禁止后台轮询），在 PR 描述中完整记录 workflow run URL、各具名 lane 结论及 `check-arch-limits.py` 实测 `honk-core` prod LOC 前后对比。

# honk-box 单引擎统一架构重构方案（v3 可派工版）

> 基线：`testing` @ `dcb203a`（2026-12-27 实测核对）。v3 修订 v2 复审（肉嘟嘟/青栀）全部阻断项：Phase 0 只解 feature 图、矩阵对齐后移、四层 trait 全签名、S1 拍板、Phase 2 拆分、验收改具名 lane 与可测口径。
> 目标不变：控制面唯一（`ControlPlane` + `CoreInboundRouter` + `BoxRuntime`），平台差异收敛到数据面；对齐 sing-box 单 `Box` 模型。时机：beta.21 之后。

## 0. 实测基线（修正数字）

| 项 | 实测值 | 出处 |
|---|---|---|
| `control/` | 160 文件 / 90,192 行（含测试） | v2 实测，复审确认 |
| `honk-core/src` cfg | 1,422 处（生产 1,242） | v2 实测 |
| userspace | 4,629 行（`userspace.rs` 2,739 + 子目录 1,890） | v2 实测 |
| MCP 共享工具 | **43** 个 `SHARED_MCP_TOOLS`；`list_devices` stdio-only，不在共享表内，HTTP 端点不存在 44/44 | `crates/honk-adapter/src/lib.rs:90-139` 逐项计数（见注） |
| userspace MCP | ABSENT 13 个 ⇒ **30/43** | `crates/honk-native-api/src/userspace/mcp.rs:6-22` |
| native-api unix 依赖 | `[target.'cfg(unix)'.dependencies]` **19** 个，其中真 unix 4 个（`honk-ebpf-common`、`honk-ebpf-runtime`、`libc`、`nix`），可移植 **15** 个 | `crates/honk-native-api/Cargo.toml` |
| honk-core prod LOC | 51,916；soft cap 50,000（已 WARN）、hard cap 55,000 | `ci/check-arch-limits.py:5` |
| 单文件门禁 | 1,500 prod 行，`prod_lines()` 在首个 `#[cfg(test)]` 截断；`--strict-files` 当前 0 违规 | `ci/check-arch-limits.py:7,40` |

注：复审称共享工具 42、userspace 29/42；v3 落笔时在 `dcb203a` 逐项复数 `SHARED_MCP_TOOLS` 为 43 项、ABSENT 13 项，故采用 43 与 30/43。派工时以代码计数断言（§8.6，Phase 0 固化）为准，文档数字不再作验收依据。

**净删行数口径**：Phase 4 毛删 4,629 行，但 `os_dns_fallback`、WAN 设备绑定防环、进程归属查询、`connect_direct_any` 超时竞速必须移植进统一引擎（估 1,200–1,800 行），**净删约 2,800–3,400 行**，不得再引用 4,500+ 净删。cfg 噪声主要在 `control/` 测试与 eBPF 门禁，统一后保留，不承诺 cfg 降幅。

**LOC cap 预算**：吸收 userspace 语义会把 honk-core prod LOC 推向 hard cap。每阶段 PR 必须报告 `check-arch-limits.py` 的 core prod LOC 增量；Phase 2a/2b 累计增量预算 ≤ +1,500，Phase 4 净删后目标回落到 ≤ 50,000（soft cap 以下）。若超预算，先拆 crate（如 `honk-platform` 承接 secure_fs/进程查询）再继续；**禁止静默上调 cap**，上调须独立 PR + 理由。v2 的「修改文件 <1,200 行」为自创口径，删除，统一用现行 1,500 门禁。

## 1. Feature 图全层清单与 Phase 0 解耦

### 1.1 现行耦合（全层，不止 honk-box）

```toml
# crates/honk-box/Cargo.toml
default    = ["jemalloc", "server_inbounds"]
server_inbounds = ["honk-core/server", "honk-inbound/server_inbounds"]
core       = ["dep:honk-ebpf-common", "dep:honk-ebpf-runtime", "dep:jiff",
              "dep:serde", "dep:url", "honk-native-api?/gateway"]  # 引擎选择，仅 unix 网关
server     = ["core", "honk-core/server"]      # 反向拉 core
ebpf       = ["core", "honk-core/ebpf", "honk-native-api?/ebpf"]
rprx       = ["core", "honk-core/rprx"]        # 反向拉 core（honk-core/rprx 本已无条件开启）
dns_syslog = ["core", "honk-core/dns_syslog"]  # 反向拉 core
clash_api  = ["honk-core/clash_api", "dep:honk-clash-api", "honk-native-api?/clash_api"]
native_api = ["dep:honk-native-api"]           # 不直接拉 honk-core/native_api；gateway 观测经 core 的 honk-native-api?/gateway 弱依赖激活
tailscale  = ["honk-core/tailscale", "honk-native-api?/tailscale"]
# honk-core 依赖无条件 features = ["userspace", "rprx"]

# crates/honk-core/Cargo.toml
native_api = ["honk-dns/native_api", "honk-ebpf-runtime/native_api", ...]  # 拉 unix-only ebpf-runtime
ebpf       = ["honk-ebpf-runtime/ebpf", "dep:honk-nfqueue", "honk-router/ebpf"]
server     = ["userspace", "honk-inbound/server_inbounds", "honk-provider/server"]
# honk-ebpf-common 为无条件依赖；jiff/clap 在 [target.'cfg(unix)'.dependencies]

# crates/honk-native-api/Cargo.toml
default = ["gateway"]
gateway = ["honk-core/native_api"]   # 经 honk-core/native_api 拉 honk-ebpf-runtime
ebpf    = ["honk-core/ebpf"]
# 19 个依赖挂 cfg(unix)，15 个可移植（§0）
```

入口分发：`crates/honk-box/src/main.rs:9-17,66-76` 以 `cfg(all(unix, feature = "core"))` 硬切 `core_entry` / userspace 入口。`lib.rs` 中 `control`（非 unix 为 stub）、`configuration`、`logging`、`runtime`、`native_bridge`、`inbound`（`cfg(all(unix, feature = "server"))`）均为 cfg 门禁，Phase 2 清单须全覆盖。

发行矩阵现状（`.github/workflows/build.yml:17,311-318,448`）：Linux `LINUX_FEATURES=ebpf,native_api,clash_api,rprx,jemalloc,server,tailscale` 且构建行另加 `core`；Windows client `clash_api,native_api,tailscale`、server 仅 `server_inbounds`；Android `ebpf,rprx,clash_api,native_api,tailscale`（无 server_inbounds）。

### 1.2 Phase 0 目标 feature 定义（钉死 alias 方向）

**alias 方向：`gateway_engine = ["core"]`，不是 `core = ["gateway_engine"]`。** 理由：`main.rs` 及全仓 `cfg(feature = "core")` 在 Phase 0 不动；若反向定义，启用 `ebpf` 将不再启用 `core`，网关构建会静默落入 userspace 入口。`gateway_engine` 只是语义别名，Phase 3 入口切换时再做全仓 cfg 机械改名（独立 PR、纯改名、CI 全 lane 验证）。

```toml
# crates/honk-box/Cargo.toml（Phase 0 后）
# Phase 0 对 honk-box 只做两件事：切断 rprx/dns_syslog/server 对 core 的反向依赖，
# 新增 gateway_engine 别名。其余 feature 定义与现行逐字一致，不动。
default    = ["jemalloc", "server_inbounds"]
server_inbounds = ["honk-core/server", "honk-inbound/server_inbounds"]
core = [  # 现行定义不变：引擎选择，仅 unix 网关构建启用
    "dep:honk-ebpf-common", "dep:honk-ebpf-runtime", "dep:jiff",
    "dep:serde", "dep:url", "honk-native-api?/gateway",
]
gateway_engine = ["core"]                                  # 新增别名，方向钉死
server     = ["honk-core/server"]                          # 只切 core，其余不变
ebpf       = ["core", "honk-core/ebpf", "honk-native-api?/ebpf"]
rprx       = ["honk-core/rprx"]                            # 只切 core
dns_syslog = ["honk-core/dns_syslog"]                      # 只切 core
clash_api  = ["honk-core/clash_api", "dep:honk-clash-api", "honk-native-api?/clash_api"]
native_api = ["dep:honk-native-api"]                       # 现行定义不变
tailscale  = ["honk-core/tailscale", "honk-native-api?/tailscale"]
```

`server` 切断兼容性：`build.yml` Linux 行显式带 `core,${LINUX_FEATURES}`，`server` 切断后 Linux 网关包功能不变；单独 `--features server`（无 `core`）明确归属 userspace/unified 引擎，Phase 0 在 `features` lane 加断言：`server`/`rprx`/`dns_syslog` 单独启用时 `cfg(feature="core")` 为假。`core` 内的 `honk-native-api?/gateway` 弱依赖语义不变：仅当 `native_api` 已启用时才激活 gateway 实现。

```toml
# crates/honk-core/Cargo.toml（Phase 0 后）
native_api = ["honk-dns/native_api", "honk-provider/native_api",
              "honk-group/flow_observation", "honk-group/owned_tasks",
              "honk-outbound/flow_observation", "honk-outbound/owned_tasks",
              "honk-router/native_api"]                    # 移除 honk-ebpf-runtime/native_api
native_api_ebpf = ["native_api", "honk-ebpf-runtime/native_api"]  # eBPF 专属观测，网关构建显式启用
```

`honk-ebpf-runtime` 在 honk-core 为 `cfg(unix)` 依赖：`native_api_ebpf`/`ebpf`/`dns_bench` 等引用它的 feature 只能在 unix 启用，Phase 0 在 features lane 加 Windows 目标的负向断言（启用即报错信息可读，而非深层链接错误）。`honk-ebpf-common` 无条件依赖改为 target 可选（`cfg(any(target_os="linux", target_os="android"))`）列入 Phase 0 清单；若牵动面过大，允许降级为 Phase 2a 首个 PR，但必须在 Phase 0 PR 描述中明示。`jiff`/`clap` unix-only：S3 超集 CLI 跨平台前，Phase 1 将 honk-core 对二者的使用收敛到 `honk-platform` 或提为顶层依赖，二选一在 Phase 1 PR 内定稿。

```toml
# crates/honk-native-api/Cargo.toml（Phase 0 后）
default = []                                               # 不再默认 gateway
gateway = ["honk-core/native_api_ebpf"]                    # unix 网关完整实现
userspace = []                                             # 现 userspace 桥，Phase 3 后删除
# Phase 1 新增 unified = ["honk-core/native_api"]，跨平台完整实现
```

调用方（honk-box `native_api` feature、build.yml）Phase 0 同步显式选择 `gateway`/`userspace`，禁止依赖 default。

### 1.3 Phase 0 范围红线

- **只做 feature 图解耦 + 安全默认落地（§5）+ 金标测试基线（§2）**。不改 `build.yml` 矩阵、不给任何发行包新增 API/监听面、不合并 Windows 包。矩阵对齐移到 Phase 1 完成之后（§4 Phase 1.5）。
- 零运行时行为变更：同一组 feature 输入，产出二进制的引擎归属与功能集与 Phase 0 前逐项一致，以 features lane 断言 + 五类发行包构建产物 `BUILD_INFO` 对照证明。
- Android 不在 Phase 0 加 `server_inbounds`（会拉 `honk-core/server=["userspace",...]` 进网关包并新增监听面）。

## 2. 语义契约 S1–S7 与金标测试（两类拆分）

S1–S7 差异表沿用 v2 §2，目标契约除 S1（§3 拍板）、S3（Windows 缺省路径改 exe 目录，见下）外不变。

**S3 修正**：Windows `-c` 缺省回退 **exe 所在目录** `config.json`，不用当前工作目录（服务上下文 cwd 可被劫持）；不存在则报清晰用法错误。Unix 缺省 `/etc/honk/config.json` 不变。

金标测试拆两类，禁止混断言：

1. **Characterization 基线**（`tests/engine_characterization.rs`，Phase 0 建立）：记录双引擎**现行分歧**，每条断言标注引擎与 S 编号。作用是防无意漂移；某阶段消除分歧时，对应断言在同一 PR 内改写并注明。
2. **目标断言**（`tests/engine_semantic_parity.rs`，Phase 0 建骨架）：断言统一后目标语义，按阶段用 `#[ignore = "phase-N"]` 或 feature 门逐条启用；Phase 3 准出时全部启用且对 unified 引擎全绿。legacy 引擎只跑 characterization，不跑目标断言。

配置兼容语料：Phase 0 收集存量配置样本（sing-box 习惯直指 Node、缺省 dns、纯服务端多实例等）入 `tests/fixtures/parity/`，两类测试共用；Phase 3 前跑一轮存量配置兼容扫描（strict parse 新拒绝项清单 + migration 说明），作为 Phase 3 准出条件。

## 3. S1 拍板：合成单节点槽位（不做 userspace-punt）

**决定：有 eBPF 入站时，直指单 Node/Endpoint 的路由规则编译为合成隐式 group 槽位；无 eBPF 入站时原生直指。userspace-punt 方案否决。**

否决 punt 理由：punt 引入 per-packet 用户态回退路径，与 NFQUEUE verdict、TPROXY 防环的交互未定义，热路径成本不可控，且与「eBPF 快路径零回退」目标冲突。合成槽位保持数据面全内核，语义可静态验证。

合成槽位规格：

- 编译期（reload prepare 阶段）为每个被直指的 Node/Endpoint 生成隐式 group：单成员、成员即该 Node/Endpoint、健康检查与 failover 退化为成员自身状态；group ID 从保留段分配（与用户 group ID 空间隔离，分配器在 `GenerationProjectionSink::prepare` 内完成，见 §4.2）。
- 槽位对用户不可见：不出现在 API group 列表、不可被 `select_group_node` 选中、配置回写不物化；诊断输出以 `synthetic:<target>` 标注。
- 一致性：同一目标在同一世代内槽位 ID 稳定；reload 跨世代按目标名复用 ID（避免 BPF map 全量抖动），目标消失则槽位随世代 retire 回收。
- 容量：合成槽位计入 group 总上限；超限在 prepare 阶段 fail-closed 报错（诊断码 `S1_SYNTHETIC_GROUP_LIMIT`，含超限数量与上限），绝不静默丢规则或拒绝整份合法配置之外的部分。合法 sing-box 配置在容量内永不因直指目标被拒。
- UDP/DNS：合成槽位与普通 group 走同一投影路径，UDP endpoint pool、DNS DOMAIN_MAP 无特例。
- 无 eBPF 时不生成槽位，`CoreInboundRouter` 原生解析 Node/Group/Endpoint 三类目标；两条路径由目标断言（§2）同构覆盖。

## 4. 四层 trait 全签名与所有权

现行 `Lifecycle`（`crates/honk-adapter/src/lib.rs:241-246`）只有 `name/start(stage)/close`，四阶段 `StartStage`。v3 不改 Lifecycle 签名；v2 文档的五阶段说法删除，统一按现行四阶段 + close 编排，drain 语义由 `DatapathLifecycle::drain` 显式承担（close 前调用，BoxRuntime 编排保证顺序）。

### 4.1 第一层 DatapathLifecycle 与入站 handoff

```rust
/// 入站流交接类型：数据面（TPROXY/UDP/NFQUEUE/TUN）把已截获流交给 CoreInboundRouter。
pub enum InboundHandoff {
    Tcp { stream: TcpStream, meta: InboundMeta },
    Udp { session: UdpSessionHandle, meta: InboundMeta },
    /// NFQUEUE verdict 流：路由决策后必须回 verdict，超时默认 drop（fail-closed）。
    Nfqueue { packet: NfqueuePacket, verdict: VerdictSender, meta: InboundMeta },
}
pub struct InboundMeta {
    pub original_dst: SocketAddr,
    pub mark: u32,                       // SO_MARK / bypass 标记，0 = 无
    pub process: Option<ProcessIdentity>,// 归属查询结果，查不到为 None 不阻塞
    pub ingress: IngressKind,            // Tproxy | UdpEndpoint | Nfqueue | Tun | Listener
}
pub trait InboundSink: Send + Sync {
    fn handoff(&self, flow: InboundHandoff) -> HandoffOutcome; // Accepted | Rejected(reason)，Rejected 时数据面立即 RST/drop 并计数
}
```

`CoreInboundRouter` 实现 `InboundSink`；监听型 inbound（mixed/ss/vless 等）不走 handoff，直接调 router 的 decide 接口。NFQUEUE verdict 超时与 queue 满策略沿用现行 `NfqueueRuntime` 语义，handoff 不改变。

```rust
#[async_trait]
pub trait DatapathLifecycle: Lifecycle {
    fn kind(&self) -> DatapathKind; // Ebpf | Tun | None
    /// 绑定入站交接出口；start(Initialize) 前调用一次。
    fn bind_inbound_sink(&mut self, sink: Arc<dyn InboundSink>);
    /// 世代切换前的排空：停止新截获、等待在途 verdict/accept 完成或超时。
    async fn drain(&self, timeout: Duration) -> anyhow::Result<DrainReport>;
    fn telemetry(&self) -> DatapathTelemetry;
}
```

实现：`EbpfDatapathComponent`（`cfg(all(unix, feature="ebpf"))`，内部持有具体类型 `EbpfBackend`/`UdpEndpointPool`/`NfqueueRuntime`/`BpfJanitor`，热路径零虚调用）；`TunDatapathComponent`（跨平台，见 Android 落点 §7）；Pure Server 不注册数据面组件。

### 4.2 第二层 GenerationProjectionSink（async 两阶段）

现行 reload 是异步事务 + `Arc<RwLock<Box<dyn EbpfBackend>>>` 共享句柄（`control/mod.rs:167`，`dns_control.rs` 同持）。投影 trait 因此设计为 async 两阶段，prepare 不触碰现行世代，commit 原子切换，rollback 释放预备资源：

```rust
#[async_trait]
pub trait GenerationProjectionSink: Send + Sync {
    /// 预备新世代投影（编译路由表、分配合成槽位、校验容量）；失败不影响现行世代。
    async fn prepare(&self, gen: u64, plan: &ProjectionPlan) -> Result<PreparedGeneration, ProjectionError>;
    /// 原子提交已预备世代；commit 失败必须保持旧世代生效并返回错误。
    async fn commit(&self, prepared: PreparedGeneration) -> Result<(), ProjectionError>;
    /// 放弃预备世代（prepare 后、commit 前调用）；幂等。
    async fn rollback(&self, prepared: PreparedGeneration);
    /// DNS 事实投影：带世代号，旧世代事实直接丢弃；返回是否已投影（背压信号）。
    fn project_dns_record(&self, gen: u64, fact: &DnsProjectionFact) -> ProjectionAck; // Applied | StaleGeneration | Dropped(reason)
    /// 回收旧世代 DNS 投影；与 project 的顺序由世代号保证，无需调用方排序。
    fn retire_dns_generation(&self, gen: u64);
    /// bypass IP 集更新（防环）；失败 fail-closed，reload 事务据此 abort。
    async fn update_bypass_ips(&self, gen: u64, ips: &BypassIpSet) -> Result<(), ProjectionError>;
    fn sync_forwarding_mode(&self, mode: ClashMode) -> Result<(), ProjectionError>;
    fn datapath_telemetry(&self) -> DatapathTelemetry;
}
/// 投影计划：只含编译产物引用，不耦合完整 Config/Router 类型。
pub struct ProjectionPlan {
    pub routing: Arc<CompiledRoutingTable>,   // 含合成槽位分配结果（§3）
    pub dns: Arc<DnsProjectionPlan>,
    pub bypass: Arc<BypassIpSet>,
}
```

`PreparedGeneration` 为不透明句柄（内部含 pin map 预备状态）；janitor sweep 与 retirement 不进 trait，由 `EbpfDatapathComponent` 内部按世代号驱动，trait 只暴露 retire 入口。Userspace/No-op 实现：prepare/commit/rollback 恒成功，`project_dns_record` 返回 `Applied`（仅核心反向 DNS 缓存），telemetry 标注 `datapath: none|tun`。

### 4.3 第三层 OutboundNetDiscipline 与 ProcessResolver

出站打标是 per-dial 路径，签名与错误策略钉死为 fail-closed（打标失败 = 本次 dial 失败，禁止无标记直连造成回环）：

```rust
pub trait OutboundNetDiscipline: Send + Sync {
    /// dial 前对 socket 施加防环纪律（SO_MARK / 接口绑定 / 无操作）。
    fn apply(&self, socket: &Socket, target: &DialTarget) -> Result<(), DisciplineError>;
    /// 目标是否应绕过数据面（bypass 判定，与 update_bypass_ips 的集合一致）。
    fn is_bypass(&self, addr: IpAddr) -> bool;
    fn kind(&self) -> DisciplineKind; // NetnsMark | InterfaceBind | Direct
}
pub trait ProcessResolver: Send + Sync {
    /// 按四元组查进程归属；查不到返回 None，不报错、不阻塞热路径（带超时上限）。
    fn resolve(&self, tuple: &FlowTuple) -> Option<ProcessIdentity>;
}
```

实现：`NetnsMarkDiscipline`（daens + SO_MARK）、`InterfaceBindDiscipline`（DefaultInterfaceMonitor + `IP_UNICAST_IF`/`SO_BINDTODEVICE`）、`DirectSocketDiscipline`（纯服务端，apply 为空操作）。ProcessResolver 实现：eBPF socket map / procfs / `GetExtendedTcpTable`。

### 4.4 第四层 PlatformHostOps 与 EngineApiBackend

```rust
pub trait PlatformHostOps: Send + Sync {
    fn secure_fs(&self) -> &dyn SecureFs;          // S5：O_NOFOLLOW/flock/renameat vs ReparseCheck/LockFileEx/ReplaceFileW
    fn instance_lock(&self, data_dir: &Path, scope: LockScope) -> Result<InstanceLock, LockError>; // S4 按资源作用域
    fn notify_ready(&self);                        // sd_notify / Windows service 状态
    fn install_signal_handlers(&self, tx: ShutdownTx) -> Result<(), HostError>;
}
/// Native/Clash API 后端抽象（Phase 1 落地）：API 层只依赖此 trait，不依赖引擎具体类型。
#[async_trait]
pub trait EngineApiBackend: Send + Sync {
    fn capabilities(&self) -> ApiCapabilities;     // 含 datapath kind、工具支持矩阵（结构化 supported:false 来源）
    async fn snapshot(&self) -> ApiSnapshot;       // groups/nodes/connections/dns 视图
    async fn reload(&self, req: ReloadRequest) -> Result<OperationId, ApiError>;
    async fn select_group_node(&self, group: &str, node: &str) -> Result<(), ApiError>;
    async fn close_connections(&self, filter: ConnectionFilter) -> Result<u64, ApiError>;
    fn datapath_telemetry(&self) -> DatapathTelemetry;
}
```

### 4.5 所有权与构造顺序（解循环）

构造顺序固定，禁止组件互相持有对方的 `Arc` 形成环：

1. `BoxRuntime` 构造 `PlatformHostOps`（secure_fs、锁）→ 取得 instance lock（S4 作用域判定后）。
2. 构造 `ControlPlane`（Router/GroupManager/DnsController），注入 `Arc<dyn GenerationProjectionSink>` 与 `Arc<dyn OutboundNetDiscipline>`——此时 sink 为占位 No-op，数据面组件构造后经 `ControlPlane::attach_projection_sink` 一次性替换（仅 start 前允许，替换后不可变）。
3. 构造数据面组件（Ebpf/Tun/无），组件持有 backend/pool/janitor 具体类型，并产出真实 projection sink 交给步骤 2 的 attach；组件需要 router 时只持有 `Arc<dyn InboundSink>`（即 CoreInboundRouter 的 trait 对象），不持有 ControlPlane。
4. `bind_inbound_sink` 后按 `StartStage` 四阶段 start；reload 事务只在 Started 后接受，Started 前的 reload 请求返回结构化错误 `not_started`，不排队。
5. 关闭顺序：停 API 监听 → `DatapathLifecycle::drain`（超时上限）→ ControlPlane close（世代 retire）→ 数据面 close（卸 TC/cgroup、回收 daens）→ 释放 instance lock。任一步失败继续后续步骤并汇总错误（沿用 `record_close` 语义）。

## 5. 安全默认（Phase 0 同步落地，不等矩阵扩张）

Phase 0 在**现有** API 表面上先落安全默认，矩阵扩张（Phase 1.5）新增监听面时直接继承，禁止先扩面后补防：

- 非 loopback 监听 + 空密码/匿名 ⇒ 启动拒绝（fail-closed），含 `allow_anonymous_loopback` 误配到非 loopback 的情形；匿名仅限显式开关 + loopback + 空密码三者同时成立。
- ≥8 字节密钥掩码回写拒绝；MCP 输出 `redact_mcp_result` 全覆盖；内核专属工具在非 eBPF 模式返回结构化 `{supported:false, datapath:"tun"|"userspace"|"none"}`，不伪造 pass。
- feature 存在 ≠ 组件注册：`native_api`/`clash_api`/`tailscale` 编译进二进制不自动监听，必须配置显式启用；默认监听地址 loopback。
- S5 secure_fs 对等实现（Windows SID DACL、reparse point 拒绝、`LockFileEx`、`ReplaceFileW`）是独立工程量，Phase 1 单独 PR，不与 API 打通同 PR 混审。
- Phase 0 准出含安全单测：非 loopback 匿名启动必拒、掩码回写必拒、匿名 loopback 正常路径不回归。

## 6. 分阶段路线

### Phase 0：feature 图解耦 + 安全默认 + 金标基线（零新监听面、零矩阵变更）
- §1.2 全层 feature 重定义；调用方显式选 feature；features lane 加引擎归属断言（含 `server` 单独启用、`native_api` Windows 负向断言）。
- §5 安全默认落地于现有表面 + 单测。
- §2 两类金标测试骨架 + characterization 基线 + 配置语料。
- MCP 工具数代码计数断言在 Phase 0 即固化进 `features` lane（`SHARED_MCP_TOOLS.len()`、userspace ABSENT 长度、HTTP 共享表与 stdio-only `list_devices` 分开断言，见 §8.6），不留到 Phase 4；此后工具增减必须同 PR 更新断言。
- 准出：五类发行包构建产物功能集与改前逐项一致（BUILD_INFO 对照）；`ci-ok` 绿（具名 lane 见 §8）；characterization 基线全绿。

### Phase 1：honk-platform secure_fs + API 跨平台打通
- **前置 types-first PR**（Phase 1 第一个 PR，先于 secure_fs 与 API 打通）：只落 §4 四层 trait 与关联类型（`EngineApiBackend`/`ApiCapabilities`/`ApiSnapshot`/`InboundHandoff`/`ProjectionPlan` 等）的类型定义与 No-op/占位实现，不改任何运行时路径；准出为全平台编译 + characterization 基线不改断言全绿。后续 PR 只填实现、不再改签名，签名变更须回 types-first 评审。
- secure_fs Windows 对等实现（独立 PR）。
- native-api 15 个可移植依赖提顶层；`unified` feature 落地 `EngineApiBackend`；clash-api 同步解 `cfg(unix)` 门禁。
- `jiff`/`clap` 跨平台收敛定稿。
- 准出：具名 feature 集（**不用 `--all-features`**，其含 gateway+ebpf 拉 unix-only 依赖，Windows 必然失败）：
  `cargo clippy --target x86_64-pc-windows-msvc -p honk-native-api --no-default-features --features unified,tailscale,clash_api` 与 `-p honk-clash-api` 同口径零警告；安全单测 Linux+Windows 双绿。gateway 实现等 Phase 2a 后再接 Windows 编译。

### Phase 1.5：构建矩阵对齐（Phase 1 之后）
- Linux Server 补 `clash_api,native_api,tailscale`；Windows 合并 client/server 为单包补齐 `server_inbounds,clash_api,native_api,tailscale`。Android `server_inbounds` 不在此阶段，移 Phase 3 与 unified 默认切换同批（VpnService 落点见 §7），避免监听面先于引擎切换扩张。
- **资产名迁移**：Windows 保留旧包名（client/server 两个 zip）一个版本周期，内容与新单包一致，Release Notes 明示弃用；`honk-server.exe` 名称消费者（脚本/systemd unit/.deb unit 名）在过渡期双写，Phase 4 才删旧名。systemd unit 变更须附升级说明与回滚步骤。
- 准出：矩阵各包 BUILD_INFO 功能集断言；新增监听面全部继承 §5 安全默认（安全单测对新包形态重跑）；**组合包 e2e 门禁**：合并后的 Windows 单包与补齐后的 Linux Server 包各跑一轮组合 e2e（同一二进制同配置同时启用 TUN/网关入站 + server_inbounds + native_api/clash_api 监听，验证防环、端口冲突报错、非 loopback 匿名拒绝、无特权启动），不得只测各 feature 单独启用。

### Phase 2a：unix 内抽接口（行为不变）
- 落地 §4 四层 trait 于 unix 网关路径：`EbpfDatapathComponent`、`GenerationProjectionSink` 两阶段、`OutboundNetDiscipline`、入站 handoff；`control/` 37 个耦合文件隔离到 ebpf 后端模块；超 1,500 行文件按职责拆分（以现行门禁为准）。
- 行为不变证明：characterization 基线不改断言全绿；eBPF VM lane（`ebpf` job）+ bench 对照（§8 噪声带口径）无回归。
- 准出：`ci-ok` 绿；LOC 增量在预算内（§0）。

### Phase 2b：Windows 编译岛
- 解除 `ControlPlane`/`CoreInboundRouter` 的 `cfg(unix)` 门禁（`lib.rs` 全清单：control/configuration/logging/runtime/native_bridge/inbound），以 compile-only cfg 岛逐个合入，每个岛独立 PR、独立可回滚；吸收 S1 合成槽位（无 eBPF 路径）与 S2 `os_dns_fallback`。
- 准出：`ControlPlane` + `CoreInboundRouter` 在 `x86_64-pc-windows-msvc` 与无 ebpf 的 `x86_64-unknown-linux-musl` 完整编译；`windows` lane 绿；`check-arch-limits.py --strict-files` 0 违规。

### Phase 3：`--engine` 双轨开关 + 默认切换 unified
- 见 §7 开关语义。Windows/Linux Server 默认 unified；Linux eBPF/Android 默认 unified（数据面组件不变，控制面统一）；legacy 保留一个 beta 周期。
- Android 在本阶段补 `server_inbounds`（自 Phase 1.5 移入）：与 unified 切换同批验证 VpnService fd 注入 + 服务端监听面，监听继承 §5 安全默认，组合 e2e（同 Phase 1.5 口径）在 Android 包形态重跑。
- 准出：目标断言全启用全绿；存量配置兼容扫描 + migration 说明发布；§8 全部硬门槛。

### Phase 4：删 legacy（beta.23+，弃用期满后）
- 删 userspace 4,629 行（净删口径 §0）、userspace API 桥、`--engine` 开关、旧资产名；三语文档 + `AGENTS.md`/rules 更新；MCP 工具数断言（Phase 0 已固化）随 userspace 桥删除更新为 unified 口径。
- 准出：core prod LOC ≤ 50,000 或 cap 调整已独立批准；`ci-ok` 绿。

## 7. `--engine` 开关语义与 Android 落点

**解析顺序**：`--engine` 在子命令分发**之前**由顶层预解析（扫描 argv 前段），决定引擎后再把剩余参数交给对应 CLI 解析。优先级：显式 flag > `HONK_ENGINE` 环境变量 > 平台默认。legacy 下管理子命令（mode/proxy/admin 等）报错语义：结构化用法错误并提示该子命令需 unified；unified 下 `--tun*`/`--outbound` 正常支持（S3 超集）。

**回退边界（明说）**：开关只回退编排层（userspace 编排 vs ControlPlane 编排）。Phase 1/2 改动的共享件（native-api backend、inbound router、secure_fs、超集 CLI）legacy 同样在用，共享代码回归退不掉，靠 characterization 基线防漂移。

**状态兼容**：unified 写出的 state DB schema 带版本号；legacy 启动时检测到更高 schema 必须拒绝并提示（不静默降级读）；经 API 回写的配置两引擎同格式（同一 config schema）；`data_dir` 锁按 S4 作用域，切换引擎不改变锁语义，禁止双开同一 data_dir。password_auth 状态库仅 unified 读写，legacy 忽略但不删除。

**安全边界**：`HONK_ENGINE` 降级到鉴权较弱的 legacy 是安全面——环境变量仅在 flag 缺省时生效，启动日志必须显式打印引擎选择与来源（flag/env/default）；systemd unit 模板不预置该变量。非特权用户能改 env 的部署形态下，文档明示此风险。

**适用范围与弃用期**：Linux eBPF/Android 包中 `--engine legacy-userspace` 含义为「不用 ControlPlane 编排、不用 eBPF 数据面」，启动时警告数据面降级。开关保留 beta.22 全周期，beta.22 启动日志与 Release Notes 发弃用警告；beta.23 删除，删除前 grep 文档/脚本引用并在 Release Notes 明示。写进 systemd unit/脚本的用法靠弃用警告期迁移。

**Android VpnService 落点**：`TunDatapathComponent` 的 Android 实现持有 VpnService fd（fd 所有权归组件，close 时归还/关闭顺序在组件内定义）；Phase 2b 只要求编译岛通过（fd 注入接口 `TunFdSource` trait），Phase 3 默认切换时 Android 走 unified + TunDatapathComponent，characterization 基线含 Android fd 注入用例。Android `server_inbounds` Phase 3 才补（自 Phase 1.5 移入，与 unified 默认切换同批），监听面继承 §5 安全默认。

**无特权启动门禁**：unified `ControlPlane` 无数据面时不得尝试 bind :53、创建 daens 或要求 caps/root。Phase 3 准出含无特权启动测试：普通用户、纯服务端配置、缺省 dns，启动成功且不监听 53；Linux Server 与 Windows service 上下文各一例。

## 8. 验收门槛（具名 lane / 可测口径）

删除 v2 的 `ci:full 20/20`、`65/65`（无源计数；`bench-server.yml` 不存在）。统一口径：

1. **CI 门禁**：以具名 run 的 `ci-ok` job 绿为准，lane 集合为现行 `ci.yml` jobs：`changes/docs/scripts/lint/test/smoke/build-ebpf/ebpf-build/ebpf/aarch64/features/windows/android-lint/ci-ok`（matrix legs 以 job 名 + leg 名引用）。每阶段 PR 描述写明 run ID 与 ci-ok 结论，不写 job 计数。
2. **协议互操作**：以现行 `stress-compare.yml` 与 `bench.yml` 的具名 suite 为准，PR 描述写明 suite 名与当次分母（由 suite 自身报告），不预设固定计数。
3. **AWS 20G 压测**：Phase 3 一次（Phase 2a 只跑 eBPF VM + bench 对照，省额度）。口径：基线与候选各 **≥3 次运行取中位数**，或复用已归档基线运行集（须注明 run ID 集合）；容差 = max(2%, 2×基线 MAD 噪声带)，指标逐项判定（direct TCP/HTTP RPS/UDP PPS）。单次运行不作判定。v2 引用的 run `52102004869` 为失败的 Stress Compare 运行，不得作基线；beta.21 未发布前基线以 beta.20 + testing 归档运行集为准并注明。
4. **RSS/体积按阶段**：Phase 3 双引擎同包期间，预算按「unified 默认配置、未启用可选监听」测：空载 RSS、启动时间、10k 连接内存三项对照 legacy，增量 ≤ +3.0 MiB（空载 RSS）；二进制体积增量 ≤ +2.5 MiB 以 Phase 4 删 legacy 后与 Phase 2b 末基线对比判定，Phase 3 只报告不判定（双引擎同包必然超）。
5. **安全专项**：§5 单测集 + 无特权启动（§7）+ 符号链接/reparse point 写入必拒 + 掩码回写必拒 + MCP 脱敏，每阶段重跑对应子集，Phase 3 全集。
6. **架构门禁**：`python3 ci/check-arch-limits.py --strict-files` 0 违规；core prod LOC 增量报告与预算（§0）；MCP 工具数以代码计数断言（`SHARED_MCP_TOOLS.len()` 与 ABSENT 长度）在 Phase 0 即固化进 features lane 并持续生效，文档数字不作依据。

## 9. 拍板清单（派工前确认）

- 方向与五阶段骨架（0/1/1.5/2a/2b/3/4）：批准后按序派工，每阶段独立 PR 链、独立可回滚。
- S1 合成槽位（§3）为已拍板方案，施工不得改回 punt；容量上限数值在 Phase 2a 首个 PR 以现行 group 上限实测值定稿。
- Windows 单包合并批准，旧资产名保留一版（§6 Phase 1.5）。
- LOC cap 不上调为默认；超预算先拆 crate（§0）。

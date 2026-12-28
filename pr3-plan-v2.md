# PR 3 方案 v2｜跨平台 Native、Clash 与 MCP 共用单一引擎

> **预估可以 GO（方案）**。本次仅静态核对 #348 head `d8cd37d` 的只读源码与方案，未构建、测试或运行。勾选只表示方案已有明确裁定，不能替代上游修复、人工复审或 CI 证据。

## hold-review.md 逐项自审

- [x] 1. 第二节列全 Native 存活树 88 个文件和依赖边界。第三节步骤 2a、2b 先移植并装配，再切读写。
- [x] 2. 第二节指定 PR 2 全程持同一把 reload_lock，第四节从真实入口交错验证，含替换失败和断连。
- [x] 3. 第五节逐名裁定 13 项，分别验 8 读、5 写及条件限制。
- [x] 4. 第三节限定核心净增 0 行，桥接先兑现删行，API 删行抵扣为零。
- [x] 5. 第六节列明 Windows 两个 API 包的独立测试命令、触发条件与防空跑要求。

## 开工门禁（HOLD）

**施工实行双 GO 门禁。** 大肥龙和 Claude 须分别对本次施工明确表态。任一方 HOLD 或未表态，均不得施工。方案的“预估可以 GO”不计作施工 GO。

- **PR 3 施工**须大肥龙 GO + Claude GO，且 PR 2 #348 已通过准出并合入 testing。
- **PR 4 施工**须大肥龙 GO + Claude GO，且 PR 2 #348 已通过准出并合入 testing，随后 PR 3 已合入 testing 且最终 CI 和验收全绿。

实施负责人逐项附完整 SHA、复审记录和 GitHub 报告，全部满足才签开工 GO。

- [ ] 核实 #348 已合入，核销主计划 §2.2 九项深化门禁与 §11 责任、人工逐行复审和披露，确认保护路径零改动。
- [ ] 第二节三项上游保证均有具名回归，含新入站提交前零转发、整笔编辑串行化、关停封写与排空。两条重载路径都在提交前拒绝 TUN 变化。编辑和 TUN 缺口由 PR 2 在合入前补齐。
- [ ] 核对最终修订的核心 ≤50,000 行、ci-ok、Linux Server 和 Windows 普通用户启动、原生 NTFS/DACL、真实 eBPF VM reload。跳过、零执行、仅 mock 均不放行。
- [ ] 固定含 #348 的 B0，核对合入后差异，按 B0 重测核心预算和受影响保证。
- [ ] 完成文件与责任人、真实签名、19 项依赖分流、gateway 全树逐文件归类、旧调用和用例、43 名及其中 13 项、平台与 CI 触发清单、首次降级落盘和权限失败裁决，落实适用授权，v2 复审通过。

依据 `plan.md` Rev 8 L37–39、58–59、349、380–388、429 和 `hold-review.md`。历史评审对照主计划 `10b0060e7` 与候选 `37e964fd7`，当时 #348 尚未合入，fmt 和 clippy 通过，nextest 仍在跑，Windows 与 eBPF VM 跳过。本次候选同样不能充当 B0。须核对最终修订的 fmt、clippy、nextest、Windows 和真实 eBPF VM 各自结果，不能沿用旧快照。

| 决策点 | 放行依据 | 缺证据时 |
| --- | --- | --- |
| 开始改代码 | 合入基线 B0、上游保证、文件责任、真实签名、依赖与工具清单均已核对 | 保持只读。底层保证缺失交回 PR 2 负责人 |
| 删除旧树 | 每个旧调用点都有去向，新入口通过原契约和故障用例，43 项逐名分派正确，旧测试逐名核销 | 保留旧模块，停在最近通过的提交，禁止双写 |
| 合入与推广 | 同一最终修订四格安全与契约测试、MCP 断言、范围检查和回退证据齐备 | 缺哪项就标明待验与负责人，不能用汇总绿灯补位 |

## 一、问题清单（按严重度）

| 级别 | 问题与影响 | 责任及关闭条件 |
| --- | --- | --- |
| 阻断 1 | 合入基线、实际事务入口和文件归属未固定。照旧行号搬 handler 可能绕过整笔写入协调 | 实施负责人完成第二节，PR 2 负责人补齐上游证据 |
| 高 2 | 依赖、装配、权限和写路径一起切换，失败难定位。删树还可能删掉唯一覆盖某行为的测试 | 构建与协议负责人按第三节分批切换，通过第四节契约检查及删树前核销 |
| 高 3 | 只数 43 项会漏掉覆盖注册、错分权限、同数换名和错派处理器 | MCP 负责人按第五节冻结独立期望，验证注册、可见性、分派及反例 |
| 高 4 | 空跑、跨提交拼结果、管理员环境替代普通用户，均会造成假通过 | CI 与平台负责人按第六节提交逐项证据和 Windows 原生报告 |
| 高 5 | 撤代码不能恢复未决事务，覆盖旧备份可能抹掉后续合法写入 | 发布与事务负责人按第七节演练隔离、排空、兼容检查和恢复 |
| 中 6 | 缺少逐步交接记录，复审时无法确定遗漏项和可退版本 | 实施负责人随每个检查点更新第八节 |

## 二、开工核对

### 1. 固定版本与上游责任

记录 #348 链接、实际合入提交、从 `origin/testing` 选取的完整 SHA（B0）及两者之间的差异。确认 B0 含合入内容，后续改动触及下表保证时补验受影响项。候选 head、PR 1 的 `2439bba4b` 和计划页首签核均不能代替 B0。

核对 PR 2 自身的 §11 责任与复审记录、L58 准出记录（含核心计数、ci-ok、Linux Server / Windows 无特权启动、eBPF VM reload）。下表每行附上游修订位置、复审结论及对应 SHA 的 GitHub 具名用例链接。PR 3 复验迁移后的接线，存储原语、锁文件、SQLite 和底层调度仍归 PR 2。

| 上游必须已保证 | PR 3 从真实入口复验 |
| --- | --- |
| 新入站提交前不转发，拒绝后候选资源释放 | API 重载期间向候选入站发流量，提交前业务转发为零。注入拒绝后旧入站可用、候选清零。与 API 监听启动失败分开测 |
| 版本检查、激活、替换、补偿统一协调，旧补偿不能覆盖后提交 | 按第四节交错 Native 编辑 A 与另一入口的写入 B，逐笔核对终态 |
| 先封外部与后台新写，再排空已接纳事务和执行器，最后退役 | 覆盖队列满、补偿中、第二监听失败、正常及 fatal 退出。HTTP、MCP、订阅无悬挂请求，无退役后发布 |

### #348 必修的两个缺口

**编辑竞态唯一修复方为 PR 2。** L384–388 的守护任务解决断连，Native 的 `config_lock` 只能串行本协议。若 A 激活后替换失败，Clash `PUT /configs`（`userspace.rs:350`）或 SIGHUP（`main.rs:400`）可能已提交 B，随后 A 在 `userspace/config.rs:377–385` 重载 previous 会撤销 B。选定 **全程持同一实例的 `EngineCore.reload_lock`**，禁止两次独立加锁的 reload 拼接。`d8cd37d` 的 `engine/reload.rs:300–305` 在每次本地重载内取锁，`userspace/config.rs:377–385` 仍分两次调用，不能证明这项保证。

1. Native 守护任务先取 `config_lock` 的 owned guard，提交一条完整编辑命令，等待终态才释放。纯用户态由受跟踪任务执行，eBPF 由 `ControlPlane::run()` 独占执行。只有最终执行方获取一次 `reload_lock`。命令携带版本条件和暂存文件所有权，传输层不能持引擎锁排队。
2. 在该锁内复核 expected、捕获 previous、校验并激活、执行安全替换、核实落盘，确定替换未发生时在锁内完成失败补偿，记录终态后解锁。调用要求已持锁的内部方法，禁止递归取锁、向自身队列发命令或反取 Native 锁。替换后状态不明按第四节隔离，禁止盲写 previous。关闭排空包含补偿和文件操作。
3. Native `reload_file`、Clash PUT 和 SIGHUP 同走该执行方，文件型请求在引擎锁内重读和校验，避免等待期间带入旧文件。Clash 和信号无需 Native 锁。MCP 写、Mode 和订阅提交也不得绕过引擎锁。
4. #348 用同步屏障分别让 Clash、SIGHUP 在 A 激活后进入，证明 A 终态前 B 无提交，解锁后 B 按最新源执行。两种执行方均验替换成功、失败补偿、断连和关停。PR 3 迁移后从真实入口复跑，不另造事务。

**用户态 TUN 拒绝归 PR 2。** `d8cd37d` 的 `honk-core/src/userspace.rs:108–121` 在接受后才检查重启告警。`box_runtime/reload.rs:563–581` 已有组件比较，但 `engine/reload.rs:441–514` 的 `commit_candidate_locked` 先走 Noop 判断，且仅在 BoxRuntime 可用时准备组件。按 L429 在持锁 Phase 1、Noop 之前复用 `reload_policy.rs:29–43` 的共享 TUN 比较规则，与 eBPF 的 `control/reload/transaction.rs:439–458` 对齐。只把 TUN 差异提为此项硬拒绝，保留组件复核。两路分别验增删改以 `inbounds.tun` 拒绝，版本、设备、编辑目标文件与旧流量不变，非 TUN 热更成功。用户态覆盖有无组件，外部已改文件不由拒绝操作复原。

### 2. 按 B0 建立文件和签名清单

每个文件标记“只读核对 / 修改 / 新增 / 删除”，填负责人、目标文件、提交和测试名。新增共享代码先核对 Cargo 依赖方向，避免两个 API crate 循环依赖。

| 分工 | 从仓库根开始查找 | 交付内容 |
| --- | --- | --- |
| 构建 | `crates/honk-native-api/Cargo.toml`，对读 `crates/{honk-box,honk-core,honk-clash-api}/Cargo.toml`、工作区清单及锁文件 | 15 行依赖表，每行填包名、别名、原 target 条件、目标通用 `[dependencies]`、版本来源、optional、default-features、features、传递依赖、构建脚本及原生链接依据 |
| 协议 | `crates/{honk-native-api,honk-clash-api}/src/{lib.rs,userspace.rs,userspace/}`，反查其他平台分支和外部测试 | 展开子模块、路由、鉴权、事件、重导出、条件编译和内联测试，区分保留的协议转换、迁移的操作及删除项 |
| 装配与核心 | `crates/honk-box/src/{main.rs,core_entry.rs}`、`userspace_entry` 定义，追至 `crates/honk-core/src/engine/`、`experimental/mode.rs`、组件及 `honk-platform` | 两条启动链各画到已有核心、能力提供方、监听句柄、写入执行器、配置文件原语和关闭负责人 |
| MCP 与 CI | 从 `crates/honk-adapter/src/lib.rs:98–143` 反查注册、列举、调用和传输扩展，对读 `.github/workflows/ci.yml`、过滤器、`ci/check-arch-limits.py` | 第五节工具清单、旧测试清册、真实包名、job、命令与组合 |

**签名页按调用链填写。** 贴 B0 完整限定名和 Rust 声明，注明可见性、feature、接收者与所有权、异步和生命周期、错误类型、断连及关闭责任。至少覆盖以下三组。

- 装配接收已有 `EngineCore`、可选 `DatapathCapability` 和协议配置，返回监听句柄或启动错误。列出启动、部分失败清理和关闭方法。若采用 trait 对象，检查对象安全、跨线程约束和无内核构建。
- 分派接收上下文、已认证身份和类型化请求，列出实际能力方法、参数、返回值及拒权、缺能力、执行失败、关闭的映射。
- 逐项追踪 `replace_source`、`commit`、`reload_file`、`reload_config`、`set_clash_mode`、`set_clash_global_selection` 或其替代接口。标出谁持有版本检查、激活、文件替换、补偿和终态。仅找到 `run_daemon_mutation` 不能证明事务完整。找不到完整入口就暂停并交上游确认。

### Native 存活树与移植表

**保留 Native 的 `gateway.rs` 与 `gateway/`。** 以 #348 head `d8cd37d` 的 `src/crates/honk-native-api/src/` 为根，根文件 1 个、子树 87 个，含嵌套测试。共 88 行，portable 83、DatapathCapability 后 2、Unix-only 3。下表是步骤 2a 的目标分工。每行只列一次，混合文件按拆分后的主职责归类。portable 表示通用代码须能脱离 Unix 与活动后端，DatapathCapability 后表示只把内核操作交给能力实现，Unix-only 表示保留的 Unix 实现或专属测试。所有通用测试都要换成可在 Windows 运行的夹具。表中标明直接依赖、父模块引入的依赖和仅含 eBPF 数据的样本。

| 文件 | 目标类别 | 当前依据与移植决定 |
| --- | --- | --- |
| `gateway.rs` | portable | ControlPlane 构造、eBPF backend、janitor、ControlCommand 和 Mode 直连（L52、76–79、148、252、990）。改注入核心、观测、可选能力与共享命令，隔离内联 eBPF mock |
| `gateway/auth.rs` | portable | 管理员凭据和会话，复用通用存储接口 |
| `gateway/auth/request.rs` | portable | 密码登录 HTTP 请求和会话校验 |
| `gateway/auth/storage.rs` | portable | 管理员记录持久化，安全文件操作走平台接口 |
| `gateway/auth/tests.rs` | portable | 凭据与会话契约共测，Unix PermissionsExt、OpenOptionsExt 用例拆出，Windows 补 DACL |
| `gateway/body.rs` | portable | 请求体限额、反序列化与错误定位 |
| `gateway/catalog.rs` | portable | 节点与组的不可变目录投影 |
| `gateway/catalog/tests.rs` | portable | 目录夹具和快照断言 |
| `gateway/config.rs` | portable | 配置权限与写入口，control::EnginePhase 改订阅共享生命周期 |
| `gateway/config/coordinator.rs` | portable | L17、52 的 ControlCommand 和 Activation 改接统一事务，抽离 control 日志与启动策略类型 |
| `gateway/config/coordinator/completion.rs` | portable | 激活终态和失败记录，使用中立结果 |
| `gateway/config/coordinator/managed_entries.rs` | portable | 托管条目编辑复用配置事务 |
| `gateway/config/coordinator/revisions.rs` | portable | 整树导入与版本激活走同一协调器 |
| `gateway/config/coordinator/tests.rs` | portable | 未确认替换等终态断言，eBPF JSON 夹具另分支 |
| `gateway/config/coordinator/validation.rs` | portable | L264 的 control::restart_required_fields 拆共享规则与能力专属检查 |
| `gateway/config/http.rs` | portable | 源读取、校验与协调器接纳的 HTTP 映射 |
| `gateway/config/revisions.rs` | portable | DB 版本列表、导入导出和激活，保留存储条件 |
| `gateway/config/tests.rs` | portable | ControlCommand、L239 的 ControlPlane 和 eBPF mock 换通用 HTTP 夹具，Unix mode、inode 另测 |
| `gateway/config/tests/creation.rs` | portable | 新建源文件，Unix symlink、mode 断言分平台 |
| `gateway/config/tests/database.rs` | portable | DB 版本写入与文件隔离，换父级夹具 |
| `gateway/config/tests/dns_rules.rs` | portable | DNS 规则编辑，换父级夹具 |
| `gateway/config/tests/groups.rs` | portable | 组补丁与版本条件，换父级夹具 |
| `gateway/config/tests/management.rs` | portable | 托管节点契约共测，L801 Unix symlink 用例隔离 |
| `gateway/config/tests/management_providers.rs` | portable | 托管提供方的接纳与拒绝 |
| `gateway/config/tests/mcp.rs` | portable | MCP 经配置入口的代理与写入 |
| `gateway/config/tests/secrets.rs` | portable | 监听密钥掩码回写拒绝 |
| `gateway/config/tests/source_authority.rs` | portable | 匿名、元数据与源权限边界 |
| `gateway/config/tests/transactions.rs` | portable | 通用事务与关停共测，拆 eBPF 入站断言、Unix mode 和 ControlCommand::Shutdown |
| `gateway/config/tests/validation.rs` | portable | 离线语法与语义校验，eBPF JSON 仅作条件样本 |
| `gateway/config_write.rs` | Unix-only | L6–12 Unix MetadataExt、nix openat/renameat/unlinkat。通用 SourceFile、WriteError、创建和清理接口移出，复用 secure_fs，删除重复实现 |
| `gateway/config_write/tests.rs` | Unix-only | Unix inode、mode、symlink 与 nix mkfifo，通用原子性和失败语义另移跨平台套件 |
| `gateway/connections.rs` | portable | 按用户态传输所有者关闭连接 |
| `gateway/datapath.rs` | DatapathCapability 后 | 现有文件。L12–14、336、1003 读 eBPF runtime、backend 与 janitor，内联测试用 eBPF common 和 mock。通用摘要与响应类型移出，能力来自实装 |
| `gateway/dns.rs` | portable | DNS 诊断与缓存控制入口 |
| `gateway/dns/cache.rs` | portable | 缓存请求与响应，接共享 DNS 服务 |
| `gateway/dns/log.rs` | portable | 进程内 DNS 历史投影 |
| `gateway/dns/records.rs` | portable | DNS 记录分页行转换 |
| `gateway/dns/rules.rs` | portable | 现役世代 DNS 路由规则只读视图 |
| `gateway/dns/tests.rs` | portable | 查询契约共测，L266 的 ControlPlane 和 eBPF mock 换核心夹具 |
| `gateway/events.rs` | portable | 进程内事件缓存、重放与订阅 |
| `gateway/events/http.rs` | portable | 事件流协商和请求解析 |
| `gateway/events/tests.rs` | portable | EventHub 重放与实时交接断言 |
| `gateway/flows.rs` | portable | observe::flows 过滤、分页和详情，使用用户态记录 |
| `gateway/groups.rs` | portable | 组编辑复用事务，L511–571 的 control 选择命令换共享执行器 |
| `gateway/handlers.rs` | portable | HTTP 注册、Tailscale 路由保留，L271、283 的数据面诊断改经能力 |
| `gateway/logs.rs` | portable | 结构化日志白名单，control 路径是匹配字符串，补用户态来源 |
| `gateway/logs/tests.rs` | portable | 隔离进程验证日志采集与过滤 |
| `gateway/management.rs` | portable | 托管条目同步操作接源协调器 |
| `gateway/mcp.rs` | portable | HTTP MCP 解析和事件观察接共享分派 |
| `gateway/observation.rs` | portable | L24–53 直接接 ControlPlane 与 eBPF Degradations，拆为核心观测与可选降级通知 |
| `gateway/offline.rs` | portable | L7、19、249、595 的 fd、ControlPlane、control 订阅重基和 nix 安全打开分别移至平台、能力与共享层 |
| `gateway/offline/admission.rs` | DatapathCapability 后 | L31–32 经父模块用 ControlPlane::compile_routing_plan。通用准入留在外层，仅 has_ebpf_inbound() 时调用离线编译能力，无活动后端也能校验已编入的配置 |
| `gateway/offline/ech_tests.rs` | portable | ECH 大小边界和内联材料优先级 |
| `gateway/offline/tests.rs` | portable | 离线读取共测，Unix symlink 隔离，eBPF JSON 换通用基例并保留专项 |
| `gateway/offline/tls_file_tests.rs` | portable | TLS 文件校验共测，eBPF 入站仅为配置样本 |
| `gateway/operations.rs` | portable | 有界操作存储、预留与接纳 |
| `gateway/operations/tests.rs` | portable | 存储契约共测，L422 的 ControlPlane 和 eBPF mock 换通用夹具 |
| `gateway/pages.rs` | portable | 有界冻结列表与游标 |
| `gateway/probes.rs` | portable | 探测队列和任务生命周期，Command 是探测器本地消息 |
| `gateway/probes/planning.rs` | portable | 请求校验和探测计划 |
| `gateway/probes/tests.rs` | portable | L23–33 的 state_with_control 返回 ControlPlane 并创建 eBPF mock，拆通用测试状态 |
| `gateway/probes/tests/chain.rs` | portable | 链式探测，替换 state_with_control 的间接 ControlPlane 依赖 |
| `gateway/probes/tests/chain/split_xhttp.rs` | portable | 分流 HTTP 链测试，替换 state_with_control 的间接 ControlPlane 依赖 |
| `gateway/probes/tests/lifecycle.rs` | portable | 子任务异常和暂停，使用通用探测夹具 |
| `gateway/probes/tests/preparation.rs` | portable | 地址族准备与失败响应 |
| `gateway/probes/tests/refusals.rs` | portable | 请求拒绝与敏感信息过滤 |
| `gateway/probes/tests/scheduling.rs` | portable | 排队和等待者唤醒 |
| `gateway/probes/wire.rs` | portable | 探测协议执行，沿用通用传输 |
| `gateway/providers.rs` | portable | 提供方观测和刷新接纳，沿用共享调度 |
| `gateway/providers/tests.rs` | portable | 迁移 ControlPlane、ControlCommand 与 eBPF mock 导入，通测刷新 |
| `gateway/providers/tests/support.rs` | portable | L83–117、206 的 ControlPlane、eBPF mock 与 ControlCommand 通道改为共享重载和关闭夹具 |
| `gateway/routing.rs` | portable | 固定世代的只读路由检查 |
| `gateway/routing/tests.rs` | portable | 路由规则与目标断言 |
| `gateway/secrets.rs` | portable | 监听密钥过滤与脱敏 |
| `gateway/security.rs` | portable | HTTP 认证与访问边界 |
| `gateway/server.rs` | portable | L97 nix 进程 CPU 时钟、L409 libc 资源错误码下沉平台层，保留连接管理与退避 |
| `gateway/settings.rs` | portable | 进程内记录器配置的原子变更 |
| `gateway/settings/tests.rs` | portable | 跨记录器补丁原子性与恢复 |
| `gateway/startup.rs` | Unix-only | 保留 Unix NativeApiBridge 与 ControlPlane、ControlCommand 绑定，隔离 eBPF mock。通用启停、观察接线和临时文件清理移至公共装配 |
| `gateway/store.rs` | portable | 文件与 DB 源选择，L145 Unix MetadataExt.mode 和 config_write 调用改接平台文件接口 |
| `gateway/store/db.rs` | portable | SQLite 版本逻辑共用，L663–677 Unix OpenOptionsExt、libc O_NOFOLLOW/O_CLOEXEC 改接安全打开 |
| `gateway/store/db/tests.rs` | portable | DB 读写共测，Unix PermissionsExt 拆出，eBPF 端口仅作配置数据 |
| `gateway/store/startup.rs` | portable | 读取现役 DB 版本或首次导入 |
| `gateway/store/startup/tests.rs` | portable | 启动导入断言，eBPF JSON 另设专项 |
| `gateway/telemetry.rs` | portable | 通用采样与序列化保留，L110、426、529 的 procfs、Unix OsStringExt 和 eBPF fd 统计隔离到 Linux，缺值不报零 |
| `gateway/telemetry/tests.rs` | portable | 通用采样断言共测，procfs、cgroup 和 Unix symlink 模拟 eBPF fd 用例限 Linux |
| `gateway/types.rs` | portable | 协议类型保留，L309、492、501 的 eBPF 摘要和 datapath 能力改读中立快照 |
| `gateway/types/tests.rs` | portable | 拒绝原因与响应结构断言 |

**表外接线。** 解除 `lib.rs:7–8` 的整树条件，通用入口不依赖 gateway feature。将 `honk-core/src/native_bridge.rs` 的 `&mut ControlPlane` 绑定限定在 Unix 适配端，命令循环独占执行权。Windows 和纯用户态直接注入已有核心，不构造假后端。B0 文件集合与表双向核销，新增、删除、重命名、重复或分类变化逐项复审。混合文件记录拆出符号、目标、cfg、责任人和替代测试。

**依赖和所有权。** `honk-native-api/Cargo.toml` 的 19 项 Unix 普通依赖中，上提 `base64`、`bytes`、`futures`、`hkdf`、`hmac`、`http`、`percent-encoding`、`rand`、`rusqlite`、`serde_path_to_error`、`sha2`、`subtle`、`thiserror`、`tracing-subscriber`、`url`。保留 Unix 限定的 `libc`、`nix`，仅 Unix 数据面实现启用 `honk-ebpf-common`、`honk-ebpf-runtime`。同步拆默认 gateway 特性和 Unix dev-dependencies，通用测试所需依赖按目标补齐。能力接口优先放在 `honk-adapter`，仅用中立类型，box 注入实现。API 之间无生产依赖，core 不反依赖 API。通用写入经 #348 执行器。

### 3. 逐点核销旧路径

L384–388 的 5 处 reload 与 3 处 Mode 写入是历史索引。按实际调用点拆行，已消失的点写替代链，另搜新增、非 userspace、信号和 MCP 路径。每行填 **B0 文件及符号 → 新文件及符号 → 权限与能力 → 读视图或写入责任方 → 外部结果 → 旧测试与替代测试 → 切换 SHA**。

| 旧定位（相对各 crate 的 src） | 迁移目标 |
| --- | --- |
| Native `userspace/config.rs:255,380,387` | 文件读取、校验和重载整体受守护。编辑提交与失败补偿属于同一笔事务，复用 `secure_fs` |
| Clash `userspace.rs:350`、box `main.rs:372` | 接入共同重载协调入口，保留各自配置来源 |
| Clash `userspace.rs:308,568`、Native `userspace/control.rs:32` | 按实际职责接共享模式或全局选择命令 |
| 其余路由、事件及 MCP | 标明查询视图、写入资源归属、事件和订阅释放点。未暴露的操作注明不适用 |

## 三、实施顺序与删树条件

一个 PR 内拆成可独立编译、可回退的提交。每步在 GitHub 检出实际检查点 SHA，失败即停，保留上一个通过点。两协议保留监听、鉴权、报文和事件格式，共用业务操作。入口合并、TUN 收口、退役 `honk-box/core` 和 Windows 单包留给 PR 4。

| 步骤 | 变更 | 进入下一步的判据 |
| --- | --- | --- |
| 0 固定行为 | B0 跑原套件，保存协议样本、产物重建信息。再用纯测试提交固定独立期望和用例清册 | 两次结果分记。旧行为与目标冲突时列出差异并由负责人裁定，禁止静默跳过 |
| 1 上提依赖 | 只把核实的 15 项移到 Native API 通用依赖表，保留原可选性和特性边界 | 两平台对照解析图、编译和旧契约。数量或可移植性不符先解释差异，禁止凑数 |
| 2a 移植存活树 | 按第二节逐文件解除整树限制，拆桥接、平台调用和能力实现，暂不切生产流量 | Windows、Linux 无 eBPF 单独编译并启动新树，Unix eBPF 验真实后端和命令循环。无平台符号泄漏才进入装配 |
| 2b 接共享上下文 | 两入口复用同一装配逻辑，注入进程已有核心、共享 Mode、Observation/Catalog 和可选能力。保留旧协议入口，先用测试适配器验证 | 双开时核心身份一致，无重复调度或执行器。`BoxRuntime` 启动后再开监听，第二监听失败能关闭第一监听并封写排空 |
| 3 先读后写 | 先迁鉴权、查询、事件，再按 Mode、选择、重载、编辑逐批提交。每批同时切所有适用入口，MCP 旧注册暂转发到新操作 | 每批跑第四节相关断言。复合请求逐步核对预读和目标操作，实际写入最多一次，拒绝零写。未迁操作维持原路，禁止双写和失败后回旧路重试 |
| 4 收拢 MCP | 统一共享注册和各传输分派，保留本地扩展。条件编译耦合时可暂留只转发的薄封装 | 第五节正反例通过，逐名确认真实入口命中新路径 |
| 5 迁测试再删除 | 先把内联与外部测试接到新公共入口，拆交叉引用，移除旧注册。分别删除两树及临时封装 | 删除前通过下述核销，每删一树重跑受影响组合，最终 SHA 跑完整准出矩阵 |

**构建核对。** 分目标用 `cargo tree -e features` 对照最小组合和实际发行组合，分开构建以免工作区特性合并掩盖缺依赖。检查默认特性及 `core → honk-native-api?/gateway → honk-core/native_api_ebpf`。Clash 可独立启用，通用 API 不依赖 gateway，Windows 和纯用户态不得引入内核执行依赖。区分共享类型与执行实现。记录实际是否带 `rprx`，建议 Linux eBPF 两种组合都跑。

**删树前停点。** 按平台、feature、用例全名比对 B0 与新入口报告。重命名、合并或拆分须列替代用例和保留的断言。必测行为找不到替代、未执行或未通过，立即判红。确认旧实现已无生产调用，再删 `crates/honk-clash-api/src/userspace.rs`、`crates/honk-native-api/src/userspace.rs` 及各自的 `userspace/`。删除后复查模块声明、导出、构造、注册和所有 feature 分支，再逐名核销一次。**保留 `crates/honk-core/src/userspace.rs` 薄外观。**

**每步范围检查。** 在仓库根以完整 B0 对照当前提交及工作区。以下 Bash 命令要求差异为空，最后一项检查新增未跟踪文件。

```bash
set -euo pipefail
: "${B0:?请先设置合入后的完整基线 SHA}"
protected=(crates/honk-ebpf crates/honk-ebpf-common crates/honk-ebpf-runtime
           crates/honk-nfqueue crates/honk-core/src/control/udp_endpoint)
git diff --exit-code "$B0" HEAD -- "${protected[@]}"
git diff --cached --exit-code HEAD -- "${protected[@]}"
git diff --exit-code -- "${protected[@]}"
extra=$(git ls-files --others --exclude-standard -- "${protected[@]}")
if [[ -n "$extra" ]]; then printf '%s\n' "$extra"; exit 1; fi
python3 ci/check-arch-limits.py --strict-files
```

用同版脚本记录 B0 与各步核心总量、逐文件差额及 1,500 行检查，核对 `runtime/gateway.rs`、核心 `userspace.rs` 的测试截断点，禁止移动属性藏行。脚本只计 `crates/honk-core/src/**/*.rs` 中符合规则的生产行，两棵 API 树删除对核心抵扣 **0 行**。**PR 3 核心净增预算为 0 行。** 旧评审的 `37e964fd7` 为 49,994/50,000，只剩 6 行，全部留作余量。`d8cd37d` 未实测。B0 超过 50,000 退回 #348。每步上限 `min(B0 实测, 50000)`，显式解析总量，缺值、超线、单文件超过 1,500 均失败。能力、分派和装配在 core 外实现。若需调整核心桥接，先移出 `native_bridge.rs` 中协议启动与适配代码，按同版脚本核销实际删行，新增桥接行不得超过已兑现抵扣。抵扣不足停步重审，不借用脚本 55,000 硬线。

## 四、协议迁移与故障验收

### 访问控制与密钥

- 保留启动时的不安全监听拒绝和运行时认证。测试 IPv4/IPv6 回环、非回环、通配及双栈映射地址，分别用空凭据、错误凭据、只读和可写身份。按实际绑定和连接判定，禁止用 Host、转发头或本机启动替代。通配绑定不可视为回环。
- Native、Clash、已有网络 MCP、订阅及升级入口均要在读配置、建流、列工具、探测能力或写入前拒绝非回环匿名访问。保留原拒绝码，断开后释放订阅。stdio 单验本地权限。按 B0 核对监听变更、轮换密钥、撤权及旧连接的生效时点，撤权生效后旧连接不能继续写。不支持在线变更时沿用明确拒绝或提示重启的契约，无需新增热更新。
- 从真实脱敏响应取密钥掩码，按适用入口做同协议、跨协议及 MCP 回写，覆盖整份替换、已支持的局部更新、嵌套列表和别名。默认填充或合并前保留字段是否显式提交的信息。显式掩码必须拒绝，断言零激活、零落盘、版本不变、无成功事件。缺省保留、清空和真实换钥分别按原契约验证。响应、日志和报告不得泄露明文。

### 数据面能力

能力由实际组件提供，公共签名不暴露内核类型。先鉴权，再按操作检查运行时能力和子能力，写入交既有执行器，保留 `ControlPlane::run()` 独占所有权。不能从编译 feature 推断组件已经激活。

| 条件 | 预期 |
| --- | --- |
| 未配置 eBPF，含已编入但未启用 | 普通用户无特权启动，无特权探测。通用操作正常，获权的内核专属工具返回结构化布尔值 `supported: false`，零副作用 |
| 显式配置 eBPF 但构建未包含支持 | stub 拒绝启动并报 `eBPF inbound is not included in this build`，不得静默开放 API |
| 已启用且所需能力可用 | 命中唯一组件，追踪等子能力单独核对 |
| 已支持但执行失败、通道关闭或退出中 | 传达实际故障或停止接纳，不冒充缺能力，不换路径重试写入 |

### 重载、编辑与结果映射

为每个现有操作按 Native、Clash、MCP 分列原状态码、字段、脱敏错误、发布状态、持久化承诺和事件。用旧客户端样本回归。沿用各协议表示，无需统一响应体。编辑的版本检查、激活、替换和补偿全程由同一受守护事务负责，HTTP Future 被丢弃也不能中断后半程。

| 注入或结果 | 必查事实 |
| --- | --- |
| 版本冲突、校验拒绝、提交前失败（`Rejected`） | 本次未发布、未替换，旧版本继续服务 |
| `Noop` 或正常提交 | 分别核对运行版本和目标文件。运行配置相同不能证明落盘已同步 |
| 重绑或 Mode 重置失败（`CommittedDegraded`） | 明示已提交及脱敏原因，核对现役监听和模式。首次降级是否落盘按 PR 2 裁决，仍降级时同配置重试可修复 |
| 替换失败、补偿成功或失败、替换后校验失败 | 重开最终文件，核对内容、权限、运行版本和重启依据。补偿也可能降级。结果不确定时保留诊断与恢复记录，禁止报普通成功或承诺已回滚 |

**断连与并发用例。** 给 Native 编辑 A 设置“已发布、尚未替换”同步点，断开客户端。由 Clash 或信号触发 B，注入 A 替换失败并放行补偿。记录两笔的接纳、提交、补偿顺序和终态，另跑正常替换分支。B 未接纳或被拒时验证无 B 副作用。B 已接纳则等待其终态，已提交时旧补偿不得撤销 B。只有 B 承诺持久化且落盘成功时才要求重启读到 B。其余按实际配置来源与最后确认的持久版本检查，不能由断连推断回滚。

**路由与校验。** 保留 `restart_required_fields`。操作员重载先合并缓存订阅节点，所有启用订阅均就绪且新引入目标仍不存在才硬拒 `unknown-routing-target`。仍有首次拉取未完成且无缓存的订阅时按原规则告警并临时编译为 Block。沿用 FlowRouter 和 DNS 后快照。纯用户态路由可直指 Node、Group、Endpoint，无 250 槽限制。已有离线校验仅在配置含 eBPF 时检查相应槽位，透传 `DetailedConfigError` 和 `S1_SYNTHETIC_GROUP_LIMIT`，无需增加网络接口。

### Mode 与跨重启兼容

1. 先在非 Native 模式保存 Clash 模式和全局目标，确认可按名称选择 Endpoint。再编入并启用 Native，启动应为 Rule、目标为空，保留原 `clash_mode`、`clash_global` 两行且运行中不覆写。
2. 从 Clash 和 Native 分别操作，按共享 `ModeState` 判定。Native 模式全局选择 Endpoint 返回 `Unsupported`（HTTP 400）。切 Global 且当前目标为空时先自动选首组或节点，仍无可用目标才返回 `Unavailable`（503）。上述限制仅针对模式选择。
3. 核对跨协议读回、模式 ID 和已挂载 Observation 时的 `runtime.updated` 事件。Native 配置源激活重置模式，订阅合并保留现役模式。关闭 Native 后重启应恢复原 Clash 缓存。

## 五、MCP 的可执行断言

以下检查放入 GitHub 必跑测试，使用正式构建也有效的断言。**共享集合共 43 项，28 只读、15 可变。** `list_devices` 仅属 stdio 扩展，保留其功能。15 个可变工具与 15 项 Cargo 依赖分别盘点。

### 旧 userspace 缺失的 13 项

按 `d8cd37d` 的 `crates/honk-native-api/src/userspace/mcp.rs:8–22` 声明顺序，与 `honk-adapter/src/lib.rs:98–143`、`mcp_dispatch.rs` 及 gateway 路由交叉核对。**13 项全部 implement，静态 unsupported 为 0，hide 为 0。** 取消列举和直调的 ABSENT 过滤。下表前八项只读，后五项可变。只读允许续租观测需求和管理订阅，不得改业务配置。写入先验权限，只读身份直调一律拒绝。

| 原缺项 | userspace 裁定 | 真实分派与验收 |
| --- | --- | --- |
| `get_dns_logs` | implement | GET DNS 历史（`dns/log.rs`），产生可辨识查询后核对记录与 limit |
| `get_logs` | implement | `logs.rs` 按级别与条数取日志，核对过滤、顺序与脱敏 |
| `list_config_revisions` | implement | `config/revisions.rs` 读 DB 版本，验活动标记和历史记录，文件模式走原不支持错误 |
| `list_flows` | implement | `flows.rs` 读取用户态流记录，验真实连接、过滤、分页与终止状态 |
| `get_flow` | implement | 按上项 flow_id 取详情并对照同一连接，未知或过期 ID 验缺失语义 |
| `get_runtime_settings` | implement | `settings.rs` 读取现役记录器设置，与补丁后读回值对照 |
| `get_operation` | implement | `operations.rs` 按 operation_id 查询已接纳操作，验身份隔离与终态 |
| `watch_events` | implement | 走 McpApi::watch_events 与事件中心，验 kinds、flow_id 过滤、实时事件、限量、超时和断连释放 |
| `set_tailscale_exit_node` | implement | `handlers.rs` 按 name 调用 exit-node PUT，验选择、清除和错误实例零写 |
| `activate_config_revision` | implement | 按正整数 number 提交 DB 版本激活，经协调器验终态和重启读回，文件模式拒绝 |
| `patch_group_config` | implement | 先读 group_id 的 config_revision，再带 If-Match 发 PATCH。验 dry_run 零写、冲突拒绝和持久读回 |
| `patch_runtime_settings` | implement | PATCH settings 对象，验记录器原子更新、非法组合零变更、不写源文件 |
| `reauth_tailscale` | implement | `handlers.rs` 按 name 调用 reauth POST，验只触发目标实例一次，失败不泄露凭据 |

**条件分支。** DB 两项在非 DB 存储下沿用 `config/revisions.rs:72–80,145–154` 的 unsupported。Tailscale 两项未编入时沿用 `handlers.rs:973–984,1015–1026` 的 404 / CapabilityNotSupported，已编入但实例不存在按 ResourceNotFound 处理。按原 MCP 错误映射验直调，仍须列名。分别用 DB 和已启用 Tailscale 的夹具补齐成功路径。上述限制独立于内核能力，不能套用内核专属的 `supported: false` 或空成功。

**开工核对与切换测试分开。** 原常量须为 13 个互异名称且均在共享 43 项内，旧 userspace 余集应为 30。冻结后不再引用被删模块。用完整获权身份在 Windows 和 Linux 无 eBPF 上分别断言共享面精确等于 43 名，缺项集合与实测可见集合之差为空。逐名验成功响应或上表登记的条件错误，再在有能力环境验对应成功分支。若上游清单变化，保留旧名对照并重新复审差异。

### 注册、可见性与分派

1. **独立冻结期望。** 实施负责人从 B0 源码逐名评审并签入清单，记录来源 SHA。每行含规范名、读写类、输入输出样本、权限、能力、目标操作和副作用。别名与传输扩展另表。测试运行时不得从生产注册表或同一宏再生成期望。
2. **插入前查重。** 共享清单原始行数为 43，无未知分类。只读集合 R 和可变集合 W 分别为 28、15，交集为空，并集为 43。在生产注册插入 map 前捕获全部注册，原始次数和唯一名称数都须为 43，或让重复插入直接失败并覆盖该分支。最终逐名比较完整的“名称 → 分类”映射，分别输出漏项、多项、重复和错分。
3. **验证列举及直调。** 逐传输取完全部分页，按独立权限规则和扩展表计算可见集合。完整共享面验 43，受限身份验对应子集。`list_devices` 在共享期望、注册和直接调用中都应缺席，非 stdio 不可见也不可直调，stdio 满足本地条件时可见可调。禁止先过滤实测结果，不能假定 stdio 总数为 44。
4. **逐名走真实分派器。** 使用有效参数和隔离夹具，比较操作标识、实际参数、响应和副作用。覆盖名称集合须等于 R∪W。读操作无业务写入，可变操作获权且能力具备、非预演时命中正确写操作一次。只读身份逐名直调 15 项全部拒绝且零写。获权但缺能力、执行故障按本节条件分支和第四节分别验证。
5. **反向验证测试。** 分别构造重复注册、等量换名、互换一读一写、混入 `list_devices` 和交换两个处理器。前四例应报对应注册或分类错误，最后一例即使映射全对也必须由分派测试检出。

## 六、GitHub Actions 准出

### Windows 必跑命令

修改 `.github/workflows/ci.yml` 的 Windows lane（候选 L1477–1486），保留原有 box 等测试，新增两个独立步骤，分别检查退出码和具名用例。PR 通过 `ci:windows`、`ci:heavy` 或 full run 触发。检查实际调度和执行记录，标签本身不算证据。Linux 同跑两包。

```powershell
cargo test --locked -p honk-native-api --all-targets
cargo test --locked -p honk-clash-api --all-targets
```

B0 核对默认特性和测试 cfg，若有受特性保护的必测项，追加显式开启对应可移植特性的独立步骤，禁止用 workspace 特性合并掩盖遗漏。MCP 注册断言另在实际归属包执行。

### 最低矩阵与记录规则

按 L59 在最终修订逐格填入实际 job、具名用例和报告链接。每格都要实跑安全与契约测试，至少包含非回环匿名拒绝、真实掩码回写拒绝及零写、协议响应和适用的编辑结果。未提供编辑的协议注明对应重载或读回用例。另验第五节 MCP 断言及 L39 的无特权启动和缺能力行为。

| 平台 | Native 安全 / 契约 | Clash 安全 / 契约 | 无数据面普通用户启动 / 能力 |
| --- | --- | --- | --- |
| Linux | 待验 | 待验 | 待验 |
| Windows | 待验 | 待验 | 待验 |

另验两协议各自单开、双开互读、Linux 编入未启用及实际启用。真实内核行为用 GitHub 对应 VM 作业证明，mock 只证明分派。按 B0 工作流填写实际组合，避免照搬 PR 2 的 job 数或要求 PR 3 重跑全部底层专项。

每个检查点、平台和组合各留一行，失败也上传脱敏日志与报告。

```text
B0 / PR head / 实际检出 SHA / 合成 merge 的父提交
run、attempt、job 链接 / OS、runner、工具链 / features、命令、过滤器
预期用例及新旧映射 / 发现、执行、通过、失败、跳过、未执行及原因
首条相关诊断 / 日志与报告链接 / 判定 / 补跑负责人
```

- 源码用于证明接线，测试结果只认 GitHub 实跑。红 run 内具名通过项只作该 SHA、平台、组合的局部证据。中断时分列已通过、失败与未执行。
- 仅编译或发现测试、过滤为零、忽略、跳过、取消、缺报告或必测名缺失都不能通过对应项。按清册逐名比对，不能用其他套件通过数抵扣。
- 最终修订的必需 job 成功、报告齐全且预期用例实际通过才放行。修复后重跑，保留原失败和重试记录，禁止跨 SHA 拼绿。

### Windows 权限证据

先由平台负责人查 PR 2 对应修订的原生报告，明确 L528–531 对旧 ACL 过宽时收紧或拒绝的裁决，以及如何处理权限合并错误。缺证据就在 GitHub Actions 补 Windows 原生 NTFS 作业。记录实际测试进程的非提升普通用户令牌及卷类型，默认提权时改用普通用户进程或合适的 runner。条件不满足明确标待验。

- **PR 2 原语证据**覆盖首建、覆盖、宽继承或额外 SID、父目录及目标重解析点拒绝、替换失败和权限合并失败。记录真实故障触发方式，模拟结果单列。
- **PR 3 接线证据**从 Native 配置编辑入口实跑成功和失败。替换后重开最终路径，核对卷号与文件索引对应预期对象，无重解析点。读取实际安全描述符，DACL 受保护，仅当前用户、SYSTEM、内置管理员组 SID 有完全控制权，无外部 SID 条目。
- 失败后同样记录文件是否存在、内容摘要、权限、运行版本和 API 结果，尤其区分替换前失败与替换后权限异常。仅有替换调用成功、StateDb 测试、交叉编译或管理员单跑均不能解除待验。Linux 对应编辑路径建议注入 rename 成功后目录同步失败，核实最终文件和重启来源。

## 七、回退与恢复服务

**合入前。** 单步失败撤本步。有后继提交时按依赖逆序撤回，先恢复被删模块和测试，再回退 MCP 注册、操作接线、装配、存活树移植和依赖。落到最近通过的 SHA，复跑受影响组合。恢复文件时只启用一套注册。

**合入或发布后。** 出现越权、掩码写入、工具错派、重复提交、权限异常或运行与磁盘结果不明，立即停止推广。

1. 发布负责人隔离受影响入口，封住外部和后台新写，按 PR 2 顺序排空已接纳事务与执行器，再退役。保留脱敏运行版本、文件身份、权限、内容摘要和每笔事务终态。
2. 事务负责人用隔离副本验证已知良好版本能读取当前配置、缓存和权限。若格式不可逆、补偿未决或权限无法确认，保持隔离，由事务或平台负责人按最后确认版本恢复。不得用旧备份覆盖后续合法提交。
3. 兼容确认后由维护者整体撤回 PR 3 或部署已验证的 PR 2 兼容产物，保留后续无关修复，不加双引擎开关。代码回退不撤销用户已提交的配置。
4. 准出前在 GitHub 演练“升级 → 一次有效持久写入 → 回退 → 重启”。实际恢复时同样复验双协议鉴权与读回、MCP 清单、无特权启动和最终文件权限。与已确认终态一致后再恢复流量。

## 八、交接记录

实施负责人将下表带入 PR 描述，逐步附链接。未填项注明责任人和阻塞步骤。

| 开工前 | 每次切换 | 准出前 |
| --- | --- | --- |
| #348 合入 SHA、B0 与差异，上游三项保证、TUN 拒绝、§11 及准出证据 | 旧点 → 新点，结果映射、替代测试、实际测试 SHA、最近可退 SHA | 最终四格报告、MCP 与能力断言、Windows 原生证据、回退演练 |
| 文件责任、真实签名、15 项依赖、43 项工具与扩展、B0 测试清册 | 每批 GitHub 结果、失败与补跑记录、禁改路径差异及架构实测 | 两树与旧引用清零、测试逐名核销、五路径零差异、核心与 API 分账 |

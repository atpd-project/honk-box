> **施工组织（おじさん 2026-12-28 明确）：PR4 必须 subagent-driven 施工。** 每步由命名子代理施工、肉嘟嘟审查、归朴验证、听澜盯 CI，主线只协调不下场。Helium 只是模型，施工组织是 subagent-driven。删除停点（4b/4c/4e）删前肉嘟嘟审，未过不删。

# PR 4 方案 v4｜统一守护进程入口、TUN 与发行包

> **大肥龙意见｜PR 4 v4 方案文本 GO，可贴至 #345 交 Claude 复审。PR 3、PR 4 施工均 HOLD。** Claude 对 PR 3 v3 文本给出 GO，对 PR 4 v3 因 B5 给出 HOLD。v4 已明确 Windows 守护进程必须显式指定配置源，并保留 Linux 无 eBPF 入站时接受并忽略 `--mock-ebpf` 的行为。Claude 对 v4 的结论待复审。方案结论、预算同意均不代替施工批准。大肥龙与 Claude 必须在各自对应的合入基线上分别明确给出该 PR 的施工 GO，缺一或任一 HOLD 均不得派工。
>
> **PR 3 核心预算｜我同意 Claude 已接受的每步上限 `min(B0 实测 + 1,000，51,000)`。** PR 3 v3 的预算待批状态及余量用途以本段为准。每步都相对同一个 B0 计量，不能逐步累加额度。原八项估算 940 行，其中启动桥接未计入 `bridge_flow` 记录，新增记录与接线偏差共用剩余 60 行。按实测限制增量可保留上游删行的收益，绝对上限防止预算随基线上移。1,000 行是上限，不能当作必须用满的额度。按评审快照的 49,856 行演算，上限为 50,856 行。派工前复算，超限先重排并双审。PR 2 仍须 ≤50,000 行，PR 3 超过 50,000 如实披露软告警，不借用 55,000 硬线。B0 用同版脚本实测，其他包删行不抵扣。
>
> **PR 3 施工｜C1 仍 OPEN。** 两条修订尚待同步到 `pr2-plan.md` 和主计划并核验。等 #348 修复、CI 和全部准出通过并合入 `testing`，以含该合入内容的 `origin/testing` 完整 SHA 固定 B0，按第二节更新事实、补齐桥接流记录方案与估算，再取得施工双 GO。
>
> **PR 4 施工｜等 PR 3 最终 CI 与验收全绿并合入 `testing`，再固定 B4 复审，另取施工双 GO。** 前序批准不顺延。

本地 `src/` 为 #348 快照 `d8cd37df318839ca86845810982237dfaaee8169`，下文候选行号据此定位。`claude-v3-review.md` 另审了较新的 `a8bf8866a`，当时 CI 未全绿。两者均不能代替实际合入基线。本次只读核对材料与源码，未核实远端最新状态，未构建或运行产品测试。

## 一、剩余开工前置条件（HOLD）

- [ ] PR 2 负责人已将 PR 3 方案第二节的两条 PR 2 修订同步到 `pr2-plan.md` 和主计划，提交修复、具名回归和最终结果。整笔编辑串行替换 `pr2-plan.md:176–178` 与主计划 L384–388，完整重启字段预检补入 PR 2 Phase 1 与主计划 L429。按实际段落核对两份修订链接，消除旧口径。本次未改上游两份计划，C1 仍 OPEN。
- [ ] 核验 PR 3 在 B0 的大肥龙、Claude 两份施工 GO。下列前置项齐备后，两人再分别对同一 B4 记录 PR 4 施工 GO。四条记录各附 PR、评审人、完整 SHA 和结论链接。

实施负责人按 `plan.md` Rev 8 L58–60、429 逐项附永久链接和完整 SHA，全部勾选并核验双 GO 后方可派工。`hold-review.md` 的 `37e964fd7` 和本次候选均不能充当 B4。

- [ ] PR 2 #348 已合入，PR 3 的 B0 和上游退出证据可追溯。核实 §2.2 九项、§11 复审与披露、保护路径零改动、核心 ≤50,000 行、ci-ok、fmt、clippy、nextest 及第二节三项保证，另验 Windows 普通用户启动、NTFS 权限、Linux Server、真实 eBPF VM reload，以及整笔编辑持 reload_lock 和 L429 全集提交前逐字段拒绝两项 #348 修复。
- [ ] PR 3 已合入，最终必需 CI 成功。核销 15 项依赖、存活树移植、两棵旧 API 树及引用清零、旧测试去向、PR 3 核心预算双审记录、每步实测与保护路径零改动。Linux/Windows × Native/Clash 四格具名用例、43 项逐名分派（含原 ABSENT 13 项）、Windows 原生编辑与 DACL、真实数据面接线和恢复演练全部通过。Windows 两个 API 包及 `native_portable`、`clash_portable` 具名测试须实跑，另核实用户态真实流、DNS、事件和 selector 证据，跳过或只有 box 测试均缺证。
- [ ] 固定 B4，复核合入差异，完成第二节入口签名、CLI 字段、源配置、旧调用与测试、特性和发行资产、CI 与负责人清单。上游保证若受改动影响先补验。
- [ ] v4 的兼容取舍通过复审，适用的仓库授权和责任已落实。后续删除、合包和发布分别按第五至七节放行。

交付范围按 `plan.md` Rev 8 §2.1 L60 执行。保留 `--tun`，统一生成 `InboundConfig::Tun`。合并 `crates/honk-box/src/main.rs` 两条守护进程启动链，删除同目录 `core_entry.rs`、`tun.rs` 和 `userspace_entry` 定义及调用。解除 `server`、`rprx`、`dns_syslog` 对 `honk-box/core` 的依赖，删除该 feature。Windows 同一发行目标合包，更新三语文档和 `AGENTS.md`。

## 二、开工核对与 PR 3 交接

1. **实施负责人固定 B4。** 取包含两次实际合入的 `origin/testing` 完整 SHA，记录两个 PR 链接、合入 SHA 和合入后到 B4 的相关差异。按实际合并方式核对内容，不能拿旧 head、PR 3 的 B0 或计划签核替代。查生效的 `AGENTS.md`、贡献规则和文件归属，落实适用的 §2、§11 责任确认、人工复审、披露及首尾 SHA 审查要求。
2. **查 PR 2 准出记录。** 核对 L58 核心行数、ci-ok、Linux Server 和 Windows 无特权启动、真实 eBPF VM reload。按 `pr3-plan-v3.md` 第二节查三个保证的修订与测试，即候选提交前不转发，版本检查至替换与补偿整笔协调，退出先封外部和后台新写再排空事务与执行器。确认实际锁序、失败清理、重启字段和文件权限契约。
3. **查 PR 3 准出记录。** 核对 15 项依赖上提、两棵 API userspace 树删除、Linux/Windows × Native/Clash 四格安全与契约、原生 NTFS 编辑和 DACL、共享 MCP 逐名断言。追到两条 box 入口如何把已有核心、可选能力、共享 Mode、监听句柄和唯一写通道交给协议层。沿用 PR 3 的清单和夹具，记录变更影响到的测试名。
4. **划定责任。** 缺上游保证或合入后发生相关变化时，先由对应负责人补证或修复，重新固定 B4。PR 4 负责参数、装配、构建、发行和文档。入口漏传、构建丢边在本 PR 修。若同夹具在 B4 也失败，辨明归属和受影响范围，不能通过新增写队列、复制 handler 或更改鉴权掩盖问题。

**PR 3 派工前核对，PR 4 在 B4 查回执。** 将下列两项记入交接清单，保留 PR 3 v3 原文。

- `flow_router/mod.rs:218` 的 `bridge_flow` 将 TUN 流量桥接到 L3 Endpoint，绕过 `tcp_flow` 和 `udp_flow`。PR 3 在桥接入口复用流记录上下文，按流开始、结束各记一次。用真实桥接流验证 `list_flows` 可见、关闭或取消后无残留、普通路径不重复计数。单列估算并纳入首页上限。
- 在 B0 逐项更新 #348 的实际符号、锁序、测试与 CI 证据。按 Claude 对 `a8bf8866a` 的记录，激活、替换、补偿已共锁，共享预检已先于 Noop。仍须核验锁内版本检查、排队后锁内重读最新文件、eBPF 最终执行方、完整重启字段集合，以及 Tailscale、增删改和 Clash/SIGHUP 交错用例。旧快照的缺口不能直接当作合入结论。

**派工表随 PR 描述维护。** 开工前填齐基线与目标，切换时追加结果。每行附 B4 永久链接、负责人、旧行为、预期差异、用例名及最近通过 SHA。材料没有给出的真实符号、包名、语言和 job 均从源码填写。

| 负责人 | 从哪里查 | 切换前必须能回答 |
| --- | --- | --- |
| 入口 | `crates/honk-box/src/main.rs` → `core_entry.rs` / `userspace_entry` → PR 3 装配与 PR 2 关闭接口 | 按平台、cfg、运行条件分别记录参数、返回值、异步句柄、资源移交点、失败清理方及退出码。哪些子命令会提前返回 |
| 入站 | CLI 定义、`tun.rs`、配置解析和编辑、信号重载、订阅刷新、入站组件 | 哪一步仍持有原始源，哪一步已有合成配置，谁开关设备，旧文件还承担哪些工具或测试 |
| 构建 | 工作区及各包 Cargo 清单、锁文件、build.rs、cfg、CI、脚本和发行配方 | 每条旧命令的包、target、默认开关、特性集合、替代边及功能探针 |
| 发布与文档 | 发行矩阵 → 归档 → 安装和更新 → 三语下载页 | 每个旧目标映射到哪个资产，如何读取包内 `BUILD_INFO`，在哪个环境执行，旧用户如何升级和降级 |
| CI 与性能 | 工作流、复用任务、过滤器、`stress-compare.yml`、`docs` | 必跑用例、实际触发方式、报告位置、20G 含义、工作流比较对象及三语扫描根目录 |

## 三、入口与 TUN 实施契约

### 3.1 先对齐可观察行为，再合并调用

在 B4 以相同夹具分别运行两条旧路径。互斥构建按平台分开录制。覆盖无配置、坏配置、相对路径、服务工作目录、环境变量、配置和数据目录优先级、日志、证书、监听地址、就绪通知与退出码。保留合法用法。存在差异时按实际用户场景写出选择及迁移说明。帮助、版本、检查等已有短路命令保持原语义，不抢运行锁、开设备或启动后台任务。

目标调用链如下，名称表示职责，实际签名用 B4 的实现。

1. `main` 解析参数并分派子命令。守护进程只调用一个装配函数。先按 3.2 校验原始源参数，再解析目录，文件模式可预读。锁定实例后才读取 DB 活动版本或按授权初始化，按 3.2 从锁内确认的原始源合成一次，执行统一校验及能力判断。保留 B4 的安全目录准备、同目录跨模式互斥和锁后配置身份复核。仅真实 eBPF 使用宿主全局锁。普通用户、Windows 和 mock 不探测全局 BPF 路径。避免照搬 L604 中尚未读配置就依赖配置选锁的文字顺序。
2. 沿用 PR 2 的数据库、订阅缓存合并、规则组装和组件构造。只创建一个 `EngineCore`、一个 `BoxRuntime` 和一套调度。按 NTP → 可选 eBPF → 普通入站 → Tailscale → Endpoint → 后台任务注册。由普通入站在 Start 准备 TUN 地址和路由，先于 Tailscale PostStart，验证 Windows `auto_route` 不绑回环。
3. 运行时启动成功后才开 PR 3 的协议监听。所有必需监听成功后再报就绪。两协议使用同一核心、Mode、Observation/Catalog 和可选 `DatapathCapability`。按平台保留 Unix 信号、Windows 控制事件和 fatal 通知。禁止失败后改走旧入口或新增 `--engine`。
4. 成功移交前由当前持有方清理，移交后只调用上游统一中止或关闭入口一次。关闭监听、封新写、排空已接纳事务和执行器、退役数据面与核心世代、逆序关闭组件、完成持久化、最后释放锁。已构造但未注册的 ControlPlane 也必须被上游接管清理。单组件超时不能截断退役。fatal 保留原因并非零退出。

**接线验证。** 用已有测试钩子核对核心身份和每项已启用任务、监听、设备的创建与释放次数。测试同目录异模式争锁、不同目录普通进程并行、启动中断、第二监听绑定失败、重载中退出、fatal 与信号竞争。断言失败不报就绪，已开监听可重绑，退出可立即重启，已接纳写入有终态。组件内部各阶段注入复用 PR 2 结果，只有移交点改变时补相应故障用例。

### 3.2 将 CLI 变成配置输入

以下选择依据 `d8cd37d` 的 `honk-box/src/main.rs:101–122,266–272,354–364`、`tun.rs:35,83–84`、`cli/mod.rs:220–247` 和 `honk-core/src/runtime/cli.rs:95`。B4 负责确认字段拼写、默认路径、旧语法和样本。与表中不同的旧行为写入迁移说明，不按构建特性切回另一套 CLI。逐项录制帮助、缺省、显式值、冲突和失败退出码，并保留别名、环境优先级、重复规则、地址族和单位。

| 差异 | 统一选择 | 必验结果 |
| --- | --- | --- |
| `--tun-dns` | **resolver-only**。仅随 `--tun` 把默认 `1.1.1.1` 或显式 IPv4 传入引擎 os_resolver。未开 `--tun` 时不应用。无设备或系统 DNS 写入，不生成 dns_mode、dns_address | 查引擎快照与实际路由分支，验显式覆盖、无开关、非法地址和重载。设备 DNS 配置调用为零 |
| `--auto-route` | 显式开启同时设置 `auto_route=true` 和 `strict_route=true`。合成 TUN 时若省略此开关，两位均为 false，无 `--tun` 时不覆盖文件路由 | 对照两位、系统路由和退出清理，显式相反的 TUN 项报冲突 |
| `--tun` 的 MTU | CLI 合成固定 **9000**，沿用现有参数集，不新增 MTU 开关。纯文件项保留配置自身默认 | 验合成值、设备实值及显式冲突 |
| `--config` | **Windows 守护进程必须显式指定配置源**。file 接受 `-c/--config` 或 `-C/--config-directory`，保留显式多源及 `-c stdin` 的合并与只读边界。db 必须显式给单一 `-c` 文件路径。通过源参数检查后，两平台均先按 `-D/--directory` 切换工作目录再解相对路径。仅 Unix file 无显式源时有 `-D` 取其下 `config.json`，否则取 `/etc/honk/config.json` | Windows 无源或仅传 `-D` 均非零退出，不自动补路径。验含空格路径、相对路径、缺文件、拒读、显式目录和只读源 |
| `--outbound` | 统一入口保留原 userspace 的 `--outbound <节点名或 direct>`，仅覆盖默认的备用出站，保留显式路由命中。无效引用拒绝启动，省略沿用配置 | 用两个可区分的出口核对实际去向、重载保留和无效值零启动 |
| `--store file/db` | 两平台开放，默认 file。db 要求 Native DB 能力，缺失即启动失败。沿用 DB 激活及初始化契约 | 真实 CLI 读取、激活、重启读回，文件模式两工具拒绝，不降级到其他存储 |
| `--data-dir` | 保留全局参数，file 按显式值、配置、平台默认依次取值。db 先按显式值或平台默认定位库，锁内核对库内配置的运行目录一致 | 同目录锁互斥，目录不符、不可写或无权限即失败，禁止悄悄换库 |
| `--log-file` | 两平台保留，覆盖 global.log_file，追加写 | 验启动、重载后目标及原内容保留，打不开明确失败 |
| `--debug` | 保留 `-d` 和长名，开启调试日志，仍执行脱敏 | 比较缺省与显式级别，保证密钥不入日志 |
| `--disable-timestamp` | 保留，仅关闭控制台时间戳 | 同次采集控制台与文件，文件仍带时间 |
| `--bpf-object` | 保留 `-b` 及长名，仅真实 eBPF 可指定。省略沿用内置对象 | 验显式路径、坏文件、缺能力及 mock 冲突 |
| `--bpf-pin-root` | 仅真实 eBPF 可指定，默认 `/sys/fs/bpf` 延迟至选择真实后端才解析 | 验 VM 实际目录，普通用户未指定时零探测 |
| `--mock-ebpf` | **Linux 无 eBPF 入站时保留接受，参数不产生作用**，即使未编入 mock 也走原用户态路径。有 eBPF 入站时只允许具备相应能力的 mock 后端，缺能力拒绝。Windows 拒绝。任何组合均禁止同时显式指定真实对象或 pin 路径 | 无 eBPF 入站时不创建 mock 或真实 eBPF 数据面，不探测 BPF 路径、不取宿主 BPF 锁。真实 TUN 仍须正常创建和转发。有 eBPF 入站时 mock 不得回落真实后端 |

**Windows 显式源（B5、C3）。** 普通用户可能先在 `%ProgramData%` 创建 `honk` 目录并放入配置，提升进程或服务若默认读取就会采用其路由、出站和日志目标。Windows 不设默认配置路径。显式 `run` 和省略子命令共用检查。在 `cli/mod.rs:220–247` 的 `build_run_args` 补参、合并或读 stdin 前按原始参数检查源类型、数量及非空值。db 两平台都不得用自动补参或合并临时文件充当单一入口。Windows 禁用 `-D` 补文件和下游解析器的默认路径。守护进程调用 `collect_config_files`（同文件 L294）时，显式源展开后没有文件就报错，禁止补读工作目录的 `config.json`。保留独立工具原有语义。`--data-dir`、已有 DB、环境变量和服务工作目录都不能代替显式源。Windows 守护进程及两平台 db 模式缺源时先报所需参数，在读配置、开库、加锁、写日志文件、开设备或监听前退出。显式源失败也不回退。帮助、版本等短路命令保持原行为。

在隔离 Windows 环境由普通用户预置内容有效、日志目标可辨认的 `%ProgramData%\honk\config.json`，另在工作目录和 `-D` 目录放不同配置。普通进程、提升进程和服务分别跑无源、仅 `-D`、仅数据目录及 db 缺 `-c`，断言非零退出、无候选文件读取、无标记日志或监听。另测空 `-C`、仅含非 JSON 的目录、空参数、文件缺失或拒读，均失败且不读备用文件。db 对 stdin、目录、多源在合并和开库前拒绝。正例分测 file 单文件、目录、多源、stdin 和 db 单文件入口，核对来源、只读限制和活动版本。显式路径本身的可信性由部署方确认，服务使用管理员管理、普通用户不可改写的绝对路径。

**守护进程后端选择（correction 3）。** file 和 db 均按锁内确认的有效入站判定，有 eBPF 的混合配置归“有”。下表的真实参数指显式传入 `-b/--bpf-object`、`--bpf-pin-root` 任一或两者，显式写默认值也算。先拒绝参数冲突，再查能力。表中接受仍须通过常规配置与权限校验。

| 平台 | eBPF 入站 | `--mock-ebpf` | 真实参数 | 结果 |
| --- | --- | --- | --- | --- |
| Windows | 无 | 无 | 无 | 用户态 |
| Windows | 任意 | 有 | 有或无 | 拒绝 mock 及其他显式后端参数 |
| Windows | 任意 | 无 | 有 | 拒绝真实参数 |
| Windows | 有 | 无 | 无 | 拒绝，缺 eBPF 能力 |
| Linux | 任意 | 有 | 有 | 拒绝冲突，不能忽略真实参数 |
| Linux | 无 | 无 | 有 | 拒绝，未选择真实后端 |
| Linux | 无 | 有或无 | 无 | 用户态，mock 标志无作用，不要求编入 mock |
| Linux | 有 | 有 | 无 | 仅构建支持 eBPF 入站及 mock 后端时接受，只用 mock |
| Linux | 有 | 无 | 有或无 | 仅具备真实 eBPF 能力时接受，只用真实后端 |

保留 `ci/linux-tun-e2e.py:652,699` 各分支原有带参和不带参调用，以及 `ci/stress-compare.py:3177,3194` 的 TUN 和 TPROXY 调用。Linux 用同一纯 TUN 配置分别带与不带 `--mock-ebpf`，核对有效入站、设备、路由、实际收发及退出清理一致。TPROXY 另验真实转发。两者都不构造 eBPF 后端。旧基线若内部创建 mock 对象，记录差异，比较实际承载流量的入站。

**参数接线（C2）。** 以 `honk-core/src/runtime/cli.rs:95–155`、`runtime/gateway.rs:395–425,453–454` 为旧行为依据。对三个后端参数保留是否由用户显式传入的信息，按表区分显式值与缺省值。Windows 拒绝三项，纯用户态拒绝显式真实对象和 pin 路径。非法组合在访问内核资源前报参数名及原因。PR 4 步骤 1 提取共用参数与源加载，步骤 3 统一公开。db 从选定数据目录的 `state/honk.db` 读取活动版本，单一配置路径只按原桥接契约作入口或初始化源，拒绝 stdin、目录合并及多源作为 DB 入口。不继承旧 CLI 仅因 store=db 就选择内核的捷径。按锁内复核的活动配置判断能力，禁止无授权初始化或失败后回落文件。Windows 和 Linux 无 eBPF 均用正式二进制测试 `list_config_revisions`、`activate_config_revision`，含失败零写和重启读回。升级说明、帮助和三语示例统一写明 Windows 必须显式指定源。

**DNS 语义（评审项 B4）。** `main.rs:272,362` 有两处传值，`tun.rs:19,31` 只声明和初始化字段，`honk-inbound/src/tun.rs:599–604` 对两个设备选项只告警。保留 `with_os_resolver` 等价接线，删除旧设备字段，改正帮助、示例和三语说明。该值用于引擎识别已知解析器，不指定所有查询的上游。`honk-core/src/flow_router/source.rs:117–130,250–255` 在组无可用条目时允许已知解析器的 53 端口直连。用未列入其他解析器来源的公网测试地址和隔离路由夹具验证该分支、未知地址及非 53 端口对照，核对重载后仍生效。文件 DNS 策略独立，启动、失败和退出均检查无设备 DNS 写入或恢复动作。

| 启动输入 | 结果 |
| --- | --- |
| 未传 `--tun` | 原样保留合法入站、数量和顺序 |
| 传参且没有 TUN | 默认设备名 `honk`、IPv4 `198.18.0.1`，前缀固定 /24（`tun.rs:29–30`），允许 `--tun-name`、`--tun-ip` 覆盖。使用固定 tag `honk-cli-tun`（占用即报冲突）合成一个 `InboundConfig::Tun`，与等价显式配置走同一创建路径 |
| 带 `--tun` 且恰有一个显式 TUN 与设备参数相容 | 启动时复用整项及其原 tag，保留其他合法入站及原顺序，不改路由引用。CLI 未指定 tag，启动匹配只判参数相容。重载另按 3.3 比较完整值 |
| 带 `--tun` 且已有 TUN 却零匹配、多个匹配，或需生成时 tag 已占用 | 在设备和路由申请前拒绝，诊断指出来源和冲突字段 |
| 缺编译能力、平台不支持、权限不足、路由设置中途失败 | 区分错误，退出失败。仅撤销本次已取得的资源，保留原有同名设备及系统设置 |

**相容判定。** 带 `--tun` 时按解析后的设备名、地址与前缀、MTU 和两项路由开关逐项核对，省略的 CLI 选项按表中默认值参与。显式项独有的其他字段原样保留。`--tun-dns` 只进入进程解析器设置，不参与设备匹配或生成项相等比较。无 `--tun` 时跳过匹配和设备默认值填充。

**实现位置。** 用不可变进程参数 A 和未经合成的源 S 生成有效配置 E。转换本身不访问设备、不落盘。放在解析之后、依赖入站的校验和组装之前。启动、文件或信号重载、Native/Clash/MCP 实际支持的源写入都在同一候选构造点应用一次。已消费有效快照的订阅刷新沿用原合并逻辑。配置检查若接受该参数，也走纯转换。

**旁路地址只在启动时计算一次。** 将 `crates/honk-box/src/route.rs:11` 的主机名解析留在启动路径。`--tun --auto-route` 下，锁后确认源和初始节点集，在改系统路由之前遍历节点，取非空 host，否则取 address。沿用 `collect_bypass_server_ips`，只收 IPv4 字面值和 bootstrap 解析得到的 IPv4，排除回环和未指定地址，去重后交给本次 TUN 组件。空地址和解析失败跳过，验证混合成功、全部失败与后续路由安装失败清理。运行期旁路快照随设备释放，不写入 S、E、导出、配置哈希或 `restart_required_fields`。用户显式配置的静态路由仍参与比较。

重载、编辑、订阅刷新和配置检查不调用该旁路构造器。测试分别改节点、轮换 DNS 答案、重复重载，断言启动构造一次、之后新增调用零、路由快照不变、无伪 `inbounds.tun`。新地址不会自动追加，需刷新旁路时重启，文档提示可能的路由回流风险。重启后核对新解析结果和实际出口。

**写入边界。** 保持 PR 3 的鉴权、掩码检查、版本检查和事务顺序。编辑基于可编辑源，保存用户明确提交的内容。CLI 合成项只存在于运行视图。区分源读取、运行查询和可回写导出，验证导出再编辑不会固化 CLI 项或误删显式项。不能靠 tag 反推来源。若上游仅提供已组装快照，或无法辨别用户显式提交与运行视图回传，停在纯转换测试，先和上游确定最小来源接口及往返契约，再一次接通所有入口。

### 3.3 重载按终态验收

**PR 2 #348 负责两修复，PR 3 复跑，PR 4 验合成后行为。** 按 `pr3-plan-v3.md` 第二节核对 PR 2 计划同步、整笔编辑持锁及重启预检证据。以下缺口仅描述旧快照 `d8cd37d`，较新进展及 B0 复核项见第二节。旧快照已挂接 BoxRuntime 时 `box_runtime/reload.rs:563–581` 在 prepare、commit 前拒绝 TUN 差异。`userspace.rs:108–121` 的告警只在接受后执行。缺口为 `main.rs:373–374` 启动窗口尚未 attach，`engine/reload.rs:510–517` 跳过组件或把错误归到 `reload-prepare-failed` / `config`，以及下列其他共享字段缺少统一硬拒绝。

最终执行方持 reload_lock，在 Phase 1 内、Noop、组件准备、发布及持久提交之前按 `reload_policy.rs:14–84` 比较现役和候选 E，保留组件复核与 eBPF 附加规则。按顺序比较完整 TunInboundConfig 列表。`honk-config/src/inbound/transparent.rs:47–51` 的派生相等包含 tag，**仅 tag 不同也必须重启**，避免运行设备和路由引用不一致。CLI 参数冲突在合成时先失败，不能用强行改 tag 消除差异。

| 用例 | 预期与证据 |
| --- | --- |
| 带 CLI 连续两次重载相同源，再改一个允许热更的非 TUN 字段 | 匹配的有效 TUN 始终一份，健康时不重开，其他变更按原规则生效。比较设备身份、路由和持续流量 |
| 不带 CLI 分别增、删、改 TUN，或带 CLI 产生合法但不同的有效 TUN | 重载在提交前以 `inbounds.tun` 提示需重启，旧流量继续，无候选转发或新设备。独立 CLI 冲突走 3.2 的输入错误。外部已修改的文件不能声称被程序恢复 |
| 带 CLI 从生成项切至相容但不同 tag 的显式项，或反向删除，或只改显式 tag | 两方向分别以对应旧配置启动。均拒绝并点名 `inbounds.tun`，旧设备、按旧 tag 匹配的流量、版本和编辑目标保持不变 |
| 带 CLI 加入或删除与生成项同 tag 且完整 TUN 列表相等的项，S 变而 E 相同 | 不触发重启。持久编辑即使运行态 Noop 也重开文件确认增删。去掉 CLI 重启后仅保存的显式项保留 |
| 用户态在 start 后 attach 前设屏障、始终无 runtime、正常挂接后三种状态分别提交候选，另跑 eBPF VM | 测 TUN 与另三类 `services`（排除 api/mcp）、`certificate_providers`、`tailscale` 单独增删改、有序列表调序和多项并改，另测 eBPF 入站变化报 `inbounds`。精确核对字段集合、拒绝先于 Noop、零发布、零成功事件、无替换及 DB 激活。合法 api/mcp 单改不误报。启动窗口直接走引擎命令，开放后走各适用真实入口 |
| 其他可热更监听重绑或 Mode 重置失败 | 按 `CommittedDegraded` 核对实际监听、版本、事件和持久化裁决，仍降级时同配置重试验证自愈。此例不要求 TUN 热重绑 |
| 编辑替换或补偿失败、客户端断连后另一入口继续写 | 复用 PR 3 的交错夹具（Native 持 config_lock，最终执行方全程持 reload_lock，Clash PUT /configs 与 SIGHUP 排队），核对最终文件身份、摘要、权限、运行版本和重启来源。旧补偿不能覆盖后提交，未决不能报成功 |

真实设备用例分别跑 CLI 与等价配置，验证 TCP、UDP、DNS、目标端收包和路由命中。记录启动前、失败后、正常退出后的接口、地址、DNS 和路由差异。无权限拒绝与有权限成功分开取证。设备替身只用于调用次数和错误分支。Linux 无 eBPF 入站时传入 `--mock-ebpf` 仍须用真实设备取证。

## 四、构建、Windows 与文档

### 4.1 先迁能力，再删 feature

1. 从 `crates/honk-box/Cargo.toml` 追直接、默认和传递边，查 `cfg(feature = "core")`、`CARGO_FEATURE_CORE`、`honk-box/core`、可选依赖、build.rs 和动态拼接。把启动公共代码移出旧条件。三项功能分别声明真正用到的依赖，保留平台约束。不能把旧 `core` 全量能力搬进默认集合。
2. 对照 L520–523 检查旧 `core → honk-native-api?/gateway → honk-core/native_api_ebpf`。若 B4 仍是该图，优先将弱转发挂到实际需要观测的 eBPF 边，让 `native_api` 负责启用可选 API 依赖。核对显式 `native_api_ebpf` 的原有承诺。只开核心 feature 可能漏掉 API 侧 cfg。实测 eBPF 单开不会顺带启用 Native，Native 单开不引入内核执行实现，二者共开能取到真实观测。
3. 逐命令改 `.github/workflows/` 下的 CI、build 和复用任务、smoke、`.github/ci/prepare-kernel-test-bins.sh`、`ci/build-android.sh`、`Justfile`、容器、发行脚本、缓存键及示例。两份旧 Windows 配方先分别用新特性试产，输出目录隔离。给外部用户列旧命令、替代命令、适用版本和行为差异。
4. 确认调用迁完再删 box 的 `core` 键、默认引用、遗留条件和转发，按需更新锁文件。用 `cargo metadata --no-deps --format-version 1` 选中实际 box 包确认无键。以原本可用的显式 `--features core` 命令负测，只接受未知该 feature 的诊断。新命令须成功。不保留空别名。
5. 保留 `honk-core` crate 及其 `src/userspace.rs` 薄外观。L339 的 `honk-core/userspace → honk-service/ssmapi` 单独查消费者。仍有使用时保留并验功能，确需退役时先迁消费者和 CI，单列兼容裁决。不可批量删除同名字符串。

**构建取证。** 在 GitHub 按包、target、默认开关和特性独立执行 `cargo tree -e features` 与实际构建，使用相同参数和隔离输出。对比 B4 与候选的启用边、原生链接及功能。保留 `honk-core` 无默认下的 `dns_syslog`、`ebpf,native_api_ebpf` 带与不带 `rprx`、`userspace,native_api,rprx` 和 Windows Native 检查，按实际迁移结果调整。box 测试见第六节。

### 4.2 Windows 单包交付

**每个 Windows target 只发一个 `honk-box.exe`。** 按 `.github/workflows/build.yml:306–322,355,405–427`，将 client 的 `clash_api,native_api,tailscale` 与 server 的 `server_inbounds` 合并。x86_64 使用 `--no-default-features --features clash_api,native_api,tailscale,server_inbounds`、`release-perf` 和 `x86_64-pc-windows-msvc`。保留包名 `honk-box-windows-x86_64`，退役 `honk-box-server-windows-x86_64`。沿用客户端 Wintun、WinDivert 的嵌入方式、版本记录和许可交付。TUN 驱动不另造 Cargo 开关。禁止引入 eBPF。旧程序 `honk-server.exe` 停发。升级时把旧服务程序路径、快捷方式和脚本改指 `honk-box.exe`，保留工作目录和服务身份，核实原有显式源，服务的相对路径按旧工作目录和 `-D` 解析为经核验的绝对路径。新装、升级和修复安装均检查最终服务命令行，file 明写 `-c` 或 `-C`，db 明写单一 `-c`，缺源停止注册或切换，安装器不得代填默认文件。旧调用若只靠 `-D` 补文件，先核实原配置及权限，再补指向该文件的绝对 `-c`，保留 `-D`。无法确认可信源时暂停升级，不猜路径。回退按第七节恢复旧程序和已核验的显式源。功能由配置启用，纯 server 不默认开 API、Tailscale 或加载驱动。同一摘要分别跑客户端、服务端和共存场景。

按渠道和实际支持的 target/架构分别合并旧用途，每目标一个正式程序包。签名和校验文件另计。不要合掉架构。先核对两种旧配方的特性、入口名、默认行为、DLL、驱动、许可证和服务启动参数。同一新二进制必须能按原配置和迁移后的参数实现两种用途。若旧行为只靠包名区分，先明确安装时如何保留选择，并在升级记录中保留原变体供回退。

- 建表记录旧版本、渠道、选择键或 URL、架构、变体 → 新资产、包内路径、摘要、签名、索引条目、回退包。同步更新上传名、缓存、安装器和实际存在的更新器。保留历史资产。
- 用两类旧客户端读取试发布索引并下载校验。旧名硬编码且无法自动升级时，在切换前实演过渡版本或手动迁移，写明适用版本。不能只在新客户端改匹配逻辑。
- 原生干净环境验证新装、两路升级、文件占用或中断后恢复、错误架构与校验失败拒绝、卸载和降级。检查旧缓存、服务唯一性、配置与启动参数保留。普通模式缺可选驱动仍可无特权启动，需驱动时诊断明确。失败后旧安装可启动，卸载保留用户数据和共享驱动。

### 4.3 三语同步

按实际三语目录共用一张事实表，逐行填页面、安装和下载目标、构建命令、能力边界、TUN 冲突及重启、配置持久化、Windows 升降级和错误提示。同步 README、示例、导航、变更说明和 `AGENTS.md` 的构建测试指引。三语 CLI 参考、快速启动、服务模板和迁移页逐一核对 3.2。Windows 示例显式传源，区分 file 与 db，注明 `-D` 设置工作目录、不指定源，列出无源失败和旧服务补参示例。默认配置路径只列在 Unix file 下。说明 Linux 无 eBPF 入站时 mock 标志无作用、冲突组合和 Windows 拒绝规则。保留有版本上下文的历史说明。逐种不同命令实跑一次，三语分别复核参数和目标资产。

## 五、提交顺序与删除停点

建议一个 PR 内按下表提交。每步在 GitHub 检出实际 SHA，只跑受影响组合，记录最近可退点。保留能定位问题的分界，避免为等待删除而提交无用模块或放宽 lint。

| 步骤 | 变更与通过条件 | 失败时撤回 |
| --- | --- | --- |
| 0 固定行为 | 在原 B4 录制两入口和发行清单，再单交夹具与独立期望。分记两个 SHA，标明旧失败 | 撤夹具，保留原报告 |
| 1 提取装配 | 先按 3.2 提取参数与存储加载，两个薄调用方共用 3.1 的启动和关闭，保持旧 TUN 所有权。两壳都先落实 3.2 的显式源检查，跑两路差分、无特权和失败清理 | 恢复原调用与资源移交 |
| 2 合成 TUN | 先跑纯转换表，再原子切换启动及所有源入口，停止旧开设备逻辑。迁工具和测试后删 `crates/honk-box/src/tun.rs` 及模块声明。跑 3.2–3.3 | 成组恢复旧设备方与全部源调用，撤掉合成 |
| 3 合并入口 | `main` 公开统一参数并直调唯一装配，跑两平台文件和 DB 实例，删除 `core_entry.rs`、`userspace_entry`、选择逻辑与重导出。重跑旧两路条件、双 API、真实 VM reload 和退出 | 恢复两壳调用，保留新 TUN 路径 |
| 4 解耦并迁调用 | 先替换依赖边和 cfg，再迁 CI 与发行命令，分两次对照特性图及功能。旧键暂可解析 | 先恢复调用，再恢复旧边 |
| 5 删除旧键 | 完成 4.1 的元数据与负测，重跑新配方和组合 | 恢复键和必要转发，保持新调用可用 |
| 6 合包与文档 | Windows 试发布及两路升级回退通过，同步三语和指引，锁定最终候选 C4 | 恢复两套使用新特性的配方、索引及配套说明 |

**删除停点适用于 2、3、5。** 在删除前的测试修订或同一变更的前置提交，用新路径跑迁移后的测试。逐项记录“旧符号或用例全名 → 新位置或用例 → 保留断言 → 平台与特性 → GitHub 结果”。查内联测试、模块声明、工具、脚本及条件分支。旧实现有生产消费者、旧断言无去向或新用例未通过时暂停删除。删除后再查活动引用并重跑受影响用例。不要留下运行时回退开关。

**范围检查。** 每步从仓库根以完整 B4 对比，另查工作树、暂存和未跟踪文件。以下命令供产品仓库使用，架构脚本在 GitHub 执行。

```bash
set -euo pipefail
: "${B4:?请设置合入后的完整基线 SHA}"
protected=('crates/honk-ebpf*' crates/honk-nfqueue crates/honk-core/src/control/udp_endpoint)
git diff --exit-code "$B4" HEAD -- "${protected[@]}"
git diff --cached --exit-code HEAD -- "${protected[@]}"
git diff --exit-code -- "${protected[@]}"
extra=$(git ls-files --others --exclude-standard -- "${protected[@]}")
if [[ -n "$extra" ]]; then printf '%s\n' "$extra"; exit 1; fi
python3 ci/check-arch-limits.py --strict-files
```

通配覆盖 `honk-ebpf`、`honk-ebpf-common`、`honk-ebpf-runtime` 及新增同前缀路径。内核、ABI、NFQUEUE、UDP 端点零改动。按同版脚本显式检查核心生产行不超过已验收 B4 实测与 PR 3 已批准上限两者中的较小值，单文件 ≤1,500，缺数即失败。L60 未新增 LOC 指标，box 删行不抵核心行数。

## 六、最终验收与证据

**测试走 GitHub Actions，其他看源码。** C4 是实际检出的最终候选完整 SHA，记录 PR head、合成 merge 父提交、工作流版本和制品摘要。候选变化后重新取证。基线对照单列。四项都通过且仓库必需检查成功才准出。

从 B4 清单加已批准的差异生成预期包、组合和用例，独立于候选动态矩阵。按原始记录查重、缺失、额外和错配。失败也上传脱敏报告，核对 job、步骤退出码及具名用例。仅编译、零执行、过滤掉必测项、跳过、取消、允许失败或缺报告均不算通过。复用现有汇总，新增校验时用漏包、错摘要或空扫描等代表性反例验证即可。

### A. 全发行包 BUILD_INFO

逐渠道、OS、target、架构和变体核销 B4 正式配方，仅 Windows 同目标两包合一。对照 `.github/workflows/build.yml:206–210,274–279,410–427,521–527` 的打包步骤，用同一试发布资产完成三项交叉验证。

1. 从独立发布清单取 checksum，按发布算法重算归档摘要并核对，存在签名时同时验签。解包后读取包内 `SHA256SUMS`，按实际相对文件名逐项重算 SHA-256，程序必须唯一匹配，漏项或摘要不符即失败。
2. 读取包内 **`BUILD_INFO` 纯文本文件**，保存原文，逐包比对 `source_commit` 与 C4、`target` 与矩阵，以及模板实际写入的 features、profile、mode 和驱动版本。Windows 新模板写入四项合并特性、release-perf 和两项驱动版本，移除旧 server 专用 mode。缺文件、必填项重复、空值、占位或错配均失败。模板未写的属性由构建记录和功能测试补证。
3. 在匹配环境用解包程序的绝对路径执行 `--version`，保存退出码和输出，核对程序摘要与上一步相同，版本与发布清单一致。模板未写程序版本时不从 BUILD_INFO 推断，也不要求程序打印该文件。禁止借 PATH 或重编代跑。交叉目标记录设备或模拟环境限制，缺执行证据待验。用错包、篡改文本和旧程序分别验证检查能检出错误。

### B. 组合 e2e

每包至少验证身份、最小合法配置启动、实际请求、干净退出及所声明功能的适用场景。特性边界构建另列。同一包可复用同一次运行的证据。平台专属故障在对应构建覆盖，无需对每个归档复制整套上游故障注入。真正不支持的组合附源码依据及预期拒绝结果。

| 组合 | 通过条件 |
| --- | --- |
| box 默认、无默认，三项无默认单开、三组两两、三项全开 | 独立构建。按启用项验 server 实际请求、rprx 连接、DNS syslog 事件和共存，关闭项核对依赖和能力边界 |
| Linux Server、Windows 普通用户，未编入或编入未启用 eBPF | 无全局特权副作用。获权内核专属工具返回结构化 `supported: false`。未编入 eBPF 入站且无参数冲突时，显式配置该入站须报告 `eBPF inbound is not included in this build`、非零退出、无 API 监听 |
| Linux 用户态、mock、真实 eBPF VM 及支持的混合入站 | 用户态直指 Node/Group/Endpoint，无 250 槽限制。真实 VM 验挂载、观测、成功重载、拒绝后旧流量和槽位越界 `S1_SYNTHETIC_GROUP_LIMIT`。mock 单列 |
| 后端参数 | 按 3.2 逐行覆盖 file、db、纯用户态及混合入站。真实参数分测短名、长名、pin、两者并用及显式默认值。分别验有无能力，拒绝时非零退出、无内核资源或监听，用户态与 mock 均无宿主 BPF 锁或探测 |
| 支持 TUN 的平台 | Linux 实跑原 `linux-tun-e2e.py` 和 `stress-compare.py` 的 `tun`、`tun_redirect`、`tproxy` 场景，核对 3.2 的兼容断言。运行第三节 CLI 与显式配置差分、重启字段、路由清理和适用的 Tailscale 时序 |
| Linux/Windows 的 Native、Clash 各自单开及双开，MCP | 单开用真实单开构建。沿用 PR 3 的 Windows 四条独立测试命令（含 native_portable、clash_portable）和 ci:windows、ci:heavy 或 full run 触发方式，复跑 PR 3 入口契约，非回环匿名拒绝、真实掩码回写拒绝且零写、双开 Mode 互读及重载。复用逐名分派断言，43 项共享工具含 28 只读、15 可变。`list_devices` 仅 stdio 可用，删旧 TUN 后仍能枚举 |
| Windows 同包两种用途 | 同一摘要完成 4.2 和 3.2 的 Windows 显式源正反例。原生 NTFS 非提升进程从 Native 编辑成功和失败后重开文件，核对身份、内容与实际 DACL。受保护且仅当前用户、SYSTEM、内置管理员组完全控制。保留令牌和卷类型证据 |

### C. AWS 20G 性能比较

L60 要求 `stress-compare.yml` 在 AWS 20G **至少三次取中位数**。未指定阈值、比较对象或 run ID 数。首次采样前由维护者和性能负责人在 PR 描述固定以下口径。

- **配对独立 run（评审项 C4），不增第二 ref 输入。** 候选 `.github/workflows/stress-compare.yml` 的 workflow_dispatch 每次只检出一个 ref。预先固定分别指向 B4 与 C4 的可调度分支或标签，登记预期完整 SHA，运行前后校验实际 checkout、构建来源与程序摘要。保留各 run 原有 upstream_compare 对照，另表只取同场景同角色的 honk 结果跨 run 比较。核对 L151–161、310–320 两处旧 core 构建与新配方的功能等价，无法对齐则先修配方或测量口径。
- **兼容场景配对。** 两侧 `protocols` 留空或包含 `direct`，不得选择会筛掉这些行的 `upstream_compare=honk-vs-shoes`。按 `stress-compare.py:3064–3069` 逐对核销 `honk_tun_direct`、`honk_tun_redirect_direct`、`honk_tproxy_direct`。B4、C4 三行均保留 `--mock-ebpf`，附脱敏实参、配置和实际数据路径。前两行用真实 TUN，分别关闭和开启 auto_redirect，第三行用真实 TPROXY，均无 eBPF 入站。真实 eBPF 对照 `honk_direct` 仍带 pin 路径且不传 mock。不得单侧删参、跳行或用 mock 数据面替代实际转发。缺行或路径不一致时暂停比较，查明原因并保留失败记录。
- **至少三对、六个独立有效 run。** 事先登记 P1 为 B4→C4，P2 为 C4→B4，P3 为 B4→C4，追加整对继续交替。所有配对统一使用 `suite_tier=full` 和相同 `build_profile`，固定 AWS 20G 依据、区域、实例规格与网络条件、镜像摘要、工具链、配置、协议、duration、concurrency、max_conns、include_gvisor、upstream_compare、预热和采样窗口。require_aws 开启，禁止跨侧或跨对复用二进制。记录 pair ID、两侧 run ID、attempt、重调度链、构建及原始报告。每侧首次调度留空 `binaries_run_id`。AWS 重调度仅允许沿用本侧本对同 SHA 的构建，核对来源 run 和下载摘要，计最后一次有效测量。非 AWS 跳过、重试、分片与同轮窗口不计新样本，基础设施中断保留记录并整对补跑。产品超时、崩溃、错误或慢轮不得剔除。
- 每轮每指标按约定窗口取一个值，统一单位，仅用完整配对，先列每对 B4、C4 原值及差值，再逐场景分侧排序取中位数，偶数取中间两值平均。附全部原值、run/attempt、计算表和 AWS 资源清理记录。禁止挑轮或跨场景抵消。
- **建议线，采样前确认。** 设两侧中位数为 B、C，有效吞吐回退 `(B-C)/B ≤ 5%`，若提供 p99 延迟则 `(C-B)/B ≤ 10%`，无新增业务错误、超时或崩溃。B 为零用预定绝对界限。主指标缺失、口径未定、有效轮不足或越线均待处理，不能事后改线。

### D. docs lychee

确认 `docs` 真实触发条件、lychee 输入、排除和失败策略。保留三语实际扫描路径、文件数、链接数、忽略明细、退出状态及报告。核对改动页、锚点、相对链接、导航和下载终点，扫描外的 `AGENTS.md` 与渲染链接补检。漏一语、空扫、全忽略、未解决的断链或网络错误均不通过。禁止扩大忽略范围换绿。未发布资产用试产清单核对生成规则，文档先指向可访问的发布入口。发布后复核真实索引与下载摘要，错配立即停推。

## 七、回退、演练与交接

**合入前**按第五节撤到最近通过 SHA。有后继提交时逆序撤回，先恢复旧键再恢复依赖它的命令。恢复旧 TUN 或入口时同步切换调用，始终只有一个设备所有者。复跑受影响矩阵。已经合入时按依赖成组撤回 PR 4，保留无关修复和 PR 3 的统一 API。

**发布后**出现启动或升级失败、越权、重复设备、路由残留、资产错配、写入终态不明或性能越线时立即停止推广。

1. 发布负责人暂停自动更新，保留失败包、摘要、索引和安装前的变体记录。运行负责人隔离受影响入口，封新写并排空后关闭，确认锁、监听、设备和路由状态。保存当前配置、缓存、权限和最后确认的事务终态。
2. 在隔离副本验证最近可靠的兼容发行版能读取当前状态。B4 若未发布，不能直接当回退包。权限异常、格式不可逆或补偿未决时保持隔离，由平台或事务负责人处理。禁止用旧备份覆盖升级后的合法写入。
3. 按原架构、用途和兼容的服务参数恢复已验证旧包、签名或校验清单、索引及文档。Windows 保留已核验的显式源，旧版若不支持对应参数或存储方式则停止自动回退，禁止恢复仅靠 `-D` 找配置的调用。重启后核对文件读回、DACL、鉴权、服务唯一性、无特权启动和真实流量。确认恢复后再开放流量和更新。

**准出前演练。** 在 GitHub 用两种旧 Windows 包分别跑“升级 → 有效持久写入 → 停机回退 → 重启读回”。Linux 同验 TUN 路由恢复与普通用户启动。新装用户没有旧变体记录时按已验证的配置用途选包，无法唯一选择时停止自动降级并给出手动路径。

**实施负责人将下表带入 PR 描述。** 当前仅交付方案，未修改产品、未执行测试或调度 AWS。

| 交付项 | 当前状态 | 应附证据 |
| --- | --- | --- |
| 上游与开工 | 大肥龙对 v4 文本 GO，待 Claude 复审。C1 OPEN，两项施工 HOLD | 两次合入与 B4、上游准出、责任及签名清单 |
| 兼容与删除 | 候选已静态核对，待 B4 复核 | TUN 字段与来源表、旧调用和用例去向、特性迁移、Windows 映射、范围差异 |
| 四项验收 | A / B / C / D 均待验 | C4 逐包原文和摘要、组合报告、AWS 原值与中位数、三语及 lychee 报告 |
| 回退 | 待演练 | 可退 SHA 和包、两路升级及 Linux 恢复记录、最终文件和流量证据 |

每条运行记录填实际 SHA、run/attempt/job 链接、平台和权限、命令与过滤器、特性及包摘要、预期用例、发现/执行/通过/失败/跳过数、首条诊断、脱敏报告、结论与补跑负责人。历史失败和补跑分行保留。


## 八、拆分施工（2026-12-28 定）

PR4 不做一个大 PR，按上文 7 步拆成 6 个可独立合并的小 PR，绿一步合一步。PR3 合入前不开工。阿浮 Neon 修完 PR3 即无额度，Opus 12-31 才有；期间 Helium 施工、子代理审查（见文首施工组织）。

| 步 | 范围 | 验收 | 停点 |
|---|---|---|---|
| 4a 差分装配 | 录两入口旧行为夹具；提取共用参数/源加载，两壳共用启动关闭；Windows 显式源检查先落地；修 dns-smoke `--mock-ebpf`/`--bpf-pin-root` 冲突 | 两路差分、无特权启动、失败清理；旧 TUN 所有权不动 | 无删除，可随时撤 |
| 4b 合成 TUN | 纯转换表先行（`--tun`→`InboundConfig::Tun`、MTU 9000、auto-route 双位、tun-dns resolver-only、旁路快照只启动算一次），再原子切换所有源入口，删 `tun.rs` | 重载 tag 不同拒 `inbounds.tun`、S 变 E 同不重启、真实设备 TCP/UDP/DNS、路由清理 | ⚠️ 删 `tun.rs` 前肉嘟嘟审旧用例去向表 |
| 4c 合并入口 | `main` 直调唯一装配，删 `core_entry.rs`/`userspace_entry`/选择逻辑；CLI 全参数统一（store/data-dir/outbound/log/debug/bpf/mock 矩阵 9 行） | 两平台 file/db 实例、后端矩阵逐行、双 API、真实 VM reload、退出重启 | ⚠️ 删入口文件前审；失败恢复两壳、保留新 TUN |
| 4d 解耦 feature | `server/rprx/dns_syslog` 解除 `honk-box/core` 依赖，迁 CI/build/脚本全部调用，旧键暂保留可解析；编译开关改名对齐 sing-box `with_*`（见末节命名对照记录）；所有开关可自定义打开/关闭、系统不支持的开关编译时具名报错不静默降级（见末节编译开关自定义要求） | 特性图对照、组合矩阵（空集/默认/全开/逐个单开/逐个单关/关键两两）脚本批量 `cargo check` 先照 cfg，CI 矩阵实跑全绿才合 | 无删除 |
| 4e 删旧键 | 删 `core` feature 及遗留 cfg，不留空别名 | `cargo metadata` 无键、`--features core` 负测只报未知、新配方全绿 | ⚠️ 删前核调用清零 |
| 4f 合包验收 | Windows 单包合一、旧服务迁移/回退演练、三语文档、BUILD_INFO 全包核销、AWS 20G 三对六 run | 两路升级→写入→回退→读回；性能中位数回退 ≤5%；lychee 三语 | 试发布不过恢复两套配方 |

分工：Helium 干 4a/4d 批量迁移和 cfg 长尾；4b/4c 语义步 Helium 施工、肉嘟嘟逐 PR 审、归朴验行为；听澜盯 CI 只跑受影响 lane，最后一次 ci:full。工期现实 10–16h、悲观约 24h；拆开的好处是每步可退、不用一锅端。

## 命名对照记录（2026-12-28，青栀对照 sing-box，おじさん要求记下）

sing-box 无 `native_api`、无 gateway mode：原生 API 是 service `type:"api"`（`service/api`，daemon gRPC），Clash 是 `experimental.clash_api` + `with_clash_api`，eBPF 入站 type `"ebpf"` + `with_ebpf`，按能力命名不按模式。

PR4 命名处置：
1. 编译开关改名对齐 sing-box `with_*`（青栀 2026-12-28 全开关对照，おじさん批准），在 **4d 解耦 feature** 时一并改，CI/脚本/文档里的 `--features` 同步迁：
   - `ebpf` → **`with_ebpf`**，且 `honk-native-api/gateway`（实为 eBPF 观测适配）**并入 `with_ebpf`**，消掉双名，不留 `gateway` 别名；
   - `clash_api` → **`with_clash_api`**；
   - `tailscale` → **`with_tailscale`**。
   已对齐同名的 `with_acme`/`with_naive_outbound`/`with_quic` 不动；honk 自有开关（`core`/`server`/`rprx`/`native_api(_ebpf)`/`mcp`/`dns_syslog`/`jemalloc`/`server_inbounds`）sing-box 无对应，不硬套 `with_` 前缀（`core` 反正 4e 删）。验收：`cargo metadata` 无旧键、旧名负测只报未知、特性组合矩阵全绿。
2. `gateway_mode: bool`（内部所有权标志，非用户 mode）→ 改名 `has_ebpf_inbound`，或在 4c 单装配时直接删除；不留 mode 字样，验收时盯。
3. `experimental.native_api` 配置键**暂不动**：与 `clash_api` 并列自洽；对齐 sing-box 需迁 `services:[{type:"api"}]`，属破坏性配置迁移，单独立项，不混进 PR4 改名。

## 编译开关自定义要求（2026-12-28，おじさん明确）

**要求：所有编译开关都可以由用户自定义打开或者关闭。** 这是 4d/4e 的硬验收项，不是文档愿望；做不到任意组合编译，4d 不合。

1. **任意子集可编译。** 用户面开关（4d 改名后：`server`、`with_ebpf`、`rprx`、`with_clash_api`、`native_api`、`native_api_ebpf`、`with_tailscale`、`mcp`、`with_acme`、`dns_syslog`、`jemalloc`、`server_inbounds`，及届时提升到用户面的 `with_naive_outbound`/`with_quic` 等）任取子集，用 `--no-default-features --features <子集>` 都必须能编译通过（在其支持平台上；子集含系统不支持的开关时按第 4 条编译期具名报错，那是预期拒绝、不算组合不可编译）。不许出现「关了 A 就编不过」「必须连带开 B 才能编」这类 cfg 长尾；PR3 的教训就是 cfg 尾巴一层一层在 CI 里暴露，4d 要用矩阵一次照全。
2. **无隐式强制开启。** 开关之间只允许真实依赖边（开了确实需要对方的代码/依赖），且每条边要在 Cargo 清单注释和三语构建文档里写明拉起了什么。复合开关（如 `native_api_ebpf`）要么拆成正交开关，要么明定义为组合别名并列清组成，不许半开状态。关掉某开关后，其代码、依赖、配置入口一并消失；配置引用已关闭能力时具名报错 fail-closed，不静默忽略、不降级成别的实现。
3. **默认集明确且唯一。** `default` 只在 `crates/honk-box/Cargo.toml` 一处定义（当前为 `jemalloc + server_inbounds`，4d 定版时复核、如改动单列变更说明）；三语构建文档与 `BUILD_INFO` 同步列出默认集全表。发行包配方一律显式写 `--no-default-features --features <全集>`，不依赖 `default` 漂移；默认集变更视同发行行为变更，要在 changelog 写明。
4. **系统不支持的开关，编译时直接明确报错（2026-12-28 おじさん补充）。** 平台相关开关（如 `with_ebpf` 仅 Unix/Android）在不支持的系统/target 上被显式开启时，必须在编译期 fail-closed：用 `compile_error!`（或等效的 build.rs 具名失败）在最早阶段直接报错，错误信息写清开关名、当前 target/系统、支持的平台、以及如何改（去掉该开关或换 target）。**不许静默降级**：不许 cfg 空转假装开着、不许编出一个没有该能力的二进制、不许推迟到运行时才拒绝、不许只打 warning 继续编、也不许以一堆 cfg 未定义符号/类型错误的形式含糊「拒绝」——那是 bug 不是报错。判定以 target 为准（含交叉编译），不以构建机系统为准；默认集与发行配方不得在不支持平台上默认拉起这类开关。
5. **CI 矩阵实跑验收。** 4d 起 CI 增加 feature-matrix job，至少覆盖：空集（`--no-default-features`）、默认集、全开、每个开关逐个单开、每个开关逐个单关（全开减一）、关键两两组合（API 类 `with_clash_api`/`native_api`/`mcp` 互组、eBPF 相关组、`server`/`server_inbounds`/`with_tailscale` 组）。矩阵用 `cargo check --all-targets`（含测试代码编译），默认集与全开另跑 nextest；Windows/Android/aarch64 跑平台相关子集，并加**不支持平台负测**：在不支持的 target 上显式开启平台限定开关（如 Windows 开 `with_ebpf`），断言编译失败且 stderr 含具名错误（开关名+target+支持平台），编成功、静默降级或只出含糊 cfg 错误都判红。防假绿：job 汇总打印实际执行组合数与清单，组合缺失或被跳过即红，不许 WARN/N/A 藏。本地先用脚本批量 `cargo check` 照 cfg（共用缓存目录），再推 CI，不靠 CI 轮次逐个发现。
6. **清单防漏。** 矩阵组合清单由脚本从 `cargo metadata` 的用户面开关生成/校验：以后新增开关未登记进矩阵与三语文档表，CI 直接红。4e 删 `core` 键后矩阵重跑一遍，旧键负测（`--features core` 只报未知）与矩阵同批验收。
7. **文档给全表。** 三语构建文档列每个开关：名称、默认开/关、支持平台、拉起的依赖边、门控的配置键，并给自定义构建示例（最小集、服务端无 API、全开）各一条可直接复制的命令。

## 开关查漏补缺表（2026-12-28，青栀对照 sing-box 本地 fork，拾光整理）

对照基准：honk-box `testing` `bcf59438` 全仓 `Cargo.toml` 实查；sing-box 本地 fork `testing-ebpf` 的 `with_*` build tags 与 `release/DEFAULT_BUILD_TAGS_OTHERS`。结论分四类：**P0 关不掉**（有开关名但实际关不掉、或重能力无开关常开，4d 必须修）、**P1 新增**（对标 sing-box 应补的用户面开关）、**不用做**（sing-box 有但 honk 无此能力/不该硬套）、**默认集**。本表与上节「编译开关自定义要求」同为 4d 硬验收：P0/P1 未处置，4d 不合。

### P0：关不掉 / 假开关（4d 必须修）

| # | 问题 | 证据（testing `bcf59438`） | 处置 |
|---|---|---|---|
| P0-1 | `rprx` 关不掉 | `crates/honk-box/Cargo.toml` 硬编码 `honk-core = { default-features = false, features = ["userspace", "rprx"] }`，用户面 `rprx` 开关形同虚设 | 去掉硬编码，`rprx` 只由用户面开关转发；关掉后 vless/vmess handler 与依赖消失，配置引用具名报错 |
| P0-2 | `with_quic`/`with_naive_outbound` 无用户面开关且关不掉 | 只在 `honk-outbound` 内部且为其 `default`；`honk-core`/`honk-clash-api`/`honk-group`/`honk-inbound`/`honk-native-api` 均 `honk-outbound.workspace = true` 未关 default，feature unification 使其恒开 | 提升到 honk-box 用户面（名不变）；内部消费者一律 `default-features = false`，只经用户面转发 |
| P0-3 | 多数出站协议无开关常开 | `honk-outbound` 无条件依赖 anytls/shadowsocks/shadowtls/snell/socks/trojan/trusttunnel/http/direct 及 quinn/h3/hyper/tokio-tungstenite/boring 全家 | 至少重依赖组做开关：`with_quic` 须真正门控 quinn/h3（现只门控 hy2/tuic 两个 proto crate，传输层常开）；其余协议按 P1 分组，轻量协议可常开但要在文档表标注「常开、无开关」及理由 |
| P0-4 | 入站传输层常开 | `honk-inbound` 无条件依赖 quinn/h2/h3/hyper/tungstenite/boring，`server_inbounds` 关掉也照编 | `server_inbounds` 关时传输重依赖应随之消失，或拆 `with_quic` 同步门控入站侧；矩阵单关 `server_inbounds` 验依赖图 |
| P0-5 | eBPF runtime 在 Unix 常开 | `honk-core` `[target.'cfg(unix)'.dependencies] honk-ebpf-runtime.workspace = true` 无 optional；`with_ebpf` 关掉仍编 runtime（stub 与否都要核） | 改 optional 只经 `with_ebpf` 拉起；关时只剩 stub 接口，`cargo tree` 验收无 aya/ebpf-runtime |
| P0-6 | TUN/netstack 常开 | `honk-box`、`honk-inbound` 无条件依赖 `honk-tun`（→`honk-netstack`），无开关 | 新增 `with_tun`（见 P1）；不支持平台显式开启按上节第 4 条编译期具名报错 |
| P0-7 | WireGuard/MASQUE 绑死 tailscale | `honk-outbound/tailscale` 一并拉 `honk-proto-wireguard`+`honk-proto-masque`，无法单独开关；sing-box `with_wireguard` 独立 | 拆 `with_wireguard` 独立开关，`with_tailscale` 只拉 tailscale 本体；masque 随 wireguard 或单列，文档写明依赖边 |
| P0-8 | `userspace`/`ssmapi` 恒开无说明 | box 硬编码 `userspace`→`honk-service/ssmapi` | 单引擎后这是唯一底座，可常开，但须在文档表标注「底座、非常开不可关」并说明理由，不许伪装成可关开关；`server` 与 `server_inbounds` 两个近名开关 4d 合并或写清区别 |

### P1：对标 sing-box 新增用户面开关

| 开关（建议名） | 对标 sing-box | 门控能力 | 默认 | 备注 |
|---|---|---|---|---|
| `with_quic`（提升） | `with_quic`（默认集） | hy2/tuic 出站 + quinn/h3 传输（出入站两侧） | 开（保现状） | 见 P0-2/P0-3/P0-4 |
| `with_naive_outbound`（提升） | `with_naive_outbound` | naive 出站 | 开（保现状） | 见 P0-2 |
| `with_wireguard`（拆分） | `with_wireguard`（默认集） | wireguard endpoint/出站（+masque 处置见 P0-7） | 开（保现状） | 与 `with_tailscale` 解绑 |
| `with_tun`（新增） | sing-box TUN 为核心入站无 tag；honk 按能力命名 | TUN 入站 + netstack | 开（保现状） | 平台限定，Windows 走 Wintun 不另造开关的旧口径在 4d 复核并写清 |
| `with_utls`（新增） | `with_utls`（默认集） | uTLS 指纹（boring 侧） | 开（保现状） | 先核 honk 现有 utls 实现范围再定门控面 |
| `with_reality_server`（新增） | `with_reality_server` | REALITY 服务端 | 随 `server_inbounds` | 客户端 reality 随 rprx/vless，不单独开关 |
| `with_ech`（新增） | `with_ech` | ECH | 开（保现状） | 先核实现范围；若只是配置字段透传则降为不用做并记录 |
| `with_grpc`（新增） | `with_grpc` | gRPC 传输（vless grpc 等） | 开（保现状） | 门控 tonic/h2 相关依赖 |
| `with_dhcp`（新增，待核） | `with_dhcp`（默认集） | DHCP 相关 DNS/入站 | 待核 | honk 有 dhcp 代码痕迹，先核是否用户面能力；无则移入不用做 |

### 不用做（sing-box 有、honk 不硬套）

| sing-box tag | 理由 |
|---|---|
| `with_cloudflared` / `with_usbip` / `with_openvpn` / `with_openconnect` / `with_ikev2` / `with_sstp` | honk 无此能力；将来真做该协议时随功能一起加开关，不预埋空开关 |
| `with_v2ray_api` | honk 无 v2ray_api；API 面是 clash/native/mcp，不预埋 |
| `with_external_windivert` | honk Windows 驱动嵌入方式不同（Wintun/WinDivert 随包），不照抄外部驱动开关 |
| `with_log`/`with_configuration`/`with_retry` 等内部 tag | sing-box 内部构建细节，非用户面能力，不对标 |
| honk 自有开关硬套 `with_` | `server`/`rprx`/`native_api(_ebpf)`/`mcp`/`dns_syslog`/`jemalloc`/`server_inbounds` 保持原名（见命名对照记录）；`core` 4e 删除 |

### 默认集

| 集 | 内容 | 说明 |
|---|---|---|
| 现默认（testing） | `jemalloc + server_inbounds` | 与实际发行配方脱节：发行靠显式 `--features`，default 只是开发便利 |
| sing-box 默认（OTHERS） | `with_quic,with_dhcp,with_wireguard,with_utls,with_acme,with_clash_api,with_tailscale,with_cloudflared,with_usbip,with_openvpn,with_openconnect,with_ikev2,with_sstp`（`with_ebpf` 不在默认集） | 对标口径：常用能力默认开、重/平台限定（ebpf）默认关 |
| honk 4d 建议默认 | `jemalloc,server_inbounds,with_quic,with_naive_outbound,with_wireguard,with_tun,with_utls,with_clash_api,with_tailscale,with_acme` | 保现状行为（现常开的转默认开）；`with_ebpf`/`native_api`/`mcp`/`rprx`/`dns_syslog` 默认关、发行配方显式写全集；默认集变更单列 changelog |
| 发行集 | 每包显式 `--no-default-features --features <全集>` | 不依赖 default 漂移（上节第 3 条）；`BUILD_INFO` 打印实际集 |

验收补充：feature-matrix 须覆盖 P0 每项的「关掉后依赖消失」断言（`cargo tree -e features` 或等效检查），不只验编译通过；P1 新开关逐个单开/单关进矩阵；默认集与上表不一致即红。

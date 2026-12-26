# 路由参考

JSON 配置顶层的 `route` 对象定义有序流量规则（`route.rules[]`）和回退出口（`route.final`）。每条规则带 matcher 字段、`outbound` 目标，以及可选的 `"must": true`。

规则或其 `not` 对象里出现 honk 不支持的 key 时，加载会失败；`honk-box check` 会以 `route.rules[2].geosite` 的形式列出它。以 `_` 开头的 key 是注释。

`geoip` 和 `geosite` 不是规则字段。请改用[规则集](#规则集)，私有地址可用 `ip_is_private`。

## 完整示例

```json
{
  "route": {
    "rule_set": [
      { "tag": "geosite-cn", "type": "local", "format": "binary", "path": "/etc/honk/geosite-cn.srs" },
      { "tag": "geosite-games", "type": "local", "format": "binary", "path": "/etc/honk/geosite-games.srs" }
    ],
    "rules": [
      { "domain_suffix": ["doubleclick.net"], "outbound": "block" },
      { "process_name": ["NetworkManager", "systemd-resolved"], "network": ["udp"],
        "port": ["53"], "outbound": "direct", "must": true },
      { "ip_is_private": true, "outbound": "direct", "must": true },
      { "source_ip_cidr": ["10.10.10.24/32", "10.10.10.25/32"],
        "not": { "port": ["53"] }, "outbound": "direct", "must": true },
      { "mac": ["aa:bb:cc:dd:ee:ff"], "ip_version": [4], "outbound": "direct" },
      { "domain": ["api.example.com"], "domain_suffix": ["example.org"],
        "domain_keyword": ["tracker"], "domain_regex": ["^bad[0-9]+\\.example$"],
        "outbound": "proxy" },
      { "rule_set": ["geosite-games"], "outbound": "proxy" },
      { "ip_cidr": ["203.0.113.0/24"], "source_port": ["1024-65535"],
        "dscp": ["46"], "outbound": "hk" },
      { "network": ["tcp"], "port": ["80", "443", "8080-8090"], "outbound": "proxy" },
      { "not": { "rule_set": ["geosite-cn"] }, "outbound": "resilient" }
    ],
    "final": "resilient"
  }
}
```

这里 `proxy`、`hk` 和 `resilient` 都是组 tag（见[组参考](./groups.md)）。宽泛私网规则带 `"must": true` 也绕过 LAN 私网 DNS；需保留接管时显式加上取反的 53 端口条件。

## 规则字段

| JSON 字段 | 参数 | 内部 `RoutingCondition` 字段 |
| --- | --- | --- |
| [`domain_suffix`](#domain)、`domain_keyword`、`domain`、`domain_regex` | 按后缀、子串、整名 glob 或正则表达式匹配流量域名。 | `domain_suffix`, `domain_keyword`, `domain`, `domain_regex` |
| [`ip_cidr`](#ip_cidr) | 按 IP 地址或 CIDR 匹配目的地址。 | `ip` |
| `ip_is_private`、`source_ip_is_private` | 为 `true` 时匹配私有的目的地址或源地址。 | `ip`, `source_ip` |
| [`rule_set`](#规则集) | 匹配所列任一 `route.rule_set` tag。 | `rule_set` |
| `source_ip_cidr` | 匹配源 IP 地址或 CIDR，解析方式同 [`ip_cidr`](#ip_cidr)。 | `source_ip` |
| `port` | 匹配目的端口，或 `0` 到 `65535` 的闭区间 `\"start-end\"`，且 `start <= end`。示例配置中取值为字符串。 | `port` |
| `source_port` | 匹配源端口，或 `0` 到 `65535` 的闭区间 `\"start-end\"`，且 `start <= end`。 | `source_port` |
| `network` | 匹配 `\"tcp\"` 或 `\"udp\"`。 | `protocol` |
| `protocol` | 匹配[嗅探](#嗅探)到的协议：TCP 为 `tls`、`http`、`ssh`、`rdp` 或 `bittorrent`；UDP 为 `quic`、`dns`、`stun`、`dtls`、`ntp` 或 `bittorrent`。 | `protocol` |
| [`process_name`](#process_name) | 把子串模式按 15 字节规范化后，匹配 `argv[0]` 里可执行文件的 basename。 | `process_name` |
| `mac` | 匹配源 MAC 地址，写作 `aa:bb:cc:dd:ee:ff`、`aa-bb-cc-dd-ee-ff`、`aabb.ccdd.eeff` 或 `aabbccddeeff`，不区分大小写。 | `mac` |
| `ip_version` | 匹配 `4` 或 `6`。 | `ip_version` |
| `dscp` | 匹配 DSCP 值（示例配置中为字符串形式）；数据包的取值为 `0` 到 `63`。 | `dscp` |
| [`clash_mode`](#clash_mode) | 按名称匹配当前 Clash 模式。 | `clash_mode` |
| `inbound`、`inbound_type`、`auth_user` | 匹配入站的 tag、类型，或入站认证出的用户。eBPF 路径不提供这些值。 | `inbound`, `inbound_type`, `auth_user` |
| `preferred_by` | 匹配所写端点承载的地址：`wireguard` 端点的 `allowed_ips`，或 `tailscale` 端点的 tailnet 网段 `100.64.0.0/10` 和 `fd7a:115c:a1e0::/48`。它不匹配名称。开启 `accept_routes` 的 tailscale 端点和其他出站会被拒绝。在 [DNS 规则](./dns.md#条件)中，它改为列出 DNS 服务器。 | `ip` |
| `domain_is_ech` | 为 `true` 时，匹配[嗅探](#嗅探)到的 ClientHello 带有 ECH 的 TLS 或 QUIC 流量。 | `domain_is_ech` |
| `wifi_ssid` | 匹配当前连接的 Wi-Fi 名称，须完全一致且区分大小写。见[网络规则](#网络规则)。 | `network_state` |
| `default_interface_address` | 列出的每个 CIDR 都与默认接口的某个网段重叠时匹配。见[网络规则](#网络规则)。 | `network_state` |
| `process_path`、`process_path_regex`、`package_name`、`package_name_regex`、`user`、`user_id`、`android_user`、`interface_name`、`client` | 可以写，但 honk 目前不提供这些值：这类条件从不匹配，取反后总是匹配。按进程匹配请用 [`process_name`](#process_name)。 | 同名 |

每个正向字段在内部模型的 `RoutingCondition.not` 下都有对应列表，取反条件进入该列表；本文写作 `not` 对象。同一字段中的多个值互为备选；一条规则里不同字段都必须匹配。

### domain

域名字段匹配流量域名：`domain_suffix` 表示后缀，`domain_keyword` 表示子串，`domain` 表示支持 `*` 和 `?` 的整名 glob，`domain_regex` 表示 Rust 正则表达式。

一条规则里的各域名字段共享一个条件，因此同时写 `"domain_keyword": ["netflix"]` 和 `"domain_suffix": ["imgur.com"]` 的规则命中任一即可。

来自 `tun`、`tproxy`、`redirect` 入站或 Windows TUN 网卡的流量只带 IP 地址，也没有 fake-IP。规则需要名称或协议时，honk 会[嗅探](#tuntproxy-和-redirect-入站)这些流量。嗅探不到名称时，域名条件（包括规则集里的）不命中，取反的域名条件命中。这类流量请使用 `ip_cidr`、地址规则集、`port` 或 `process_name` 规则。

`domain`、`domain_suffix` 和 `domain_keyword` 不区分大小写。`domain` 匹配整个名称：`*` 匹配任意字符序列，`?` 匹配一个字符，其他字符都按字面处理。`domain_suffix` 按标签边界匹配，因此 `"example.com"` 匹配 `example.com` 和 `www.example.com`，不匹配 `notexample.com`；开头有没有点都一样。

`domain_regex` 使用 [Rust regex 语法](https://docs.rs/regex/latest/regex/#syntax)，不是 glob 语法。匹配前域名会转为小写，因此模式请用小写书写。无效模式会使 honk 构建路由器时失败。空后缀值不匹配任何域名。

取反按字段经内部模型的 `not` 列表表达，本文写作装有相同字段名的 `not` 对象。

```json
{
  "route": {
    "rules": [
      { "domain": ["*.example.com"], "outbound": "proxy" },
      { "domain_regex": ["(^|\\.)example\\.com$"], "outbound": "proxy" },
      { "domain_suffix": ["example.com"], "outbound": "proxy" },
      { "not": { "domain_suffix": ["cn"] }, "outbound": "proxy" }
    ],
    "final": "direct"
  }
}
```

上面的 glob 匹配子域名，但不匹配 `example.com` 本身；正则表达式和后缀同时匹配两者。三者都不匹配 `notexample.com`。

### `ip_cidr`

`ip_cidr` 按 IPv4/IPv6 地址或 CIDR 匹配目的地址，不接受主机名。单个地址转换为 `/32` 或 `/128`；CIDR 的主机位会被清零。`source_ip_cidr` 以同样方式读取源地址。

```json
{
  "route": {
    "rules": [
      { "ip_cidr": ["203.0.113.0/24"], "outbound": "proxy" }
    ]
  }
}
```

### `process_name`

`process_name` 把子串模式按 15 字节规范化，再匹配 `argv[0]` 里可执行文件的 basename。在 Windows 上，写不写 `.exe` 都能匹配。

运行时没有 BTF 偏移，或没有 verifier 允许的内核 argv 访问方式时，cgroup hook 同步改用调用线程的 `comm`。只匹配 honk 所在主机上的进程，不匹配 LAN 客户端上的应用。

```json
{
  "route": {
    "rules": [
      { "process_name": ["NetworkManager", "systemd-resolved"], "network": ["udp"],
        "port": ["53"], "outbound": "direct", "must": true }
    ]
  }
}
```

在 Windows 上，只有规则或规则所用的规则集包含 `process_name` 时，honk 才会查询新连接所属的进程。要为每个连接都查询（例如在 Clash 面板中显示进程名），请将 `route.find_process` 设为 `true`。

### clash_mode

当前 Clash 模式等于所列任一名称时，`clash_mode` 匹配，与 sing-box 的 `clash_mode` 规则项一致。名称为 `Rule`、`Global`、`Direct` 或 [`experimental.clash_api.mode_list`](./experimental.md#clash_apimode_list) 中的条目，按 ASCII 不区分大小写比较。设置了 `mode_list` 时，其他名称校验失败，报 `unknown-clash-mode`；否则该名称成为自定义模式。

```json
{
  "experimental": { "clash_api": { "mode_list": ["Google VPN"] } },
  "route": {
    "rules": [
      { "clash_mode": ["Google VPN"], "domain_suffix": ["google.com"], "outbound": "direct" },
      { "not": { "clash_mode": ["Google VPN"] }, "domain_suffix": ["google.com"],
        "outbound": "proxy" }
    ],
    "final": "proxy"
  }
}
```

eBPF 数据路径和用户态判断的是同一个模式：通过 Clash API 切换模式后，新连接立即生效，无需重新发布规则；已建立的连接保持原有决策。内置的 `Global` 和 `Direct` 覆盖仍在规则判断之后生效，但有一个例外：`clash_mode` 列出 `Direct`、未取反且出站为分组的规则，例如 `"clash_mode": ["Direct"], "outbound": "proxy"`，会保留它的分组。这类规则在它列出的每个模式下都等同于设置了 [`"must": true`](#must)，因此命中的 53 端口流量会绕过 honk 的 DNS，命中的连接也不再嗅探。要让 DNS 留在 honk，请加上取反的 53 端口条件。出站为 `direct` 或 `block` 的规则不受影响；自定义模式没有覆盖。

### 网络规则

`wifi_ssid` 和 `default_interface_address` 比较的是主机所在的网络，而不是流量本身：主机连着该 Wi-Fi 时，`{ "wifi_ssid": "Home", "outbound": "direct" }` 对所有流量生效。

- 网络变化后最多 2 秒生效。已经建立的流量保持原来的出站。
- 没有 Wi-Fi 或没有默认接口时，条件不匹配，取反后匹配。
- `wifi_ssid` 支持 Linux、Windows 和已 root 的 Android。Windows 11 24H2 及以后的版本只在允许位置访问时提供名称；被拒绝时，honk 按没有 Wi-Fi 处理。名称不是 UTF-8 时，先替换无效字节再比较。
- honk 自己的 TUN 不会被当作默认接口。
- 使用 `ebpf` 入站时，内核无法判断这类规则，到达该规则的流量会交给用户态，因此请把大流量的 `direct` 规则放在它前面。内核决定[端口 53 的所有权](#端口-53-所有权)时会跳过这类规则。
- DNS 规则不接受这两个字段。

## 规则结构

一条规则是 `route.rules[]` 中的一个对象：matcher 字段、`outbound` 目标，以及可选的 `"must": true`（`direct` 还可带策略路由 `mark`，见[策略路由 mark](#策略路由-mark)）。`route.final` 是没有规则最终确定结果时使用的回退出口；省略时解析为 `outbounds` 中第一个组、`direct`、`block` 或 `bridge` 条目（普通节点条目跳过），没有这样的条目时为 `direct`；只有解析结果不是 `direct` 时才给出 `implicit-route-final` warning，显式写 `route.final` 可消除该 warning。

- 规则按数组顺序求值；JSON 加载器按该顺序分配内部模型的 `priority` 值 `0, 1, ...`。honk 不会自行插入本地接口路由规则。
- 同一字段内列出的值互为备选。一条规则里每个非空字段都必须匹配。
- 取反按字段经内部模型的 `not` 列表表达：规则仅在正向字段匹配且所有取反字段都未命中时匹配。
- 流量缺少域名、进程名、MAC 或 DSCP 元数据时，对应字段算作未命中，取反形式反而会命中：尚未嗅探出域名的流量满足取反的域名 条件，没有进程名的流量满足取反的 `process_name`。
- 未知的 matcher 字段和不支持的条件均使配置校验失败，并产生带位置的诊断；合取中不支持的条件不会被单独丢弃。（本文开头所列未核实字段的确切 JSON 拼写仍待对照 schema 确认。）
- 没有 matcher 字段的规则永不匹配；兜底请用 `route.final`。
- `ip_cidr` 或 `source_ip_cidr` 中的无效地址、无效的 MAC 或 DSCP 值，以及不支持的 `network` 或 `ip_version` 值，都会使配置被拒绝。规则或逻辑子规则没有任何条件却设置了 `invert` 时，同样会被拒绝。
- `source` 格式的规则集中，如果规则含有 honk 不支持的字段，整个规则集会被拒绝。honk 不在规则集内判断 Wi-Fi 或网络状态，所以带有 `wifi_ssid`、`wifi_bssid`、`network_type`、`network_is_expensive` 或 `network_is_constrained` 的规则从不命中，其取反形式总是命中。
- 格式错误的端口以 `Invalid port` 失败。内核路由策略编译器会拒绝 `\"443-80\"` 这样的反向区间。

```json
{
  "route": {
    "rules": [
      { "source_ip_cidr": ["10.10.10.24/32", "10.10.10.25/32"],
        "not": { "port": ["53"] }, "outbound": "direct", "must": true }
    ],
    "final": "proxy"
  }
}
```

## 出站目标与 must

| 目标 | 含义 |
| --- | --- |
| `direct` | 内置直连出站 |
| `block` | 内置阻断出站。`mixed` 或 `http` inbound 的 HTTP 客户端会收到 `403 Forbidden`；如果 honk 为了嗅探已先接受其 `CONNECT`，则直接关闭连接 |
| 代理组名 | 按该出站组及其策略解析 |
| `bridge` 出站的 tag | 直连；设置了 `interface` 时从该网卡发出。在 Windows x64 上[直接转发](nodes.md#windows-上的数据包转发) TUN 流量的数据包 |

`Config::validate` 拒绝裸节点名作出站目标。先把节点加入组，例如用 `"outbounds": ["node"]` 建一个组，再引用组名。组与节点也不允许同名。每份配置最多可定义 250 个顶层用户组；更高的路由序号由 ABI 保留。

`outbounds[]` 中的 `direct` 或 `block` 条目可以使用自己的 tag，例如 `{ "type": "block", "tag": "REJECT" }`。规则、`route.final`、DNS 服务器的 `detour` 以及组的 `outbounds`、`default` 和 `final` 可用该 tag 引用对应的内置出站。

用户态路由器（Windows、`tun` 与服务端入站）还接受节点名或 endpoint 名。引用未定义的出站时，honk 记录一条警告并阻断其流量。当出站未定义，或其组没有可用成员且未设置 `final` 时，发往已知 DNS 服务器的端口 53 流量仍走直连，以便解析代理自身的主机名：`dns.servers` 中的普通 UDP/TCP 服务器、bootstrap 解析器、私有地址、honk 在其 Windows 网卡上设置的 DNS 服务器（`--tun-dns`），以及系统 `resolv.conf` 中的 nameserver。发往其他地址的端口 53 流量会被阻断。如果系统使用其他公共 DNS 服务器，请将它写入 `dns.servers`。规则无法编译（例如规则集文件缺失）时启动失败；重载遇到这种规则会被拒绝，当前配置保持不变。

网关的服务端入站只在有规则需要目标地址时，才在路由前解析请求的域名。解析失败时，代理出站仍会收到该域名；但如果命中的规则及其之前有 IP 规则或规则集没能检查，honk 会拒绝直连。确实要直连的域名，请在 IP 规则之前加一条域名规则。

### must

规则设置 `"must": true` 时，命中的结果会立即结束规则搜索，并跳过嗅探与后续的域名重路由，语义同 `no_sniff`。选中的 direct、block 或 group 动作照常执行，`must` 并不等于整体绕过 honk。Clash 的 `Global` 和 `Direct` 模式都无法覆盖 must 结果或 `block`。`"must": true` 也不是历史上那个先设置 must、再继续扫描的内部 `MustRules` opcode。

### 端口 53 所有权

`mac` 规则命中且 `"outbound": "direct", "must": true` 时，可以让该客户端绕过透明 DNS；普通 `direct` 不行。LAN/WAN 的 TCP/UDP 目的端口 `53` 在完成既有入口与控制面排除后，会执行一次正常的有序流量策略，不单独扫描 must 规则。LAN 端口 `53` 跳过本地 socket 探测，即使 dnsmasq 或 `dns.bind` 已监听该目的地址也不例外。

| 流量策略结果 | DNS 所有权 |
| --- | --- |
| `direct` 且 `"must": true` | 跳过 DNS 控制器。LAN 流量及无 mark 的 WAN 流量使用 Linux 原生交付；非零 mark 的 WAN 结果由带 mark 的直连 socket 重新执行策略路由查找。 |
| `block` 且 `"must": true` | 丢弃报文。 |
| 组且 `"must": true` | 通过该组的原始传输（TCP relay 或 UDP `PacketTransport`）转发。这条路径跳过 `DnsController`、缓存、hosts、请求/响应策略和路由投影。 |
| 任何不带 `"must": true` 的结果，包括普通 `block` | 有效 DNS 查询进入 `DnsController`。Clash 模式直连 offload 不会剥夺接管权限。 |

畸形的非 must UDP53 负载走通用 UDP 回退，不进入 `DnsController`。表中的控制器行只描述合法 DNS，并不表示端口 53 上的所有负载都是 DNS。路由元数据的 admission 遵循[控制面的 TCP/UDP 区分](../design/control-plane.md#透明代理入口)。

LAN 本地 socket 优先接收报文这条规则，只适用于非 53 目的端口，并按传输分别判断。通配绑定还要求完整 FIB 返回 `NOT_FWDED`，非 DNS 的 TCP 纯 SYN 仍然跳过探测。绑定 `:53` 的 socket 不能先于上述策略结果。透明 LAN 与原生/loopback 交付的区别，见[DNS 所有权状态机](../design/dns.md#dns-所有权状态机)。

admission 与策略规模限制见 [LAN 单源新流预算](../design/datapath.md#单源新流限制)和[编译策略容量](../design/routing.md#受限原生后端)。

## 嗅探

在 eBPF 路径上，honk 只嗅探数据路径交给控制面的流量；TC hook 留在 Linux 原生路径上的流量不经过嗅探。`tun`、`tproxy` 和 `redirect` 入站也会嗅探，[区别见下文](#tuntproxy-和-redirect-入站)；[`mixed`、`socks` 和 `http` 入站](#mixedsocks-和-http-入站)在有嗅探规则时嗅探。其他入站不嗅探。

- TCP：最多读取 16 KiB，识别 TLS、HTTP、SSH、RDP 和 BitTorrent，并提取 TLS SNI 或 HTTP `Host`；其中的 IP 地址不算名称。读到的字节在中继开始前写入选中的出站，所以嗅探不消费应用数据。
- UDP：解密 QUIC v1/v2 的 Initial packet，提取 TLS ClientHello 的 SNI；还能识别 DNS、STUN、DTLS、NTP 和 BitTorrent。等待 ClientHello 其余部分时暂存的数据包总会转发。

以下情况跳过嗅探：

- `dial_mode` 为 `ip`。
- 数据路径的 handoff 已是最终的 `direct` 或 `block`。
- 命中的规则设置了 `"must": true`。
- 规则中有 [`sniff` 动作](#嗅探规则)，而流量没有到达其中任何一条。
- 仅 TCP：目的端口是由服务器先发数据的邮件端口：25、110、143、465、587、993 或 995。
- 仅 TCP：同一客户端到同一目的地址和出站的流量，连续三次无法识别协议后，十分钟内不再嗅探。没有名称的 TLS 或 HTTP 不计入。

嗅探到的名称如何使用取决于 `dial_mode`，见[拨号模式](./global.md#拨号模式)；`domain` 模式下名称要先通过 DNS reality check。`sniffing_timeout` 是兼容字段，控制面不读取它。上限与超时见[嗅探与流初始化](../design/control-plane.md#嗅探与流初始化)。

### TUN、TProxy 和 redirect 入站

这些入站在 Linux 和 Windows 上识别的协议相同，但与 eBPF 路径有以下区别：

- 没有 `sniff` 规则时，只有可能决定该流量的规则检查域名、`protocol` 或 `domain_is_ech`，honk 才会嗅探。此时，不先发送数据的客户端最多等待 300 ms。
- `dial_mode` 不适用。嗅探到的名称只用于选择规则：honk 不用 DNS 核对它，仍然连接原来的 IP 地址。因此，客户端可以发送虚假名称来选择规则。
- `tproxy` 入站只检查第一个 UDP 数据包，因此 QUIC ClientHello 跨多个数据包时得不到名称。

### Mixed、SOCKS 和 HTTP 入站

`mixed`、`socks` 或 `http` 入站的客户端在代理请求中给出目标。目标为域名时，规则直接匹配该域名，honk 不嗅探。目标为 IP 地址时（例如自行解析域名的 `socks5://` 客户端），只有连接到达[嗅探规则](#嗅探规则)，honk 才会嗅探。把 `{ "action": "sniff" }` 放在第一条，即可覆盖所有这类连接，但 honk 从不嗅探的[邮件端口](#嗅探) TCP 连接除外。

- TCP 包括 SOCKS4、SOCKS5、HTTP `CONNECT` 和普通 HTTP 代理请求。SOCKS5 UDP 包括 QUIC（ClientHello 跨多个包时也可以）和其他 UDP 协议。
- 客户端在代理接受请求后才发送第一批数据，因此对要嗅探的 SOCKS 或 `CONNECT` 请求，honk 会在路由之前先回复成功。之后如果规则阻止该连接或拨号失败，客户端看到的是连接被关闭，而不是 SOCKS 或 HTTP 错误。不嗅探的请求仍会收到错误。
- 不先发送数据的客户端最多等待规则的 `timeout`。连续三次无法识别后暂停嗅探十分钟的机制在这里不适用，因为同一台机器上的所有程序共用一个客户端地址。
- 与 TUN 相同，嗅探到的名称只用于选择规则，honk 仍然连接原来的 IP 地址。
- 目标为域名的请求不嗅探，因此 `protocol` 和 `domain_is_ech` 规则不匹配它们；sing-box 会嗅探。

### 嗅探规则

带 `"action": "sniff"` 的规则不选择出站。流量到达这条规则时才嗅探，然后从下一条规则继续匹配。没有这类规则时，honk 在路由前嗅探所有符合条件的流量。sing-box 在这种情况下不嗅探；honk 会嗅探，这样没有嗅探规则的网关配置中，域名规则仍然有效。如需关闭嗅探，把 `dial_mode` 设为 `ip`。

```json
{
  "route": {
    "rules": [
      { "ip_cidr": ["10.0.0.0/8"], "outbound": "direct" },
      { "action": "sniff", "network": "tcp", "sniffer": ["tls", "http"], "timeout": "200ms" },
      { "domain_suffix": ["example.com"], "outbound": "proxy" }
    ],
    "final": "direct"
  }
}
```

上例中，私有地址直接路由，不嗅探，也不做 DNS reality check；只嗅探其余 TCP 流量。

| 字段 | 含义 |
| --- | --- |
| 匹配字段 | 与其他规则相同。不写表示所有流量。 |
| `sniffer` | 要识别的协议，名称同 `protocol` 字段。不写表示全部。 |
| `timeout` | 等待首个数据的时间，`1ms` 到 `10s`，默认 `300ms`。UDP 最多等待 `1s`。 |

- 嗅探规则之前的规则看不到嗅探结果，因此那里的域名规则只能匹配内核已从 DNS 得知的名称。
- 嗅探规则之前有域名规则时，honk 不向内核发布嗅探到的名称，每条新流量都会重新嗅探。
- 流量在命中前经过多条嗅探规则时，honk 只嗅探一次，识别这些规则要求的所有协议，并按最长的 `timeout` 等待。
- 对 `ebpf` 入站，名称的用途仍由 `dial_mode` 决定。`dial_mode: ip` 关闭嗅探；若同时存在嗅探规则，会给出 warning。
- 嗅探规则作用于 `ebpf`、`tun`、`tproxy`、`redirect`、`mixed`、`socks` 和 `http` 入站的流量。在 Linux 上，配置中没有这些入站时，honk 会给出 warning。
- honk 没有实现 sing-box 的逐规则目标覆盖。嗅探规则带 `override_destination` 或 `sniff_override_destination` 时加载失败，请使用 `dial_mode`。

## 解析规则

带 `"action": "resolve"` 的规则不选择出站。目标为域名的连接到达这条规则时，honk 解析该域名，后面的规则按解析到的地址匹配。

```json
{
  "route": {
    "rules": [
      { "domain_suffix": ["example.com"], "outbound": "proxy" },
      { "action": "resolve", "server": "local", "route_only": true },
      { "ip_cidr": ["10.0.0.0/8"], "outbound": "direct" }
    ],
    "final": "proxy"
  }
}
```

上例中，`example.com` 以外的域名由 DNS 服务器 `local` 解析。若有地址属于 `10.0.0.0/8`，连接走直连；否则代理收到的是域名，而不是地址。

| 字段 | 含义 |
| --- | --- |
| 匹配字段 | 与其他规则相同。不写表示所有连接。 |
| `server` | 用于解析的 DNS 服务器 tag，此时跳过 DNS 规则和 DNS 缓存。不写则按 DNS 规则解析。 |
| `route_only` | `true` 表示地址只用于选择规则，默认 `false`。`match_only` 是它的旧名称。 |

- 没有 `route_only` 时，出站连接解析到的地址，而不是域名。代理收到第一个地址，因此无法自行解析该域名。
- 任意一个解析到的地址符合时，IP 条件（`ip_cidr`、`ip_is_private`、`ip_version` 和规则集）即匹配。
- 连接经过多条解析规则时，后面的规则看到最近一次的结果。honk 连接的是最近一条不带 `route_only` 的规则的结果。
- 解析失败时，连接终止。
- 目标为 IP 地址时，该规则不起作用，与 sing-box 相同。`ebpf`、`tun`、`tproxy` 和 `redirect` 入站的全部流量都属于这种情况，即使 honk 嗅探到了名称。它作用于客户端会发送域名的入站，例如 `mixed`、`socks`、`http` 和各种代理服务端。
- `strategy`、`disable_cache`、`rewrite_ttl`、`client_subnet` 等其他选项会使加载失败。地址族由 [`dns.strategy`](./dns.md#strategy) 决定。

## 策略路由 mark

`direct` 规则可带策略路由 mark（内部模型字段 `mark`；其确切 JSON 拼写尚未核实，本文写作 `"mark": 512`，即 `0x200` 的十进制形式）。范围为 `0..=0x3fffffff`；`0xc0000000` 位属于数据路径，不供用户策略使用。超范围或格式错误的 mark 拒绝配置；与全局 mark 设置不同，格式错误的直连 mark 不会静默变为零。mark 只支持 `direct`，不支持代理目标和组目标。

`mark` 可与同一规则上的 `"must": true` 组合，`route.final` 在内部模型中接受相同的带 mark 直连形式。回退只在全部普通规则之后生效。

在 IPv4/IPv6 的 TCP 和 UDP 上，非零直连 mark 替换全局 socket mark 的策略有效位，**不与 `so_mark_from_dae` 或 `0x100` 按位 OR**。原生直连、NFQUEUE 批准的直连以及用户态直连 socket，会在低 30 位策略值之外额外保留 `CLASSIFIED_MARK`，这个位是 `0x40000000`。例如配置 `0x200` 时可观测到 `0x40000200`，Linux 策略路由规则必须用掩码排除保留位。mark 为 `0` 表示未指定：用户态发起的直连 socket 使用全局 mark，原生直连不添加用户 mark。代理 carrier、bootstrap 和 DNS 控制器上游使用全局值，不继承被拦截流量规则的 mark。

例如，全局 socket mark 设为 `0x200`（512；见[全局参考](./global.md)）时，选择两个由用户配置的 WAN 路由表：

```json
{
  "route": {
    "rules": [
      { "domain_suffix": ["example.net"], "outbound": "direct", "mark": 768 }
    ],
    "final": { "outbound": "direct", "mark": 512 }
  }
}
```

```sh
ip -4 rule add pref 10000 fwmark 0x200/0x3fffffff lookup 100
ip -6 rule add pref 10000 fwmark 0x200/0x3fffffff lookup 100
ip -4 rule add pref 10001 fwmark 0x300/0x3fffffff lookup 200
ip -6 rule add pref 10001 fwmark 0x300/0x3fffffff lookup 200
```

请为表 `100`、`200` 分别配置对应地址族的直连路由和默认路由，并处理各 WAN 的源地址、NAT 与防火墙权限；honk 不管理这些路由表。LAN 原生直连在 Linux 转发路由查找前设置 mark。主机/WAN 出站命中非零直连 mark 时，会经过用户态直连转发，由新 socket 触发带 mark 的路由查找，不会保留客户端的原始源 socket；这条路径也适用于 must，包括原始端口 53 的流量。must 仍跳过 DNS 控制器。未指定 mark 的原生 `direct` 且 `"must": true` 保持既有的源地址保留路径。修改全局 mark 需要重启，流量规则可以 reload。编译策略最多允许 256 个不同的非零带 mark `direct` 值（带 `"must": true`），包括带 mark 的 must 回退。WAN 原始 UDP/53 报文携带一个 mark 表索引，该索引随它的路由 generation 固定，不会借用其他报文 tuple handoff 的 mark。

## 规则集

`route.rule_set[]` 按 sing-box 格式声明列表，规则通过 tag 引用。geosite 和 GeoIP 列表请用规则集；honk 的规则不读取 `geoip.dat` 或 `geosite.dat`。

```json
{
  "route": {
    "rule_set": [
      { "tag": "geosite-cn", "type": "local", "format": "binary", "path": "/etc/honk/geosite-cn.srs" },
      { "tag": "ads", "type": "inline", "rules": [{ "domain_suffix": ["doubleclick.net"] }] }
    ],
    "rules": [
      { "rule_set": ["ads"], "outbound": "block" },
      { "rule_set": ["geosite-cn"], "outbound": "direct" }
    ],
    "final": "proxy"
  }
}
```

`"type": "remote"` 的规则集从 `url` 下载。没有缓存文件时的首次下载和手动刷新始终直连。定期更新时，`download_detour` 指定承载请求的节点或组。没有设置时，honk 使用规则集 `http_client` 所指 `http_clients[]` 条目的 `detour`；`http_client` 为空时，使用 `route.default_http_client` 所指的条目。如果不能直连该 URL，请用 `initial_path` 指定本地副本。`http_client` 指向未声明的 tag 会使校验失败。`http_client` 也可以是只含 `detour` 的对象。

`tag` 可以是列表。honk 会为每个 tag 声明一个规则集，并替换 `url`、`path` 和 `initial_path` 中的 `{tag}`。有多个 tag 时，`url`（本地规则集则为 `path`）和每个已设置的路径都必须含有 `{tag}`。省略 `format` 时，以 `.json` 结尾的名称按 `source` 处理，其他按 `binary` 处理。

```json
{
  "tag": ["geosite-cn", "geosite-google"],
  "type": "remote",
  "url": "https://example.com/{tag}.srs",
  "http_client": { "detour": "proxy" }
}
```

```json
{
  "http_clients": [{ "tag": "via-proxy", "detour": "proxy" }],
  "route": {
    "rule_set": [
      { "tag": "geosite-cn", "type": "remote", "format": "binary",
        "url": "https://example.com/geosite-cn.srs", "http_client": "via-proxy" }
    ]
  }
}
```

`"ip_is_private": true` 不需要规则集，覆盖 `10.0.0.0/8`、`100.64.0.0/10`、`127.0.0.0/8`、`169.254.0.0/16`、`172.16.0.0/12`、`192.168.0.0/16`、`::1/128`、`fc00::/7` 和 `fe80::/10`。

在 eBPF 网关上，规则引用的规则集内容决定该规则在哪里求值：

- 只有目的地址：在内核中求值。
- 只有名称（`domain`、`domain_suffix`、`domain_keyword`、`domain_regex` 或 AdGuard 规则）：在内核中求值，适用于 honk 已从 DNS 或嗅探得知名称的地址，与 `domain` 条件相同。
- 其他内容，包括名称与地址混用：在用户态求值。`protocol` 规则和逻辑规则也是如此。规则集中只含名称的条目仍能匹配 honk 已从 DNS 得知的名称。

一份配置最多有 256 个不同的域名条件。规则集使用 `domain*` 条件用剩的名额；超出的规则集在用户态求值，并且只匹配嗅探到的名称。

流量到达用户态规则后会离开内核路径，即使结果是 `direct`；该规则的其他条件已排除这条流量时除外。要让 `direct` 流量留在内核中，请把名称列表和地址列表写成不同的规则，并把用户态规则放在靠后的位置，或用 `network`、`port`、`ip_cidr` 缩小范围。53 端口会跳过用户态规则；请用 `port`、`ip_cidr` 或名称条件路由 DNS。

## 显式本地路由

honk 不会在启动、reload 或接口变化时注入接口地址的 `direct` 且 `"must": true` 规则。也没有隐藏的内核地址白名单可以替代，`route.rules` 顺序保持由用户编写。接口地址仍用于拓扑检测、ECS 刷新和健康探测，但 honk 不会据此生成路由规则。要让网关管理访问不随代理健康状态消失，请按所需顺序在 `route.rules` 中自己写一条直连规则，例如：

```json
{
  "route": {
    "rules": [
      { "ip_cidr": ["192.168.50.1", "fd00:50::1"], "not": { "port": ["53"] },
        "outbound": "direct", "must": true }
    ]
  }
}
```

这是一条可选的用户规则，honk 不会自动插入。它把端口 `53` 留给透明 DNS 接管，除非另一条终局 must 结果接管了该端口。本地 socket 优先接收非 53 目的端口，这是入口归属判断，并不意味着所有网关地址都强制直连；探测使用报文所在的当前网络命名空间。非 DNS 的 TCP 纯 SYN 仍沿用现有探测策略，因此不加配置时，honk 不保证网关管理面始终可达。

使用真实 LAN 绑定时，honk 会按编译后规则的实际顺序检查覆盖情况。如果无法确认下列条件成立，它就发出 warning：配置中已观测到的 LAN/WAN 网卡地址，在 TCP 和 UDP 的目的端口 `1–65535` 上都有无条件的 `direct` 且 `"must": true` 覆盖，端口 `53` 除外。`direct` 且 `"must": true` 的回退也算覆盖。

检查在启动时、成功应用流量路由变化后，以及观测到网络变化时执行；无变化或仅节点变化的 reload 不会重复检查。尚不存在的网卡或尚未取得的地址，会在发现后重新检查。

这只是提示，不阻止启动或 reload，也不改变显式阻断和规则顺序。依赖来源、域名、进程等条件的规则，以及拆分的端口覆盖，可能是有意设置的合法策略，仍可能被判为无法确认。该 warning 不证明 listener、防火墙或端到端管理访问可达。

宽泛的私网 `direct` 且 `"must": true` 规则也会绕过 LAN 私网 DNS。要保留这部分 DNS 接管，必须在规则里显式加上取反的 53 端口条件；honk 不会改写这条规则。原生 `direct` 且 `"must": true` 不会由 honk 改写客户端源 IP/端口，但是否仍发生 SNAT/MASQUERADE，取决于其他防火墙和网络配置。被绕过的应答如何投影，以及它与 `as_is` 有何区别，见[DNS 来源边界](../design/dns.md#入口路径)。

## Fail-closed 行为

健康检查将出站标记为失活后，eBPF 数据面通常用 `TC_ACT_SHOT` 丢弃路由到它的新流，仍遵循配置指定的出站。只有一个叶节点且未配置 `final` 的 TCP 组可以对同一代理作最后一次尝试，让真实流量证明恢复。普通组中可达的 `direct` 或 `block` 会让组槽保持开放。出口路由和可承载 UDP 的链按当前策略允许的路径判断连通性。选中 `block` 后由用户态拒绝流量。详见[出站存活状态](../design/datapath.md#出站存活状态)。

LAN 入站和 WAN 出站的 TCP、UDP 目的端口 `53` 豁免健康检查丢包。终局 must 规则仍然生效，其他 DNS 流量可以到达控制面。

为应对节点故障，可以配置以下路径：

- 添加 `"ip_is_private": true, "outbound": "direct", "must": true` 规则，让私有网络流量不依赖代理健康状态。这条规则也会绕过 LAN 私网 DNS，要保留接管就显式加上取反的 53 端口条件。
- 让 `route.final` 指向至少包含两个节点的 [`"type": "fallback"` 代理组](./groups.md)，而不是单个节点。
- 至少保留一个走直连路径的 DNS 上游。

## 相关文档

- [路由设计](../design/routing.md)
- [全局参考](./global.md)
- [组参考](./groups.md)

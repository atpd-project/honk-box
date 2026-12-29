# DNS 配置参考

JSON 配置顶层的 `dns` 对象配置 DNS：命名服务器（`dns.servers[]`）、request 规则（`dns.rules[]`）与 request 回退（`dns.final`）、response 规则（`dns.response`）、hosts、EDNS Client Subnet、缓存和可选的独立 listener。省略 `bind` 可保持独立 listener 关闭。

## 示例

```json
{
  "dns": {
    "use_host": true,
    "strategy": "prefer_ipv4",
    "servers": [
      { "tag": "default", "type": "udp", "server": "223.5.5.5", "server_port": 53 },
      { "tag": "cloudflare_dot", "type": "tls", "server": "1.1.1.1", "server_port": 853,
        "tls": { "server_name": "cloudflare-dns.com" } },
      { "tag": "google_doh", "type": "https", "server": "dns.google", "path": "/dns-query",
        "detour": "proxy" }
    ],
    "rules": [
      { "source_ip_cidr": ["192.168.50.0/24", "100.64.0.0/10"], "server": "google_doh" },
      { "rule_set": ["ads"], "action": "reject" },
      { "domain_suffix": ["cn"], "server": "default" },
      { "query_type": [65], "action": "reject" }
    ],
    "final": "default",
    "response": {
      "rules": [
        { "conditions": [{ "type": "upstream", "names": ["google_doh"] }], "action": "accept" },
        { "conditions": [
            { "type": "ip", "cidrs": ["10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16"] },
            { "type": "qname", "not": true, "matchers": [{ "suffix": "cn" }] }
          ],
          "action": { "upstream": "google_doh" } }
      ],
      "fallback": "accept"
    },
    "cache": { "enabled": true, "ttl": 600, "max_size": 10000 },
    "fixed_domain_ttl": { "ddns.example.org": 10, "nocache.test": 0 }
  },
  "route": {
    "rule_set": [
      { "tag": "ads", "type": "inline", "rules": [{ "domain_suffix": ["doubleclick.net"] }] }
    ]
  }
}
```

## 字段

| Key | 默认值 | 含义 |
| --- | --- | --- |
| `bind` | 省略（`""`） | 可选的独立 DNS listener；空值只关掉这个 listener。见 [`bind`](#独立-listenerbind)。 |
| `use_host` | 省略（无来源） | hosts 来源：`true` 或路径 `/etc/hosts` 按标准 hosts 语法读取，其他路径按 OxiDNS 兼容的规则文件读取；字符串数组按顺序列出多个来源。见 [`use_host`](#hosts-快照use_host)。 |
| `client_subnet` | 省略（`""`） | 命名服务器使用的可选 EDNS Client Subnet 预设值，可取 IPv4 或 IPv6 地址或 CIDR、`auto` 或 `auto(IPv4)`。见 [`client_subnet`](#edns-client-subnetclient_subnet)。 |
| `servers[]` | 省略（一个 tag 为 `default` 的 [`local`](#local-服务器) 服务器；Android 上为 `udp` 的 `223.5.5.5:53`） | 命名 DNS 服务器；显式数组会替换内置条目。见[服务器](#服务器)。 |
| `rules[]` | 省略（无规则） | 有序的 request 规则，第一条匹配的规则生效。见 [DNS 路由](#dns-路由)。 |
| `final` | 省略（`default`，或显式 `servers[]` 的第一个条目） | request 回退：服务器 tag、`reject` 或 `as_is`。见 [Request 动作](#request-动作)。 |
| `response` | 省略（无规则；回退为 `accept`） | `response.rules[]` 下的有序 response 规则，以及无规则匹配时使用的 `response.fallback`。见 [Response 动作](#response-动作)。 |
| `default_reject_rcode` | 省略（`REFUSED`） | 自身没有 `rcode` 的 `"action": "reject"` 规则所用的响应码。见 [Request 动作](#request-动作)。 |
| `strategy` | 省略（`both`） | 地址族偏好：`both`、`prefer_ipv4`、`prefer_ipv6`、`ipv4_only` 或 `ipv6_only`。见 [`strategy`](#strategy)。 |
| `cache.enabled` | 省略（`true`） | 启用正、负缓存的读取和写入。见 [`cache.enabled`](#cacheenabled)。 |
| `cache.ttl` | 省略（`0`） | 除 NODATA 和失败响应码外，所有应答的固定缓存 TTL 和报文 TTL（秒）；`0` 使用上游应答里的最小 TTL。见 [`cache.ttl`](#cachettl)。 |
| `cache.stale_reply_ttl` | 省略（`0`） | 非零时，上游失败期间返回过期应答，并使用该 TTL（秒）；`0` 不返回过期应答。见 [`cache.stale_reply_ttl`](#cachestale_reply_ttl)。 |
| `cache.max_size` | 省略（`10000`） | 缓存条目数上限，最大 100,000（sing-box 默认为 1024）；它也决定分片字节预算。见 [`cache.max_size`](#cachemax_size)。 |
| `fixed_domain_ttl` | 省略（空对象） | 按域名覆盖正应答和 NODATA 的 TTL，写作 `{domain: seconds}` 对象；写 `0` 时所有响应码的应答都不缓存。见 [`fixed_domain_ttl`](#fixed_domain_ttl)。 |
| `disable_cache` | 省略（`false`） | `sing-box` 选项，禁用 DNS 缓存。 |
| `disable_expire` | 省略（`false`） | `sing-box` 选项，禁用 DNS 缓存 TTL 过期。缓存的应答（包括 NXDOMAIN）超过 TTL 后仍保留。 |
| `optimistic` | 省略（`false`） | 上游失败期间返回过期应答；`cache.stale_reply_ttl` 为零时将其设为 `30`。`sing-box` 先返回过期条目，honk 则先查询上游。也接受对象形式 `{ "enabled": true, "timeout": "1d" }`；其中 `timeout` 不起作用，并产生警告。不可与 `disable_cache` 或 `disable_expire` 同时启用。 |
| `independent_cache` | 省略（`false`） | 已弃用的 `sing-box` 选项，不起作用：honk 始终按 DNS 服务器分别缓存。设置它会记录警告。 |
| `cache_capacity` | 省略（`None`） | `sing-box` DNS 缓存容量。仅在 `cache.max_size` 为默认值时生效；与 `sing-box` 一样，小于 `1024` 的值按 `1024` 处理。 |
| `reverse_mapping` | 省略（`false`） | 连接的目标地址来自 honk 的 DNS 应答时，在 TTL 有效期内按查询的域名匹配域名规则。嗅探到的域名优先。多个域名共用一个地址时，以最后查询的为准。与 `sing-box` 相同，最多保留 1024 个地址。eBPF 网关捕获的流量不需要该 key 就会这样匹配；该 key 让其他入站也这样匹配。 |
| `timeout` | 省略（`None`） | 可选的 `sing-box` 默认 DNS 查询超时时间字符串（如 `"5s"`）。 |

所有 key 都是可选的。默认值栏写「省略」，表示该 key 可以省略，括号里是它的默认值。接受的 JSON 类型见[解析规则](#解析规则)。

SIGHUP reload 会把 `bind` 的主机、端口或传输集合变化当作需重启项并拒绝；见 [`bind`](#独立-listenerbind)。

用户态路由器（Windows、`tun` 与服务端入站）通过这些服务器解析域名。没有 `dns` 设置时，默认服务器失败后会回退到操作系统解析器。一旦配置了 `dns`，查询失败、结果为空或被拒绝都会使该连接失败。如需使用操作系统解析器，请配置 `"type": "local"` 服务器；`as_is` 也会使用它，因为域名查询没有原始 DNS 目的地址。指向 `wireguard` 或 `masque` 端点的 `detour` 在此不可用：honk 启动时记录警告，相应查询失败。`tailscale` 服务器需要启用 `tailscale` feature 的构建，Windows 发布版本已启用。

### TUN DNS 劫持

`tun` 入站在两种情况下通过这些服务器应答 UDP 与 TCP DNS：

- 发往接口地址之后一个地址的查询，例如 `172.19.0.1/30` 对应 `172.19.0.2`。此项始终开启。在 Windows 上启用 `auto_route` 时，honk 把该地址设为适配器的 DNS 服务器，因此系统的查询会经过 honk。
- 发往该入站 `dns_hijack` 所列目的地址的查询，格式为 `any:53` 或 `ip:port`。`any:53` 接管进入 TUN 的全部 53 端口流量。

带 `"action": "hijack-dns"` 的路由规则会为其覆盖的 `tun` 入站添加 `any:53`。它覆盖全部 `tun` 入站，或 `inbound` 条件所列的入站。除 `inbound` 外，该规则只能使用包含 DNS 的 `port`、`port_range`、`protocol` 与 `network` 条件；含其他条件的规则会被忽略并记录警告。即使规则只写 `udp`，UDP 与 TCP 也都会被劫持。无论该规则在列表中的位置如何，劫持都先于所有路由规则。其他端口上的 DNS 不会被劫持。

启用 `auto_redirect` 时，网络中客户端的 IPv4 UDP 53 端口查询始终由 honk 应答，包括发往本机的查询。

使用 TUN 时，`local` 与 `dhcp` 服务器、`as_is` 以及代理主机名的查询会直接询问系统的其他 DNS 服务器，因为系统解析器会把它们送回 honk。在 Linux 上是系统解析器文件中的服务器，不含 TUN 与 systemd-resolved 的 stub。在 Windows 上是物理适配器的 IPv4 DNS 服务器。没有这类服务器时，这些查询会失败。`resolved` 服务器或本机上的 DNS 转发器仍会让自己的查询经过 TUN，请勿与 `any:53` 同时使用。

## 独立 listener（`bind`）

独立 listener 用主机网络命名空间里的普通 socket，不设置 bypass mark。关掉它不影响透明 TCP/UDP 53 端口拦截；透明路径遵循[流量规则所有权](./routing.md#出站目标与-must)。

| 值 | 结果 |
| --- | --- |
| 省略或 `""` | 不创建独立 listener。 |
| 数字 `IP:port`，如 `127.0.0.1:1053` 或 `[::1]:1053` | UDP listener。 |
| `udp://host:port` | UDP listener。 |
| `tcp://host:port` | TCP listener。 |
| `tcp+udp://host:port` | 在同一地址和端口创建 TCP 和 UDP listener。 |

主机名必须带 scheme，例如 `udp://localhost:1053`。IPv6 字面量必须加方括号。`tcp+udp://:1053` 这种空 host 表示通配地址。每种形式都要显式写出十进制 `u16` 端口。端口写 `0` 表示申请临时端口，honk 会记录最终选定的地址。

裸主机名无效。JSON 加载器还会拒绝 userinfo、path、query、fragment、反斜杠、IPv6 zone identifier、错误的方括号、不支持的 scheme 和超范围的端口。用主机名时，honk 按系统解析顺序逐个尝试地址，选出第一个能让所有请求传输都绑定成功的地址。绑定是同步执行的，而且必须全部成功；有一个失败，honk 就关掉其他已选的 socket，让启动失败。

listener 归进程所有。SIGHUP reload 接受语义等价的不同写法；但主机、端口或传输集合只要变了，就算需重启项，SIGHUP 会拒绝。通配绑定或绑在 LAN 侧会暴露一个无认证的递归解析器，必须用主机防火墙限制来源，绝不能发布到不可信网络。

监听 `:53` 不会抢在 LAN 流量策略之前收到查询。即使 dnsmasq 或 `dns.bind` 占着这个 socket，不带 `must` 的 LAN TCP/UDP53 查询仍然进入 honk 透明 DNS。主机 loopback 上的查询，以及显式原生 `direct` 且 `"must": true` 交付的查询，仍能到达这个普通 listener；见[listener 矩阵](../design/dns.md#dns-所有权状态机)。

```json
{ "dns": { "bind": "tcp+udp://127.0.0.1:1053" } }
```

## Hosts 快照（`use_host`）

`use_host` 接受布尔值、单个字符串或字符串数组。`true`——或数组中不区分大小写的 `true`、`yes`、`1`、`on`——会把 `/etc/hosts` 加进来。`false`，以及数组中的 `false`、`no`、`0`、`off` 或空字符串，不加来源，也不会移除此前的来源。其他字符串都是路径。`/etc/hosts` 不管是用 `true` 加入还是直接写成路径，都按标准 `IP canonical-name aliases...` 语法读取；其他路径都是 OxiDNS 兼容的 `matcher target...` 规则文件。honk 按声明顺序把每个来源读一次，合并成一份快照；后面的来源会覆盖前面相同的精确名称或 matcher。同一路径只加载一次。

```json
{ "dns": { "use_host": ["true", "false", "hosts.txt"] } }
```

绝对路径保持原样。相对路径依次在配置的 `data_dir` 下、`/var/share/honk` 下和工作目录里找已有的副本；三处都没有时，路径仍定位到 `data_dir` 下。查询时只用生成好的不可变快照，不做文件 I/O。

自定义 matcher 支持 `full:example.com`，也可以只写不带前缀的精确名称；`domain:example.com` 匹配该名称以及标签边界内的所有子域；另外支持 `keyword:text` 和 `regexp:pattern`。匹配优先级依次是精确名称、最长的 domain 后缀、第一个匹配的 regexp、第一个匹配的 keyword。同一 matcher 定义多次时，后者替换它的目标。full、domain 和 keyword 名称按 ASCII 大小写不敏感处理，末尾点会归一化。regexp 保持大小写敏感，匹配的是不带末尾点的小写名称；需要忽略大小写时写 `(?i)`。honk 会去掉重复地址。

规则文件每行一个 matcher，后面跟一个或多个 IPv4/IPv6 地址，或者恰好一个别名目标主机名。`#` 总是开始注释，也没有引号机制，所以 matcher 里不能有空白或 `#`。`hosts.txt` 示例：

```text
full:api.example.com 192.0.2.10 2001:db8::10
domain:example.org 192.0.2.20
keyword:internal 192.0.2.30
regexp:^(foo|bar)\.example$ 192.0.2.40 # 共享地址
```

`ipv4_only`/`ipv6_only` 的硬地址族过滤之后，已知名称的 IN class A 或 AAAA 查询优先于 request 规则、缓存查询和上游交换，`reject` 规则也不例外。地址条目没有所请求的地址族时，honk 返回 NOERROR/NODATA，不查上游。其他 class 和 qtype 照常走正常管线。本地地址记录用 60 秒 TTL，hosts 应答不走 honk 的 DNS 缓存。

honk 在 OxiDNS 格式上做了扩展：规则可以只写域名、不写地址，此时这个名称就成为该域名的别名：

```text
full:a.example b.example
domain:corp.example gateway.example
```

目标和 matcher 名称一样要归一化，并且必须是有效主机名。名称与地址混写、写两个域名，或者精确名称以自身为别名，都是无效规则。查询别名的 A 或 AAAA 记录时，honk 用相同 qtype 让目标走完整管线：hosts、request 规则、缓存、上游。应答先给出从查询名称经各级别名到目标的 `CNAME` 记录，再附上目标应答里的 CNAME 和所请求的地址记录。本地别名 CNAME 和本地地址记录用 60 秒 TTL；来自目标应答的记录沿用目标自己的 TTL 策略。合成的应答不缓存；目标查询保留调用者的缓存策略，显式绕过缓存也一样。

派生的目标查询要求恰好一个问题，即 `QD=1`；answer 和 authority section 为空，即 `AN=NS=0`；additional section 为空，或恰好包含一个 OPT，即 `AR=0` 或 `1`。派生查询替换 QNAME，保留事务 ID、全部 header flags、QTYPE 和 QCLASS。有 OPT 时，精确保留它的 class、TTL 和选项字节，根名称 owner 单独编码，不依赖原问题的编码方式。其他 section 形状会让查询在发往目标前就失败；honk 不会把记录直接丢掉，也不会退回去查原名称。

目标为 NODATA 时，honk 返回只含 CNAME 链的 NOERROR；目标为 NXDOMAIN 时，按 RFC 6604 返回带 CNAME 链的 NXDOMAIN。其他完整的 12 位 RCODE 不带 answer 记录：EDNS 客户端收到完整 RCODE；客户端没用 EDNS、无法表示该 RCODE 时，返回不带记录的 SERVFAIL。目标查询失败，本次查询就失败。合成应答保留目标最终应答的 `TC` 位，即使合成后的包没有超出客户端的大小限制。

全部来源合并后，每个别名目标都必须在 8 级以内走到一个不是别名的名称。出现环路，或者链更长，都算无效配置，错误信息会给出对应的 matcher 和目标。经[节点域名 hook](#节点服务器域名) 解析的域名也遵守别名规则。

SIGHUP 会构建新快照。启动时任一来源不可读，或者自定义规则无效，启动就失败。reload 时，新的运行时 generation 会在发布前失败，当前的运行时 generation 继续运行。

## EDNS Client Subnet（`client_subnet`）

ECS 会把近似的客户端网络告诉上游权威服务器。只有 CDN 本地性确实需要时才设置 `client_subnet`，否则留空。该设置只作用于 `dns.servers[]` 中的命名服务器。

- 显式值：IPv4 地址表示 `/32`，IPv6 地址表示 `/128`；honk 会把 CIDR 规范化为网络地址，所以 `203.0.113.7/24` 实际发送 `203.0.113.0/24`，`2001:db8::7/56` 实际发送 `2001:db8::/56`。写主机名或端口会让配置失败。
- 自动值：不区分大小写的 `auto` 会带 bypass mark 向 `1.1.1.1` 的 `33434` 到 `33469` 端口发 UDP 探测；`auto(IPv4)` 只替换目标地址。路由选出的本地地址是公网地址时，honk 直接用它。否则每个 TTL 用 3 个独立 UDP 流，最多检查 12 个 TTL，选第一个公网 ICMP 路由跳点。结果总是 IPv4 `/24`。推断在 2 秒后放弃。探测不依赖 DNS 或 HTTP 服务。
- 刷新：启动时、SIGHUP 时，以及路由、链路或地址变化时，honk 都会为新的 DNS 运行时 generation 解析出一个不可变值。有界探测失败时，这个 generation 不生成 ECS。

改用其他探测目标：

```json
{ "dns": { "client_subnet": "auto(9.9.9.9)" } }
```

客户端自己带的 ECS，honk 不会覆盖，`/0` 也不覆盖。客户端查询只要带任何 EDNS 选项，包括自带的 ECS，就既不缓存也不合并；honk 自己添加的 ECS 不影响缓存。生成的 ECS 按下面的规则走：

- 显式 `detour` 选择和普通流量路由都走完后，以最终解析出的拨号路径为准。直连尝试可以注入 ECS，`"detour": "direct"` 也算；走代理叶节点的尝试不注入。
- 每次 UDP 地址重试，honk 都单独判断。失败的直连尝试带上的 ECS 不会进入后续代理重试。
- 查询没有 ECS、又发往合格的命名服务器时，honk 在 cache/singleflight admission 之后加上配置的选项，校验上游回显的 ECS，并在缓存或答复之前只移除自己注入的状态。
- 有效前缀参与 DNS 策略身份，所以自动前缀变化前后的应答不会交叉复用。`as_is` 请求保持逐字节不变。

## 服务器

每个 `dns.servers[]` 条目是一个命名服务器：`tag`、`type`，以及网络类型所需的 `server` 主机、可选的 `server_port`，和可选的 `detour`（强制查询经该节点或组发出）：

```json
{
  "dns": {
    "servers": [
      { "tag": "default", "type": "udp", "server": "223.5.5.5", "server_port": 53 },
      { "tag": "google_doh", "type": "https", "server": "dns.google", "path": "/dns-query",
        "detour": "proxy" }
    ]
  }
}
```

服务器 tag 保留原来的拼写，request 和 response 规则按原样引用：JSON 加载器不会把规则目标转成小写，所以 tag 建议用小写（例如 `alidns`），各处拼写保持一致。

启动和 reload 时，完整配置校验会检查生效的 request 规则、response 规则以及回退引用的每个服务器 tag。只解析配置的 API 不做这项校验。显式 `servers[]` 数组会替换内置的 `default`，所以必须保留 tag 为 `default` 的条目，或者把 `dns.final` 设为已声明的 tag，或者把 request 回退设为 `reject`、`as_is` 这类终局动作。即使 request 规则覆盖了所有查询，回退校验也免不掉。显式写了 `servers[]` 而省略 `dns.final` 时，回退是第一个条目的 tag。

### 服务器类型与默认值

| `type` | 运行时协议 | 默认端口 / path |
| --- | --- | --- |
| `udp` | UDP；应答带 `TC` 时改用 TCP 重试 | `53` |
| `tcp` | TCP DNS | `53` |
| `tls` | DNS over TLS（DoT） | `853` |
| `https` | DNS over HTTPS（DoH，HTTP/2）；`path` 设置请求路径 | `443`，path 为 `/dns-query` |
| `h3` | DNS over HTTP/3（DoH3）；`path` 设置请求路径 | `443`，path 为 `/dns-query` |
| `quic` | DNS over QUIC（DoQ） | `853` |
| `tailscale` | 内存 Tailscale MagicDNS（A/AAAA/PTR 与搜索后缀）；`endpoint` 写实例名，也可以写成 `server`。honk 总是使用 tailnet 的搜索域。`accept_default_resolvers: true` 无效并给出警告；参见 [Tailscale 参考](./tailscale.md#magicdns) | — |
| `local` | 系统的 hosts 文件和 nameserver；见 [`local` 服务器](#local-服务器) | — |
| `group` | `servers` 中按 tag 列出的其他服务器。`strategy` 为 `parallel`（默认：同时查询全部，采用第一个有效应答）、`fallback`（按顺序）或 `round_robin` | — |
| `hosts` | hosts 文件和 `predefined` 中的名称，不访问网络；见 [`hosts` 与 `rcode` 服务器](#hosts-与-rcode-服务器) | — |
| `rcode` | 固定的响应码，不访问网络 | — |

`server` 是不带方括号和端口的主机名或 IP 字面量；端口写在 `server_port`。IPv6 字面量不需要方括号：

```json
{
  "dns": {
    "servers": [
      { "tag": "default", "type": "udp", "server": "2606:4700:4700::1111", "server_port": 53 },
      { "tag": "cloudflare_v6_dot", "type": "tls", "server": "2606:4700:4700::1111",
        "server_port": 853, "tls": { "server_name": "cloudflare-dns.com" } }
    ]
  }
}
```

主机名由 bootstrap 解析器解析，或由 `domain_resolver` 指定的服务器解析：

```json
{
  "dns": {
    "servers": [
      { "tag": "bootstrap", "type": "udp", "server": "223.5.5.5" },
      { "tag": "google_doh", "type": "https", "server": "dns.google",
        "domain_resolver": { "server": "bootstrap", "strategy": "ipv4_only" } }
    ]
  }
}
```

值是服务器 tag，或包含 `server` 和可选 `strategy` 的对象；`strategy` 在这次查询中替代 `dns.strategy`。被指定的网络服务器没有 `detour` 时，这次查询总是直接拨号，即使 `route.rules` 会把它送进代理。需要自己的应答才能解析的服务器会使校验失败；`group` 服务器、未声明的 tag、`rewrite_ttl` 和 `client_subnet` 也一样。查询失败后，honk 最多在 10 分钟内继续使用上次的地址；没有这些地址时，原查询失败。不会退回 bootstrap 解析器。其他类型的服务器会忽略 `domain_resolver` 并发出警告。

基于 TLS 的类型（`tls`、`https`、`h3`、`quic`）用 `tls.server_name` 设置 SNI 和证书校验，默认取 `server` 主机名。`tls.insecure` 接受任何证书，`tls.alpn` 替换 honk 提供的协议名称。证书校验需要 DNS 名称时，IP 字面量 endpoint 要显式写 `tls.server_name`：

```json
{
  "dns": {
    "servers": [
      { "tag": "cloudflare_dot", "type": "tls", "server": "1.1.1.1", "server_port": 853,
        "tls": { "server_name": "cloudflare-dns.com" } }
    ]
  }
}
```

`tls.server_name` 只改 SNI 和证书校验，所以 IP 字面量形式的 DoH 服务器仍必须接受把这个 IP 当作 HTTP authority；HTTP authority 是 endpoint 的主机和端口。

DoH 和 DoH3 默认以 `application/dns-message` 发送 `POST` 请求，同时也支持设置 `"method": "GET"`（按 `?dns=<base64url>` 携带查询）以及自定义 HTTP `headers`（受限于统一 header 数量与字节上限；禁止覆盖 `host`、`content-type`、`content-length`、`accept` 等协议托管/逐跳头）。

与 `sing-box` 不同，没有 `fakeip` 服务器类型：honk 始终返回真实地址。含有该类型的配置加载失败，错误信息会指出它。

### `local` 服务器

`local` 服务器对 A 和 AAAA 查询先读取 `/etc/hosts`，其余查询转发给 `/run/systemd/resolve/resolv.conf` 或 `/etc/resolv.conf` 中的 nameserver，所用 socket 绕过 honk 自身的 53 端口拦截。两个文件都没有可用的服务器时，以及在 Windows 上，由操作系统解析器应答。该解析器只应答 A 和 AAAA 查询，其他类型得到不带记录的成功应答。

如果唯一的 nameserver 运行在本机（例如 dnsmasq），可能形成循环：honk 可能在已绑定的 WAN 接口上拦截该程序自身的查询，`bind` 也可能正是它监听的地址。此时请配置显式服务器，或添加一条 [`must` 规则](./routing.md#出站目标与-must)，把该程序的流量发往 `direct`。

### `hosts` 与 `rcode` 服务器

```json
{
  "dns": {
    "servers": [
      { "tag": "remote", "type": "https", "server": "1.1.1.1" },
      { "tag": "lan", "type": "hosts", "path": "/etc/honk/lan.hosts",
        "predefined": { "nas.lan": "192.168.1.10", "www.lan": "nas.lan" } },
      { "tag": "blocked", "type": "rcode", "code": "REFUSED" }
    ],
    "rules": [
      { "domain_suffix": "lan", "server": "lan" },
      { "domain_suffix": "ads.example", "server": "blocked" }
    ],
    "final": "remote"
  }
}
```

`hosts` 服务器应答 A 和 AAAA 查询，TTL 为 600 秒。未知名称和其他查询类型得到 `NXDOMAIN`。名称只有另一地址族的地址时，得到不带记录的成功应答。

- `path` 是一个文件或数组，使用标准的 `IP 名称...` 语法。省略 `path` 时，读取系统 hosts 文件（如果存在）。列出的文件无法读取时，启动或 reload 失败。reload 会读取改动后的文件。
- `predefined` 把名称映射到一个地址、一个地址数组，或同一张表中的另一个名称（honk 扩展），并优先于文件。出现循环或超过八级的链时，启动或 reload 失败。
- [`use_host`](#hosts-快照use_host) 不同：它先于请求规则应答，并放行未知名称。

`rcode` 服务器对所有查询以 `code` 应答，不带记录。`code` 接受 [Request 动作](#request-动作)列出的名称，或 sing-box 的 `success`、`format_error`、`server_failure`、`name_error`、`not_implemented` 和 `refused`，默认为 `NOERROR`。

在服务器组中，`NOERROR` 和 `NXDOMAIN` 就是最终应答，因此不会再查询排在这类 `hosts` 或 `rcode` 服务器之后的成员。组可以包含其他组，最多四层；sing-box 不允许组内嵌套组。

### 出站选择

服务器条目的 `detour` 强制该上游走指定的节点或代理组。`"detour": "direct"` 直接拨号，不经过流量路由；`"detour": "block"` 让每个查询都失败。tag 与任何节点或组都不匹配，或者组里没有可用节点时，查询失败，不会退回直连。省略 `detour` 时，honk 解析上游目的地址，再套用普通流量的 `route.rules` 规则；这条路由仍然可以选到代理叶节点。

```json
{
  "dns": {
    "servers": [
      { "tag": "default", "type": "udp", "server": "223.5.5.5", "server_port": 53,
        "detour": "direct" }
    ]
  }
}
```

流量路由把上游当作 honk 自己发起的流量。输入有上游主机名（只在写明了的时候才有）、解析出的 IP 和端口、来源 `0.0.0.0:0`，还有网络类型：UDP、DoQ 和 DoH3 为 `udp`，TCP、DoT 和 DoH 为 `tcp`。即使选中的代理用 TCP-DNS 承载，UDP 上游仍按 `udp` 路由。

| 协议 | 经过选定的节点或组 |
| --- | --- |
| UDP（`udp`） | 通过该出站承载为 TCP-DNS。 |
| TCP | 支持通过出站 TCP stream。 |
| DoT | 支持；TLS 在出站 TCP stream 上运行。 |
| DoH | 支持；TLS 与 HTTP/2 在出站 TCP stream 上运行。 |
| DoQ | 支持经出站的 UDP-capable `PacketTransport`。 |
| DoH3 | 支持经出站的 UDP-capable `PacketTransport`。 |

带 [`exit`](./groups.md#出口) 的组通过路由的 TCP 流传输 TCP、DoT、DoH 和经代理的 UDP 上游。DoQ 和 DoH3 在组选路前排除由组出口组成的多跳路由。支持 UDP 且符合条件的节点可以承载这两种上游，包括支持 UDP 的配置链和折叠为一个合格节点的路由。选中的 `block` 仍是终止动作。

## DNS 路由

Request 路由是有序的 `dns.rules[]` 数组，回退是 `dns.final`；response 路由是 `dns.response.rules[]`，回退是 `dns.response.fallback`。第一条匹配的规则生效。

Request 规则带 matcher 字段，外加 `server`（服务器 tag）或 `action`（`reject`、`predefined` 或 `as_is`）二选一。matcher 字段有 `domain`（精确）、`domain_suffix`、`domain_keyword`、`domain_regex`、`source_ip_cidr`、`clash_mode`、`query_type`、`ip_version`、`network`、`port`、`preferred_by` 和 `rule_set`；每个字段接受单个值或数组（`ip_version` 只接受单个值）。同一字段内的值按 OR 组合，不同字段按 AND 组合。`"invert": true` 对规则的 matcher 字段整体取反。

逻辑规则用来组合其他规则：`{"type": "logical", "mode": "or", "rules": [...], "server": "<tag>"}`。`mode` 为 `and` 或 `or`。内层规则只能带 matcher 字段、`invert` 或另一条逻辑规则；外层规则自身不能带 matcher 字段。

扁平字段表达不了的条件——`subtag` matcher、逐条件取反、或不同条件种类各自取反——改用显式的 `conditions[]` 形式，此时 `action` 写 `"reject"`、`"as_is"` 或 `{"upstream": "<tag>"}`。每个条件是一个对象，带 `type`（`qname`、`qtype`、`sip`、`subtag`、`clash_mode`、`network`、`port`、`preferred_by`、`upstream`、`ip`、`rule_set`）、可选的 `"not": true` 和它的 matcher 列表；条件之间按 AND 组合，同一条件内的 matcher 按 OR 组合。Response 规则一律用这种 `conditions[]` 形式，`action` 写 `"accept"`、`"reject"` 或 `{"upstream": "<tag>"}`。

`query_type` 中未知的 QTYPE 名称会让加载失败；应改正名称或改用数字类型码。规则或条件里出现 honk 不支持的 key 同样会让加载失败，`honk-box check` 会列出它；以 `_` 开头的 key 是注释。没有任何条件的 Request 规则会匹配所有查询，因此也会被拒绝：默认服务器请写在 `dns.final`。同一条规则不能同时使用 matcher 字段和 `conditions[]`。无效的 `domain_regex` 或 `subtag` 正则表达式，以及空的来源列表，能通过 JSON 加载，但会让启动或 reload 失败。`source_ip_cidr` 中的无效网络同样会让完整配置校验失败，而不是把规则丢掉。

### 条件

| JSON 字段 / 条件 | 范围 | 含义 |
| --- | --- | --- |
| `domain_suffix: ["example.com"]`，或 `qname` matcher `{"suffix": "example.com"}` | Request 与 response | 点边界后缀匹配。 |
| `domain_keyword: ["ads"]`，或 `{"keyword": "ads"}` | Request 与 response | 子串匹配。 |
| `domain: ["api.example.com"]`，或 `{"full": "api.example.com"}` | Request 与 response | 精确域名匹配。 |
| `domain_regex: ["..."]`，或 `{"regex": "..."}` | Request 与 response | Rust 正则表达式匹配。 |
| `rule_set: ["geosite-cn"]`，或 `rule_set` 条件的 `tags` | Request 与 response | 匹配所列任一 [`route.rule_set`](./routing.md#规则集) tag。 |
| `query_type: [1, 28]`，或 `qtype` 条件的 `types` | Request 与 response | 按数字码或名称匹配 QTYPE。可识别名称为 `A`、`AAAA`、`CNAME`、`MX`、`TXT`、`NS`、`PTR`、`SOA`、`SRV`、`HTTPS`、`SVCB`、`ANY` 和 `*`。`*` 是 `ANY`（255）的别名，不是通配符。 |
| `source_ip_cidr: ["192.168.50.1", "100.64.0.0/10"]`，或 `sip` 条件的 `cidrs` | 仅 request | 把逻辑客户端来源和列出的任一个 IP 主机地址或 CIDR 匹配。 |
| `ip_version: 4` | 仅 request | `4` 匹配 A 查询，`6` 匹配 AAAA 查询；其他类型永不匹配。 |
| `network: "udp"`，或 `network` 条件的 `networks` | 仅 request | 匹配客户端所用的传输：`udp` 或 `tcp`。 |
| `port: 53`，或 `port` 条件的 `ports` | 仅 request | 匹配客户端发送被拦截查询时的目标端口。发往 `dns.bind` 的查询没有该值。 |
| `preferred_by: ["ts"]`，或 `preferred_by` 条件的 `names` | 仅 request | 匹配所列 DNS 服务器自己知道的名称。值是服务器 tag，类型须为 `tailscale`（已连接时该 tailnet 的名称，含短名称）、`hosts`（`predefined` 或其文件中的名称）或 `local`（系统 hosts 文件中的名称）。其他类型或未知 tag 无法通过校验。 |
| `clash_mode: ["Rule", "Google VPN"]`，或 `clash_mode` 条件的 `names` | 仅 request | 匹配当前 Clash 模式；名称规则同路由的 [`clash_mode`](./routing.md#clash_mode)。 |
| `subtag` 条件的 `tags`：`[{"exact": "MyAirport"}, {"keyword": "Air"}, {"regex": "^Paid"}]` | 仅 request | 匹配[节点服务器域名](#节点服务器域名)查询所属订阅的 tag：精确值、keyword 或 regex，区分大小写。 |
| `upstream` 条件的 `names` | 仅 response | 匹配生成当前应答的服务器 tag。名称精确比较。 |
| `ip` 条件的 `cidrs` | 仅 response | 任一应答 IP 属于所列 CIDR 时匹配。 |

域名 matcher 用去掉末尾点的小写查询名称匹配。`domain` 和 `domain_suffix` 的模式会转成小写，但模式里的末尾点会保留，所以带末尾点的模式永远匹配不上。`domain_keyword` 和 `domain_regex` 模式区分大小写；应写小写，或者加 `(?i)`。

正则表达式是普通 JSON 字符串，括号不需要额外引号（JSON 字符串转义仍然适用）：

```json
{
  "dns": {
    "rules": [
      { "domain_regex": ["^(foo|bar)\\.example$"], "server": "default" },
      { "query_type": [255], "action": "reject" },
      { "query_type": [1, 28], "server": "default" }
    ]
  }
}
```

`subtag` matcher 对象显式选择种类：`{"exact": "keyword: Air"}` 匹配名为 `keyword: Air` 的 tag，而 `{"keyword": "Air"}` 匹配包含 `Air` 的任意 tag。

透明 53 端口和 `dns.bind` 入口的逻辑来源是 socket peer。为已通过 admission 的 TCP/UDP 流做 DNS 解析时，逻辑来源是这条流的客户端地址。内部查询、bootstrap 查询、prefetch 和 Clash API 查询都没有逻辑来源。来源未知时，正向和取反的来源条件都是 false，请求路由继续看下一条规则或回退；`network` 和 `port` 条件同样如此，`invert` 也不会把未知事实变成匹配。只有透明 53 端口的查询有已知的 `port`；`dns.bind` 的查询和 `tun` 入站重定向的查询没有。DNS 查询不带入站和进程信息，因此 `inbound` 和 `process_name` 会使加载失败。response 路由不接受来源条件。

来源条件和应答 IP 条件在内部模型中共用同一个 IP/CIDR 解码器。裸 IPv4 和 IPv6 地址分别表示 `/32` 和 `/128`；CIDR 里的主机位会被清零。无效网络会让校验失败，而不是静默丢掉规则。等价的网络写法使用相同的策略标识，参数顺序不变，重复参数也不会删除。

包括内部查询和 Clash API 查询在内，每个请求看到的都是数据路径最近发布的模式。与 sing-box 一样，模式切换后，已缓存的应答在过期前继续使用。

### 节点服务器域名

节点服务器域名经配置的 `route.default_domain_resolver`、`/etc/hosts` 和系统 nameserver 解析，不走 DNS 路由。含 `subtag` 条件的 request 规则会接管匹配订阅里节点的服务器域名，XHTTP 下载域名也包括在内：

```json
{
  "dns": {
    "servers": [
      { "tag": "alidns", "type": "udp", "server": "223.5.5.5", "server_port": 53 },
      { "tag": "providerdoh", "type": "https", "server": "doh.provider.example",
        "path": "/dns-query", "detour": "direct" }
    ],
    "rules": [
      { "conditions": [
          { "type": "subtag", "tags": [{ "exact": "MyAirport" }] },
          { "type": "qname", "matchers": [{ "suffix": "private.provider.example" }] }
        ],
        "action": { "upstream": "providerdoh" } }
    ],
    "final": "alidns"
  }
}
```

- 代理链本身没有服务器域名；各物理节点的域名保留各自的订阅标签。
- 节点域名只匹配含 `subtag` 条件的规则；普通规则、回退和没匹配上的域名仍走 bootstrap 解析。其他查询不带订阅，对它们来说正向和取反的 `subtag` 条件都是 false。
- 被接管的查询只发往选中的上游，遵守 `strategy` 和 `use_host`，不走缓存和 response 规则，也不回退：查询失败就表示物理节点连接或探测连接失败。
- 接管按域名生效，不是端到端的下载目标解析策略。下载时为选路而预先解析 URL 域名，只是尽力而为；代理下载的 URL 域名仍由代理解析，而承载代理自身的节点服务器解析遵守这条规则。显式使用 bootstrap 解析器的下载绕过这个 hook。
- tag 属于主机名，不属于节点：不同订阅里共用同一主机名的节点，各自的 tag 会合并，所以第一条匹配的规则就为这个主机名选定一个上游。
- 这条规则只能和 `qname` 条件组合，而且所选服务器的每条声明都必须设置 `"detour": "direct"`，否则校验报错：`subtag-dns-condition`、`subtag-dns-action` 或 `subtag-dns-upstream-route`。
- ECH 发现和离线 `delay` 子命令仍使用 bootstrap 解析器；上游自身的域名在没有 `domain_resolver` 时也是如此。
- 域名匹配到 `use_host` 中的[别名](#hosts-快照use_host)时，honk 改为解析别名目标。别名链停在地址条目上，就直接用这些地址；否则把目标域名当作节点域名解析，也就是交给接管该目标的 `subtag` 规则，没有接管就走 bootstrap。直接匹配原始域名的地址条目不会经这个 hook 接管；honk 用的是别名链终点的地址条目。所有被接管的查询，包括本地地址结果和 bootstrap 目标，都遵守 DNS 运行时 admission 与取消机制。目标或 subtag 路径一旦选定，该路径失败就是最终结果。查询执行前 reload 删掉了这个别名时，原域名按没有别名的情况解析。
- 别名匹配所有交给 bootstrap 解析器的域名，不限于节点服务器域名：没有指定显式 bootstrap 解析器的订阅、Geo 数据和外部 UI 下载的 URL 域名，SOCKS5 节点的 UDP 中继域名，以及健康检查、延迟测试、连通性探测和内部解析回退到 bootstrap 时的域名。DNS 上游自身的域名和 ECH 发现不走这个 hook。
- 每个 DNS generation 根据订阅 tag 和有序规则，预先算出节点域名的策略结果，包括没匹配上的结果。用到这些结果时，原生流追踪会以 `not_instrumented` 标成 `partial`：节点域名的规则决策证据还没有采集。

#### `domain_resolver`

与 sing-box 相同，代理出站的 `domain_resolver` 指定由哪个 DNS 服务器解析它的服务器域名，XHTTP 下载域名也包括在内。[`override_dialer`](./subscription.md#override_dialer) 可为 provider 的每个节点设置它。值是服务器 tag，或含 `server` 和可选 `strategy` 的对象；`strategy` 在这次解析中代替 `dns.strategy`。

- 服务器必须在 `dns.servers` 中。`hosts`、`rcode`、`group` 和 `tailscale` 服务器会被拒绝。带 `detour` 的服务器经由该 `detour` 查询。如果 `detour` 的每条路径都要先得到这个结果，校验会失败。如果只有当时选中的节点如此，或该组的成员来自过滤器或 provider，则该次解析失败；部分协议要等到连接超时才失败。没有 `detour` 的服务器在这类解析中始终直连，即使 `route.rules` 会让它走代理。
- 结果不缓存，因此 `disable_cache` 没有作用。`rewrite_ttl` 和 `client_subnet` 会被拒绝。
- 它优先于 `subtag` 规则，但在 `use_host` 别名之后。解析失败则连接失败，不会回退。
- 它按域名生效。服务器域名相同的节点若设置了不同的值，honk 会给出警告并使用第一个。共用该域名但没有 `domain_resolver` 的节点也会使用它。
- honk 忽略订阅正文中的 `domain_resolver`，因为它指向 provider 自己配置中的服务器。请使用 `override_dialer`。离线 `delay` 子命令也忽略该 key。
- 使用 `detour` 或出口组时，服务器域名由前一跳解析，不使用 `domain_resolver`。

### Request 动作

| 动作 | 结果 |
| --- | --- |
| `"server": "<tag>"` | 查询该命名服务器。 |
| `"action": "reject"` | 以 `dns.default_reject_rcode` 应答，不带记录；未设置时为 `REFUSED`。 |
| `"action": "reject", "rcode": "NXDOMAIN"` | 以该响应码应答，不带记录：`NOERROR`、`FORMERR`、`SERVFAIL`、`NXDOMAIN`、`NOTIMP` 或 `REFUSED`。 |
| `"action": "reject", "method": "drop"` | 不应答。TCP 客户端的连接会被关闭。 |
| `"action": "predefined"` | 以 `rcode`（默认 `NOERROR`）应答，不带记录。`answer`、`ns` 和 `extra` 会使加载失败；需要返回地址时请用 `hosts` 服务器。 |
| `"action": "as_is"` | 用 honk 自己发起的 socket，向拦截时得到的原始 DNS 目的地址重新查询，不保留客户端的网络来源 IP 和端口。透明查询保留入口 transport；UDP 应答带 `TC` 时，对同一目的地址改用 TCP 重试。独立查询没有原始目的地址，会直接失败，不会递归拨回 listener。 |
| `dns.final`：`"<tag>"`、`"reject"` 或 `"as_is"` | 没有 request 规则匹配时使用的动作；默认用 `default` 服务器，或显式 `servers[]` 的第一个条目。 |

代表已通过 admission 的流执行、带有来源的查询，没有拦截时得到的 DNS 服务器原始目的地址。如果它的 request 策略选了 `as_is`，解析按 fail-closed 处理，绝不会退回到兼容的默认上游。

原生 `direct` 且 `"must": true` 的绕过与 `as_is` 重新查询不同；见 [DNS 来源/NAT 与投影限制](../design/dns.md#入口路径)。

### Response 动作

| 动作 | 结果 |
| --- | --- |
| `"action": "accept"` | 返回当前应答。 |
| `"action": "reject"` | 把当前应答换成空的成功应答。 |
| `"action": {"upstream": "<tag>"}` | 通过该命名服务器重新查询，然后再次执行 response 路由。 |
| `dns.response.fallback`：`"accept"`、`"reject"` 或 `{"upstream": "<tag>"}` | 没有 response 规则匹配时使用的判定或命名服务器；默认是 `accept`。 |

`NXDOMAIN` 和 `SERVFAIL` 跳过应答规则和回退动作。对可缓存的查询，如果上游交换失败或返回 `SERVFAIL`，而[过期应答](#缓存与固定-ttl)还在且已启用 serve-stale，honk 就改为返回它；本地数据包拒绝不会触发这一行为。

一次 response 遍历最多查三个上游，初始上游也算在内；第四次交换 honk 会拒绝。重新查询形成环路时，honk 同样拒绝。

## 地址族策略

### `strategy`

`dns.strategy` 设置 A 和 AAAA 查询的地址族偏好。

| `strategy` | 内部策略 | 行为 |
| --- | --- | --- |
| 省略、`"both"` 或 `"as_is"` | `both` | 查询两个地址族，IPv4 在前。 |
| `"prefer_ipv4"` | `prefer_ipv4` | 查询两个地址族，先尝试 IPv4。 |
| `"prefer_ipv6"` | `prefer_ipv6` | 查询两个地址族，先尝试 IPv6。 |
| `"ipv4_only"` | `ipv4_only` | 对上游主机名只查询并拨号 IPv4；查询按硬地址族过滤。 |
| `"ipv6_only"` | `ipv6_only` | 对上游主机名只查询并拨号 IPv6；查询按硬地址族过滤。 |

默认 `both`。内部模型也接受 `preferipv4`、`preferipv6`、`ipv4only` 和 `ipv6only` 作为别名拼写。

```json
{ "dns": { "strategy": "prefer_ipv4" } }
```

### 对客户端查询的影响

`prefer_ipv4` 和 `prefer_ipv6` 只决定 honk 自身查询和拨号的地址顺序，与 sing-box 一致。客户端的 A 或 AAAA 查询总是得到上游的应答。

`ipv4_only` 和 `ipv6_only` 对另一地址族的查询返回不带记录的应答，并隐藏 HTTPS 和 SVCB 应答中该地址族的地址提示（`ipv6hint` 或 `ipv4hint`）：提示变成清零的私有参数，客户端会忽略它。

### bootstrap 拨号顺序

同一策略也控制上游主机名的 bootstrap 查询与拨号顺序。域名上游的 bootstrap 解析结果按 DNS generation 缓存（TTL 钳制在 30–300 秒，带 stale 回退，并在网络变化或全量 DNS 缓存清空时标记待刷新；见[上游 bootstrap 解析与缓存](../design/dns.md#上游-bootstrap-解析与缓存)）。`both` 和 `prefer_ipv4` 先拨 IPv4，`prefer_ipv6` 先拨 IPv6；在各自地址族内，honk 会把最近一次成功的地址提前，但不会覆盖偏好地址族。TCP、DoT、DoH、DoQ、DoH3 以及经代理承载的 DNS，在拨号失败后会继续试后面的地址。直连 UDP 把那唯一一次重试优先给另一个地址族，再考虑同族的其他地址，并复用连接成功的 socket。`ipv4_only` 和 `ipv6_only` 对上游主机名只查询并拨号对应地址族。

## 缓存与固定 TTL

### `cache.enabled`

启用正、负缓存的读取和写入。默认 `true`；设为 `false` 时，回复保留上游 TTL。

```json
{ "dns": { "cache": { "enabled": false } } }
```

### `cache.ttl`

设置除 NODATA 和失败响应码（如 NXDOMAIN、SERVFAIL、REFUSED）外所有应答的缓存生命周期和回复里的 RR TTL；这几类应答按[负应答](#负应答)处理。默认 `0`，即使用上游应答里的最小 TTL。该值是 JSON 秒数。

```json
{ "dns": { "cache": { "ttl": 600 } } }
```

### `cache.stale_reply_ttl`

启用 serve-stale，并设置过期应答的 TTL。非零值替换每个非 OPT RR 的 TTL。默认 `0`：不返回过期应答，客户端会看到上游的失败。

```json
{ "dns": { "cache": { "stale_reply_ttl": 30 } } }
```

### `cache.max_size`

设置缓存条目数上限和每个分片的应答字节预算。默认 `10000`。条目上限最多分摊到 16 个分片，每个分片的预算按 `max(条目容量 × 1 KiB, 65,535 字节)` 计算；honk 按 LRU 淘汰，直到两个上限都满足。单条超过 65,535 字节的应答不缓存。大于 100,000 的值会被钳到 100,000，`0` 会被钳成一个条目；两种情况都产生 warning。

```json
{ "dns": { "cache": { "max_size": 20000 } } }
```

### `fixed_domain_ttl`

按域名覆盖正应答和 NODATA 的 TTL，先于 `cache.ttl` 应用。默认空。写 `0` 时，所有响应码的应答都不缓存，NXDOMAIN 和 SERVFAIL 也一样。key 只匹配一个精确名称，用不带末尾点的小写形式，不覆盖子域。

例如，`www.example.com` 需要单独的条目：

```json
{
  "dns": {
    "fixed_domain_ttl": {
      "example.com": 120,
      "www.example.com": 120,
      "ddns.example.org": 10,
      "nocache.test": 0
    }
  }
}
```

每个固定 TTL 是无符号 32 位 JSON 秒数，包括 `0` 和 `4294967295`。

### 缓存条目与过期

Request 路由在缓存查询之前执行。查询除事务 ID 外完全相同，走同一类入口，又选中相同的 DNS 策略和相同的上游或 `as_is` 目的地址时，客户端才共享缓存条目；原始客户端来源不参与缓存 key。

honk 在路由、缓存和返回应答之前，会丢弃 additional 段里关于其他名称的记录。保留的只有 OPT，以及属主是被查询名称或其下级名称的 A、AAAA 记录。因此上游无法把无关域名的地址放进缓存或客户端收到的应答。

没有 `cache.ttl` 或 `fixed_domain_ttl` 覆盖时，`NOERROR` 正应答取 answer、authority 和 additional 段里所有非 OPT 记录的最小 TTL。缓存这份应答时，honk 把每个非 OPT 记录的 TTL 改写成这个最小值。只要有一条记录的 TTL 为零，honk 就不缓存该应答，并移除精确缓存槽，避免旧地址或更早的负应答再次返回。非零的配置 TTL 或固定 TTL 仍能覆盖零值。

honk 只在缓存应答时改写回复 TTL；不可缓存的查询，或者 `"cache": {"enabled": false}` 时，保留上游 TTL。失败响应码从不按 `cache.ttl` 处理，见[负应答](#负应答)。

即使响应策略 `reject` 把回复换成合成的 NOERROR，缓存生命周期仍按原始上游应答的分类、响应码和 TTL 决定。所以被拒绝的 REFUSED 不会缓存；没有配置 TTL 或固定 TTL 覆盖时，被拒绝的 NOERROR 正应答用原始 TTL。

缓存命中时，每条记录的 TTL 都是该条目的剩余寿命。`disable_expire` 使条目超过寿命后仍保留时，返回原始 TTL。移除操作只发生在内存里，已保存的持久化行不会被删。

### 负应答

NXDOMAIN 的缓存时间是 `min(SOA TTL, SOA MINIMUM, 300)` 秒。缺少 SOA，或者 SOA 生命周期为零时，honk 不缓存，并移除精确缓存 key 下已有的正、负缓存，避免旧地址又作为过期应答返回。前台结果替换当时已有的写入结果；后台刷新只移除它开始时读到的那一版。`"fixed_domain_ttl": {"<domain>": 0}` 禁止缓存，但已有的条目不删。SERVFAIL 和其他失败响应码（如 REFUSED）从不缓存，也不影响已有条目。

这里的 NODATA 指没有 answer 记录的 NOERROR 应答，即 `ANCOUNT=0`。answer 非空时，honk 仍把它归为正应答，只含 CNAME/DNAME 的也算。NODATA 的完整报文留在正缓存槽里，生命周期是 `min(SOA TTL, SOA MINIMUM, 300)` 秒。非零的 `fixed_domain_ttl` 优先于 SOA 和上限，即使缺 SOA 也生效。没有这个覆盖值时，缺 SOA 或生命周期为零的 NODATA 和 NXDOMAIN 一样处理：移除精确缓存槽，新应答不保留。

缓存的 NODATA 仍能作为过期应答返回；过期应答改写的是 SOA 记录 TTL，不是 SOA MINIMUM。对上游 NODATA 套用响应策略 `reject`，会生成空的 NOERROR 报文；它的缓存生命周期按同样的 TTL 规则算，SOA 取被拒绝的应答，不取合成报文。后续请求在这个生命周期内复用合成应答。

### serve-stale 与刷新

设置了 `cache.stale_reply_ttl` 或 `optimistic` 时，过期应答（包括缓存的 `NODATA`）到期后 1 小时内可用于 serve-stale，除非已经被淘汰。`cache.stale_reply_ttl` 只设置回复 TTL，不管这个窗口。缓存命中时，剩余时间不超过 `max(原 TTL / 10, 1)` 秒就启动一次后台刷新。

### 路由投影

不保留缓存不等于关闭 DNS 路由投影。已接受但不可缓存的正应答，`fixed_domain_ttl` 为 `0` 的结果也算，用 wire 里非 OPT 记录的最小正 TTL 作为投影寿命；这些 TTL 全为零时回落到 60 秒。这条规则不改写应答，也不会让应答变得可缓存；缓存命中的剩余寿命和 served-stale 寿命都不变。

## 解析规则

`dns` 对象是普通 JSON：字符串用双引号，数字是 JSON 数字，`cache.enabled` 是 JSON 布尔值（`true`/`false`；旧拼写 `yes`/`on`/`1` 在这里不是布尔值）。`use_host` 另外接受 [`use_host`](#hosts-快照use_host) 中列出的字符串拼写。服务器条目拒绝未知字段。Request 规则必须带 `server` 或 `action`；两者都没有的规则会让加载失败。

`hosts_file` 已移除，改用 `use_host` 路径。

## 从旧 `.dae` 格式迁移

旧 `.dae` DSL 解析器已移除，旧 `.dae` 文件没有自动转换。把 DNS 部分改写为上文的 JSON `dns` 对象：`upstream` 条目变成 `dns.servers[]`（`name: 'udp://host:port' -> tag` 变成 `{"tag": "name", "type": "udp", "server": "host", "server_port": port, "detour": "tag"}`），request 规则变成 `dns.rules[]` 并以 `dns.final` 为回退，response 规则变成 `dns.response.rules[]` 并以 `dns.response.fallback` 为回退。扁平的旧版 `routing.rules`/`fallback` 兼容字段同样不从 JSON 读取；用 `dns.rules[]` 和 `dns.final` 表达。

整体 JSON 布局见[旧格式移除说明](./dialect.md)和[配置指南](../configuration.md)。

## 相关文档

- [DNS 设计](../design/dns.md)
- [实验性配置参考（`store_dns`）](./experimental.md)
- [全局配置参考](./global.md)

# 路由參考

JSON 設定頂層的 `route` 物件定義有序流量規則（`route.rules[]`）和回退出口（`route.final`）。每條規則帶 matcher 欄位、`outbound` 目標，以及可選的 `"must": true`。

規則或其 `not` 物件裡出現 honk 不支援的 key 時，載入會失敗；`honk-box check` 會以 `route.rules[2].geosite` 的形式列出它。以 `_` 開頭的 key 是註解。

`geoip` 和 `geosite` 不是規則欄位。請改用[規則集](#規則集)，私有位址可用 `ip_is_private`。

## 完整範例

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

這裡 `proxy`、`hk` 和 `resilient` 都是群組 tag（見[群組參考](./groups.md)）。範圍過寬的私網規則帶 `"must": true` 也繞過 LAN 私網 DNS；需保留接管時明確加上取反的 53 埠條件。

## 規則欄位

| JSON 欄位 | 引數 | 內部 `RoutingCondition` 欄位 |
| --- | --- | --- |
| [`domain_suffix`](#domain)、`domain_keyword`、`domain`、`domain_regex` | 按字尾、子串、整名 glob 或正規表示式匹配流量網域。 | `domain_suffix`, `domain_keyword`, `domain`, `domain_regex` |
| [`ip_cidr`](#ip_cidr) | 按 IP 位址或 CIDR 匹配目的位址。 | `ip` |
| `ip_is_private`、`source_ip_is_private` | 為 `true` 時匹配私有的目的位址或源位址。 | `ip`, `source_ip` |
| [`rule_set`](#規則集) | 匹配所列任一 `route.rule_set` tag。 | `rule_set` |
| `source_ip_cidr` | 匹配源 IP 位址或 CIDR，解析方式同 [`ip_cidr`](#ip_cidr)。 | `source_ip` |
| `port` | 匹配目的埠，或 `0` 到 `65535` 的閉區間 `\"start-end\"`，且 `start <= end`。範例設定中取值為字串。 | `port` |
| `source_port` | 匹配源埠，或 `0` 到 `65535` 的閉區間 `\"start-end\"`，且 `start <= end`。 | `source_port` |
| `network` | 匹配 `\"tcp\"` 或 `\"udp\"`。 | `protocol` |
| `protocol` | 匹配[嗅探](#嗅探)到的協定：TCP 為 `tls`、`http`、`ssh`、`rdp` 或 `bittorrent`；UDP 為 `quic`、`dns`、`stun`、`dtls`、`ntp` 或 `bittorrent`。 | `protocol` |
| [`process_name`](#process_name) | 把子串模式按 15 位元組正規化後，匹配 `argv[0]` 裡執行檔的 basename。 | `process_name` |
| `mac` | 匹配源 MAC 位址，寫作 `aa:bb:cc:dd:ee:ff`、`aa-bb-cc-dd-ee-ff`、`aabb.ccdd.eeff` 或 `aabbccddeeff`，不區分大小寫。 | `mac` |
| `ip_version` | 匹配 `4` 或 `6`。 | `ip_version` |
| `dscp` | 匹配 DSCP 值（範例設定中為字串形式）；封包的取值為 `0` 到 `63`。 | `dscp` |
| [`clash_mode`](#clash_mode) | 按名稱匹配目前的 Clash 模式。 | `clash_mode` |
| `inbound`、`inbound_type`、`auth_user` | 匹配入站的 tag、類型，或入站驗證出的使用者。eBPF 路徑不提供這些值。 | `inbound`, `inbound_type`, `auth_user` |
| `preferred_by` | 匹配所寫端點承載的位址：`wireguard` 端點的 `allowed_ips`，或 `tailscale` 端點的 tailnet 網段 `100.64.0.0/10` 和 `fd7a:115c:a1e0::/48`。它不匹配名稱。開啟 `accept_routes` 的 tailscale 端點和其他出站會被拒絕。在 [DNS 規則](./dns.md#條件)中，它改為列出 DNS 伺服器。 | `ip` |
| `domain_is_ech` | 為 `true` 時，匹配[嗅探](#嗅探)到的 ClientHello 帶有 ECH 的 TLS 或 QUIC 流量。 | `domain_is_ech` |
| `wifi_ssid` | 比對目前連線的 Wi-Fi 名稱，須完全一致且區分大小寫。見[網路規則](#網路規則)。 | `network_state` |
| `default_interface_address` | 列出的每個 CIDR 都與預設介面的某個網段重疊時比對成功。見[網路規則](#網路規則)。 | `network_state` |
| `process_path`、`process_path_regex`、`package_name`、`package_name_regex`、`user`、`user_id`、`android_user`、`interface_name`、`client` | 可以寫，但 honk 目前不提供這些值：這類條件從不匹配，取反後總是匹配。依程序匹配請用 [`process_name`](#process_name)。 | 同名 |

每個正向欄位在內部模型的 `RoutingCondition.not` 下都有對應列表，取反條件進入該列表；本文寫作 `not` 物件。同一欄位中的多個值互為備選；一條規則裡不同欄位都必須匹配。

### domain

網域欄位匹配流量網域：`domain_suffix` 表示字尾，`domain_keyword` 表示子串，`domain` 表示支援 `*` 和 `?` 的整名 glob，`domain_regex` 表示 Rust 正規表示式。

一條規則裡的各網域欄位共享一個條件，因此同時寫 `"domain_keyword": ["netflix"]` 和 `"domain_suffix": ["imgur.com"]` 的規則命中任一即可。

來自 `tun`、`tproxy`、`redirect` 入站或 Windows TUN 介面卡的流量只帶 IP 位址，也沒有 fake-IP。規則需要名稱或協定時，honk 會[嗅探](#tuntproxy-和-redirect-入站)這些流量。嗅探不到名稱時，網域條件（包括規則集裡的）不命中，取反的網域條件命中。這類流量請使用 `ip_cidr`、位址規則集、`port` 或 `process_name` 規則。

`domain`、`domain_suffix` 和 `domain_keyword` 不區分大小寫。`domain` 匹配整個名稱：`*` 匹配任意字元序列，`?` 匹配一個字元，其他字元都按字面處理。`domain_suffix` 按標籤邊界匹配，因此 `"example.com"` 匹配 `example.com` 和 `www.example.com`，不匹配 `notexample.com`；開頭有沒有點都一樣。

`domain_regex` 使用 [Rust regex 語法](https://docs.rs/regex/latest/regex/#syntax)，不是 glob 語法。匹配前網域會轉為小寫，因此模式請用小寫書寫。無效模式會使 honk 建構路由器時失敗。空字尾值不匹配任何網域。

取反按欄位經內部模型的 `not` 列表表達，本文寫作裝有相同欄位名的 `not` 物件。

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

上面的 glob 匹配子網域，但不匹配 `example.com` 本身；正規表示式和字尾同時匹配兩者。三者都不匹配 `notexample.com`。

### `ip_cidr`

`ip_cidr` 按 IPv4/IPv6 位址或 CIDR 匹配目的位址，不接受主機名稱。單個位址轉換為 `/32` 或 `/128`；CIDR 的主機位會被清零。`source_ip_cidr` 以同樣方式讀取源位址。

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

`process_name` 把子串模式按 15 位元組正規化，再匹配 `argv[0]` 裡執行檔的 basename。在 Windows 上，寫不寫 `.exe` 都能匹配。

執行時沒有 BTF 偏移，或沒有 verifier 允許的核心 argv 存取方式時，cgroup hook 同步改用呼叫執行緒的 `comm`。只匹配 honk 所在主機上的行程，不匹配 LAN 用戶端上的應用。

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

在 Windows 上，只有規則或規則所用的規則集包含 `process_name` 時，honk 才會查詢新連線所屬的行程。要為每個連線都查詢（例如在 Clash 面板中顯示行程名），請將 `route.find_process` 設為 `true`。

### clash_mode

目前的 Clash 模式等於所列任一名稱時，`clash_mode` 匹配，與 sing-box 的 `clash_mode` 規則項一致。名稱為 `Rule`、`Global`、`Direct` 或 [`experimental.clash_api.mode_list`](./experimental.md#clash_apimode_list) 中的項目，按 ASCII 不區分大小寫比較。設定了 `mode_list` 時，其他名稱驗證失敗，報 `unknown-clash-mode`；否則該名稱成為自訂模式。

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

eBPF 資料路徑和使用者空間判斷的是同一個模式：透過 Clash API 切換模式後，新連線立即生效，無需重新發布規則；已建立的連線保持原有決策。內建的 `Global` 和 `Direct` 覆寫仍在規則判斷之後生效，但有一個例外：`clash_mode` 列出 `Direct`、未取反且出站為群組的規則，例如 `"clash_mode": ["Direct"], "outbound": "proxy"`，會保留它的群組。這類規則在它列出的每個模式下都等同於設定了 [`"must": true`](#must)，因此命中的 53 連接埠流量會繞過 honk 的 DNS，命中的連線也不再嗅探。要讓 DNS 留在 honk，請加上取反的 53 連接埠條件。出站為 `direct` 或 `block` 的規則不受影響；自訂模式沒有覆寫。

### 網路規則

`wifi_ssid` 和 `default_interface_address` 比對的是主機所在的網路，而不是流量本身：主機連著該 Wi-Fi 時，`{ "wifi_ssid": "Home", "outbound": "direct" }` 對所有流量生效。

- 網路變更後最多 2 秒生效。已經建立的流量維持原本的出站。
- 沒有 Wi-Fi 或沒有預設介面時，條件不匹配，取反後匹配。
- `wifi_ssid` 支援 Linux、Windows 和已 root 的 Android。Windows 11 24H2 及以後的版本只在允許位置存取時提供名稱；被拒絕時，honk 視為沒有 Wi-Fi。名稱不是 UTF-8 時，先替換無效位元組再比對。
- honk 自己的 TUN 不會被當作預設介面。
- 使用 `ebpf` 入站時，核心無法判斷這類規則，到達該規則的流量會交給使用者空間，因此請把大流量的 `direct` 規則放在它前面。核心決定[埠 53 的所有權](#埠-53-所有權)時會跳過這類規則。
- DNS 規則不接受這兩個欄位。

## 規則結構

一條規則是 `route.rules[]` 中的一個物件：matcher 欄位、`outbound` 目標，以及可選的 `"must": true`（`direct` 還可帶策略路由 `mark`，見[策略路由 mark](#策略路由-mark)）。`route.final` 是沒有規則做出最終決定時使用的回退出口；省略時解析為 `outbounds` 中第一個群組、`direct`、`block` 或 `bridge` 項目（普通節點項目跳過），沒有這樣的項目時為 `direct`；只有解析結果不是 `direct` 時才給出 `implicit-route-final` warning，明確寫 `route.final` 可消除該 warning。

- 規則按陣列順序求值；JSON 載入器按該順序分配內部模型的 `priority` 值 `0, 1, ...`。honk 不會自行插入本地介面路由規則。
- 同一欄位內列出的值互為備選。一條規則裡每個非空欄位都必須匹配。
- 取反按欄位經內部模型的 `not` 列表表達：規則僅在正向欄位匹配且所有取反欄位都未命中時匹配。
- 流量缺少網域、行程名、MAC 或 DSCP 中繼資料時，對應欄位算作未命中，取反形式反而會命中：尚未嗅探出網域的流量滿足取反的網域 條件，沒有行程名的流量滿足取反的 `process_name`。
- 未知的 matcher 欄位和不支援的條件均使設定驗證失敗，並產生帶位置的診斷；合取中不支援的條件不會被單獨丟棄。（本文開頭所列未核實欄位的確切 JSON 拼寫仍待對照 schema 確認。）
- 沒有 matcher 欄位的規則永不匹配；保底請用 `route.final`。
- `ip_cidr` 或 `source_ip_cidr` 中的無效位址、無效的 MAC 或 DSCP 值，以及不支援的 `network` 或 `ip_version` 值，都會使設定被拒絕。規則或邏輯子規則沒有任何條件卻設定了 `invert` 時，同樣會被拒絕。
- `source` 格式的規則集中，如果規則含有 honk 不支援的欄位，整個規則集會被拒絕。honk 不在規則集內判斷 Wi-Fi 或網路狀態，所以帶有 `wifi_ssid`、`wifi_bssid`、`network_type`、`network_is_expensive` 或 `network_is_constrained` 的規則從不命中，其取反形式一律命中。
- 格式錯誤的埠以 `Invalid port` 失敗。核心路由策略編譯器會拒絕 `\"443-80\"` 這樣的反向區間。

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

## 出站目標與 must

| 目標 | 含義 |
| --- | --- |
| `direct` | 內建直連出站 |
| `block` | 內建阻斷出站。`mixed` 或 `http` inbound 的 HTTP 用戶端會收到 `403 Forbidden`；如果 honk 為了嗅探已先接受其 `CONNECT`，則直接關閉連線 |
| 代理群組名 | 依該出站群組及其策略解析 |
| `bridge` 出站的 tag | 直連；設定了 `interface` 時從該網路介面卡送出。在 Windows x64 上[直接轉送](nodes.md#windows-上的封包轉送) TUN 流量的封包 |

`Config::validate` 拒絕裸節點名作出站目標。先把節點加入群組，例如用 `"outbounds": ["node"]` 建一個群組，再引用群組名。群組與節點也不允許同名。每份設定最多可定義 250 個頂層使用者群組；更高的路由序號由 ABI 保留。

`outbounds[]` 中的 `direct` 或 `block` 項目可以使用自己的 tag，例如 `{ "type": "block", "tag": "REJECT" }`。規則、`route.final`、DNS 伺服器的 `detour` 以及群組的 `outbounds`、`default` 和 `final` 可用該 tag 引用對應的內建出站。

使用者態路由器（Windows、`tun` 與伺服端入站）還接受節點名或 endpoint 名。引用未定義的出站時，honk 記錄一則警告並阻斷其流量。當出站未定義，或其群組沒有可用成員且未設定 `final` 時，送往已知 DNS 伺服器的連接埠 53 流量仍走直連，以便解析代理自身的主機名稱：`dns.servers` 中的一般 UDP/TCP 伺服器、bootstrap 解析器、私有位址、honk 在其 Windows 網路介面卡上設定的 DNS 伺服器（`--tun-dns`），以及系統 `resolv.conf` 中的 nameserver。送往其他位址的連接埠 53 流量會被阻斷。如果系統使用其他公共 DNS 伺服器，請將它寫入 `dns.servers`。規則無法編譯（例如規則集檔案缺失）時啟動失敗；重新載入遇到這種規則會被拒絕，目前設定保持不變。

閘道的伺服端入站只在有規則需要目標位址時，才在路由前解析請求的網域。解析失敗時，代理出站仍會收到該網域；但如果命中的規則及其之前有 IP 規則或規則集沒能檢查，honk 會拒絕直連。確實要直連的網域，請在 IP 規則之前加一條網域規則。

### must

規則設定 `"must": true` 時，命中的結果會立即結束規則搜尋，並跳過嗅探與後續的網域重路由，語義同 `no_sniff`。選中的 direct、block 或 group 動作照常執行，`must` 並不等於整體繞過 honk。Clash 的 `Global` 和 `Direct` 模式都無法覆蓋 must 結果或 `block`。`"must": true` 也不是歷史上那個先設定 must、再繼續掃描的內部 `MustRules` opcode。

### 埠 53 所有權

`mac` 規則命中且 `"outbound": "direct", "must": true` 時，可以讓該用戶端繞過透明 DNS；普通 `direct` 不行。LAN/WAN 的 TCP/UDP 目的埠 `53` 在完成既有入口與控制面排除後，會執行一次正常的有序流量策略，不單獨掃描 must 規則。LAN 埠 `53` 跳過本地 socket 探測，即使 dnsmasq 或 `dns.bind` 已監聽該目的位址也不例外。

| 流量策略結果 | DNS 所有權 |
| --- | --- |
| `direct` 且 `"must": true` | 跳過 DNS 控制器。LAN 流量及無 mark 的 WAN 流量使用 Linux 原生交付；非零 mark 的 WAN 結果由帶 mark 的直連 socket 重新執行策略路由查詢。 |
| `block` 且 `"must": true` | 丟棄封包。 |
| 群組且 `"must": true` | 透過該群組的原始傳輸（TCP relay 或 UDP `PacketTransport`）轉發。這條路徑跳過 `DnsController`、快取、hosts、請求/回應策略和路由投影。 |
| 任何不帶 `"must": true` 的結果，包括普通 `block` | 有效 DNS 查詢進入 `DnsController`。Clash 模式直連 offload 不會剝奪接管權限。 |

畸形的非 must UDP53 負載走通用 UDP 回退，不進入 `DnsController`。表中的控制器行只描述合法 DNS，並不表示埠 53 上的所有負載都是 DNS。路由後設資料的 admission 遵循[控制面的 TCP/UDP 區分](../design/control-plane.md#透明代理入口)。

LAN 本地 socket 優先接收封包這條規則，只適用於非 53 目的埠，並按傳輸分別判斷。通配繫結還要求完整 FIB 查詢結果為 `NOT_FWDED`，非 DNS 的 TCP 純 SYN 仍然跳過探測。繫結 `:53` 的 socket 不能先於上述策略結果。透明 LAN 與原生/loopback 交付的區別，見[DNS 所有權狀態機](../design/dns.md#dns-所有權狀態機)。

admission 與策略規模限制見 [LAN 單源新流預算](../design/datapath.md#單源新流限制)和[編譯策略容量](../design/routing.md#受限原生後端)。

## 嗅探

在 eBPF 路徑上，honk 只嗅探資料路徑交給控制面的流量；TC hook 留在 Linux 原生路徑上的流量不經過嗅探。`tun`、`tproxy` 和 `redirect` 入站也會嗅探，[區別見下文](#tuntproxy-和-redirect-入站)；[`mixed`、`socks` 和 `http` 入站](#mixedsocks-和-http-入站)在有嗅探規則時嗅探。其他入站不嗅探。

- TCP：最多讀取 16 KiB，識別 TLS、HTTP、SSH、RDP 和 BitTorrent，並提取 TLS SNI 或 HTTP `Host`；其中的 IP 位址不算名稱。讀到的位元組在中繼開始前寫入選中的出站，所以嗅探不消費應用資料。
- UDP：解密 QUIC v1/v2 的 Initial packet，提取 TLS ClientHello 的 SNI；還能識別 DNS、STUN、DTLS、NTP 和 BitTorrent。等待 ClientHello 其餘部分時暫存的封包一定會轉送。

以下情況跳過嗅探：

- `dial_mode` 為 `ip`。
- 資料路徑的 handoff 已是最終的 `direct` 或 `block`。
- 命中的規則設定了 `"must": true`。
- 規則中有 [`sniff` 動作](#嗅探規則)，而流量沒有到達其中任何一條。
- 僅 TCP：目的埠是由伺服器先送資料的郵件埠：25、110、143、465、587、993 或 995。
- 僅 TCP：同一用戶端到同一目的位址和出站的流量，連續三次無法識別協定後，十分鐘內不再嗅探。沒有名稱的 TLS 或 HTTP 不計入。

嗅探到的名稱如何使用取決於 `dial_mode`，見[撥號模式](./global.md#撥號模式)；`domain` 模式下名稱要先通過 DNS reality check。`sniffing_timeout` 是相容欄位，控制面不讀取它。上限與逾時見[嗅探與流初始化](../design/control-plane.md#嗅探與流初始化)。

### TUN、TProxy 和 redirect 入站

這些入站在 Linux 和 Windows 上識別的協定相同，但與 eBPF 路徑有以下區別：

- 沒有 `sniff` 規則時，只有可能決定該流量的規則檢查網域、`protocol` 或 `domain_is_ech`，honk 才會嗅探。此時，不先傳送資料的用戶端最多等待 300 ms。
- `dial_mode` 不適用。嗅探到的名稱只用於選擇規則：honk 不用 DNS 核對它，仍然連線到原來的 IP 位址。因此，用戶端可以傳送虛假名稱來選擇規則。
- `tproxy` 入站只檢查第一個 UDP 封包，因此 QUIC ClientHello 跨多個封包時得不到名稱。

### Mixed、SOCKS 和 HTTP 入站

`mixed`、`socks` 或 `http` 入站的用戶端在代理請求中給出目標。目標為網域時，規則直接匹配該網域，honk 不嗅探。目標為 IP 位址時（例如自行解析網域的 `socks5://` 用戶端），只有連線到達[嗅探規則](#嗅探規則)，honk 才會嗅探。把 `{ "action": "sniff" }` 放在第一條，即可涵蓋所有這類連線，但 honk 從不嗅探的[郵件連接埠](#嗅探) TCP 連線除外。

- TCP 包括 SOCKS4、SOCKS5、HTTP `CONNECT` 和一般 HTTP 代理請求。SOCKS5 UDP 包括 QUIC（ClientHello 跨多個封包時也可以）和其他 UDP 協定。
- 用戶端在代理接受請求後才傳送第一批資料，因此對要嗅探的 SOCKS 或 `CONNECT` 請求，honk 會在路由之前先回覆成功。之後如果規則封鎖該連線或撥號失敗，用戶端看到的是連線被關閉，而不是 SOCKS 或 HTTP 錯誤。不嗅探的請求仍會收到錯誤。
- 不先傳送資料的用戶端最多等待規則的 `timeout`。連續三次無法識別後暫停嗅探十分鐘的機制在這裡不適用，因為同一台機器上的所有程式共用一個用戶端位址。
- 與 TUN 相同，嗅探到的名稱只用於選擇規則，honk 仍然連線到原來的 IP 位址。
- 目標為網域的請求不嗅探，因此 `protocol` 和 `domain_is_ech` 規則不匹配它們；sing-box 會嗅探。

### 嗅探規則

帶 `"action": "sniff"` 的規則不選擇出站。流量到達這條規則時才嗅探，然後從下一條規則繼續匹配。沒有這類規則時，honk 在路由前嗅探所有符合條件的流量。sing-box 在這種情況下不嗅探；honk 會嗅探，這樣沒有嗅探規則的閘道設定中，網域規則仍然有效。如需關閉嗅探，把 `dial_mode` 設為 `ip`。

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

上例中，私有位址直接路由，不嗅探，也不做 DNS reality check；只嗅探其餘 TCP 流量。

| 欄位 | 含義 |
| --- | --- |
| 匹配欄位 | 與其他規則相同。不寫表示所有流量。 |
| `sniffer` | 要識別的協定，名稱同 `protocol` 欄位。不寫表示全部。 |
| `timeout` | 等待首筆資料的時間，`1ms` 到 `10s`，預設 `300ms`。UDP 最多等待 `1s`。 |

- 嗅探規則之前的規則看不到嗅探結果，因此那裡的網域規則只能匹配核心已從 DNS 得知的名稱。
- 嗅探規則之前有網域規則時，honk 不向核心發布嗅探到的名稱，每條新流量都會重新嗅探。
- 流量在命中前經過多條嗅探規則時，honk 只嗅探一次，識別這些規則要求的所有協定，並依最長的 `timeout` 等待。
- 對 `ebpf` 入站，名稱的用途仍由 `dial_mode` 決定。`dial_mode: ip` 關閉嗅探；若同時存在嗅探規則，會發出 warning。
- 嗅探規則作用於 `ebpf`、`tun`、`tproxy`、`redirect`、`mixed`、`socks` 和 `http` 入站的流量。在 Linux 上，設定中沒有這些入站時，honk 會發出 warning。
- honk 沒有實作 sing-box 的逐規則目標覆寫。嗅探規則帶 `override_destination` 或 `sniff_override_destination` 時載入失敗，請使用 `dial_mode`。

## 解析規則

帶 `"action": "resolve"` 的規則不選擇出站。目標為網域的連線到達這條規則時，honk 解析該網域，後面的規則依解析到的位址匹配。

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

上例中，`example.com` 以外的網域由 DNS 伺服器 `local` 解析。若有位址屬於 `10.0.0.0/8`，連線走直連；否則代理收到的是網域，而不是位址。

| 欄位 | 含義 |
| --- | --- |
| 匹配欄位 | 與其他規則相同。不寫表示所有連線。 |
| `server` | 用於解析的 DNS 伺服器 tag，此時略過 DNS 規則和 DNS 快取。不寫則依 DNS 規則解析。 |
| `route_only` | `true` 表示位址只用於選擇規則，預設 `false`。`match_only` 是它的舊名稱。 |

- 沒有 `route_only` 時，出站連線到解析到的位址，而不是網域。代理收到第一個位址，因此無法自行解析該網域。
- 任意一個解析到的位址符合時，IP 條件（`ip_cidr`、`ip_is_private`、`ip_version` 和規則集）即匹配。
- 連線經過多條解析規則時，後面的規則看到最近一次的結果。honk 連線的是最近一條不帶 `route_only` 的規則的結果。
- 解析失敗時，連線終止。
- 目標為 IP 位址時，該規則不起作用，與 sing-box 相同。`ebpf`、`tun`、`tproxy` 和 `redirect` 入站的全部流量都屬於這種情況，即使 honk 嗅探到了名稱。它作用於用戶端會傳送網域的入站，例如 `mixed`、`socks`、`http` 和各種代理伺服端。
- `strategy`、`disable_cache`、`rewrite_ttl`、`client_subnet` 等其他選項會使載入失敗。位址族由 [`dns.strategy`](./dns.md#strategy) 決定。

## 策略路由 mark

`direct` 規則可帶策略路由 mark（內部模型欄位 `mark`；其確切 JSON 拼寫尚未核實，本文寫作 `"mark": 512`，即 `0x200` 的十進位形式）。範圍為 `0..=0x3fffffff`；`0xc0000000` 位屬於資料路徑，不供使用者策略使用。超範圍或格式錯誤的 mark 拒絕設定；與全域 mark 設定不同，格式錯誤的直連 mark 不會靜默變為零。mark 只支援 `direct`，不支援代理目標和群組目標。

`mark` 可與同一規則上的 `"must": true` 組合，`route.final` 在內部模型中接受相同的帶 mark 直連形式。回退只在全部普通規則之後生效。

在 IPv4/IPv6 的 TCP 和 UDP 上，非零直連 mark 替換全域 socket mark 的策略有效位，**不與 `so_mark_from_dae` 或 `0x100` 按位元 OR**。原生直連、NFQUEUE 批准的直連以及使用者態直連 socket，會在低 30 位策略值之外額外保留 `CLASSIFIED_MARK`，這個位是 `0x40000000`。例如設定 `0x200` 時可觀測到 `0x40000200`，Linux 策略路由規則必須用遮罩排除保留位。mark 為 `0` 表示未指定：使用者態發起的直連 socket 使用全域 mark，原生直連不新增使用者 mark。代理 carrier、bootstrap 和 DNS 控制器上游使用全域值，不繼承被攔截流量規則的 mark。

例如，全域 socket mark 設為 `0x200`（512；見[全域參考](./global.md)）時，選擇兩個由使用者設定的 WAN 路由表：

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

請為表 `100`、`200` 分別設定對應位址族的直連路由和預設路由，並處理各 WAN 的源位址、NAT 與防火牆權限；honk 不管理這些路由表。LAN 原生直連在 Linux 轉發路由查詢前設定 mark。主機/WAN 出站命中非零直連 mark 時，會經過使用者態直連轉發，由新 socket 觸發帶 mark 的路由查詢，不會保留用戶端的原始源 socket；這條路徑也適用於 must，包括原始埠 53 的流量。must 仍跳過 DNS 控制器。未指定 mark 的原生 `direct` 且 `"must": true` 保持既有的源位址保留路徑。修改全域 mark 需要重啟，流量規則可以 reload。編譯策略最多允許 256 個不同的非零帶 mark `direct` 值（帶 `"must": true`），包括帶 mark 的 must 回退。WAN 原始 UDP/53 封包攜帶一個 mark 表索引，該索引隨它的路由 generation 固定，不會借用其他封包 tuple handoff 的 mark。

## 規則集

`route.rule_set[]` 按 sing-box 格式宣告列表，規則透過 tag 引用。geosite 和 GeoIP 列表請用規則集；honk 的規則不讀取 `geoip.dat` 或 `geosite.dat`。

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

`"type": "remote"` 的規則集從 `url` 下載。沒有快取檔案時的首次下載和手動重新整理一律直連。定期更新時，`download_detour` 指定承載請求的節點或群組。沒有設定時，honk 使用規則集 `http_client` 所指 `http_clients[]` 條目的 `detour`；`http_client` 為空時，使用 `route.default_http_client` 所指的條目。如果不能直連該 URL，請用 `initial_path` 指定本機副本。`http_client` 指向未宣告的 tag 會使驗證失敗。`http_client` 也可以是只含 `detour` 的物件。

`tag` 可以是清單。honk 會為每個 tag 宣告一個規則集，並替換 `url`、`path` 和 `initial_path` 中的 `{tag}`。有多個 tag 時，`url`（本機規則集則為 `path`）和每個已設定的路徑都必須含有 `{tag}`。省略 `format` 時，以 `.json` 結尾的名稱按 `source` 處理，其他按 `binary` 處理。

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

`"ip_is_private": true` 不需要規則集，涵蓋 `10.0.0.0/8`、`100.64.0.0/10`、`127.0.0.0/8`、`169.254.0.0/16`、`172.16.0.0/12`、`192.168.0.0/16`、`::1/128`、`fc00::/7` 和 `fe80::/10`。

在 eBPF 閘道上，規則引用的規則集內容決定該規則在哪裡求值：

- 只有目的位址：在核心中求值。
- 只有名稱（`domain`、`domain_suffix`、`domain_keyword`、`domain_regex` 或 AdGuard 規則）：在核心中求值，適用於 honk 已從 DNS 或嗅探得知名稱的位址，與 `domain` 條件相同。
- 其他內容，包括名稱與位址混用：在使用者態求值。`protocol` 規則和邏輯規則也是如此。規則集中只含名稱的條目仍能匹配 honk 已從 DNS 得知的名稱。

一份設定最多有 256 個不同的網域條件。規則集使用 `domain*` 條件用剩的名額；超出的規則集在使用者態求值，並且只匹配嗅探到的名稱。

流量到達使用者態規則後會離開核心路徑，即使結果是 `direct`；該規則的其他條件已排除這條流量時除外。要讓 `direct` 流量留在核心中，請把名稱清單和位址清單寫成不同的規則，並把使用者態規則放在靠後的位置，或用 `network`、`port`、`ip_cidr` 縮小範圍。53 埠會跳過使用者態規則；請用 `port`、`ip_cidr` 或名稱條件路由 DNS。

## 顯式本地路由

honk 不會在啟動、reload 或介面變化時注入介面位址的 `direct` 且 `"must": true` 規則。也沒有隱藏的核心位址白名單可以替代，`route.rules` 順序保持由使用者編寫。介面位址仍用於拓撲檢測、ECS 重新整理和健康探測，但 honk 不會據此生成路由規則。要讓閘道器管理存取不隨代理健康狀態消失，請按所需順序在 `route.rules` 中自己寫一條直連規則，例如：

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

這是一條可選的使用者規則，honk 不會自動插入。它把埠 `53` 留給透明 DNS 接管，除非另一條終局 must 結果接管了該埠。本地 socket 優先接收非 53 目的埠，這是入口歸屬判斷，並不意味著所有閘道器位址都強制直連；探測使用封包所在的當前網路命名空間。非 DNS 的 TCP 純 SYN 仍沿用現有探測策略，因此不加設定時，honk 不保證閘道器管理面始終可達。

使用真實 LAN 繫結時，honk 會按編譯後規則的實際順序檢查覆蓋情況。如果無法確認下列條件成立，它就發出 warning：設定中已觀測到的 LAN/WAN 網路卡位址，在 TCP 和 UDP 的目的埠 `1–65535` 上都有無條件的 `direct` 且 `"must": true` 覆蓋，埠 `53` 除外。`direct` 且 `"must": true` 的回退也算覆蓋。

檢查在啟動時、成功應用流量路由變化後，以及觀測到網路變化時執行；無變化或僅節點變化的 reload 不會重複檢查。尚不存在的網路卡或尚未取得的位址，會在發現後重新檢查。

這只是提示，不阻止啟動或 reload，也不改變顯式阻斷和規則順序。依賴來源、網域、行程等條件的規則，以及拆分的埠覆蓋，可能是有意設定的合法策略，仍可能被判為無法確認。該 warning 不證明 listener、防火牆或端到端管理存取可達。

範圍過寬的私網 `direct` 且 `"must": true` 規則也會繞過 LAN 私網 DNS。要保留這部分 DNS 接管，必須在規則裡明確加上取反的 53 埠條件；honk 不會改寫這條規則。原生 `direct` 且 `"must": true` 不會由 honk 改寫用戶端源 IP/埠，但是否仍發生 SNAT/MASQUERADE，取決於其他防火牆和網路設定。被繞過的應答如何投影，以及它與 `as_is` 有何區別，見[DNS 來源邊界](../design/dns.md#入口路徑)。

## Fail-closed 行為

健康檢查將出站標記為失效後，eBPF 資料面通常會用 `TC_ACT_SHOT` 丟棄路由到它的新流量，仍遵循設定指定的出站。只有一個葉節點且未設定 `final` 的 TCP 群組，可對同一代理作最後一次嘗試，讓實際流量證明恢復。一般群組中可達的 `direct` 或 `block` 會讓群組槽位保持開放。出口路由和可承載 UDP 的鏈依目前策略允許的路徑判斷連線狀態。選中 `block` 後由使用者空間拒絕流量。詳見[出站存活狀態](../design/datapath.md#出站存活狀態)。

LAN 入站和 WAN 出站的 TCP、UDP 目的埠 `53` 豁免健康檢查丟包。終局 must 規則仍然生效，其他 DNS 流量可以到達控制面。

為應對節點故障，可以設定以下路徑：

- 新增 `"ip_is_private": true, "outbound": "direct", "must": true` 規則，讓私有網路流量不依賴代理健康狀態。這條規則也會繞過 LAN 私網 DNS，要保留接管就明確加上取反的 53 埠條件。
- 讓 `route.final` 指向至少包含兩個節點的 [`"type": "fallback"` 代理群組](./groups.md)，而不是單個節點。
- 至少保留一個走直連路徑的 DNS 上游。

## 相關文件

- [路由設計](../design/routing.md)
- [全域參考](./global.md)
- [群組參考](./groups.md)

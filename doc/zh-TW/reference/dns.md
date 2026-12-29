# DNS 設定參考

JSON 設定頂層的 `dns` 物件設定 DNS：命名伺服器（`dns.servers[]`）、request 規則（`dns.rules[]`）與 request 回退（`dns.final`）、response 規則（`dns.response`）、hosts、EDNS Client Subnet、快取和可選的獨立 listener。省略 `bind` 可保持獨立 listener 關閉。

## 範例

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

## 欄位

| Key | 預設值 | 意義 |
| --- | --- | --- |
| `bind` | 省略（`""`） | 可選的獨立 DNS listener；空值只關閉這個 listener。見 [`bind`](#獨立-listenerbind)。 |
| `use_host` | 省略（無來源） | hosts 來源：`true` 或路徑 `/etc/hosts` 按標準 hosts 語法讀取，其他路徑按 OxiDNS 相容的規則檔案讀取；字串陣列按順序列出多個來源。見 [`use_host`](#hosts-快照use_host)。 |
| `client_subnet` | 省略（`""`） | 命名伺服器使用的可選 EDNS Client Subnet 預設值，可取 IPv4 或 IPv6 位址或 CIDR、`auto` 或 `auto(IPv4)`。見 [`client_subnet`](#edns-client-subnetclient_subnet)。 |
| `servers[]` | 省略（一個 tag 為 `default` 的 [`local`](#local-伺服器) 伺服器；Android 上為 `udp` 的 `223.5.5.5:53`） | 命名 DNS 伺服器；明確陣列會替換內建條目。見[伺服器](#伺服器)。 |
| `rules[]` | 省略（無規則） | 有序的 request 規則，第一條匹配的規則生效。見 [DNS 路由](#dns-路由)。 |
| `final` | 省略（`default`，或明確 `servers[]` 的第一個條目） | request 回退：伺服器 tag、`reject` 或 `as_is`。見 [Request 動作](#request-動作)。 |
| `response` | 省略（無規則；回退為 `accept`） | `response.rules[]` 下的有序 response 規則，以及無規則匹配時使用的 `response.fallback`。見 [Response 動作](#response-動作)。 |
| `default_reject_rcode` | 省略（`REFUSED`） | 自身沒有 `rcode` 的 `"action": "reject"` 規則所用的回應碼。見 [Request 動作](#request-動作)。 |
| `strategy` | 省略（`both`） | 位址族偏好：`both`、`prefer_ipv4`、`prefer_ipv6`、`ipv4_only` 或 `ipv6_only`。見 [`strategy`](#strategy)。 |
| `cache.enabled` | 省略（`true`） | 啟用正、負快取的讀取和寫入。見 [`cache.enabled`](#cacheenabled)。 |
| `cache.ttl` | 省略（`0`） | 除 NODATA 和失敗回應碼外，所有應答的固定快取 TTL 和訊息 TTL（秒）；`0` 使用上游應答裡的最小 TTL。見 [`cache.ttl`](#cachettl)。 |
| `cache.stale_reply_ttl` | 省略（`0`） | 非零時，上游失敗期間傳回過期應答，並使用該 TTL（秒）；`0` 不傳回過期應答。見 [`cache.stale_reply_ttl`](#cachestale_reply_ttl)。 |
| `cache.max_size` | 省略（`10000`） | 快取條目數上限，最大 100,000（sing-box 預設為 1024）；它也決定分片位元組預算。見 [`cache.max_size`](#cachemax_size)。 |
| `fixed_domain_ttl` | 省略（空物件） | 按網域覆寫正應答和 NODATA 的 TTL，寫作 `{domain: seconds}` 物件；寫 `0` 時所有回應碼的應答都不快取。見 [`fixed_domain_ttl`](#fixed_domain_ttl)。 |
| `disable_cache` | 省略（`false`） | `sing-box` 選項，停用 DNS 快取。 |
| `disable_expire` | 省略（`false`） | `sing-box` 選項，停用 DNS 快取 TTL 過期。快取的回應（包括 NXDOMAIN）超過 TTL 後仍保留。 |
| `optimistic` | 省略（`false`） | 上游失敗期間傳回過期應答；`cache.stale_reply_ttl` 為零時將其設為 `30`。`sing-box` 先傳回過期條目，honk 則先查詢上游。也接受物件形式 `{ "enabled": true, "timeout": "1d" }`；其中 `timeout` 不起作用，並產生警告。不可與 `disable_cache` 或 `disable_expire` 同時啟用。 |
| `independent_cache` | 省略（`false`） | 已棄用的 `sing-box` 選項，不起作用：honk 始終按 DNS 伺服器分別快取。設定它會記錄警告。 |
| `cache_capacity` | 省略（`None`） | `sing-box` DNS 快取容量。僅在 `cache.max_size` 為預設值時生效；與 `sing-box` 一樣，小於 `1024` 的值按 `1024` 處理。 |
| `reverse_mapping` | 省略（`false`） | 連線的目標位址來自 honk 的 DNS 應答時，在 TTL 有效期內依查詢的網域比對網域規則。嗅探到的網域優先。多個網域共用一個位址時，以最後查詢的為準。與 `sing-box` 相同，最多保留 1024 個位址。eBPF 閘道擷取的流量不需要該 key 就會這樣比對；該 key 讓其他入站也這樣比對。 |
| `timeout` | 省略（`None`） | 可選的 `sing-box` 預設 DNS 查詢逾時時間字串（如 `"5s"`）。 |

所有 key 都是可選的。預設值欄寫「省略」，表示該 key 可以省略，括號裡是它的預設值。接受的 JSON 型別見[解析規則](#解析規則)。

SIGHUP reload 會把 `bind` 的主機、埠或傳輸集合變化當作需重啟項並拒絕；見 [`bind`](#獨立-listenerbind)。

使用者態路由器（Windows、`tun` 與伺服端入站）透過這些伺服器解析網域。沒有 `dns` 設定時，預設伺服器失敗後會退回作業系統解析器。一旦設定了 `dns`，查詢失敗、結果為空或被拒絕都會使該連線失敗。如需使用作業系統解析器，請設定 `"type": "local"` 伺服器；`as_is` 也會使用它，因為網域查詢沒有原始 DNS 目的位址。指向 `wireguard` 或 `masque` 端點的 `detour` 在此不可用：honk 啟動時記錄警告，相應查詢失敗。`tailscale` 伺服器需要啟用 `tailscale` feature 的建置，Windows 發行版本已啟用。

### TUN DNS 劫持

`tun` 入站在兩種情況下透過這些伺服器應答 UDP 與 TCP DNS：

- 發往介面位址之後一個位址的查詢，例如 `172.19.0.1/30` 對應 `172.19.0.2`。此項一律開啟。在 Windows 上啟用 `auto_route` 時，honk 把該位址設為介面卡的 DNS 伺服器，因此系統的查詢會經過 honk。
- 發往該入站 `dns_hijack` 所列目的位址的查詢，格式為 `any:53` 或 `ip:port`。`any:53` 接管進入 TUN 的全部 53 連接埠流量。

帶 `"action": "hijack-dns"` 的路由規則會為其涵蓋的 `tun` 入站加入 `any:53`。它涵蓋全部 `tun` 入站，或 `inbound` 條件所列的入站。除 `inbound` 外，該規則只能使用包含 DNS 的 `port`、`port_range`、`protocol` 與 `network` 條件；含其他條件的規則會被忽略並記錄警告。即使規則只寫 `udp`，UDP 與 TCP 也都會被劫持。無論該規則在清單中的位置如何，劫持都先於所有路由規則。其他連接埠上的 DNS 不會被劫持。

啟用 `auto_redirect` 時，網路中用戶端的 IPv4 UDP 53 連接埠查詢一律由 honk 應答，包括發往本機的查詢。

使用 TUN 時，`local` 與 `dhcp` 伺服器、`as_is` 以及代理主機名稱的查詢會直接詢問系統的其他 DNS 伺服器，因為系統解析器會把它們送回 honk。在 Linux 上是系統解析器檔案中的伺服器，不含 TUN 與 systemd-resolved 的 stub。在 Windows 上是實體介面卡的 IPv4 DNS 伺服器。沒有這類伺服器時，這些查詢會失敗。`resolved` 伺服器或本機上的 DNS 轉發器仍會讓自己的查詢經過 TUN，請勿與 `any:53` 同時使用。

## 獨立 listener（`bind`）

獨立 listener 用主機網路名稱空間裡的普通 socket，不設定 bypass mark。關閉它不影響透明 TCP/UDP 53 埠攔截；透明路徑遵循[流量規則所有權](./routing.md#出站目標與-must)。

| 值 | 結果 |
| --- | --- |
| 省略或 `""` | 不建立獨立 listener。 |
| 數字 `IP:port`，如 `127.0.0.1:1053` 或 `[::1]:1053` | UDP listener。 |
| `udp://host:port` | UDP listener。 |
| `tcp://host:port` | TCP listener。 |
| `tcp+udp://host:port` | 在同一位址和埠建立 TCP 和 UDP listener。 |

主機名必須帶 scheme，例如 `udp://localhost:1053`。IPv6 字面量必須加方括號。`tcp+udp://:1053` 這種空 host 表示通配位址。每種形式都要明確寫出十進位 `u16` 埠。埠寫 `0` 表示申請臨時埠，honk 會記錄最終選定的位址。

裸主機名無效。JSON 載入器還會拒絕 userinfo、path、query、fragment、反斜線、IPv6 zone identifier、錯誤的方括號、不支援的 scheme 和超範圍的埠。用主機名時，honk 按系統解析順序逐個嘗試位址，選出第一個能讓所有請求傳輸都繫結成功的位址。繫結是同步執行的，而且必須全部成功；有一個失敗，honk 就關閉其他已選的 socket，讓啟動失敗。

listener 歸行程所有。SIGHUP reload 接受語義等價的不同寫法；但主機、埠或傳輸集合只要變了，就算需重啟項，SIGHUP 會拒絕。通配繫結或綁在 LAN 側會暴露一個無認證的遞迴解析器，必須用主機防火牆限制來源，絕不能暴露到不可信網路。

監聽 `:53` 不會搶在 LAN 流量策略之前收到查詢。即使 dnsmasq 或 `dns.bind` 佔著這個 socket，不帶 `must` 的 LAN TCP/UDP53 查詢仍然進入 honk 透明 DNS。主機 loopback 上的查詢，以及明確原生 `direct` 且 `"must": true` 交付的查詢，仍能到達這個普通 listener；見[listener 矩陣](../design/dns.md#dns-所有權狀態機)。

```json
{ "dns": { "bind": "tcp+udp://127.0.0.1:1053" } }
```

## Hosts 快照（`use_host`）

`use_host` 接受布林值、單個字串或字串陣列。`true`——或陣列中不區分大小寫的 `true`、`yes`、`1`、`on`——會把 `/etc/hosts` 加進來。`false`，以及陣列中的 `false`、`no`、`0`、`off` 或空字串，不加來源，也不會移除此前的來源。其他字串都是路徑。`/etc/hosts` 不管是用 `true` 加入還是直接寫成路徑，都按標準 `IP canonical-name aliases...` 語法讀取；其他路徑都是 OxiDNS 相容的 `matcher target...` 規則檔案。honk 按宣告順序把每個來源讀一次，合併成一份快照；後面的來源會覆寫前面相同的精確名稱或 matcher。同一路徑只載入一次。

```json
{ "dns": { "use_host": ["true", "false", "hosts.txt"] } }
```

絕對路徑保持原樣。相對路徑依次在設定的 `data_dir` 下、`/var/share/honk` 下和工作目錄裡找已有的副本；三處都沒有時，路徑仍定位到 `data_dir` 下。查詢時只用產生好的不可變快照，不做檔案 I/O。

自訂 matcher 支援 `full:example.com`，也可以只寫不帶字首的精確名稱；`domain:example.com` 匹配該名稱以及標籤邊界內的所有子域；另外支援 `keyword:text` 和 `regexp:pattern`。匹配優先順序依次是精確名稱、最長的 domain 字尾、第一個匹配的 regexp、第一個匹配的 keyword。同一 matcher 定義多次時，後者替換它的目標。full、domain 和 keyword 名稱按 ASCII 大小寫不敏感處理，末尾點會正規化。regexp 保持大小寫敏感，匹配的是不帶末尾點的小寫名稱；需要忽略大小寫時寫 `(?i)`。honk 會去掉重複位址。

規則檔案每行一個 matcher，後面跟一個或多個 IPv4/IPv6 位址，或者恰好一個別名目標主機名。`#` 總是開始註釋，也沒有引號機制，所以 matcher 裡不能有空白或 `#`。`hosts.txt` 範例：

```text
full:api.example.com 192.0.2.10 2001:db8::10
domain:example.org 192.0.2.20
keyword:internal 192.0.2.30
regexp:^(foo|bar)\.example$ 192.0.2.40 # 共用位址
```

`ipv4_only`/`ipv6_only` 的硬位址族過濾之後，已知名稱的 IN class A 或 AAAA 查詢優先於 request 規則、快取查詢和上游交換，`reject` 規則也不例外。位址條目沒有所請求的位址族時，honk 返回 NOERROR/NODATA，不查上游。其他 class 和 qtype 照常走正常管線。本機位址記錄用 60 秒 TTL，hosts 應答不走 honk 的 DNS 快取。

honk 對 OxiDNS 格式做了擴充：規則可以只寫網域、不寫位址，此時這個名稱就成為該網域的別名：

```text
full:a.example b.example
domain:corp.example gateway.example
```

目標和 matcher 名稱一樣要正規化，並且必須是有效主機名。名稱與位址混寫、寫兩個網域，或者精確名稱以自身為別名，都是無效規則。查詢別名的 A 或 AAAA 記錄時，honk 用相同 qtype 讓目標走完整管線：hosts、request 規則、快取、上游。應答先給出從查詢名稱經各級別名到目標的 `CNAME` 記錄，再附上目標應答裡的 CNAME 和所請求的位址記錄。本機別名 CNAME 和本機位址記錄用 60 秒 TTL；來自目標應答的記錄沿用目標自己的 TTL 策略。合成的應答不快取；目標查詢保留呼叫者的快取策略，明確繞過快取也一樣。

派生的目標查詢要求恰好一個問題，即 `QD=1`；answer 和 authority section 為空，即 `AN=NS=0`；additional section 為空，或恰好包含一個 OPT，即 `AR=0` 或 `1`。派生查詢替換 QNAME，保留交易 ID、全部 header flags、QTYPE 和 QCLASS。有 OPT 時，精確保留它的 class、TTL 和選項位元組，根名稱 owner 單獨編碼，不依賴原問題的編碼方式。其他 section 形狀會讓查詢在發往目標前就失敗；honk 不會把記錄直接丟棄，也不會退回去查原名稱。

目標為 NODATA 時，honk 返回只含 CNAME 鏈的 NOERROR；目標為 NXDOMAIN 時，按 RFC 6604 返回帶 CNAME 鏈的 NXDOMAIN。其他完整的 12 位 RCODE 不帶 answer 記錄：EDNS 用戶端收到完整 RCODE；用戶端沒用 EDNS、無法表示該 RCODE 時，返回不帶記錄的 SERVFAIL。目標查詢失敗，本次查詢就失敗。合成應答保留目標最終應答的 `TC` 位，即使合成後的封包沒有超出用戶端的大小限制。

全部來源合併後，每個別名目標都必須在 8 級以內走到一個不是別名的名稱。出現環路，或者鏈更長，都算無效設定，錯誤訊息會給出對應的 matcher 和目標。經[節點網域 hook](#節點伺服器網域) 解析的網域也遵守別名規則。

SIGHUP 會建構新快照。啟動時任一來源不可讀，或者自訂規則無效，啟動就失敗。reload 時，新的執行時 generation 會在釋出前失敗，目前的執行時 generation 繼續執行。

## EDNS Client Subnet（`client_subnet`）

ECS 會把近似的用戶端網路告訴上游權威伺服器。只有 CDN 本地性確實需要時才設定 `client_subnet`，否則留空。該設定只作用於 `dns.servers[]` 中的命名伺服器。

- 明確值：IPv4 位址表示 `/32`，IPv6 位址表示 `/128`；honk 會把 CIDR 正規化為網路位址，所以 `203.0.113.7/24` 實際傳送 `203.0.113.0/24`，`2001:db8::7/56` 實際傳送 `2001:db8::/56`。寫主機名或埠會讓設定失敗。
- 自動值：不區分大小寫的 `auto` 會帶 bypass mark 向 `1.1.1.1` 的 `33434` 到 `33469` 埠發 UDP 探測；`auto(IPv4)` 只替換目標位址。路由選出的本地位址是公網位址時，honk 直接用它。否則每個 TTL 用 3 個獨立 UDP 流，最多檢查 12 個 TTL，選第一個公網 ICMP 路由跳點。結果總是 IPv4 `/24`。推斷在 2 秒後放棄。探測不依賴 DNS 或 HTTP 服務。
- 重新整理：啟動時、SIGHUP 時，以及路由、鏈路或位址變化時，honk 都會為新的 DNS 執行時 generation 解析出一個不可變值。有界探測失敗時，這個 generation 不產生 ECS。

改用其他探測目標：

```json
{ "dns": { "client_subnet": "auto(9.9.9.9)" } }
```

用戶端自己帶的 ECS，honk 不會覆寫，`/0` 也不覆寫。用戶端查詢只要帶任何 EDNS 選項，包括自帶的 ECS，就既不快取也不合併；honk 自己新增的 ECS 不影響快取。產生的 ECS 按下面的規則走：

- 明確 `detour` 選擇和普通流量路由都走完後，以最終解析出的撥號路徑為準。直連嘗試可以注入 ECS，`"detour": "direct"` 也算；走代理葉節點的嘗試不注入。
- 每次 UDP 位址重試，honk 都單獨判斷。失敗的直連嘗試帶上的 ECS 不會進入後續代理重試。
- 查詢沒有 ECS、又發往合格的命名伺服器時，honk 在 cache/singleflight admission 之後加上設定的選項，驗證上游回傳的 ECS，並在快取或回覆之前只移除自己注入的狀態。
- 有效字首參與 DNS 策略身分，所以自動字首變化前後的應答不會交叉重用。`as_is` 請求保持逐位元組不變。

## 伺服器

每個 `dns.servers[]` 條目是一個命名伺服器：`tag`、`type`，以及網路類型所需的 `server` 主機、可選的 `server_port`，和可選的 `detour`（強制查詢經該節點或群組發出）：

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

伺服器 tag 保留原來的拼寫，request 和 response 規則按原樣引用：JSON 載入器不會把規則目標轉成小寫，所以 tag 建議用小寫（例如 `alidns`），各處拼寫保持一致。

啟動和 reload 時，完整設定驗證會檢查生效的 request 規則、response 規則以及回退引用的每個伺服器 tag。只解析設定的 API 不做這項驗證。明確 `servers[]` 陣列會替換內建的 `default`，所以必須保留 tag 為 `default` 的條目，或者把 `dns.final` 設為已宣告的 tag，或者把 request 回退設為 `reject`、`as_is` 這類終局動作。即使 request 規則涵蓋了所有查詢，回退驗證也免不掉。明確寫了 `servers[]` 而省略 `dns.final` 時，回退是第一個條目的 tag。

### 伺服器類型與預設值

| `type` | 執行時協定 | 預設埠 / path |
| --- | --- | --- |
| `udp` | UDP；應答帶 `TC` 時改用 TCP 重試 | `53` |
| `tcp` | TCP DNS | `53` |
| `tls` | DNS over TLS（DoT） | `853` |
| `https` | DNS over HTTPS（DoH，HTTP/2）；`path` 設定請求路徑 | `443`，path 為 `/dns-query` |
| `h3` | DNS over HTTP/3（DoH3）；`path` 設定請求路徑 | `443`，path 為 `/dns-query` |
| `quic` | DNS over QUIC（DoQ） | `853` |
| `tailscale` | 記憶體 Tailscale MagicDNS（A/AAAA/PTR 與搜尋字尾）；`endpoint` 寫實例名，也可以寫成 `server`。honk 總是使用 tailnet 的搜尋網域。`accept_default_resolvers: true` 無效並給出警告；參見 [Tailscale 參考](./tailscale.md#magicdns) | — |
| `local` | 系統的 hosts 檔案和 nameserver；見 [`local` 伺服器](#local-伺服器) | — |
| `group` | `servers` 中按 tag 列出的其他伺服器。`strategy` 為 `parallel`（預設：同時查詢全部，採用第一個有效應答）、`fallback`（按順序）或 `round_robin` | — |
| `hosts` | hosts 檔案和 `predefined` 中的名稱，不存取網路；見 [`hosts` 與 `rcode` 伺服器](#hosts-與-rcode-伺服器) | — |
| `rcode` | 固定的回應碼，不存取網路 | — |

`server` 是不帶方括號和埠的主機名或 IP 字面量；埠寫在 `server_port`。IPv6 字面量不需要方括號：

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

主機名稱由 bootstrap 解析器解析，或由 `domain_resolver` 指定的伺服器解析：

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

值是伺服器 tag，或包含 `server` 和可選 `strategy` 的物件；`strategy` 在這次查詢中取代 `dns.strategy`。被指定的網路伺服器沒有 `detour` 時，這次查詢總是直接撥號，即使 `route.rules` 會把它送進代理。需要自己的應答才能解析的伺服器會使驗證失敗；`group` 伺服器、未宣告的 tag、`rewrite_ttl` 和 `client_subnet` 也一樣。查詢失敗後，honk 最多在 10 分鐘內繼續使用上次的位址；沒有這些位址時，原查詢失敗。不會退回 bootstrap 解析器。其他類型的伺服器會忽略 `domain_resolver` 並發出警告。

基於 TLS 的類型（`tls`、`https`、`h3`、`quic`）用 `tls.server_name` 設定 SNI 和憑證驗證，預設取 `server` 主機名。`tls.insecure` 接受任何憑證，`tls.alpn` 取代 honk 提供的協定名稱。憑證驗證需要 DNS 名稱時，IP 字面量 endpoint 要明確寫 `tls.server_name`：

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

`tls.server_name` 只改 SNI 和憑證驗證，所以 IP 字面量形式的 DoH 伺服器仍必須接受把這個 IP 當作 HTTP authority；HTTP authority 是 endpoint 的主機和埠。

DoH 和 DoH3 預設以 `application/dns-message` 傳送 `POST` 請求，同時也支援設定 `"method": "GET"`（按 `?dns=<base64url>` 攜帶查詢）以及自訂 HTTP `headers`（受限於統一 header 數量與位元組上限；禁止覆寫 `host`、`content-type`、`content-length`、`accept` 等協定託管/逐跳標頭）。

與 `sing-box` 不同，沒有 `fakeip` 伺服器類型：honk 始終傳回真實位址。含有該類型的設定載入失敗，錯誤訊息會指出它。

### `local` 伺服器

`local` 伺服器對 A 和 AAAA 查詢先讀取 `/etc/hosts`，其餘查詢轉送給 `/run/systemd/resolve/resolv.conf` 或 `/etc/resolv.conf` 中的 nameserver，所用 socket 繞過 honk 自身的 53 連接埠攔截。兩個檔案都沒有可用的伺服器時，以及在 Windows 上，由作業系統解析器應答。該解析器只應答 A 和 AAAA 查詢，其他類型得到不帶記錄的成功應答。

如果唯一的 nameserver 執行在本機（例如 dnsmasq），可能形成迴圈：honk 可能在已繫結的 WAN 介面上攔截該程式自身的查詢，`bind` 也可能正是它監聽的位址。此時請設定明確的伺服器，或新增一條 [`must` 規則](./routing.md#出站目標與-must)，把該程式的流量送往 `direct`。

### `hosts` 與 `rcode` 伺服器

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

`hosts` 伺服器回應 A 和 AAAA 查詢，TTL 為 600 秒。未知名稱和其他查詢類型得到 `NXDOMAIN`。名稱只有另一位址族的位址時，得到不帶記錄的成功應答。

- `path` 是一個檔案或陣列，使用標準的 `IP 名稱...` 語法。省略 `path` 時，讀取系統 hosts 檔案（如果存在）。列出的檔案無法讀取時，啟動或 reload 失敗。reload 會讀取改動後的檔案。
- `predefined` 把名稱對應到一個位址、一個位址陣列，或同一張表中的另一個名稱（honk 擴充），並優先於檔案。出現迴圈或超過八級的鏈時，啟動或 reload 失敗。
- [`use_host`](#hosts-快照use_host) 不同：它先於請求規則應答，並放行未知名稱。

`rcode` 伺服器對所有查詢以 `code` 應答，不帶記錄。`code` 接受 [Request 動作](#request-動作)列出的名稱，或 sing-box 的 `success`、`format_error`、`server_failure`、`name_error`、`not_implemented` 和 `refused`，預設為 `NOERROR`。

在伺服器群組中，`NOERROR` 和 `NXDOMAIN` 就是最終回應，因此不會再查詢排在這類 `hosts` 或 `rcode` 伺服器之後的成員。群組可以包含其他群組，最多四層；sing-box 不允許群組內巢狀群組。

### 出站選擇

伺服器條目的 `detour` 強制該上游走指定的節點或代理群組。`"detour": "direct"` 直接撥號，不經過流量路由；`"detour": "block"` 讓每個查詢都失敗。tag 與任何節點或群組都不匹配，或者群組裡沒有可用節點時，查詢失敗，不會退回直連。省略 `detour` 時，honk 解析上游目的位址，再套用普通流量的 `route.rules` 規則；這條路由仍然可以選到代理葉節點。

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

流量路由把上游當作 honk 自己發起的流量。輸入有上游主機名（只在寫明了的時候才有）、解析出的 IP 和埠、來源 `0.0.0.0:0`，還有網路類型：UDP、DoQ 和 DoH3 為 `udp`，TCP、DoT 和 DoH 為 `tcp`。即使選中的代理用 TCP-DNS 承載，UDP 上游仍按 `udp` 路由。

| 協定 | 經過選定的節點或群組 |
| --- | --- |
| UDP（`udp`） | 透過該出站承載為 TCP-DNS。 |
| TCP | 支援透過出站 TCP stream。 |
| DoT | 支援；TLS 在出站 TCP stream 上執行。 |
| DoH | 支援；TLS 與 HTTP/2 在出站 TCP stream 上執行。 |
| DoQ | 支援經出站的 UDP-capable `PacketTransport`。 |
| DoH3 | 支援經出站的 UDP-capable `PacketTransport`。 |

帶 [`exit`](./groups.md#出口) 的群組透過路由的 TCP 流傳輸 TCP、DoT、DoH 和經代理的 UDP 上游。DoQ 和 DoH3 在群組選路前排除由群組出口組成的多跳路由。支援 UDP 且符合條件的節點可以承載這兩種上游，包括支援 UDP 的設定鏈和折疊為一個合格節點的路由。選中的 `block` 仍是終止動作。

## DNS 路由

Request 路由是有序的 `dns.rules[]` 陣列，回退是 `dns.final`；response 路由是 `dns.response.rules[]`，回退是 `dns.response.fallback`。第一條匹配的規則生效。

Request 規則帶 matcher 欄位，外加 `server`（伺服器 tag）或 `action`（`reject`、`predefined` 或 `as_is`）二選一。matcher 欄位有 `domain`（精確）、`domain_suffix`、`domain_keyword`、`domain_regex`、`source_ip_cidr`、`clash_mode`、`query_type`、`ip_version`、`network`、`port`、`preferred_by` 和 `rule_set`；每個欄位接受單個值或陣列（`ip_version` 只接受單個值）。同一欄位內的值按 OR 組合，不同欄位按 AND 組合。`"invert": true` 對規則的 matcher 欄位整體取反。

邏輯規則用來組合其他規則：`{"type": "logical", "mode": "or", "rules": [...], "server": "<tag>"}`。`mode` 為 `and` 或 `or`。內層規則只能帶 matcher 欄位、`invert` 或另一條邏輯規則；外層規則自身不能帶 matcher 欄位。

扁平欄位表達不了的條件——`subtag` matcher、逐條件取反、或不同條件種類各自取反——改用明確的 `conditions[]` 形式，此時 `action` 寫 `"reject"`、`"as_is"` 或 `{"upstream": "<tag>"}`。每個條件是一個物件，帶 `type`（`qname`、`qtype`、`sip`、`subtag`、`clash_mode`、`network`、`port`、`preferred_by`、`upstream`、`ip`、`rule_set`）、可選的 `"not": true` 和它的 matcher 清單；條件之間按 AND 組合，同一條件內的 matcher 按 OR 組合。Response 規則一律用這種 `conditions[]` 形式，`action` 寫 `"accept"`、`"reject"` 或 `{"upstream": "<tag>"}`。

`query_type` 中未知的 QTYPE 名稱會讓載入失敗；應改正名稱或改用數字型別碼。規則或條件裡出現 honk 不支援的 key 同樣會讓載入失敗，`honk-box check` 會列出它；以 `_` 開頭的 key 是註解。沒有任何條件的 Request 規則會匹配所有查詢，因此也會被拒絕：預設伺服器請寫在 `dns.final`。同一條規則不能同時使用 matcher 欄位和 `conditions[]`。無效的 `domain_regex` 或 `subtag` 正規表示式，以及空的來源清單，能通過 JSON 載入，但會讓啟動或 reload 失敗。`source_ip_cidr` 中的無效網路同樣會讓完整設定驗證失敗，而不是把規則丟棄。

### 條件

| JSON 欄位 / 條件 | 範圍 | 意義 |
| --- | --- | --- |
| `domain_suffix: ["example.com"]`，或 `qname` matcher `{"suffix": "example.com"}` | Request 與 response | 點邊界字尾匹配。 |
| `domain_keyword: ["ads"]`，或 `{"keyword": "ads"}` | Request 與 response | 子串匹配。 |
| `domain: ["api.example.com"]`，或 `{"full": "api.example.com"}` | Request 與 response | 精確網域匹配。 |
| `domain_regex: ["..."]`，或 `{"regex": "..."}` | Request 與 response | Rust 正規表示式匹配。 |
| `rule_set: ["geosite-cn"]`，或 `rule_set` 條件的 `tags` | Request 與 response | 匹配所列任一 [`route.rule_set`](./routing.md#規則集) tag。 |
| `query_type: [1, 28]`，或 `qtype` 條件的 `types` | Request 與 response | 按數字碼或名稱匹配 QTYPE。可識別名稱為 `A`、`AAAA`、`CNAME`、`MX`、`TXT`、`NS`、`PTR`、`SOA`、`SRV`、`HTTPS`、`SVCB`、`ANY` 和 `*`。`*` 是 `ANY`（255）的別名，不是萬用字元。 |
| `source_ip_cidr: ["192.168.50.1", "100.64.0.0/10"]`，或 `sip` 條件的 `cidrs` | 僅 request | 把邏輯用戶端來源和列出的任一個 IP 主機位址或 CIDR 匹配。 |
| `ip_version: 4` | 僅 request | `4` 匹配 A 查詢，`6` 匹配 AAAA 查詢；其他類型永不匹配。 |
| `network: "udp"`，或 `network` 條件的 `networks` | 僅 request | 匹配用戶端所用的傳輸：`udp` 或 `tcp`。 |
| `port: 53`，或 `port` 條件的 `ports` | 僅 request | 匹配用戶端傳送被攔截查詢時的目的埠。傳往 `dns.bind` 的查詢沒有該值。 |
| `preferred_by: ["ts"]`，或 `preferred_by` 條件的 `names` | 僅 request | 匹配所列 DNS 伺服器自己知道的名稱。值是伺服器 tag，類型須為 `tailscale`（已連線時該 tailnet 的名稱，含短名稱）、`hosts`（`predefined` 或其檔案中的名稱）或 `local`（系統 hosts 檔案中的名稱）。其他類型或未知 tag 無法通過校驗。 |
| `clash_mode: ["Rule", "Google VPN"]`，或 `clash_mode` 條件的 `names` | 僅 request | 匹配目前的 Clash 模式；名稱規則同路由的 [`clash_mode`](./routing.md#clash_mode)。 |
| `subtag` 條件的 `tags`：`[{"exact": "MyAirport"}, {"keyword": "Air"}, {"regex": "^Paid"}]` | 僅 request | 匹配[節點伺服器網域](#節點伺服器網域)查詢所屬訂閱的 tag：精確值、keyword 或 regex，區分大小寫。 |
| `upstream` 條件的 `names` | 僅 response | 匹配產生目前應答的伺服器 tag。名稱精確比較。 |
| `ip` 條件的 `cidrs` | 僅 response | 任一應答 IP 屬於所列 CIDR 時匹配。 |

網域 matcher 用去掉末尾點的小寫查詢名稱匹配。`domain` 和 `domain_suffix` 的模式會轉成小寫，但模式裡的末尾點會保留，所以帶末尾點的模式永遠匹配不上。`domain_keyword` 和 `domain_regex` 模式區分大小寫；應寫小寫，或者加 `(?i)`。

正規表示式是普通 JSON 字串，括號不需要額外引號（JSON 字串跳脫仍然適用）：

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

`subtag` matcher 物件明確選擇種類：`{"exact": "keyword: Air"}` 匹配名為 `keyword: Air` 的 tag，而 `{"keyword": "Air"}` 匹配包含 `Air` 的任意 tag。

透明 53 埠和 `dns.bind` 入口的邏輯來源是 socket peer。為已通過 admission 的 TCP/UDP 流做 DNS 解析時，邏輯來源是這條流的用戶端位址。內部查詢、bootstrap 查詢、prefetch 和 Clash API 查詢都沒有邏輯來源。來源未知時，正向和取反的來源條件都是 false，請求路由繼續看下一條規則或回退；`network` 和 `port` 條件同樣如此，`invert` 也不會把未知事實變成匹配。只有透明 53 埠的查詢有已知的 `port`；`dns.bind` 的查詢和 `tun` 入站重新導向的查詢沒有。DNS 查詢不帶入站和行程資訊，因此 `inbound` 和 `process_name` 會使載入失敗。response 路由不接受來源條件。

來源條件和應答 IP 條件在內部模型中共用同一個 IP/CIDR 解碼器。裸 IPv4 和 IPv6 位址分別表示 `/32` 和 `/128`；CIDR 裡的主機位會被清零。無效網路會讓驗證失敗，而不是靜默丟棄規則。等價的網路寫法使用相同的策略識別碼，引數順序不變，重複引數也不會刪除。

包括內部查詢和 Clash API 查詢在內，每個請求看到的都是資料路徑最近發布的模式。與 sing-box 一樣，模式切換後，已快取的回應在過期前繼續使用。

### 節點伺服器網域

節點伺服器網域經設定的 `route.default_domain_resolver`、`/etc/hosts` 和系統 nameserver 解析，不走 DNS 路由。含 `subtag` 條件的 request 規則會接管匹配訂閱裡節點的伺服器網域，XHTTP 下載網域也包括在內：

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

- 代理鏈本身沒有伺服器網域；各實體節點的網域保留各自的訂閱標籤。
- 節點網域只匹配含 `subtag` 條件的規則；普通規則、回退和沒匹配上的網域仍走 bootstrap 解析。其他查詢不帶訂閱，對它們來說正向和取反的 `subtag` 條件都是 false。
- 被接管的查詢只發往選中的上游，遵守 `strategy` 和 `use_host`，不走快取和 response 規則，也不回退：查詢失敗就表示實體節點連線或探測連線失敗。
- 接管按網域生效，不是端到端的下載目標解析策略。下載時為選路而預先解析 URL 網域，只是盡力而為；代理下載的 URL 網域仍由代理解析，而承載代理自身的節點伺服器解析遵守這條規則。明確使用 bootstrap 解析器的下載繞過這個 hook。
- tag 屬於主機名，不屬於節點：不同訂閱裡共用同一主機名的節點，各自的 tag 會合併，所以第一條匹配的規則就為這個主機名選定一個上游。
- 這條規則只能和 `qname` 條件組合，而且所選伺服器的每條宣告都必須設定 `"detour": "direct"`，否則驗證報錯：`subtag-dns-condition`、`subtag-dns-action` 或 `subtag-dns-upstream-route`。
- ECH 發現和離線 `delay` 子命令仍使用 bootstrap 解析器；上游自身的網域在沒有 `domain_resolver` 時也是如此。
- 網域匹配到 `use_host` 中的[別名](#hosts-快照use_host)時，honk 改為解析別名目標。別名鏈停在位址條目上，就直接用這些位址；否則把目標網域當作節點網域解析，也就是交給接管該目標的 `subtag` 規則，沒有接管就走 bootstrap。直接匹配原始網域的位址條目不會經這個 hook 接管；honk 用的是別名鏈終點的位址條目。所有被接管的查詢，包括本機位址結果和 bootstrap 目標，都遵守 DNS 執行時 admission 與取消機制。目標或 subtag 路徑一旦選定，該路徑失敗就是最終結果。查詢執行前 reload 刪掉了這個別名時，原網域按沒有別名的情況解析。
- 別名匹配所有交給 bootstrap 解析器的網域，不限於節點伺服器網域：沒有指定明確 bootstrap 解析器的訂閱、Geo 資料和外部 UI 下載的 URL 網域，SOCKS5 節點的 UDP 中繼網域，以及健康檢查、延遲測試、連通性探測和內部解析回退到 bootstrap 時的網域。DNS 上游自身的網域和 ECH 發現不走這個 hook。
- 每個 DNS generation 根據訂閱 tag 和有序規則，預先算出節點網域的策略結果，包括沒匹配上的結果。用到這些結果時，原生流追蹤會以 `not_instrumented` 標成 `partial`：節點網域的規則決策證據還沒有收集。

#### `domain_resolver`

與 sing-box 相同，代理出站的 `domain_resolver` 指定由哪個 DNS 伺服器解析它的伺服器網域，XHTTP 下載網域也包括在內。[`override_dialer`](./subscription.md#override_dialer) 可為 provider 的每個節點設定它。值是伺服器 tag，或含 `server` 和可選 `strategy` 的物件；`strategy` 在這次解析中取代 `dns.strategy`。

- 伺服器必須在 `dns.servers` 中。`hosts`、`rcode`、`group` 和 `tailscale` 伺服器會被拒絕。帶 `detour` 的伺服器經由該 `detour` 查詢。如果 `detour` 的每條路徑都要先得到這個結果，驗證會失敗。如果只有當時選中的節點如此，或該群組的成員來自篩選器或 provider，則該次解析失敗；部分協定要等到連線逾時才失敗。沒有 `detour` 的伺服器在這類解析中一律直連，即使 `route.rules` 會讓它走代理。
- 結果不快取，因此 `disable_cache` 沒有作用。`rewrite_ttl` 和 `client_subnet` 會被拒絕。
- 它優先於 `subtag` 規則，但在 `use_host` 別名之後。解析失敗則連線失敗，不會回退。
- 它按網域生效。伺服器網域相同的節點若設定了不同的值，honk 會給出警告並使用第一個。共用該網域但沒有 `domain_resolver` 的節點也會使用它。
- honk 忽略訂閱正文中的 `domain_resolver`，因為它指向 provider 自己設定中的伺服器。請使用 `override_dialer`。離線 `delay` 子命令也忽略該 key。
- 使用 `detour` 或出口群組時，伺服器網域由前一跳解析，不使用 `domain_resolver`。

### Request 動作

| 動作 | 結果 |
| --- | --- |
| `"server": "<tag>"` | 查詢該命名伺服器。 |
| `"action": "reject"` | 以 `dns.default_reject_rcode` 應答，不帶記錄；未設定時為 `REFUSED`。 |
| `"action": "reject", "rcode": "NXDOMAIN"` | 以該回應碼應答，不帶記錄：`NOERROR`、`FORMERR`、`SERVFAIL`、`NXDOMAIN`、`NOTIMP` 或 `REFUSED`。 |
| `"action": "reject", "method": "drop"` | 不應答。TCP 用戶端的連線會被關閉。 |
| `"action": "predefined"` | 以 `rcode`（預設 `NOERROR`）應答，不帶記錄。`answer`、`ns` 和 `extra` 會使載入失敗；需要返回位址時請用 `hosts` 伺服器。 |
| `"action": "as_is"` | 用 honk 自己發起的 socket，向攔截時得到的原始 DNS 目的位址重新查詢，不保留用戶端的網路來源 IP 和埠。透明查詢保留入口 transport；UDP 應答帶 `TC` 時，對同一目的位址改用 TCP 重試。獨立查詢沒有原始目的位址，會直接失敗，不會遞迴撥回 listener。 |
| `dns.final`：`"<tag>"`、`"reject"` 或 `"as_is"` | 沒有 request 規則匹配時使用的動作；預設用 `default` 伺服器，或明確 `servers[]` 的第一個條目。 |

對已通過 admission 的流執行、帶有來源的查詢而言，沒有攔截時得到的 DNS 伺服器原始目的位址。如果它的 request 策略選了 `as_is`，解析按 fail-closed 處理，絕不會退回到相容的預設上游。

原生 `direct` 且 `"must": true` 的繞過與 `as_is` 重新查詢不同；見 [DNS 來源/NAT 與投影限制](../design/dns.md#入口路徑)。

### Response 動作

| 動作 | 結果 |
| --- | --- |
| `"action": "accept"` | 返回目前應答。 |
| `"action": "reject"` | 把目前應答換成空的成功應答。 |
| `"action": {"upstream": "<tag>"}` | 透過該命名伺服器重新查詢，然後再次執行 response 路由。 |
| `dns.response.fallback`：`"accept"`、`"reject"` 或 `{"upstream": "<tag>"}` | 沒有 response 規則匹配時使用的判定或命名伺服器；預設是 `accept`。 |

`NXDOMAIN` 和 `SERVFAIL` 略過應答規則和回退動作。對可快取的查詢，如果上游交換失敗或返回 `SERVFAIL`，而[過期應答](#快取與固定-ttl)還在且已啟用 serve-stale，honk 就改為返回它；本機封包拒絕不會觸發這一行為。

一輪 response 最多查三個上游，初始上游也算在內；第四次交換 honk 會拒絕。重新查詢形成環路時，honk 同樣拒絕。

## 位址族策略

### `strategy`

`dns.strategy` 設定 A 和 AAAA 查詢的位址族偏好。

| `strategy` | 內部策略 | 行為 |
| --- | --- | --- |
| 省略、`"both"` 或 `"as_is"` | `both` | 查詢兩個位址族，IPv4 在前。 |
| `"prefer_ipv4"` | `prefer_ipv4` | 查詢兩個位址族，先嘗試 IPv4。 |
| `"prefer_ipv6"` | `prefer_ipv6` | 查詢兩個位址族，先嘗試 IPv6。 |
| `"ipv4_only"` | `ipv4_only` | 對上游主機名只查詢並撥號 IPv4；查詢按硬位址族過濾。 |
| `"ipv6_only"` | `ipv6_only` | 對上游主機名只查詢並撥號 IPv6；查詢按硬位址族過濾。 |

預設 `both`。內部模型也接受 `preferipv4`、`preferipv6`、`ipv4only` 和 `ipv6only` 作為別名拼寫。

```json
{ "dns": { "strategy": "prefer_ipv4" } }
```

### 對用戶端查詢的影響

`prefer_ipv4` 和 `prefer_ipv6` 只決定 honk 自身查詢和撥號的位址順序，與 sing-box 一致。用戶端的 A 或 AAAA 查詢總是得到上游的應答。

`ipv4_only` 和 `ipv6_only` 對另一位址族的查詢傳回不帶記錄的應答，並隱藏 HTTPS 和 SVCB 應答中該位址族的位址提示（`ipv6hint` 或 `ipv4hint`）：提示變成清零的私有參數，用戶端會忽略它。

### bootstrap 撥號順序

同一策略也控制上游主機名的 bootstrap 查詢與撥號順序。網域上游的 bootstrap 解析結果依 DNS generation 快取（TTL 限制在 30–300 秒，帶 stale 回退，並在網路變化或全量 DNS 快取清除時標記待重新整理；見[上游 bootstrap 解析與快取](../design/dns.md#上游-bootstrap-解析與快取)）。`both` 和 `prefer_ipv4` 先撥 IPv4，`prefer_ipv6` 先撥 IPv6；在各自位址族內，honk 會把最近一次成功的位址提前，但不會覆蓋偏好位址族。TCP、DoT、DoH、DoQ、DoH3 以及經代理承載的 DNS，在撥號失敗後會繼續試後面的位址。直連 UDP 把那唯一一次重試優先給另一個位址族，再考慮同族的其他位址，並重用連線成功的 socket。`ipv4_only` 和 `ipv6_only` 對上游主機名只查詢並撥號對應位址族。

## 快取與固定 TTL

### `cache.enabled`

啟用正、負快取的讀取和寫入。預設 `true`；設為 `false` 時，回覆保留上游 TTL。

```json
{ "dns": { "cache": { "enabled": false } } }
```

### `cache.ttl`

設定除 NODATA 和失敗回應碼（如 NXDOMAIN、SERVFAIL、REFUSED）外所有應答的快取生命週期和回覆裡的 RR TTL；這幾類應答按[負應答](#負應答)處理。預設 `0`，即使用上游應答裡的最小 TTL。該值是 JSON 秒數。

```json
{ "dns": { "cache": { "ttl": 600 } } }
```

### `cache.stale_reply_ttl`

啟用 serve-stale，並設定過期應答的 TTL。非零值替換每個非 OPT RR 的 TTL。預設 `0`：不傳回過期應答，用戶端會看到上游的失敗。

```json
{ "dns": { "cache": { "stale_reply_ttl": 30 } } }
```

### `cache.max_size`

設定快取條目數上限和每個分片的應答位元組預算。預設 `10000`。條目上限最多分攤到 16 個分片，每個分片的預算按 `max(條目容量 × 1 KiB, 65,535 位元組)` 計算；honk 按 LRU 淘汰，直到兩個上限都滿足。單條超過 65,535 位元組的應答不快取。大於 100,000 的值會被鉗到 100,000，`0` 會被鉗成一個條目；兩種情況都產生 warning。

```json
{ "dns": { "cache": { "max_size": 20000 } } }
```

### `fixed_domain_ttl`

按網域覆寫正應答和 NODATA 的 TTL，先於 `cache.ttl` 應用。預設空。寫 `0` 時，所有回應碼的應答都不快取，NXDOMAIN 和 SERVFAIL 也一樣。key 只匹配一個精確名稱，用不帶末尾點的小寫形式，不覆寫子域。

例如，`www.example.com` 需要單獨的條目：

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

每個固定 TTL 是無符號 32 位 JSON 秒數，包括 `0` 和 `4294967295`。

### 快取條目與過期

Request 路由在快取查詢之前執行。查詢除交易 ID 外完全相同，走同一類入口，又選中相同的 DNS 策略和相同的上游或 `as_is` 目的位址時，用戶端才共享快取條目；原始用戶端來源不參與快取 key。

honk 在路由、快取和傳回應答之前，會捨棄 additional 段裡關於其他名稱的記錄。保留的只有 OPT，以及擁有者是被查詢名稱或其下層名稱的 A、AAAA 記錄。因此上游無法把無關網域的位址放進快取或用戶端收到的應答。

沒有 `cache.ttl` 或 `fixed_domain_ttl` 覆寫時，`NOERROR` 正應答取 answer、authority 和 additional 段裡所有非 OPT 記錄的最小 TTL。快取這份應答時，honk 把每個非 OPT 記錄的 TTL 改寫成這個最小值。只要有一條記錄的 TTL 為零，honk 就不快取該應答，並移除精確快取槽，避免舊位址或更早的負應答再次返回。非零的設定 TTL 或固定 TTL 仍能覆寫零值。

honk 只在快取應答時改寫回復 TTL；不可快取的查詢，或者 `"cache": {"enabled": false}` 時，保留上游 TTL。失敗回應碼從不按 `cache.ttl` 處理，見[負應答](#負應答)。

即使回應策略 `reject` 把回覆換成合成的 NOERROR，快取生命週期仍按原始上游應答的分類、回應碼和 TTL 決定。所以被拒絕的 REFUSED 不會快取；沒有設定 TTL 或固定 TTL 覆寫時，被拒絕的 NOERROR 正應答用原始 TTL。

快取命中時，每筆記錄的 TTL 都是該條目的剩餘壽命。`disable_expire` 使條目超過壽命後仍保留時，傳回原始 TTL。移除操作只發生在記憶體裡，已儲存的持久化行不會被刪。

### 負應答

NXDOMAIN 的快取時間是 `min(SOA TTL, SOA MINIMUM, 300)` 秒。缺少 SOA，或者 SOA 生命週期為零時，honk 不快取，並移除精確快取 key 下已有的正、負快取，避免舊位址又作為過期應答返回。前景結果替換當時已有的寫入結果；背景重新整理只移除它開始時讀到的那一版。`"fixed_domain_ttl": {"<domain>": 0}` 禁止快取，但已有的條目不刪。SERVFAIL 和其他失敗回應碼（如 REFUSED）從不快取，也不影響已有條目。

這裡的 NODATA 指沒有 answer 記錄的 NOERROR 應答，即 `ANCOUNT=0`。answer 非空時，honk 仍把它歸為正應答，只含 CNAME/DNAME 的也算。NODATA 的完整訊息留在正快取槽裡，生命週期是 `min(SOA TTL, SOA MINIMUM, 300)` 秒。非零的 `fixed_domain_ttl` 優先於 SOA 和上限，即使缺 SOA 也生效。沒有這個覆寫值時，缺 SOA 或生命週期為零的 NODATA 和 NXDOMAIN 一樣處理：移除精確快取槽，新應答不保留。

快取的 NODATA 仍能作為過期應答返回；過期應答改寫的是 SOA 記錄 TTL，不是 SOA MINIMUM。對上游 NODATA 套用回應策略 `reject`，會產生空的 NOERROR 訊息；它的快取生命週期按同樣的 TTL 規則算，SOA 取被拒絕的應答，不取合成訊息。後續請求在這個生命週期內重用合成應答。

### serve-stale 與重新整理

設定了 `cache.stale_reply_ttl` 或 `optimistic` 時，過期應答（包括快取的 `NODATA`）到期後 1 小時內可用於 serve-stale，除非已經被淘汰。`cache.stale_reply_ttl` 只設定回覆 TTL，不管這個視窗。快取命中時，剩餘時間不超過 `max(原 TTL / 10, 1)` 秒就啟動一次背景重新整理。

### 路由投影

不保留快取不等於關閉 DNS 路由投影。已接受但不可快取的正應答，`fixed_domain_ttl` 為 `0` 的結果也算，用 wire 裡非 OPT 記錄的最小正 TTL 作為投影壽命；這些 TTL 全為零時回落到 60 秒。這條規則不改寫應答，也不會讓應答變得可快取；快取命中的剩餘壽命和 served-stale 壽命都不變。

## 解析規則

`dns` 物件是普通 JSON：字串用雙引號，數字是 JSON 數字，`cache.enabled` 是 JSON 布林值（`true`/`false`；舊拼寫 `yes`/`on`/`1` 在這裡不是布林值）。`use_host` 另外接受 [`use_host`](#hosts-快照use_host) 中列出的字串拼寫。伺服器條目拒絕未知欄位。Request 規則必須帶 `server` 或 `action`；兩者都沒有的規則會讓載入失敗。

`hosts_file` 已移除，改用 `use_host` 路徑。

## 從舊 `.dae` 格式遷移

舊 `.dae` DSL 解析器已移除，舊 `.dae` 檔案沒有自動轉換。把 DNS 部分改寫為上文的 JSON `dns` 物件：`upstream` 條目變成 `dns.servers[]`（`name: 'udp://host:port' -> tag` 變成 `{"tag": "name", "type": "udp", "server": "host", "server_port": port, "detour": "tag"}`），request 規則變成 `dns.rules[]` 並以 `dns.final` 為回退，response 規則變成 `dns.response.rules[]` 並以 `dns.response.fallback` 為回退。扁平的舊版 `routing.rules`/`fallback` 相容欄位同樣不從 JSON 讀取；用 `dns.rules[]` 和 `dns.final` 表達。

整體 JSON 版面見[舊格式移除說明](./dialect.md)和[設定指南](../configuration.md)。

## 相關文件

- [DNS 設計](../design/dns.md)
- [實驗性設定參考（`store_dns`）](./experimental.md)
- [全域設定參考](./global.md)

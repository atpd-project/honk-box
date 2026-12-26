# Tailscale 設定參考

`endpoints` 中 `"type": "tailscale"` 的項目以 JSON 設定純 Rust、零 TUN 的 Tailscale 與 Headscale 用戶端執行個體，`tag` 是執行個體名稱。每個執行個體完全在 honk 使用者空間執行（`honk-tailscale`：`ts2021` Noise over HTTP/2 控制面、DERP 中繼、STUN/Disco 打洞、混合 ML-KEM-768 / 經典 WireGuard 與 safe-Rust 分片使用者空間協定堆疊），不建立核心 `tailscale0` TUN 介面，也不修改主機路由表。

rooted Android 版本以及其他不含 `server` feature 的組建，可以在 `ebpf` 入站旁執行 Tailscale 端點，只需要 `tailscale` feature。`wireguard`、`masque` 端點和 `ebpf` 以外的所有入站類型需要 `server`。honk 在變更 `dae0` 或任何 eBPF 狀態之前完成這項檢查。

Windows 用戶端包含 Tailscale。它把登入 URL 寫入主控台日誌，並把節點身分儲存在 `data_dir`。它的原生 API 沒有 Tailscale 路由，因此修改 `exit_node` 需要重新啟動。TUN 接管預設路由時，引擎的 socket 使用實體網路卡，主機切換網路後會在 10 秒內跟隨；只能經第二張網路卡到達的對端此時可能一直走 DERP 中繼。群組會跳過尚未登入的端點，但不會跳過 exit node 離線的端點。要存取 tailnet，把它的位址和名稱路由到該端點，例如 `{ "ip_cidr": ["100.64.0.0/10", "fd7a:115c:a1e0::/48"], "outbound": "<tag>" }`。

## 範例

```json
{
  "endpoints": [
    {
      "type": "tailscale",
      "tag": "ts-home",
      "control_url": "https://controlplane.tailscale.com",
      "auth_key": "tskey-auth-...",
      "hostname": "honk-router",
      "ephemeral": false,
      "accept_routes": true,
      "exit_node": "exit-jp",
      "advertise_exit_node": false,
      "advertise_routes": [],
      "advertise_tags": [
        "tag:honk",
        "tag:router"
      ],
      "detour": "direct"
    }
  ],
  "dns": {
    "servers": [
      {
        "tag": "alidns",
        "type": "udp",
        "server": "223.5.5.5",
        "server_port": 53
      },
      {
        "tag": "ts_dns",
        "type": "tailscale",
        "server": "ts-home"
      }
    ],
    "rules": [
      {
        "domain_suffix": [
          "example-tailnet.ts.net"
        ],
        "server": "ts_dns"
      }
    ],
    "final": "alidns"
  },
  "route": {
    "rules": [
      {
        "ip_cidr": [
          "100.64.0.0/10",
          "fd7a:115c:a1e0::/48"
        ],
        "outbound": "ts-home"
      },
      {
        "domain_suffix": [
          "example-tailnet.ts.net"
        ],
        "outbound": "ts-home"
      }
    ]
  }
}
```

## 欄位

| 鍵 | 預設值 | 意義 |
| --- | --- | --- |
| `control_url` | `'https://controlplane.tailscale.com'` | 協調伺服器網址（`http://` 或 `https://`）；自架 Headscale 時填寫服務端 URL。 |
| `auth_key` | `omitted`（無） | 預先驗證金鑰（`tskey-auth-...`）。未設定時若尚未授權，honk 會非阻塞啟動並透過警告日誌輸出互動登入 `AuthURL`。 |
| `hostname` | `omitted`（`<主機名>-<執行個體名>`） | 向協調伺服器註冊的節點主機名稱。 |
| `ephemeral` | `false` | 為 `true` 時每次啟動僅在記憶體中產生暫時金鑰（不寫入 `honk.db` 的 `tailscale_state`），並註冊為暫時節點。 |
| `accept_routes` | `false` | 是否將對端通告的非預設子網路路由納入執行個體的 `AllowedIPs`。 |
| `exit_node` | `omitted`（無） | 可選 Exit Node 對端識別（節點 IP `100.x.y.z` / `fd7a:...`、MagicDNS FQDN 或短主機名稱）。必須唯一比對到一個通告預設路由（`0.0.0.0/0`、`::/0`）的節點：若多個節點共用同一個短主機名稱則不會選中。其餘節點的預設路由一律拒絕，且目標 Exit Node 離線時依賴它的撥號會立即失敗。不可與 `advertise_exit_node` 同時設定。 |
| `advertise_exit_node` | `false` | 向 tailnet 對端通告預設出口路由（`0.0.0.0/0`、`::/0`）並轉發其流量（見[入站轉發](#入站轉發)）。不可與 `exit_node` 同時設定。 |
| `advertise_routes` | `omitted`（空） | 子網路 CIDR 清單（JSON 陣列），透過 `Hostinfo.RoutableIPs` 通告給對端並轉發其流量（見[入站轉發](#入站轉發)）。 |
| `advertise_tags` | `omitted`（空） | Tailscale ACL 標籤（JSON 陣列）（`tag:<name>`），於註冊與映射協商時透過 `Hostinfo.RequestTags` 提交。最多 64 個不重複標籤，每個最長 128 位元組。 |
| `detour` | `omitted`（`direct`） | 可選出站標籤（`direct`、某個 `node` 或 `group`），用於透過代理鏈建立 TS2021 控制面與 DERP TCP 連線；非直連時會自動停用直連 UDP STUN/Disco 以防繞過代理。 |

Tailscale endpoint 的所有欄位在設定重載（`SIGHUP` 或 Native API）時皆為 **restart-required**；僅調整路由規則、群組或 DNS 規則時，執行中的 Tailscale 引擎、WireGuard 工作階段與 `honk.db` 持久化金鑰維持不變。不重啟的情況下，也可透過 [Tailscale Native API](./api.md#tailscale-狀態) 與 [`honk-box api tailscale`](./cli.md#api-tailscale原-tailscale)（原 `honk-tool tailscale`，已併入唯一的 `honk-box` 二進位檔）動態切換 `exit_node` 或觸發金鑰重新驗證。

## 出站與 Fail-Closed 語意

- 每個 Tailscale endpoint 會依其 `tag` 合成保留內建出站（例如 `ts-home`）。
- `tag` 不得與節點、群組、`direct`、`block` 或其他 Tailscale endpoint 重複。
- 路由規則（`"outbound": "ts-home"`）與明確群組過濾（`name('ts-home')`）可直接引用；未過濾或萬用字元群組不會意外納入 Tailscale 執行個體。
- **Fail-Closed 啟動**：控制面驗證與對等清單非同步取得，不阻塞其餘普通代理流量；在收到 `SelfNode` 與節點 `MapResponse` 前，所有指向 `ts-home` 的撥號與健康檢查一律嚴格失敗（fail closed）。控制面連線中斷不會停用 tailnet：重新連線期間已建立的節點仍可使用，只有控制面拒絕本節點註冊時撥號才會重新嚴格失敗。
- **Socket 標記隔離**：TS2021、DERP、STUN 與 WireGuard 傳輸 socket 均攜帶 honk 的 `bypass_mark()`（`global.so_mark_from_dae`），避免 eBPF 二次擷取造成迴圈。
- **身分持久化與金鑰輪換**：非暫時執行個體的 Machine/Node/Disco X25519 金鑰儲存於 `<data_dir>/state/honk.db`（`tailscale_state` 資料表）。sing-box 的 `state_directory` 讓該執行個體的金鑰改存於 `<state_directory>/state/honk.db`；相對路徑位於 `data_dir` 之下。目錄中還沒有該執行個體的金鑰時，honk 會從 `data_dir` 複製，因此節點保持登入。之後再變更目錄或刪除該選項都不會移動金鑰：請自行移動 `state/honk.db`，或重新登入。honk 不讀取 sing-box 或 `tailscaled` 寫入的狀態檔案。當協調伺服器回報 `NodeKeyExpired` 或接近 `SelfNode.KeyExpiry`（以及手動觸發 `reauth`）時，honk 會輪換 `NodeKey`、在 TS2021 重新註冊時提交 `OldNodeKey`、更新執行中的 WireGuard/DERP 工作階段，並在非暫時執行個體下持久化新金鑰。
- **可觀測性與執行期控制**：啟用 `native_api` 時，可透過 [`GET /api/v1/x-honk/tailscale`](./api.md#tailscale-狀態) 檢視執行個體就緒狀態、待授權 `AuthURL`、本機尾網 IP、STUN 觀測端點與節點 DERP/直連路徑；`PUT /api/v1/x-honk/tailscale/{name}/exit-node` 與 `POST /api/v1/x-honk/tailscale/{name}/reauth` 可於執行期切換 `exit_node` 或觸發金鑰輪換。

## 入站轉發

設定 `advertise_exit_node` 或 `advertise_routes` 後，尾網對端可透過本節點轉發流量：

- **Tailnet ACL**：honk 會對每一條新建入站 TCP 連線與 UDP 流強制執行協調伺服器下發的封包過濾器（`MapResponse.PacketFilter` / `PacketFilters`）。在收到控制面過濾器前，入站流預設拒絕。
- **路由規則**：入站轉發的 TCP 連線依與一般 honk 流量相同的規則路由，套用 `route.rules`、`must`/`block`、策略群組與代理節點，並依目的位址比對（規則無法讀取對端來源位址）。入站轉發的 UDP 僅在規則比對到 `direct` 時送出；被路由到代理或策略群組的 UDP 會被丟棄。
- **永不轉發的目標**：無論設定如何通告，loopback、未指定位址、link-local、群播/廣播、IPv4-mapped IPv6 與 honk 內部 `fd00:686f:6e6b::/64` 位址段永不轉發，對端無法藉此存取路由器本機的 loopback 服務（例如 Clash API 或 Native API）。
- 目的為本節點自身尾網 IP 的流量不會轉發至主機服務。
- 容量上限：每個執行個體最多 1024 條並行入站轉發 TCP 連線、512 條 UDP 流（任一方向閒置 60 s 後過期）。

## MagicDNS

於 `dns.servers` 中宣告 `"type": "tailscale"`、`"endpoint": "<name>"` 的項目（見 [DNS 參考](./dns.md#伺服器類型與預設值)），並在 `dns.rules` 中用 `{ "preferred_by": "<伺服器 tag>", "server": "<伺服器 tag>" }` 把本 tailnet 的名稱交給它，也可以自行比對 MagicDNS 尾碼（例如 `example-tailnet.ts.net`）或短主機名稱。此上游解析本節點及其對端，只對自身尾碼下的未知名稱回傳 NXDOMAIN；其他名稱（包括其他 tailnet 的 `*.ts.net` 與公開的 Funnel 主機）回傳 SERVFAIL，因此不要把整個 `ts.net` 路由給它。MagicDNS 直接查詢記憶體控制面映射（不改動系統 `/etc/resolv.conf`），並將解析出的 `100.64.0.0/10` / `fd7a:115c:a1e0::/48` 位址自動寫入 eBPF `DomainRouting` 投影以支援網域分流。

## 目前範圍與非目標

### 刻意為之的非目標

- **不接管主機 TUN 或系統 DNS**：honk 永不建立核心 `tailscale0` 介面、不改寫主機路由表，也不修改 `/etc/resolv.conf`。出站（`exit_node`）與入站（`advertise_exit_node` / `advertise_routes`）轉發皆完全於 honk 使用者空間完成。

### 尚未實作

- **執行期修改 `advertise_*` 或執行個體拓撲**：暫不支援在不重啟的情況下動態增刪 Tailscale endpoint 或修改 `advertise_exit_node` / `advertise_routes` / `advertise_tags`（endpoint 欄位仍為 `restart-required`，執行期修改涵蓋 `exit_node` 與 `reauth`）。
- **Capability ACL 與主機服務暴露**：控制面 `PacketFilter` / `PacketFilters` 已強制生效（見[入站轉發](#入站轉發)），但 `cap:` 選擇器與對端 capability 授權暫不比對任何規則；以 honk 主機自身尾網 IP 為目標的入站服務、Taildrop、Tailscale SSH、Serve 與 Funnel 尚未實作。
- **Web UI 面板**：外部 Web UI 面板獨立維護於本倉庫之外。
- **真實上游 Tailscale/Headscale 端到端測試**：CI 已離線驗證迴圈 TS2021/DERP/STUN、`gotatun` + `stack_go`、`exit_node`/入站轉發、金鑰輪換、Android 與 eBPF VM；針對真實線上協調伺服器的自動化互通測試暫未接入。

關於控制面、WireGuard、分片使用者空間協定堆疊與安全邊界細節，請參閱 [Tailscale 架構設計](../../en/design/tailscale.md)。

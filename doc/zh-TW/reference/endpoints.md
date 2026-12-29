# 端點（`endpoints[]`）

`endpoints[]` 設定由 `honk-endpoint` 統一託管的雙向三層（L3）隧道端點（`Endpoint` trait + `EndpointManager` 三階段啟停與回滾），架構與 `sing-box` 的 endpoint 模型對齊。

## `masque`（別名：`masque-server`）

RFC 9484 `CONNECT-IP` HTTP/3 伺服器端點，支援中心星型組網：多台 `honk` 或 `sing-box` 客戶端透過 QUIC/HTTP/3 接入，取得獨立隧道 IP，並透過中心節點存取被路由目標或其他已接入客戶端的隧道 IP。

> 若需要 P2P Mesh 全互連、NAT 打洞或自動協調面，請改用 `tailscale` 或 `wireguard`。

### 設定範例

```json
{
  "endpoints": [
    {
      "tag": "mq_hub",
      "type": "masque-server",
      "listen": "::",
      "listen_port": 443,
      "address": ["172.16.0.1/24", "fd00::1/64"],
      "advertise_routes": ["0.0.0.0/0", "::/0"],
      "path": "/",
      "tls": {
        "certificate_path": "/etc/honk/cert.pem",
        "key_path": "/etc/honk/key.pem"
      },
      "users": [
        {
          "username": "node-a",
          "password": "change-me-a",
          "address": ["172.16.0.2/32", "fd00::2/128"],
          "allowed_routes": ["10.1.0.0/16"]
        },
        {
          "username": "node-b",
          "password": "change-me-b"
        }
      ]
    }
  ]
}
```

### 欄位說明

| 欄位 | 說明 |
| --- | --- |
| `tag` | 端點唯一識別碼。 |
| `type` | `masque` 或 `masque-server`。 |
| `listen` / `listen_port` | UDP 監聽位址與連接埠。 |
| `address` | 最多 1 個 IPv4 網段與 1 個 IPv6 網段。伺服器佔用設定的主機位址（若填寫網路位址則佔用首個主機位址）；客戶端依 `users.address` 固定分配或從位址池動態分配，斷線自動回收。 |
| `advertise_routes` | 透過 `ROUTE_ADVERTISEMENT` 通告的 CIDR 路由，並對客戶端入站封包執行嚴格過濾。設定認證時預設 `0.0.0.0/0` 與 `::/0`；匿名模式（未設定 `users` 與頂層 `username`/`password`）必須明確將 `advertise_routes` 限制為非預設網段。 |
| `allow_peer_forward` | 是否允許已接入客戶端經中心節點進行三層互通轉發（預設 `true`）；設為 `false` 可隔離客戶端。 |
| `path` | 選填，限制 `CONNECT-IP` 請求的 `:path`。 |
| `tls.certificate_path` / `tls.key_path` | 必填，HTTP/3 使用的 PEM 憑證與私鑰路徑。相對路徑先在 `data_dir` 下尋找，再在工作目錄下尋找。 |
| `users[]` | Basic 認證使用者清單（非空且不含 `:` 的 `username`、非空 `password`、必須落在 `address` 網段內且不得與伺服器/網路/廣播位址衝突或互相重疊的固定 `address[]`，以及授權客戶端通告且跨使用者不得重疊的 `allowed_routes[]`）。同一來源 IP 連續認證失敗將觸發限速鎖定（`429` + `Retry-After`）。匿名模式禁止通告預設全路由（`0.0.0.0/0` 或 `::/0`）。 |
| `mtu` | 隧道 MTU（`1280..=9000`，預設 `1280`）。 |

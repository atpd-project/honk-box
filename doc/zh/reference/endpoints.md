# 端点（`endpoints[]`）

`endpoints[]` 配置由 `honk-endpoint` 统一托管的双向三层（L3）隧道端点（`Endpoint` trait + `EndpointManager` 三阶段启停与回滚），架构与 `sing-box` 的 endpoint 模型对齐。

## `masque`（别名：`masque-server`）

RFC 9484 `CONNECT-IP` HTTP/3 服务端端点，支持中心星型组网：多台 `honk` 或 `sing-box` 客户端通过 QUIC/HTTP/3 接入，获得独立隧道 IP，并通过中心节点访问被路由目标或其他已接入客户端的隧道 IP。

> 若需要 P2P Mesh 全互联、NAT 打洞或自动协调面，请改用 `tailscale` 或 `wireguard`。

### 配置示例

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
          "address": ["172.16.0.2/32", "fd00::2/128"]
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

### 字段说明

| 字段 | 说明 |
| --- | --- |
| `tag` | 端点唯一标识。 |
| `type` | `masque` 或 `masque-server`。 |
| `listen` / `listen_port` | UDP 监听地址与端口。 |
| `address` | 最多 1 个 IPv4 网段与 1 个 IPv6 网段。服务端占用配置的主机地址（若填写网络地址则占用首个主机地址）；客户端按 `users.address` 固定分配或从池中动态分配，断连自动回收。 |
| `advertise_routes` | 通过 `ROUTE_ADVERTISEMENT` 通告的 CIDR 路由，并对客户端入站报文执行严格过滤。配置认证时默认 `0.0.0.0/0` 与 `::/0`；匿名模式（未配置 `users` 与顶层 `username`/`password`）必须显式将 `advertise_routes` 限制为非默认网段。 |
| `allow_peer_forward` | 是否允许已接入客户端经中心节点进行三层互通转发（默认 `true`）；设为 `false` 可隔离客户端。 |
| `path` | 可选，限制 `CONNECT-IP` 请求的 `:path`。 |
| `tls.certificate_path` / `tls.key_path` | 必填，HTTP/3 使用的 PEM 证书与私钥路径。相对路径先在 `data_dir` 下查找，再在工作目录下查找。 |
| `users[]` | Basic 认证用户列表（非空且不含 `:` 的 `username`、非空 `password`、必须落在 `address` 网段内且不得与服务端/网络/广播地址冲突或互相重叠的固定 `address[]`，以及授权客户端通告且跨用户不得重叠的 `allowed_routes[]`）。同一来源 IP 连续认证失败将触发限速锁定（`429` + `Retry-After`）。匿名模式禁止通告默认全路由（`0.0.0.0/0` 或 `::/0`）。 |
| `mtu` | 隧道 MTU（`1280..=9000`，默认 `1280`）。 |

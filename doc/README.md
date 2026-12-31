# Documentation / 文档

The **honk** design, configuration, and operations docs are in [en/](./en/) for English, [zh/](./zh/) for Simplified Chinese and [zh-TW/](./zh-TW/) for Traditional Chinese (Taiwan). All three trees share the same layout, except `design/tailscale.md` which is English-only.

**honk** 的设计、配置与运维文档按语言分目录：英文在 [en/](./en/)，简体中文在 [zh/](./zh/)，正体中文（台湾）在 [zh-TW/](./zh-TW/)。三个目录结构基本一致（仅 `design/tailscale.md` 目前为英文独有）。

Start with the Startup guide to install honk and choose a minimal configuration, then use the Configuration guide to add routing, DNS, Tailscale and subscriptions. Use Reference for exact fields, Operations for deployment checks, and Migration when upgrading. The root [README.md](../README.md) gives the project overview.

先读启动指南，完成安装并选择最小配置，再用配置指南添加路由、DNS、Tailscale 和订阅。查字段时看参考文档，检查部署时看运维文档，升级时看迁移说明。项目概览见仓库根目录 [README.md](../README.md)。

## Guide / 指南

| Document | English | 简体中文 | 正體中文 |
| ---------- | --------- | ------ | ------ |
| Startup guide | [en/how-to-start.md](./en/how-to-start.md) | [zh/how-to-start.md](./zh/how-to-start.md) | [zh-TW/how-to-start.md](./zh-TW/how-to-start.md) |
| Configuration guide | [en/configuration.md](./en/configuration.md) | [zh/configuration.md](./zh/configuration.md) | [zh-TW/configuration.md](./zh-TW/configuration.md) |

## Reference / 参考

Field-by-field configuration and API reference. / 逐字段的配置与 API 参考。

| Document | English | 简体中文 | 正體中文 |
| ---------- | --------- | ------ | ------ |
| Process-wide settings | [en/reference/global.md](./en/reference/global.md) | [zh/reference/global.md](./zh/reference/global.md) | [zh-TW/reference/global.md](./zh-TW/reference/global.md) |
| Nodes + share links | [en/reference/nodes.md](./en/reference/nodes.md) | [zh/reference/nodes.md](./zh/reference/nodes.md) | [zh-TW/reference/nodes.md](./zh-TW/reference/nodes.md) |
| Subscriptions | [en/reference/subscription.md](./en/reference/subscription.md) | [zh/reference/subscription.md](./zh/reference/subscription.md) | [zh-TW/reference/subscription.md](./zh-TW/reference/subscription.md) |
| Groups | [en/reference/groups.md](./en/reference/groups.md) | [zh/reference/groups.md](./zh/reference/groups.md) | [zh-TW/reference/groups.md](./zh-TW/reference/groups.md) |
| Routing | [en/reference/routing.md](./en/reference/routing.md) | [zh/reference/routing.md](./zh/reference/routing.md) | [zh-TW/reference/routing.md](./zh-TW/reference/routing.md) |
| DNS | [en/reference/dns.md](./en/reference/dns.md) | [zh/reference/dns.md](./zh/reference/dns.md) | [zh-TW/reference/dns.md](./zh-TW/reference/dns.md) |
| Tailscale | [en/reference/tailscale.md](./en/reference/tailscale.md) | [zh/reference/tailscale.md](./zh/reference/tailscale.md) | [zh-TW/reference/tailscale.md](./zh-TW/reference/tailscale.md) |
| Endpoints | [en/reference/endpoints.md](./en/reference/endpoints.md) | [zh/reference/endpoints.md](./zh/reference/endpoints.md) | [zh-TW/reference/endpoints.md](./zh-TW/reference/endpoints.md) |
| Download defaults (internal field names) | [en/reference/assets.md](./en/reference/assets.md) | [zh/reference/assets.md](./zh/reference/assets.md) | [zh-TW/reference/assets.md](./zh-TW/reference/assets.md) |
| Experimental settings | [en/reference/experimental.md](./en/reference/experimental.md) | [zh/reference/experimental.md](./zh/reference/experimental.md) | [zh-TW/reference/experimental.md](./zh-TW/reference/experimental.md) |
| Native API, Clash API and `/stats` | [en/reference/api.md](./en/reference/api.md) | [zh/reference/api.md](./zh/reference/api.md) | [zh-TW/reference/api.md](./zh-TW/reference/api.md) |
| MCP (`POST /mcp` & `honk-mcp`) | [en/reference/mcp.md](./en/reference/mcp.md) | [zh/reference/mcp.md](./zh/reference/mcp.md) | [zh-TW/reference/mcp.md](./zh-TW/reference/mcp.md) |
| CLI (`honk-box`) | [en/reference/cli.md](./en/reference/cli.md) | [zh/reference/cli.md](./zh/reference/cli.md) | [zh-TW/reference/cli.md](./zh-TW/reference/cli.md) |
| Legacy `.dae` format removal (JSON cutover) | [en/reference/dialect.md](./en/reference/dialect.md) | [zh/reference/dialect.md](./zh/reference/dialect.md) | [zh-TW/reference/dialect.md](./zh-TW/reference/dialect.md) |

## Migration / 迁移

Per-release configuration changes that affect an existing configuration (added for releases with breaking configuration changes). / 影响已有配置的版本迁移说明（仅对含破坏性配置变更的发行版提供）。

| Release | English | 简体中文 | 正體中文 |
| --------- | --------- | ------ | ------ |
| `v0.1.0-beta.1` | [en/v0.1.0-beta.1.md](./migration/en/v0.1.0-beta.1.md) | [zh/v0.1.0-beta.1.md](./migration/zh/v0.1.0-beta.1.md) | — |
| `v0.1.0-beta.3` | [en/v0.1.0-beta.3.md](./migration/en/v0.1.0-beta.3.md) | [zh/v0.1.0-beta.3.md](./migration/zh/v0.1.0-beta.3.md) | — |
| `v0.1.0-beta.21` | [en/v0.1.0-beta.21.md](./migration/en/v0.1.0-beta.21.md) | [zh/v0.1.0-beta.21.md](./migration/zh/v0.1.0-beta.21.md) | — |
| `v0.1.0-beta.22` | [en/v0.1.0-beta.22.md](./migration/en/v0.1.0-beta.22.md) | [zh/v0.1.0-beta.22.md](./migration/zh/v0.1.0-beta.22.md) | — |

## Operations / 运维

| Document | English | 简体中文 | 正體中文 |
| ---------- | --------- | ------ | ------ |
| DNS canary and rollback runbook | [en/operations/dns-rollout.md](./en/operations/dns-rollout.md) | [zh/operations/dns-rollout.md](./zh/operations/dns-rollout.md) | [zh-TW/operations/dns-rollout.md](./zh-TW/operations/dns-rollout.md) |
| Long connections and keepalive / 长连接与保活 | [en/operations/long-connections.md](./en/operations/long-connections.md) | [zh/operations/long-connections.md](./zh/operations/long-connections.md) | [zh-TW/operations/long-connections.md](./zh-TW/operations/long-connections.md) |

## Design / 设计

How honk works, by subsystem. / honk 的工作原理，按子系统划分。

| Document | English | 简体中文 | 正體中文 |
| ---------- | --------- | ------ | ------ |
| Architecture overview | [en/design/overview.md](./en/design/overview.md) | [zh/design/overview.md](./zh/design/overview.md) | [zh-TW/design/overview.md](./zh-TW/design/overview.md) |
| eBPF datapath | [en/design/datapath.md](./en/design/datapath.md) | [zh/design/datapath.md](./zh/design/datapath.md) | [zh-TW/design/datapath.md](./zh-TW/design/datapath.md) |
| Routing engine | [en/design/routing.md](./en/design/routing.md) | [zh/design/routing.md](./zh/design/routing.md) | [zh-TW/design/routing.md](./zh-TW/design/routing.md) |
| Held-first-packet UDP (NFQUEUE) | [en/design/nfqueue.md](./en/design/nfqueue.md) | [zh/design/nfqueue.md](./zh/design/nfqueue.md) | [zh-TW/design/nfqueue.md](./zh-TW/design/nfqueue.md) |
| Userspace control plane | [en/design/control-plane.md](./en/design/control-plane.md) | [zh/design/control-plane.md](./zh/design/control-plane.md) | [zh-TW/design/control-plane.md](./zh-TW/design/control-plane.md) |
| DNS subsystem | [en/design/dns.md](./en/design/dns.md) | [zh/design/dns.md](./zh/design/dns.md) | [zh-TW/design/dns.md](./zh-TW/design/dns.md) |
| Client DNS audit over TCP syslog / 客户端 DNS TCP syslog 审计 | [en/design/dns-syslog.md](./en/design/dns-syslog.md) | [zh/design/dns-syslog.md](./zh/design/dns-syslog.md) | [zh-TW/design/dns-syslog.md](./zh-TW/design/dns-syslog.md) |
| Outbound stack | [en/design/outbound.md](./en/design/outbound.md) | [zh/design/outbound.md](./zh/design/outbound.md) | [zh-TW/design/outbound.md](./zh-TW/design/outbound.md) |
| Pure-Rust Tailscale | [en/design/tailscale.md](./en/design/tailscale.md) | — | — |
| Groups, health, warm-up | [en/design/groups.md](./en/design/groups.md) | [zh/design/groups.md](./zh/design/groups.md) | [zh-TW/design/groups.md](./zh-TW/design/groups.md) |

## Plans / 计划

Historical working notes, not a description of the current behavior. / 历史工作记录，不代表当前行为。

- [Unified platform plan](./plans/honk-unified-platform-plan.md)
- [Native API and zashboard audit](./plans/honk-native-api-zashboard-audit.md)

---

Conventions / 约定：

- Links between translated documentation pages use the same language. / 已翻译的文档页面之间使用同一语言的链接。
- The reference files are exhaustive for their config section; the design files explain mechanisms and invariants. / 参考文档穷尽对应配置小节的字段，设计文档解释机制与不变量。
- The [AGENTS.md](../AGENTS.md) at the repo root carries agent-oriented layout notes. / 仓库根目录的 [AGENTS.md](../AGENTS.md) 提供面向代理的结构说明。

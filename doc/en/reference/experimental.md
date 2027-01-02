# Experimental Configuration Reference

The top-level JSON `experimental` object configures the native API, Clash modes and persistent runtime state. It shares its name with the Clash/mihomo `experimental` section but not its keys.

## Example

```json
{
  "experimental": {
    "clash_api": {
      "default_mode": "Rule",
      "mode_list": ["Work"]
    },
    "cache_file": {
      "enabled": true,
      "store_dns": true
    }
  }
}
```

## Nested sections

| Nested section | Purpose |
| --- | --- |
| `clash_api` | Clash modes: `default_mode` and `mode_list`. |
| `cache_file` | Runtime choices, delay samples and optional DNS state in the state db. |
| `native_api` | Opt-in observation, bounded diagnostics, runtime and source control, and the local UI directory. |
| `runtime` | Cross-platform runtime tuning (data directory, health checks, timeouts, warm-up, dial budget, TLS fragmentation). |

Every effective key in `native_api`, `clash_api` and `cache_file` is startup-owned. A configuration change takes effect only after a restart, and SIGHUP rejects a candidate that changes any of them, so the active listener and configuration generation stay in place. The legacy `cache_file` keys are the exception; see [Legacy keys](#legacy-keys).

## `runtime`

Cross-platform runtime tuning lives under `experimental.runtime` (`ExperimentalRuntimeConfig`). It is omitted during serialization when every field matches its default, keeping standard `sing-box` JSON untouched.

| Key | Default | Meaning |
| --- | --- | --- |
| `data_dir` | `"/var/lib/honk"` (Linux), `"/data/adb/honk"` (Android), `%LOCALAPPDATA%\honk` (Windows) | Root for generated state and relative runtime-supplied assets. |
| `store_subscribe` | `true` | Persist fetched subscription bodies under `data_dir/state/honk.db` for startup recovery. |
| `tcp_check_url` | `["https://www.gstatic.com/generate_204"]` | URLs used for TCP/HTTP health checks. |
| `tcp_check_http_method` | `"HEAD"` | HTTP method used for TCP/HTTP health checks. |
| `udp_check_dns` | omitted (defaults to `["dns.google:53", "8.8.8.8", "2001:4860:4860::8888"]`) | Explicit DNS targets for UDP health checks and routed UDP recovery. |
| `check_interval_secs` | `30` | Health-check interval in seconds (must be positive). |
| `check_tolerance_ms` | `50` | Latency improvement threshold in milliseconds before URLTest switches members. |
| `connect_timeout_ms` | `3000` | Timeout for TCP connect and protocol handshakes in milliseconds. |
| `dns_resolve_timeout_ms` | `2000` | Timeout for control-plane DNS resolution in milliseconds. |
| `preconnect_node_count` | `auto` (`min(nodes, 8)`) | Startup bare-TCP warm-up node count (`0` disables). |
| `udp_warm_node_count` | `0` | Per-group UDP warm-candidate count (`0` disables). |
| `max_concurrent_dials` | `64` | Process-wide cap on physical proxied connects and protocol handshakes. |
| `shutdown_wait_connections` | `false` | Give accepted connections up to five seconds to finish on ordinary shutdown. |
| `tls_fragment` | `false` | Enable global TLS ClientHello fragmentation default. |
| `tls_fragment_length` | `""` | Global TLS ClientHello fragment length range (e.g. `"50-100"`). |
| `tls_fragment_interval` | `""` | Global TLS ClientHello fragment interval range (e.g. `"10ms-20ms"`). |

## `native_api`

The `native_api` listener is always compiled in `honk-box` and `honk-core` (the former `native_api` Cargo feature has been removed). The listener remains off by default until `experimental.native_api.enabled` is set to `true`.

A `services` entry of type `native_api` also enables this listener: `{ "type": "native_api", "listen": "127.0.0.1", "listen_port": 9080 }`. That entry accepts both the split `listen` + `listen_port` form and the combined `listen: "127.0.0.1:9080"` form; `experimental.native_api` itself takes only the combined form. When both are present and `experimental.native_api.enabled` is true, the `experimental` section wins and the `services` entry is ignored with a warning. An entry of type `api` is a different API; see [sing-box API service](#sing-box-api-service).

These startup errors point at a misplaced setting. `native API setting belongs inside native_api { }` means the field sits directly under `experimental`; move it into `experimental.native_api`. `unknown experimental setting` means the key is not part of any experimental section; `enabled` and `secret` also produce it because they belong to several blocks.

Unknown fields, wrongly-typed values, malformed booleans and empty security-list members are errors.

Boolean keys take JSON `true` or `false`; any other value produces an `invalid-config-value` error. The legacy `.dae` DSL has been removed; see the [dialect page](./dialect.md), which is now a stub recording that removal.

| Key | Default | Meaning |
| --- | --- | --- |
| `enabled` | `false` | Start the independent native listener. |
| `listen` | `"127.0.0.1:9080"` | Numeric IP plus port 1–65535; no hostname and no `:port` shorthand. |
| `secret` | `""` | Static bearer token. See [`native_api.secret`](#native_apisecret). |
| `password_auth` | `false` | Administrator password login in place of a token. See [`native_api.password_auth`](#native_apipassword_auth). |
| `allow_anonymous_loopback` | `false` | Credential-free requests on a loopback listener. See [`native_api.allow_anonymous_loopback`](#native_apiallow_anonymous_loopback). |
| `allow_anonymous` | `false` | Retained for config parsing only; non-loopback anonymous access is rejected. Configure `secret`, `password_auth`, or loopback `allow_anonymous_loopback`. |
| `allow_origins` | `Omitted` | Additional HTTP(S) origins allowed for browser pages. See [`native_api.allow_origins`](#native_apiallow_origins). |
| `allowed_hosts` | `Omitted` | Additional HTTP Host authorities accepted. See [`native_api.allowed_hosts`](#native_apiallowed_hosts). |
| `record_flows` | `true` | Permit bounded userspace flow recording under flow diagnostic demand or an explicit runtime pin. |
| `record_traffic` | `true` | Keep up to 600 traffic samples for 600 seconds, even without clients. |
| `record_memory` | `true` | Keep up to 600 memory samples for 600 seconds, even without clients. |
| `record_logs` | `true` | Permit up to 512 structured logs for 60 seconds under an admitted `/logs` SSE demand or an explicit runtime pin. |
| `record_dns_log` | `true` | Permit client DNS history under a successful `/dns/log` GET or an explicit runtime pin, bounded to 512 records and 8 MiB. |
| `config_write` | `false` | Allow whole-source replacement and reload of the accepted main file and includes. See [`native_api.config_write`](#native_apiconfig_write). |

```json
{
  "experimental": {
    "native_api": {
      "enabled": true,
      "listen": "127.0.0.1:9080",
      "secret": "operator-supplied-random-token",
      "allow_anonymous_loopback": false
    }
  }
}
```

### `native_api.secret`

A static bearer token for the native listener. A nonempty value selects token mode, and token mode cannot be combined with `password_auth`. The value must be visible ASCII without whitespace or commas, matching the HTTP bearer parser; unsupported bytes fail shared configuration admission instead of creating an unusable listener.

Native API responses mask this value. A value shorter than 8 bytes is not masked and is reported at startup. On a non-loopback address, a Native API or MCP secret that short fails validation.

The listener speaks plain HTTP. With a credential on a non-loopback address, startup logs a WARN that the credential crosses the network unencrypted.

Use an unpredictable token of at least 16 bytes. In token mode, an enabled non-loopback listener emits one WARN at startup activation and at each accepted configuration reactivation when the secret is shorter than 16 bytes; a wildcard binding counts as non-loopback. The WARN records only the structured `listen` and `secret_length` fields, never the secret, and does not reject the configuration. Loopback-only listeners and password mode do not emit this advisory. It is separate from the masking warning above.

### `native_api.password_auth`

`true` selects administrator password login instead of a token. It takes effect only when `secret` is empty. It cannot be combined with `allow_anonymous_loopback`. The default is `false`. Creating the administrator from another device needs a [one-time token from the log](./api.md#authentication-discovery-and-password-sessions).

### `native_api.allow_anonymous_loopback`

`true` permits credential-free requests only when `secret` is empty, `password_auth` is `false`, and the actual listening IP is loopback. The default is `false`.

```json
{
  "experimental": {
    "native_api": {
      "listen": "127.0.0.1:9080",
      "allow_anonymous_loopback": true
    }
  }
}
```

### `native_api.allow_anonymous`

Retained for deserialization compatibility only. Non-loopback listeners (wildcard, private LAN, link-local) require `secret` or `password_auth`; setting `allow_anonymous: true` does not bypass authentication. `deny_public` filters peer IPs only and never substitutes for authentication. For local credential-free read-only access, bind to loopback and set `allow_anonymous_loopback: true`. The default is `false`.

### `native_api.allow_origins`

Additional explicit HTTP(S) origins allowed for browser pages, without paths, credentials, query, fragment, `null` or wildcards. An omitted port means 80 for `http` and 443 for `https`. The default is an empty list.

```json
{
  "experimental": {
    "native_api": {
      "allow_origins": [
        "http://localhost:3000",
        "https://panel.example"
      ]
    }
  }
}
```

### `native_api.allowed_hosts`

Additional explicit HTTP Host authorities accepted, without URL schemes, paths, credentials or wildcards. An omitted port means 80, not the listener's port. The default is an empty list.

```json
{
  "experimental": {
    "native_api": {
      "allowed_hosts": [
        "panel.example",
        "panel.example:443"
      ]
    }
  }
}
```

### `native_api.config_write`

Allow whole-source replacement and reload of the accepted main file and of every accepted include, and allow creating new JSON files that an include loads. Listener-credential-bearing sources are excluded. The key requires a nonempty `secret` or `"password_auth": true`.

### Authentication modes

Choose one authentication mode:

- Static token: set a nonempty `secret`.
- Password login: leave `secret` empty and set `password_auth: true`. Do not combine this with `allow_anonymous_loopback`.
- Local development without credentials: leave `secret` empty, keep `password_auth` false, explicitly enable anonymous loopback and bind to an actual loopback address.

An enabled listener with none of these modes fails validation, and `config_write: true` requires token or password mode.

Replace the example secret. For local credential-free development, omit `secret` and explicitly set `allow_anonymous_loopback: true`. Never publish that anonymous listener through a reverse proxy. A token over plain HTTP on a non-loopback network is not a secure deployment; terminate TLS at a trusted proxy.

### Host and Origin checks

Host and Origin checks apply independently of authentication:

- By default, Host must name the concrete listening authority. A loopback listener also accepts `localhost`, `127.0.0.1` and `[::1]` at that port.
- A wildcard bind accepts any IP-literal Host, and `localhost`, at the listening port, because these name the listener itself on whichever interface received the request. A DNS name still needs authorization, because a name can be rebound.
- Only directly corresponding plain-HTTP origins are automatically allowed. On a wildcard bind, the origin must name the request's own Host. A page served from another address at the same port needs `allow_origins`.
- A TLS proxy preserving `Host: panel.example` needs `"allowed_hosts": ["panel.example"]` and `"allow_origins": ["https://panel.example"]`. If it preserves `Host: panel.example:443`, add `"allowed_hosts": ["panel.example", "panel.example:443"]`.

Forwarded headers do not grant authorization.

A host in either list is an IPv4 address, a bracketed IPv6 address such as `[::1]:9527`, or an ASCII DNS name. A DNS name uses letters, digits and inner hyphens only: no underscores, empty labels or trailing dot. An explicit port is 1 to 65535.

Lists are JSON arrays of strings, such as `"allow_origins": ["http://localhost:3000", "https://panel.example"]`. Omit a list to leave it empty.

### Geodata sources

An administrator controls file-configured geodata sources, and changing them requires a restart. Source writes cannot change them. With a state db, downloads can also use authenticated URL overrides or built-in sources. Userinfo, fragments, redirects and content encoding are rejected. Direct hostname sources resolve through `route.default_domain_resolver` when configured; honk does not fall back to system DNS. `assets.geodata.route` or the stored route can send downloads through the routing rules or a group instead. A route that cannot carry a request never falls back to direct. Updates use the applicable configured, stored or built-in sources. The [management contract](./api.md#managed-entries-and-geodata) distinguishes network limits, verified-byte activation and partial durable replacement from rollback.

Geodata download URLs and routes belong to [`assets.geodata`](./assets.md). The former `native_api` keys are still accepted, with a warning for each, and the assets reference lists the replacement for each one.

### Shared sampling and optional history

Traffic and memory histories share the one-second sampler. A missing sample stays a gap or a null; honk neither zero-fills nor interpolates it. A memory reading is the process RSS and available cgroup-v2 data, not kernel accounting. The histories live in memory only and are cleared on restart.

`record_flows: false` prohibits flow recording, including explicit runtime pins. `record_logs: false` prohibits log capture, and `record_dns_log: false` prohibits DNS history. `record_traffic: false` and `record_memory: false` disable that history and release its buffer on restart. Live counters, runtime readings, outbound readings, memory readings, and console logging stay available.

Automatic flow, log and DNS-log capture each have their own 60-second grace. Ordinary events enable event capture only. A successful flow read or an explicit flow-event filter enables flow capture. `/logs` SSE enables log capture, and a successful `/dns/log` GET enables DNS-log capture. Other API requests, validation, failed GETs and HEAD never enable diagnostic capture; runtime On/Off and configuration prohibitions follow the [recorded userspace flows](./api.md#recorded-userspace-flows) contract.

`PATCH /api/v1/runtime/settings` can transiently adjust the supported log/DNS-log/flow limits and native log level, but cannot enable a disabled recorder. The merged settings take effect atomically after validation. An accepted explicit activation, including a no-op, restores the configured values, and a provider or network refresh preserves the overrides. Activation reset behavior is described in [native logs and runtime settings](./api.md#native-logs-and-runtime-settings).

### Configuration management trust boundary

Configuration metadata, validation and reload operations require a genuine JSON source snapshot captured at startup. Programmatic configs do not supply one.

- Reads return the accepted content and mask only declared listener-secret values. This covers duplicate and overridden declarations, and every other occurrence of the same value. Admitted anonymous loopback requests read the same data as bearer-authenticated requests.
- Credential-bearing sources stay read-only and retain original-byte hashes.
- Source `path` stays entry-directory-relative; `absolute_path` exposes the canonical absolute path.
- To make the main source editable, move credentials to a dedicated read-only include locally, then restart. The API cannot change or move API credentials, or alter native settings; both require a local edit and restart.

With `config_write: true`, every accepted noncredential include is writable, and ordinary `include` glob, ordering and no-match semantics remain unchanged. Accepted sources and their dependencies share one admission budget of 32 sources and 8 MiB, and a dependency referenced more than once is charged once per reference. HTTP JSON bodies stay capped at 64 KiB.

Reading a body and writing it are separate permissions. A credential-bearing source stays readable with its secrets masked, and its masked body cannot be written back. Selector writes, restricted Group PATCH, and main-source creation and deletion reuse the same source write permissions. Fixed members from automatic policies apply only at runtime and are never written back to a source.

To save a source, send its opaque source ID with an RFC 9110 `If-Match` header over the disk-content SHA-256, then run the real reload operation. The header accepts strong tags, a list or multiple field lines, or `*`. Weak tags never match. A successful write does not mean activation succeeded, and an editor that does not coordinate externally can still race the final check and rename. Restricted Group PATCH uses the same source transaction, but it requires the accepted group or config ETag, checked before writing and again before activation, with the source and its dependencies checked separately. That revision is not the disk hash. See [source safety and failure semantics](./api.md#accepted-configuration-and-reload-operations).

### Probe targets

Probe targets come only from accepted configuration. Resolution, IPv4-mapped IPv6 normalization and selected-IP pinning still apply. Callers cannot supply URLs, and probes do not follow redirects. Probes, geodata and shared downloads use configured targets without an address or port allowlist: whoever can write the configuration or control subscription content decides those targets, and provider content is trusted configuration.

`probe_allowed_cidrs` and `probe_allowed_ports` are removed. The JSON loader still accepts both keys, with one warning per key. Their values are ignored, the keys can be deleted, and neither key is serialized.

## `clash_api`

`experimental.clash_api` keeps its sing-box name but holds only the Clash modes that routing rules use. honk has no Clash API: startup, reload and `honk-box check` refuse every other non-default field in it with `"honk no longer has a Clash API: ..."`. Use [`native_api`](#native_api) instead, and switch modes with [`PUT /api/v1/x-honk/runtime/mode`](./api.md#connection-closing-mode-and-datapath-lifecycle). Fields that hold their default value are accepted.

| Key | Default | Meaning |
| --- | --- | --- |
| `default_mode` | `"Rule"` | Startup mode with the native API disabled. See [`clash_api.default_mode`](#clash_apidefault_mode). |
| `mode_list` | `[]` | Custom Clash modes after `Rule`, `Global` and `Direct`. See [`clash_api.mode_list`](#clash_apimode_list). |

### `clash_api.default_mode`

With the native API disabled, `default_mode` accepts `Rule`, `Global`, `Direct` or a [`mode_list`](#clash_apimode_list) entry, in any case. If `mode_list` is set, any other value fails validation with `unknown-clash-mode`. The mode is not saved: a restart starts in `default_mode`.

With the native API enabled, honk ignores `default_mode`. The mode is not saved either, starts at `Rule`, and returns to `Rule` on every accepted explicit activation, a no-op included, when the backend reset succeeds. It keeps its mode across a provider or network refresh. A reset failure after commit retains the previous mode, closes admission and returns `CommittedDegraded`. Native `Global` mode targets a stable node/group identity and fails closed if a refresh removes it. See [runtime mode](./api.md#connection-closing-mode-and-datapath-lifecycle).

### `clash_api.mode_list`

Declares custom Clash modes, as sing-box `clash_api` modes do. The effective list is `Rule`, `Global`, `Direct`, then the custom names in declaration order; the native API reports it as `mode_list` and accepts any entry. Built-in names in the list are skipped, so a copied Clash `mode-list` is accepted.

Without `mode_list`, the custom modes are the ones that `default_mode` and rules name, as in sing-box. With it, any other name is refused, which catches a misspelled one.

```json
{
  "experimental": {
    "clash_api": {
      "default_mode": "Rule",
      "mode_list": [
        "Google VPN",
        "AllowAds"
      ]
    }
  }
}
```

- Names are trimmed and compared ASCII case-insensitively; the API and logs use the declared spelling.
- A name is non-empty, at most 64 bytes and free of control characters (`invalid-clash-mode`), and unique ignoring case (`duplicate-clash-mode`). At most 61 custom names fit, 64 modes in total (`too-many-clash-modes`).
- A custom mode is rule-like: routing rules decide, and direct offload behaves as in `Rule`. Only rules with [`clash_mode(...)`](./routing.md#clash_mode) and DNS request rules with [`clash_mode(...)`](./dns.md#conditions) see the difference.
- `mode_list` is restart-required, like `default_mode`: a reload that changes the effective list is rejected.

## sing-box API service

A `services` entry of type `api` serves sing-box's gRPC control API, which the [sing-box dashboard](https://github.com/SagerNet/sing-box-dashboard) and other sing-box clients use. It speaks gRPC, gRPC-Web and gRPC-Web over WebSocket (the `grpc-websockets` subprotocol), and serves the dashboard at `/dashboard/`. It is independent of `experimental.native_api`. It needs the `sing_api` Cargo feature, which the releases do not include. A build without it refuses to start with such an entry.

```json
{
  "services": [
    {
      "type": "api",
      "listen": "127.0.0.1",
      "listen_port": 9095,
      "secret": "replace-with-a-long-random-value",
      "dashboard": true
    }
  ]
}
```

| Key | Default | Meaning |
| --- | --- | --- |
| `tag` | `"api"` | Name in the log. |
| `listen` | `"127.0.0.1"` | Numeric listen address. |
| `listen_port` | required | Listen port. `listen` may include it instead. |
| `secret` | `""` | Bearer token of every call. A non-loopback address requires one of at least 8 bytes. |
| `access_control_allow_origin` | `[]` | Origins of the web pages that may use the API, as one string or a list. One `*` stands for any text, as in `https://*.panel.example`. |
| `access_control_allow_private_network` | `false` | Tell browsers that a public site may reach the API on a private address. |
| `dashboard` | off | `true`, a folder, or the object below. |

Without a `secret`, only this machine may use the API, and only from a local page or one that `access_control_allow_origin` lists without `*`. sing-box answers every page there.

A WebSocket from a page that may not use the API is refused at the upgrade. The `secret` goes in the first message, as in sing-box; honk closes a socket that does not send it within 10 seconds, and answers nothing before it is checked. A request may be up to 64 KiB, less than sing-box's 4 MiB.

| `dashboard` key | Default | Meaning |
| --- | --- | --- |
| `enabled` | `false` | Serve the dashboard. |
| `path` | `"dashboard"` | Folder of the files. A relative path is below the state directory in `data_dir`. |
| `download_url` | sing-box dashboard | ZIP archive to download. |
| `http_client` | omitted | Tag of an `http_clients[]` entry, or an object with only `detour`. Without it, the routing rules decide. |
| `update_interval` | `"24h"` | Time between updates. |

honk downloads the dashboard into an empty or missing folder and updates only folders it downloaded, which contain an `.etag` file. Other folders are served as they are.

The API reports status, traffic, log lines, groups, outbounds, connections and the Clash mode. It selects outbounds, runs delay tests, changes the mode and closes connections. Connections are read at the interval the client asks for, so one that is shorter may not be listed. Other calls answer `UNIMPLEMENTED`, among them those for Tailscale, network tests and VPN clients. The service has no TLS of its own. Changing it requires a restart, and `--store db` refuses it.

## `cache_file`

| Key | Default | Meaning |
| --- | --- | --- |
| `enabled` | `Omitted` | Persist runtime state in the state db, `<data_dir>/state/honk.db`. See [`cache_file.enabled`](#cache_fileenabled). |
| `store_dns` | `false` | With `enabled: true`, also persist and restore DNS cache answers. See [`cache_file.store_dns`](#cache_filestore_dns). |

### `cache_file.enabled`

`enabled` selects which runtime-cache tables the state db keeps. Omitting the key keeps Selector choices and delay samples; `true` also allows `store_dns`; `false` keeps no runtime state.

Upgrade note: to keep DNS answers, set both `enabled: true` and `store_dns: true`. Explicit `false` disables these runtime-cache stores. It does not affect configuration, credential or subscription storage.

```json
{
  "experimental": {
    "cache_file": {
      "enabled": true
    }
  }
}
```

### `cache_file.store_dns`

With `enabled: true`, also persist and restore DNS cache answers. The default is `false`.

```json
{
  "experimental": {
    "cache_file": {
      "enabled": true,
      "store_dns": true
    }
  }
}
```

### Legacy keys

`path`, `cache_id` and `store_fakeip` are no longer settings. They still parse, emit a `legacy-cache-file` warning and have no effect, and SIGHUP accepts edits to them. `path` and `cache_id` are read once, to import a legacy `cache.db` (see [Upgrading from `cache.db`](#upgrading-from-cachedb)).

An omitted or empty `path` means `cache.db`, and an omitted `cache_id` means `""`, which leaves keys without a prefix.

### Persisted state

Unless `enabled` is `false`, honk keeps per-network (TCP and UDP) Selector choices and each node's last real delay sample in the state db, like mihomo's `store-selected`. Delay samples are written as one batch every minute. Restoration discards zero samples and samples older than 24 hours. Liveness is not restored.

When neither `--store db` nor `native_api.password_auth` is set, database failures have these outcomes:

- Corrupt database: after taking the instance lock, honk moves `honk.db` and `honk.db-wal` to `honk.db.corrupt` and `honk.db.corrupt-wal`, then starts a new file.
- Existing `honk.db.corrupt`: honk keeps both files and runs without persistence until one is removed.
- Unavailable, unsafe or reset-locked database: honk warns and runs without persistence. An unsafe database is not a private file owned by the honk user. A reset lock belongs to `honk-box admin reset`.

For an unsafe path, the `persistence_unavailable` degradation adds `rule` in addition to `reason`, with these values: `not_owner`, `group_or_other_bits`, `not_directory`, `not_file`, `symlink` or `identity_changed`. The log names the path and how to fix it.

A database from a newer honk or another program refuses startup in every mode. Moving it aside would destroy data only that program can read.

### Limits

A maintenance tick runs every 60 seconds. honk keeps a Selector choice only for a Selector group in the configuration, and a delay sample only for a configured node. It deletes a row whose group or node is missing at two consecutive ticks, so a reload that briefly drops one keeps its row. Each tick deletes delay samples older than 24 hours and expired DNS rows, and returns up to 1 MiB of freed pages to the filesystem. At most 4,096 DNS rows are kept. After each batch the earliest expiry is evicted first.

If startup opens the state db because `--store db`, `password_auth`, `store_subscribe` or `cache_file` needs it, these settings clear stored cache state:

| Startup setting | Tables emptied |
| --- | --- |
| `enabled: false` | Selector, delay, Clash-state and DNS |
| `enabled` unset | DNS |
| `store_dns: false` | DNS |

Startup without a state db leaves the file unchanged.

The state db file is capped at 112 MiB. Cache writes keep 24 MiB of it free for configuration revisions and subscription bodies. If a batch would leave more than 88 MiB in use, the writer first deletes DNS rows down to 2,048. If that is not enough, it rolls the batch back. Skipped DNS entries are counted as `budget_skipped`, not as written. The legacy `cache.db` import obeys the same budget: a copy that would pass it is not committed, and the next start tries again.

### DNS persistence

With `store_dns: true`, each answer is one `dns_answer` row holding an `HDNS` version-2 payload, keyed by the digest of its exact cache key. honk restores a row only while it is unexpired, and only when its key digest, canonical query wire, response wire identity and active DNS policy match. The exact key also preserves the ingress profile, request scope and operation, so an entry is never reused across different DNS contexts. An entry that encodes to more than 4 KiB is not persisted and is counted as `oversize`.

### Upgrading from `cache.db`

On the first start with a state db and `enabled` not `false`, honk imports the legacy `cache.db` that `path` names. An absolute path is used as written. A relative path prefers an existing path below `experimental.runtime.data_dir`, then below `/var/share/honk`, then relative to the original config directory.

Only keys under this instance's `cache_id` prefix are read. honk copies per-network Selector choices of Selector groups in the configuration, and delay samples newer than 24 hours of configured nodes. It does not copy the Clash mode or the Clash GLOBAL selection. Rows already in the state db win. Name-only Selector choices from older releases, DNS answers and FakeIP rows are not imported, so persisted DNS answers are refetched.

The import is recorded in the state db per file and `cache_id`, and it never repeats, even if an older binary recreates the file. Another `cache_id` can still import its own keys from a kept file.

honk leaves a `cache.db` in place with a warning when it is a symlink, is not a regular file owned by the honk user, is writable by other users, or cannot be read as a `cache.db`. The next start tries again. In db mode, the relative-path fallback uses the active revision's original entry directory, even when the current `-c` points elsewhere and is ignored for startup.

With an empty `cache_id`, honk then deletes `cache.db`, its `-wal` and `-shm`. Any `cache.db.corrupt-*` copies stay. With a non-empty `cache_id`, another instance may share the file, so honk keeps the file and logs one warning. An older binary started afterwards finds no `cache.db` and starts with empty runtime state.

## Related docs

- [API reference](./api.md)
- [NFQUEUE design](../design/nfqueue.md)
- [Global configuration reference](./global.md)

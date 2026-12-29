# DNS configuration reference

The top-level `dns` object in the JSON configuration configures DNS: named servers (`dns.servers[]`), request rules (`dns.rules[]`) and the request fallback (`dns.final`), response rules (`dns.response`), hosts, EDNS Client Subnet, cache, and the optional standalone listener. Omit `bind` to keep the standalone listener disabled.

## Example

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

## Fields

| Key | Default | Meaning |
| --- | --- | --- |
| `bind` | omitted (`""`) | Optional standalone DNS listener; an empty value disables only this listener. See [`bind`](#standalone-listener-bind). |
| `use_host` | omitted (no sources) | Hosts source: `true` or the path `/etc/hosts` reads standard hosts syntax, any other path reads an OxiDNS-compatible rule file, and an array of strings lists several sources in order. See [`use_host`](#hosts-snapshot-use_host). |
| `client_subnet` | omitted (`""`) | Optional EDNS Client Subnet preset for named servers: an IPv4 or IPv6 address or CIDR, `auto` or `auto(IPv4)`. See [`client_subnet`](#edns-client-subnet-client_subnet). |
| `servers[]` | omitted (one [`local`](#local-server) server tagged `default`; on Android, `udp` at `223.5.5.5:53`) | Named DNS servers; an explicit array replaces the built-in entry. See [Servers](#servers). |
| `rules[]` | omitted (no rules) | Ordered request rules; the first matching rule wins. See [DNS routing](#dns-routing). |
| `final` | omitted (`default`, or the first entry of an explicit `servers[]`) | Request fallback: a server tag, `reject`, or `as_is`. See [Request actions](#request-actions). |
| `response` | omitted (no rules; fallback `accept`) | Ordered response rules under `response.rules[]`, with `response.fallback` when none matches. See [Response actions](#response-actions). |
| `default_reject_rcode` | omitted (`REFUSED`) | Response code of `"action": "reject"` rules without their own `rcode`. See [Request actions](#request-actions). |
| `strategy` | omitted (`both`) | Address-family preference for lookups and upstream dialing: `both`, `prefer_ipv4`, `prefer_ipv6`, `ipv4_only` or `ipv6_only`. See [`strategy`](#strategy). |
| `cache.enabled` | omitted (`true`) | Enables positive and negative cache reads and writes. See [`cache.enabled`](#cacheenabled). |
| `cache.ttl` | omitted (`0`) | Fixed cache and wire TTL in seconds for every response except NODATA and failure codes; `0` uses the upstream's minimum TTL. See [`cache.ttl`](#cachettl). |
| `cache.stale_reply_ttl` | omitted (`0`) | A non-zero value serves an expired answer while the upstream fails, with this TTL in seconds; `0` serves none. See [`cache.stale_reply_ttl`](#cachestale_reply_ttl). |
| `cache.max_size` | omitted (`10000`) | Maximum number of cache entries, at most 100,000 (sing-box defaults to 1024); it also sets the per-shard byte budget. See [`cache.max_size`](#cachemax_size). |
| `fixed_domain_ttl` | omitted (empty object) | Per-domain positive and NODATA TTL overrides as a `{domain: seconds}` object; `0` disables caching for every response code. See [`fixed_domain_ttl`](#fixed_domain_ttl). |
| `disable_cache` | omitted (`false`) | `sing-box` option to disable DNS caching. |
| `disable_expire` | omitted (`false`) | `sing-box` option to disable DNS cache TTL expiration. Cached answers, including NXDOMAIN, are kept past their TTL. |
| `optimistic` | omitted (`false`) | Serves expired answers while the upstream fails; sets `cache.stale_reply_ttl` to `30` when it is zero. `sing-box` answers from the expired entry first; honk asks the upstream first. Also accepts the object form `{ "enabled": true, "timeout": "1d" }`; `timeout` has no effect and gives a warning. Cannot be combined with `disable_cache` or `disable_expire`. |
| `independent_cache` | omitted (`false`) | Deprecated `sing-box` option without effect: honk always caches per DNS server. Setting it logs a warning. |
| `cache_capacity` | omitted (`None`) | `sing-box` DNS cache capacity. It applies while `cache.max_size` has its default; a value below `1024` becomes `1024`, as in `sing-box`. |
| `reverse_mapping` | omitted (`false`) | A connection to an address that honk's DNS answered matches domain rules by the name asked for, while the TTL lasts. A sniffed name takes precedence. If several names share an address, the last one asked for counts. honk keeps 1024 addresses, as `sing-box` does. Traffic captured by the eBPF gateway matches this way without the key; the key adds the other inbounds. |
| `timeout` | omitted (`None`) | Optional `sing-box` default DNS query timeout duration string (e.g. `"5s"`). |

All keys are optional. `omitted` in the Default column marks a key you may leave out; the parenthesized text is its default value. See [Parsing rules](#parsing-rules) for accepted JSON types.

A SIGHUP reload rejects a change to the `bind` host, port or transport set as restart-required; see [`bind`](#standalone-listener-bind).

The userspace router (Windows, `tun` and server inbounds) resolves names through these servers. With no `dns` settings it falls back to the operating system's resolver when the default server fails. Once `dns` is configured, a failed, empty or rejected lookup fails the connection instead. Use a `"type": "local"` server to ask the operating system on purpose; `as_is` does so too, because a name lookup has no original DNS destination. A `detour` naming a `wireguard` or `masque` endpoint does not work here: honk warns at startup and those lookups fail. A `tailscale` server needs a build with the `tailscale` feature, which the Windows release has.

### TUN DNS hijack

A `tun` inbound answers DNS over UDP and TCP through these servers in two cases:

- Queries to the address after the interface address, for example `172.19.0.2` for `172.19.0.1/30`. This is always on. On Windows with `auto_route`, honk makes this address the adapter's DNS server, so the system's lookups go through honk.
- Queries to the destinations in the inbound's `dns_hijack`, a list of `any:53` or `ip:port`. `any:53` takes all port-53 traffic that enters the TUN.

A route rule with `"action": "hijack-dns"` adds `any:53` to the `tun` inbounds it covers. It covers all of them, or those in its `inbound` condition. Apart from `inbound`, the rule may only have `port`, `port_range`, `protocol` and `network` conditions that include DNS; a rule with others is ignored with a warning. Both UDP and TCP are hijacked, also when the rule names only `udp`. Hijacking comes before all route rules, wherever the rule stands in the list. DNS on other ports is not hijacked.

With `auto_redirect`, honk always answers IPv4 UDP port 53 of clients on the network, including queries to this host.

With a TUN, `local` and `dhcp` servers, `as_is` and the lookup of proxy host names ask the system's other DNS servers directly, because the system's resolver would send them back to honk. On Linux these are the servers in the system's resolver files, without the TUN and the systemd-resolved stub. On Windows they are the IPv4 DNS servers of the physical adapter. If there are none, these lookups fail. A `resolved` server, or a DNS forwarder on this host, still sends its own queries through the TUN, so do not combine one with `any:53`.

## Standalone listener (`bind`)

The standalone listener uses ordinary, unmarked sockets in the host network namespace. Disabling it does not disable transparent TCP/UDP port-53 interception, which follows [traffic-rule ownership](./routing.md#outbound-targets-and-must).

| Value | Result |
| --- | --- |
| `omitted` or `""` | No standalone listener. |
| Numeric `IP:port`, such as `127.0.0.1:1053` or `[::1]:1053` | UDP listener. |
| `udp://host:port` | UDP listener. |
| `tcp://host:port` | TCP listener. |
| `tcp+udp://host:port` | TCP and UDP listeners on the same address and port. |

A hostname requires a scheme, for example `udp://localhost:1053`. IPv6 literals use brackets. An empty host, as in `tcp+udp://:1053`, selects a wildcard address. Every form requires an explicit decimal `u16` port. Port `0` requests an ephemeral port; honk logs the selected address.

A bare hostname is invalid. The JSON loader also rejects userinfo, paths, queries, fragments, backslashes, IPv6 zone identifiers, malformed brackets, unsupported schemes, and out-of-range ports. For a hostname, honk tries addresses in system resolution order and uses the first address on which every requested transport binds. Binding is synchronous and all-or-nothing. Any failure closes the other selected sockets and fails startup.

Listener ownership is process-scoped. A SIGHUP reload accepts a semantically equivalent spelling but rejects any change to the host, port or transport set as restart-required. A wildcard or LAN-facing bind exposes an unauthenticated recursive resolver. Restrict source access with the host firewall and never publish it to an untrusted network.

Listening on `:53` does not preempt LAN traffic policy: non-`must` LAN TCP/UDP53 queries use transparent honk DNS even when dnsmasq or `dns.bind` owns the socket. Host-loopback and explicit native `direct` delivery with `"must": true` can still reach that ordinary listener; see the [listener matrix](../design/dns.md#dns-ownership-state-machine).

```json
{ "dns": { "bind": "tcp+udp://127.0.0.1:1053" } }
```

## Hosts snapshot (`use_host`)

`use_host` takes a boolean, one string, or an array of strings. `true` — or, inside the array, `true`, `yes`, `1` or `on` in any case — adds `/etc/hosts`. `false`, and the array entries `false`, `no`, `0`, `off` or an empty string, add nothing and do not remove earlier sources. Any other string is a path. `/etc/hosts`, whether added by `true` or written as a path, uses standard `IP canonical-name aliases...` syntax. Every other path is an OxiDNS-compatible `matcher target...` rule file. All sources are read once in declaration order and merged into one snapshot. A later source replaces an earlier definition of the same exact name or matcher. Duplicate source paths are loaded once.

```json
{ "dns": { "use_host": ["true", "false", "hosts.txt"] } }
```

An absolute path is used as written. Relative paths prefer an existing copy below the configured `data_dir`, then an existing `/var/share/honk` copy, then an existing working-directory path. A missing path still resolves below `data_dir`. The query path uses the resulting immutable snapshot and performs no file I/O.

Custom matchers are `full:example.com`, `domain:example.com`, `keyword:text`, and `regexp:pattern`. An unprefixed name is an exact match, like `full:`. `domain:` matches the name and all label-boundary subdomains. Matching precedence is exact, longest domain suffix, first matching regexp, then first matching keyword. Redefining the same matcher replaces its target. Full, domain, and keyword names are ASCII case-insensitive and normalize trailing dots. Regexps remain case-sensitive and run against the lowercase name without a trailing dot. Use `(?i)` when a regexp needs case-insensitive matching. Duplicate addresses are removed.

A rule file has one matcher followed by one or more IPv4/IPv6 addresses or exactly one alias hostname per line. `#` always starts a comment, and there is no quoting, so a matcher cannot contain whitespace or `#`. An example `hosts.txt`:

```text
full:api.example.com 192.0.2.10 2001:db8::10
domain:example.org 192.0.2.20
keyword:internal 192.0.2.30
regexp:^(foo|bar)\.example$ 192.0.2.40 # Shared address
```

After hard `ipv4_only`/`ipv6_only` filtering, a known IN-class A or AAAA name takes precedence over request rules (including `reject`), cache lookup, and upstream exchange. If an address entry has no address in the requested family, honk returns NOERROR/NODATA without querying an upstream. Other classes and qtypes continue through the normal pipeline. Local address records use a 60-second TTL and hosts answers bypass honk's DNS cache.

As a honk extension to the OxiDNS format, a rule may name exactly one domain instead of addresses. The name then becomes an alias of that domain:

```text
full:a.example b.example
domain:corp.example gateway.example
```

The target is normalized like a matcher name and must be a valid hostname. A rule that mixes names with addresses, names two domains, or aliases an exact name to itself is invalid. An A or AAAA query for an alias resolves the target with the same type through the whole pipeline: hosts, request rules, cache, upstream. The answer contains `CNAME` records from the queried name through any further aliases to the target. It then appends the target's CNAME and requested address records. Local alias CNAMEs and local address records use a 60-second TTL. Records from the target's answer retain the target's own TTL policy. The composed answer is uncached. The target lookup keeps the caller's cache policy, including an explicit cache bypass.

The derived target query requires exactly one question (`QD=1`), empty answer and authority sections (`AN=NS=0`), and either no additional records or exactly one OPT (`AR=0` or `1`). It replaces QNAME while preserving the transaction ID, all header flags, QTYPE and QCLASS. When present, the OPT keeps its exact class, TTL and option bytes, with its root owner encoded independently of the original question. Any other section shape fails before target I/O. honk does not strip records or fall back to querying the original name.

A target NODATA answers NOERROR with the CNAME chain only, and a target NXDOMAIN answers NXDOMAIN with the CNAME chain, as RFC 6604 specifies. Other full 12-bit response codes are returned without answer records. EDNS clients receive the full code, while a code that cannot be represented without EDNS becomes SERVFAIL without records. A failed target lookup fails the query. The composed answer preserves the final target response's `TC` bit, even when the composed packet fits within the client's size limit.

After all sources are merged, every alias target must reach a name that is not an alias within eight aliases. A loop or a longer chain is invalid, and the error names the matcher and target. Aliases also apply to hostnames honk resolves through its [node host hook](#node-server-hosts).

SIGHUP builds a new snapshot. Any unreadable source or invalid custom rule aborts startup. On reload the replacement generation fails before publication and the active generation remains in use.

## EDNS Client Subnet (`client_subnet`)

ECS reveals an approximate client network to upstream authoritative servers. Leave `client_subnet` empty unless CDN locality requires it. The setting applies only to named servers in `dns.servers[]`.

- Explicit value: an IPv4 address is a `/32` and an IPv6 address a `/128`; honk normalizes a CIDR to its network, so `203.0.113.7/24` sends `203.0.113.0/24` and `2001:db8::7/56` sends `2001:db8::/56`. Hostnames and ports fail the configuration.
- Automatic value: `auto` in any case sends bypass-marked UDP probes toward `1.1.1.1`, to destination ports `33434` through `33469`; `auto(IPv4)` changes only the target address. honk uses the route-selected local address when it is public. Otherwise, it checks at most 12 TTLs with three independent UDP flows per TTL and selects the first public ICMP hop. The result is always an IPv4 `/24`. Inference gives up after two seconds. The probe needs neither DNS nor an HTTP service.
- Refresh: startup, SIGHUP and route/link/address changes resolve a new immutable value for the replacement DNS generation. A bounded failure disables generated ECS for that generation.

To probe toward another target:

```json
{ "dns": { "client_subnet": "auto(9.9.9.9)" } }
```

honk never overrides client-supplied ECS, including `/0`. A client query carrying any EDNS option, ECS included, is neither cached nor coalesced. ECS that honk adds does not affect caching. For generated ECS:

- The resolved dial route applies after both explicit `detour` selection and ordinary traffic routing. Direct attempts, including `"detour": "direct"`, are eligible; attempts with a proxy leaf omit ECS.
- honk judges each UDP address retry separately. ECS from a failed direct attempt cannot reach a proxied retry.
- For an eligible named-server query without ECS, honk adds the configured option after cache/singleflight admission. It validates any echoed ECS and removes only its injected state before caching or replying.
- The effective prefix partitions DNS policy identity, so answers cannot cross a changed automatic prefix. `as_is` requests remain byte-for-byte unchanged.

## Servers

Each `dns.servers[]` entry is one named server: a `tag`, a `type`, and, for network types, a `server` host with an optional `server_port` and an optional `detour` naming the node or group the query is forced through:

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

Server tags preserve their spelling, and request and response rules reference them exactly: the JSON loader does not lowercase rule targets, so use lowercase tags (for example, `alidns`) and spell them the same way everywhere.

Whole-config validation checks every effective named request and response rule or fallback against the declared tags. It runs at startup and on reload. Parse-only loading APIs accept unresolved names for callers that do not validate the whole configuration. An explicit `servers[]` array replaces the built-in `default`: retain an entry tagged `default`, set `dns.final` to a declared tag, or use a terminal request fallback such as `reject` or `as_is`. A catch-all request rule does not waive fallback validation. When `servers[]` is explicit and `dns.final` is omitted, the fallback is the first entry's tag.

### Server types and defaults

| `type` | Runtime protocol | Default port / path |
| --- | --- | --- |
| `udp` | UDP, with TCP retry when the response has `TC` set | `53` |
| `tcp` | TCP DNS | `53` |
| `tls` | DNS over TLS (DoT) | `853` |
| `https` | DNS over HTTPS (DoH, HTTP/2); `path` sets the request path | `443`, path `/dns-query` |
| `h3` | DNS over HTTP/3 (DoH3); `path` sets the request path | `443`, path `/dns-query` |
| `quic` | DNS over QUIC (DoQ) | `853` |
| `tailscale` | In-memory Tailscale MagicDNS (A/AAAA/PTR/search suffix); `endpoint` names the instance, and honk also reads it from `server`. honk always applies the tailnet's search domains. `accept_default_resolvers: true` has no effect and gives a warning; see [Tailscale reference](./tailscale.md#magicdns) | — |
| `local` | The system's hosts file and nameservers; see [`local` server](#local-server) | — |
| `group` | Other servers, listed by tag in `servers`. `strategy` is `parallel` (default: ask all, take the first good answer), `fallback` (in order) or `round_robin` | — |
| `hosts` | Names from hosts files and `predefined`, without a network; see [`hosts` and `rcode` servers](#hosts-and-rcode-servers) | — |
| `rcode` | A fixed response code, without a network | — |

`server` is a hostname or IP literal without brackets or a port; the port goes in `server_port`. An IPv6 literal needs no brackets:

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

A hostname is looked up by the bootstrap resolver, or by the server that `domain_resolver` names:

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

The value is a server tag, or an object with `server` and an optional `strategy`, which replaces `dns.strategy` for this lookup. A named network server without a `detour` is dialed directly for it, also where `route.rules` would send it through a proxy. A server that needs its own answer fails validation. So do a `group` server, an undeclared tag, `rewrite_ttl` and `client_subnet`. After a failed lookup honk uses the last addresses for up to 10 minutes; without them the query fails. There is no fallback to the bootstrap resolver. Other server types ignore `domain_resolver` with a warning.

For TLS-based types (`tls`, `https`, `h3`, `quic`), `tls.server_name` sets SNI and certificate validation. `tls.insecure` accepts any certificate, and `tls.alpn` replaces the protocol names honk offers. `tls.server_name` defaults to the `server` hostname; an IP-literal endpoint needs an explicit `tls.server_name` when certificate validation requires a DNS name:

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

`tls.server_name` changes only SNI and certificate validation, so an IP-literal DoH server must still accept the IP as HTTP authority; the HTTP authority is the endpoint's host and port.

DoH and DoH3 default to `POST` requests with `application/dns-message`, and also support `"method": "GET"` (sending `?dns=<base64url>` queries) and custom HTTP `headers` (within the bounded header map contract; protocol-managed headers such as `host`, `content-type`, `content-length`, `accept`, and hop-by-hop headers are rejected).

There is no `fakeip` server type, unlike in `sing-box`: honk always returns real addresses. A configuration with one fails loading with an error that names it.

### `local` server

A `local` server reads `/etc/hosts` for A and AAAA queries. It forwards everything else to the nameservers in `/run/systemd/resolve/resolv.conf` or `/etc/resolv.conf`, over sockets that bypass honk's own port-53 interception. When neither file names a usable server, and always on Windows, the operating system's resolver answers. That resolver answers only A and AAAA queries; other types get an empty successful answer.

A loop is possible when the only nameserver runs on the same host, for example dnsmasq: honk may intercept that program's own queries on a bound WAN interface, or `bind` may be the address it listens on. In that case, configure an explicit server, or add a [`must` rule](./routing.md#outbound-targets-and-must) that sends the program's traffic to `direct`.

### `hosts` and `rcode` servers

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

A `hosts` server answers A and AAAA queries with a TTL of 600 seconds. A name it does not know, and any other query type, gets `NXDOMAIN`. A name that has only addresses of the other family gets an empty successful answer.

- `path` is one file or an array, in standard `IP name...` syntax. Without `path`, the system hosts file is read if it exists. A listed file that cannot be read fails the start or reload. A reload picks up changed files.
- `predefined` maps a name to one address, an array of addresses, or another name in the same table (a honk extension). It wins over the files. A loop, or a chain of more than eight names, fails the start or reload.
- [`use_host`](#hosts-snapshot-use_host) differs: it answers before the request rules and passes unknown names on.

An `rcode` server answers every query with `code` and no records. `code` takes the names listed under [Request actions](#request-actions) or sing-box's `success`, `format_error`, `server_failure`, `name_error`, `not_implemented` and `refused`. It defaults to `NOERROR`.

In a server group, `NOERROR` and `NXDOMAIN` settle the query, so members after such a `hosts` or `rcode` server are not asked. A group may contain other groups, up to four levels in all; sing-box allows no groups inside a group.

### Outbound selection

A server entry's `detour` forces the upstream through that node or group. `"detour": "direct"` dials directly without consulting traffic routing, and `"detour": "block"` fails every query. When the tag matches no node or group, or the group has no available node, the query fails. It does not fall back to direct. Without `detour`, honk resolves the upstream destination and applies the ordinary `route.rules` traffic rules. That route can still select a proxy leaf.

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

Traffic routing sees the upstream as a honk-originated flow. The flow carries the upstream hostname when there is one, the resolved IP and port, source `0.0.0.0:0`, and network `udp` for UDP, DoQ and DoH3 or `tcp` for TCP, DoT and DoH. A UDP upstream is routed as `udp` even when the selected proxy carries it as TCP-DNS.

| Protocol | Through a selected node/group |
| --- | --- |
| UDP (`udp`) | Carried as TCP-DNS through the outbound. |
| TCP | Supported through the outbound TCP stream. |
| DoT | Supported; TLS runs over the outbound TCP stream. |
| DoH | Supported; TLS and HTTP/2 run over the outbound TCP stream. |
| DoQ | Supported through the outbound's UDP-capable `PacketTransport`. |
| DoH3 | Supported through the outbound's UDP-capable `PacketTransport`. |

A group with an [`exit`](./groups.md#exit) carries TCP, DoT, DoH and proxied UDP upstreams over the route's TCP stream. DoQ and DoH3 filter out synthesized multi-hop routes before group selection. An eligible UDP-capable node, including a configured chain with UDP support or a route that collapses to one eligible node, can serve them. A selected `block` remains terminal.

## DNS routing

Request routing is the ordered `dns.rules[]` array with `dns.final` as fallback; response routing is `dns.response.rules[]` with `dns.response.fallback`. The first matching rule wins.

A request rule carries matcher fields plus either `server` (a server tag) or `action` (`reject`, `predefined` or `as_is`). The matcher fields are `domain` (exact), `domain_suffix`, `domain_keyword`, `domain_regex`, `source_ip_cidr`, `clash_mode`, `query_type`, `ip_version`, `network`, `port`, `preferred_by`, and `rule_set`; each takes one value or an array (`ip_version` takes one value). Values within one field are OR-ed, and different fields in one rule are AND-ed. `"invert": true` negates the rule's matcher fields as a whole.

A logical rule combines other rules: `{"type": "logical", "mode": "or", "rules": [...], "server": "<tag>"}`. `mode` is `and` or `or`. The inner rules carry only matcher fields, `invert` or another logical rule, and the outer rule has no matcher fields of its own.

Conditions that the flat fields cannot express — `subtag` matchers, per-condition negation, or mixing condition kinds with separate negation — use the explicit `conditions[]` form instead, with `action` as `"reject"`, `"as_is"`, or `{"upstream": "<tag>"}`. Each condition is an object with a `type` (`qname`, `qtype`, `sip`, `subtag`, `clash_mode`, `network`, `port`, `preferred_by`, `upstream`, `ip`, `rule_set`), an optional `"not": true`, and its matcher list; conditions are AND-ed and matchers within one condition are OR-ed. Response rules always use this `conditions[]` form, with `action` as `"accept"`, `"reject"`, or `{"upstream": "<tag>"}`.

Unknown QTYPE names in `query_type` fail loading; correct the name or use its numeric code. A key honk does not support in a rule or a condition also fails loading, and `honk-box check` prints it; keys that start with `_` are comments. A request rule without conditions fails too, because it would match every query: use `dns.final` for the default server. Matcher fields and `conditions[]` cannot be combined in one rule. An invalid `domain_regex` or `subtag` regexp and an empty source list pass JSON loading but fail startup or reload. Malformed networks in `source_ip_cidr` likewise fail validation of the whole configuration rather than dropping the rule.

### Conditions

| JSON field / condition | Scope | Meaning |
| --- | --- | --- |
| `domain_suffix: ["example.com"]`, or `qname` matchers `{"suffix": "example.com"}` | Request and response | Dot-boundary suffix match. |
| `domain_keyword: ["ads"]`, or `{"keyword": "ads"}` | Request and response | Substring match. |
| `domain: ["api.example.com"]`, or `{"full": "api.example.com"}` | Request and response | Exact domain match. |
| `domain_regex: ["..."]`, or `{"regex": "..."}` | Request and response | Rust regular expression match. |
| `rule_set: ["geosite-cn"]`, or a `rule_set` condition's `tags` | Request and response | Match any listed [`route.rule_set`](./routing.md#rule-sets) tag. |
| `query_type: [1, 28]`, or a `qtype` condition's `types` | Request and response | Match QTYPEs by numeric code or name. Recognized names are `A`, `AAAA`, `CNAME`, `MX`, `TXT`, `NS`, `PTR`, `SOA`, `SRV`, `HTTPS`, `SVCB`, `ANY`, and `*`. `*` is an alias for `ANY` (255), not a wildcard. |
| `source_ip_cidr: ["192.168.50.1", "100.64.0.0/10"]`, or a `sip` condition's `cidrs` | Request only | Match the logical client source against any listed IP host or CIDR. |
| `ip_version: 4` | Request only | Match A queries for `4` and AAAA queries for `6`; other types never match. |
| `network: "udp"`, or a `network` condition's `networks` | Request only | Match the transport the client used: `udp` or `tcp`. |
| `port: 53`, or a `port` condition's `ports` | Request only | Match the port the client sent an intercepted query to. Queries to `dns.bind` have none. |
| `preferred_by: ["ts"]`, or a `preferred_by` condition's `names` | Request only | Match the names a listed DNS server knows itself. The value is a server tag of type `tailscale` (the tailnet's names, including short ones, while it is connected), `hosts` (names in `predefined` or its files) or `local` (names in the system's hosts file). Any other type or an unknown tag fails validation. |
| `clash_mode: ["Rule", "Google VPN"]`, or a `clash_mode` condition's `names` | Request only | Match the active Clash mode; names follow routing [`clash_mode`](./routing.md#clash_mode). |
| a `subtag` condition's `tags`: `[{"exact": "MyAirport"}, {"keyword": "Air"}, {"regex": "^Paid"}]` | Request only | Match the subscription tags of a [node server host](#node-server-hosts) lookup: exact, keyword or regex, case-sensitive. |
| an `upstream` condition's `names` | Response only | Match the server tag that produced the current response. Names compare exactly. |
| an `ip` condition's `cidrs` | Response only | Match when any answer IP belongs to a listed CIDR. |

Domain matchers run against the lowercase query name without a trailing dot. `domain` and `domain_suffix` patterns are lowercased, but a trailing dot in a pattern is kept and never matches. `domain_keyword` and `domain_regex` patterns are case-sensitive; write them in lowercase or add `(?i)`.

Regexp values are plain JSON strings, so parentheses need no quoting (JSON string escaping still applies):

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

A `subtag` matcher object selects its kind explicitly: `{"exact": "keyword: Air"}` matches the tag `keyword: Air`, while `{"keyword": "Air"}` matches any tag containing `Air`.

For transparent port-53 and `dns.bind` ingress, the logical source is the socket peer. DNS resolution for an admitted TCP/UDP flow uses that flow's client address. Internal, bootstrap, prefetch, and Clash API queries have no logical source. An unknown source makes both positive and negated source conditions false, so request routing continues to the next rule or fallback; `network` and `port` conditions work the same way, and `invert` cannot turn an unknown fact into a match. Only transparent port-53 queries have a known `port`; `dns.bind` queries and those a `tun` inbound redirects do not. A DNS query carries no inbound or process, so `inbound` and `process_name` fail loading. Source conditions are not valid in response routing.

Source and answer-IP conditions share one IP-or-CIDR decoder in the internal model. Bare IPv4 and IPv6 addresses mean `/32` and `/128`. CIDR host bits are truncated. Malformed networks fail validation instead of silently dropping the rule. Equivalent network spellings use the same policy identity without reordering or deduplicating arguments.

Every request, internal and Clash API queries included, sees the mode the datapath last published. A cached answer is reused after a mode switch until it expires, as in sing-box.

### Node server hosts

Node server hosts resolve through the configured `route.default_domain_resolver`, then `/etc/hosts` and the system nameserver, not through DNS routing. A request rule containing a `subtag` condition instead claims the server hosts, including XHTTP download hosts, of nodes from matching subscriptions:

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

- A chain has no server hostname of its own. Its physical hops keep their own subscription tags.
- Only `subtag` rules are evaluated for node hosts; ordinary rules, the fallback and unmatched hosts still use the bootstrap resolver. Other queries carry no subscription, so positive and negated `subtag` conditions are false for them.
- A claimed lookup queries only the selected upstream, honors `strategy` and `use_host`, and skips the cache and response rules. It never falls back, so its failure fails the physical node or probe connection.
- A claim applies to the hostname. It is not an end-to-end policy for the download destination. A download's preliminary URL lookup for routing is best effort; proxied URL domains are still resolved by the proxy, while that proxy's own node-server lookup obeys the rule. Downloads using an explicit bootstrap resolver bypass the hook.
- Tags attach to the hostname, not the node. Nodes from different subscriptions that share a hostname share the union of their tags, so the first matching rule picks one upstream for that hostname.
- The rule may combine only with `qname` conditions and must select a server whose every declaration sets `"detour": "direct"`. Otherwise validation fails with `subtag-dns-condition`, `subtag-dns-action` or `subtag-dns-upstream-route`.
- ECH discovery and the offline `delay` subcommand still use the bootstrap resolver. So does an upstream's own hostname without a `domain_resolver`.
- A host matching a `use_host` [alias](#hosts-snapshot-use_host) resolves to its target instead. If the alias chain ends at an address entry, it resolves to those addresses. Otherwise it resolves as a node host with that name would: through a `subtag` rule claiming the target, or else bootstrap. A direct address entry matching the original hostname does not claim it through this hook. An address entry at the end of an alias chain is used. Every claimed lookup, including a local address result or a bootstrap target, obeys DNS runtime admission and cancellation. Once the target/subtag path is selected, its failure is authoritative. A reload that removes the alias before the lookup runs resolves the original host as if it had no alias.
- Aliases are matched against every hostname that reaches the bootstrap resolver, not only node server hosts. That includes the URL host of a subscription, geodata or external UI download that names no explicit bootstrap resolver. It also includes a SOCKS5 node's UDP relay host, and the bootstrap fallback of health checks, latency tests, connectivity probes and internal name resolution. DNS upstream hostnames and ECH discovery do not reach the hook.
- Each DNS generation precomputes node-host policy outcomes, including nonmatching hosts, from the subscription tags and ordered rules. Native flow traces report `partial` with `not_instrumented` when consuming these outcomes. The node-host rule decision is not captured.

#### `domain_resolver`

A proxy outbound's `domain_resolver` sends the lookup of its server names, including XHTTP download hosts, to one DNS server, as in sing-box. [`override_dialer`](./subscription.md#override_dialer) sets it for every node of a provider. The value is a server tag, or an object with `server` and an optional `strategy`, which replaces `dns.strategy` for this lookup.

- The server must be in `dns.servers`. `hosts`, `rcode`, `group` and `tailscale` servers are refused. A server with a `detour` is asked through it. If every way through the `detour` needs this answer first, validation fails. If only the node picked at that moment does, or the group takes members from a filter or a provider, the lookup fails, for some protocols only after the connect timeout. A server without a `detour` is always dialed directly for these lookups, also where `route.rules` would send it through a proxy.
- Answers are not cached, so `disable_cache` changes nothing. `rewrite_ttl` and `client_subnet` are refused.
- It comes before `subtag` rules and after `use_host` aliases. A failed lookup fails the connection; there is no fallback.
- It applies to the hostname. If nodes with the same server name have different values, honk warns and uses the first. A node without `domain_resolver` that shares the name uses it too.
- honk ignores a `domain_resolver` inside a subscription body, because it names a server of the provider's own configuration. Use `override_dialer`. The offline `delay` subcommand ignores the key too.
- With a `detour` or an exit group, the previous hop resolves the server name, so `domain_resolver` is not used.

### Request actions

| Action | Result |
| --- | --- |
| `"server": "<tag>"` | Query that named server. |
| `"action": "reject"` | Answer `dns.default_reject_rcode` without records; `REFUSED` when unset. |
| `"action": "reject", "rcode": "NXDOMAIN"` | Answer this code without records: `NOERROR`, `FORMERR`, `SERVFAIL`, `NXDOMAIN`, `NOTIMP` or `REFUSED`. |
| `"action": "reject", "method": "drop"` | Send no answer. A TCP client's connection is closed. |
| `"action": "predefined"` | Answer `rcode`, `NOERROR` by default, without records. `answer`, `ns` and `extra` fail loading; use a `hosts` server for addresses. |
| `"action": "as_is"` | Create a new query to the intercepted original DNS destination using honk-originated sockets, not the client's network source IP/port. A transparent query preserves its ingress transport; UDP retries the same destination over TCP when the response has `TC` set. A standalone query has no original destination and fails instead of recursing into the listener. |
| `dns.final`: `"<tag>"`, `"reject"` or `"as_is"` | Action used when no request rule matches; default is the `default` server, or the first explicit `servers[]` entry. |

A source-aware lookup made for an admitted flow carries no intercepted DNS-server destination. If its request policy selects `as_is`, resolution fails closed; it never falls through to the compatibility/default upstream.

Native `direct` bypass with `"must": true` differs from `as_is` re-querying; see [DNS source/NAT and projection caveats](../design/dns.md#ingress-paths).

### Response actions

| Action | Result |
| --- | --- |
| `"action": "accept"` | Return the current response. |
| `"action": "reject"` | Replace the current response with an empty successful response. |
| `"action": {"upstream": "<tag>"}` | Re-query through the named server, then evaluate response routing again. |
| `dns.response.fallback`: `"accept"`, `"reject"` or `{"upstream": "<tag>"}` | Verdict or named server used when no response rule matches; default is `accept`. |

NXDOMAIN and SERVFAIL skip response rules and fallback. When the upstream exchange fails or returns SERVFAIL for a cacheable query, honk serves a retained [expired answer](#cache-and-fixed-ttl) instead if one exists and serve-stale is on. A local packet refusal never does.

A response traversal allows at most three upstreams, including the initial upstream. The planner rejects a fourth exchange and any re-query cycle.

## Address-family strategy

### `strategy`

`dns.strategy` sets the address-family preference for eligible A and AAAA lookups.

| `strategy` | Internal strategy | Behavior |
| --- | --- | --- |
| omitted, `"both"` or `"as_is"` | `both` | Look up both families, IPv4 first. |
| `"prefer_ipv4"` | `prefer_ipv4` | Look up both families and try IPv4 first. |
| `"prefer_ipv6"` | `prefer_ipv6` | Look up both families and try IPv6 first. |
| `"ipv4_only"` | `ipv4_only` | Query and dial only IPv4 for upstream hostnames; hard family filtering for lookups. |
| `"ipv6_only"` | `ipv6_only` | Query and dial only IPv6 for upstream hostnames; hard family filtering for lookups. |

The default is `both`. The spellings `preferipv4`, `preferipv6`, `ipv4only` and `ipv6only` are accepted as aliases in the internal model.

```json
{ "dns": { "strategy": "prefer_ipv4" } }
```

### Effect on client queries

`prefer_ipv4` and `prefer_ipv6` only order the addresses of honk's own lookups and dials, as in sing-box. A client's A or AAAA query always gets the upstream's answer.

`ipv4_only` and `ipv6_only` answer queries for the other family without records. They also hide that family's address hints (`ipv6hint` or `ipv4hint`) in HTTPS and SVCB answers: the hint becomes a zeroed private-use parameter, which clients ignore.

### Bootstrap dial order

The same strategy controls upstream bootstrap queries and dial order for an upstream hostname. Domain-upstream bootstrap addresses are cached per DNS generation (TTL clamped to 30–300 seconds, with stale fallback and invalidation on network changes or full DNS cache flush; see [upstream bootstrap resolution and caching](../design/dns.md#upstream-bootstrap-resolution-and-caching)). `both` and `prefer_ipv4` dial IPv4 first; `prefer_ipv6` dials IPv6 first. Within each family, honk promotes the most recently succeeded address without overriding the preferred family. TCP, DoT, DoH, DoQ, DoH3, and proxied DNS try subsequent addresses after a failed dial. Direct UDP uses its one retry for the other family before another address in the same family, then reuses the successful socket. The `ipv4_only` and `ipv6_only` strategies query and dial only that family for upstream hostnames.

## Cache and fixed TTL

### `cache.enabled`

Enables positive and negative cache reads and writes. Defaults to `true`; with `false`, replies keep upstream TTLs.

```json
{ "dns": { "cache": { "enabled": false } } }
```

### `cache.ttl`

Sets the cache lifetime and the returned RR TTLs for every response except NODATA and failure codes such as NXDOMAIN, SERVFAIL and REFUSED; those follow [Negative answers](#negative-answers). Defaults to `0`, which uses the upstream's minimum TTL. The value is a JSON number of seconds.

```json
{ "dns": { "cache": { "ttl": 600 } } }
```

### `cache.stale_reply_ttl`

Turns on serve-stale and sets the TTL of the expired answers. A non-zero value replaces every non-OPT RR TTL. Defaults to `0`: no expired answer is served, and the client sees the upstream's failure.

```json
{ "dns": { "cache": { "stale_reply_ttl": 30 } } }
```

### `cache.max_size`

Sets the maximum number of cache entries and the per-shard answer-byte budget. Defaults to `10000`. The entry limit is divided across at most 16 shards, and each shard's budget is `max(entry capacity × 1 KiB, 65,535 bytes)`. honk evicts LRU entries until both limits hold. Individual answers over 65,535 bytes are not cached. Values above 100,000 clamp to 100,000 and `0` clamps to one entry, each with a warning.

```json
{ "dns": { "cache": { "max_size": 20000 } } }
```

### `fixed_domain_ttl`

Overrides the positive and NODATA TTL for one domain, applied before `cache.ttl`. Empty by default. `0` disables caching for every response code, including NXDOMAIN and SERVFAIL. Keys match one exact name, written in lowercase without a trailing dot, and they do not cover subdomains.

For example, `www.example.com` needs its own entry:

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

Each fixed TTL is an unsigned 32-bit JSON number of seconds, including `0` and `4294967295`.

### Cache entries and expiry

Request routing runs before cache lookup. Clients share a cache entry only when their queries are identical apart from the transaction ID. The queries must also arrive through the same ingress type and select the same DNS policy and the same upstream or `as_is` destination. The raw client source is not part of the key.

honk drops Additional records about other names before it routes, caches or returns a response. It keeps OPT, and A and AAAA records whose owner is a queried name or a name below it. An upstream therefore cannot place addresses for an unrelated domain in the cache or in a client's reply.

Without a `cache.ttl` or `fixed_domain_ttl` override, a positive NOERROR answer uses the minimum TTL across all non-OPT answer, authority, and additional records. A cached answer has every non-OPT record TTL rewritten to that minimum. If any such TTL is zero, honk does not cache the response and supersedes the exact cache slot. That prevents either an old address or an older negative from returning. A nonzero configured or fixed TTL still overrides that zero.

honk rewrites reply TTLs only for a response it caches. An uncacheable query or `"cache": {"enabled": false}` leaves upstream TTLs unchanged. Failure codes never follow `cache.ttl`; see [Negative answers](#negative-answers).

Cache lifetime selection uses the original upstream answer's class, response code, and TTL even when response-policy `reject` replaces the reply with synthetic NOERROR. A rejected REFUSED is therefore not cached. A rejected positive NOERROR uses its original TTLs when no configured or fixed override applies.

A cache hit returns the remaining lifetime as the TTL of every record. An entry that `disable_expire` keeps past its lifetime returns its original TTL. Supersession affects memory only. It does not delete a saved persistence row.

### Negative answers

NXDOMAIN is cached for `min(SOA TTL, SOA MINIMUM, 300)` seconds. Missing SOA or a zero SOA lifetime prevents caching and removes the existing positive and negative values for the exact cache key, so an old address cannot return as stale. A foreground result replaces whichever publication is present. A refresh removes only the revision it started from. `"fixed_domain_ttl": {"<domain>": 0}` prevents caching without removing an existing entry. SERVFAIL and every other failure code, such as REFUSED, are never cached and leave existing entries alone.

NODATA here means NOERROR with no answer records (`ANCOUNT=0`). A nonempty answer, including a CNAME/DNAME-only answer, remains positive. NODATA retains its full wire response in the positive slot for `min(SOA TTL, SOA MINIMUM, 300)` seconds. A nonzero `fixed_domain_ttl` takes precedence over both SOA and the cap, including when SOA is absent. Without that override, missing SOA or zero lifetime supersedes the exact slot without caching, just as for NXDOMAIN.

Cached NODATA remains eligible for serve-stale. The stale rewrite changes the SOA record TTL, not SOA MINIMUM. A response-policy `reject` applied to upstream NODATA produces an empty NOERROR wire. Its cache lifetime follows the same TTL rules using the rejected answer's SOA, not the synthetic wire. Subsequent requests reuse the synthetic response for that lifetime.

### Serve-stale and refresh

With `cache.stale_reply_ttl` or `optimistic` set, expired answers, including cached NODATA, stay available for serve-stale for one hour unless evicted. `cache.stale_reply_ttl` sets the reply TTL, not this window. A cache hit with at most `max(original TTL / 10, 1)` seconds left starts one background refresh.

### Routing projection

Disabling cache retention does not disable DNS routing projection. An accepted uncacheable positive answer (including a `fixed_domain_ttl` of `0`) uses the minimum positive non-OPT wire TTL for projection, falling back to 60 seconds when all such TTLs are zero. This does not rewrite the reply or make it cacheable. Cache-hit remaining lifetimes and served-stale lifetimes are unchanged.

## Parsing rules

The `dns` object is plain JSON: strings are double-quoted, numbers are JSON numbers, and `cache.enabled` is a JSON boolean (`true`/`false` — the legacy spellings `yes`/`on`/`1` are not booleans here). `use_host` additionally accepts the string spellings listed under [`use_host`](#hosts-snapshot-use_host). Server entries reject unknown fields. A request rule must carry `server` or `action`; a rule with neither fails loading.

`hosts_file` was removed; use `use_host` paths instead.

## Migration from the legacy `.dae` format

The legacy `.dae` DSL parser has been removed; there is no automatic conversion of an old `.dae` file. Rewrite the DNS section as the JSON `dns` object described above: `upstream` entries become `dns.servers[]` (`name: 'udp://host:port' -> tag` becomes `{"tag": "name", "type": "udp", "server": "host", "server_port": port, "detour": "tag"}`), request rules become `dns.rules[]` with `dns.final` as the fallback, and response rules become `dns.response.rules[]` with `dns.response.fallback`. The flat legacy `routing.rules`/`fallback` compatibility fields are likewise not read from JSON; express them as `dns.rules[]` and `dns.final`.

See the [legacy format removal stub](./dialect.md) and the [configuration guide](../configuration.md) for the overall JSON layout.

## Related docs

- [DNS design](../design/dns.md)
- [Experimental reference (`store_dns`)](./experimental.md)
- [Global reference](./global.md)

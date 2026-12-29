# Group reference

A group is an entry in the top-level `outbounds` array whose `type` is a group policy (`selector`, `urltest`, `loadbalance`, `fallback` or `score`), with a `tag`, members (see [Filter resolution](#filter-resolution)), and an optional `final`. A configuration may define at most 250 top-level user groups; higher routing ordinals are reserved by the ABI.

The JSON keys are the ones in the table below. `honk-box check` rejects any other key; `honk-box run` ignores it, so a group that names its members in an unknown key has no members. honk logs a warning when a group has no members and no `final`.

```json
{
  "outbounds": [
    {
      "tag": "hk",
      "type": "urltest",
      "providers": ["airport"],
      "filter": "HK|^Hong Kong ",
      "url": "https://probe.example:8443/check,192.0.2.10,2001:db8::10",
      "icon": "https://example.com/icon.svg",
      "tolerance": 50,
      "idle_timeout": 1800,
      "interrupt_exist_connections": true,
      "final": "direct"
    },
    {
      "tag": "proxy",
      "type": "selector",
      "outbounds": ["hk", "backup"],
      "default": "hk",
      "final": "direct"
    }
  ]
}
```

## Fields

| Key | Default | Meaning |
| --- | --- | --- |
| `tag` | required | Group tag used as an outbound in routing and APIs; the internal field is `name`. |
| `type` | required | Member-selection policy; accepted values are in [Policies](#policies). |
| `strategy` | `round-robin` | Load-balance selection strategy for `loadbalance` groups: `round-robin` (default; alias `round_robin`) or `consistent-hashing` (alias `consistent_hashing`, hashes the target's registrable domain or IP via FNV-1a 64 + Jump Consistent Hash). Ignored by other policies. |
| `outbounds` | `[]` | Names of nodes and groups, in order. An explicit empty array is rejected unless another key supplies members. |
| `filter` (alias `include`) | `null` | [Regular expression](https://docs.rs/regex/latest/regex/#syntax); adds every node whose name matches. |
| `exclude_filter` (alias `exclude`) | `null` | Regular expression; leaves out nodes whose name matches. Does not affect names listed in `outbounds`. |
| `providers` | `[]` | Subscription tags; adds the nodes of these subscriptions. |
| `use_all_providers` | `false` | Adds the nodes of every subscription. |
| `groups` | `[]` | Names of nested groups; the same as naming them in `outbounds`. |
| `default` | `null` | Initial or fallback member tag for `selector`. |
| `final` | `null` | Target used when the policy has no eligible selection; see [`final`](#final). |
| `exit` | `null` | Experimental. Append one [supported proxy hop](./nodes.md#proxy-chains) to the selected path. VLESS TCP multiplexing and hostname-based ECH discovery are unavailable on that hop. See [UDP path requirements](#udp-through-an-exit). An explicit `block` remains terminal. |
| `url` | `null` | Per-group TCP health-check target for non-Selector policies; see [`url`](#url). |
| `tolerance` | `50` | URLTest switch threshold in milliseconds; see [`tolerance`](#tolerance). |
| `idle_timeout` | `null` | Seconds without a selection after which a group pauses member probes; see [`idle_timeout`](#idle_timeout). |
| `interrupt_exist_connections` | `false` | Closes affected live transports when the selection changes; see [`interrupt_exist_connections`](#interrupt_exist_connections). |
| `icon` | `null` | Group icon served by native group reads; see [`icon`](#icon). |
| `interval` | `null` | Time between health checks of the members, such as `"3m"`. `null` and `0` use the [global interval](./experimental.md). See [`interval`](#interval). |

This page distinguishes three terms: a health check is the check a proxy group performs periodically; a delay test is triggered on demand through an API or the UI; a probe is a single measurement, and health checks and delay tests both consist of probes.

### final

Target used when the group's policy has no eligible selection, including when the group is nested.

The value is a node, a group, `direct`, or `block`. The default is `null`: no final target is configured. The internal field is `final_outbound`.

An unknown target rejects the configuration at startup or reload with `invalid-group-final-target`. Final nodes remain health-gated. A final path that loops back selects nothing and never falls back to `direct`.

### Strict member selector validation

- Invalid `filter` or `exclude_filter` regular expressions fail validation with `invalid-group-filter-regex` at `groups[n].filter` or `groups[n].exclude_filter`.
- Unknown literal entries in `outbounds` (matching no assembled node name/UUID, group tag, tailscale instance, or builtin `direct`/`block`/`dns`) fail assembled validation with `invalid-group-outbound-reference` at `groups[n].outbounds[m]`.

```json
{
  "outbounds": [
    { "tag": "hk", "type": "selector", "filter": "HK", "final": "direct" }
  ]
}
```

### url

Per-group TCP health-check target for non-Selector policies.

The value is an HTTP(S) URL; a target without a scheme uses HTTP. Comma-separated entries after the URL are literal IPv4 or IPv6 addresses on the URL's port, tried before the addresses DNS returns, and invalid entries are ignored.

The default is `null`.

Do not set it on a Selector: honk logs a warning and never probes the URL. The Selector still reads that URL's health for TCP, and an unprobed URL counts as healthy, so TCP health stops gating the group. The key does not affect UDP.

```json
{
  "outbounds": [
    { "tag": "hk", "type": "urltest", "filter": "HK",
      "url": "https://probe.example:8443/check,192.0.2.10,2001:db8::10" }
  ]
}
```

### tolerance

Milliseconds by which another URLTest member must be faster before the group switches to it.

The value is a plain JSON integer number of milliseconds: write `"tolerance": 50`, not `"50ms"`. The effective minimum is 1 ms.

The default is `50`: without an explicit value, a URLTest group inherits the global `check_tolerance` setting.

A URLTest group keeps its current member until another member is faster by more than `max(tolerance, 1 ms)`. A current member without a fresh measurement or with recent failures gets no such hold.

```json
{
  "outbounds": [
    { "tag": "hk", "type": "urltest", "filter": "HK", "tolerance": 50 }
  ]
}
```

### idle_timeout

Seconds without a selection after which a group pauses member probes. The behavior corresponds to Clash's `lazy`.

The value is a number of seconds or a duration string such as `"30m"`. `"idle_timeout": 0` keeps the group idle between selections without triggering per-selection wake-up probes; it does not time out connections.

The default is `null`, and honk then uses 1800 seconds.

An automatic group is idle until its first selection and again after `idle_timeout` seconds without one. Periodic probes of its direct members pause while it is idle and resume on the next unpinned selection (traversed automatic subgroups wake on use). An active `Selector` or a manually pinned automatic group (on its pinned network) never wakes unselected direct members or unselected subgroups; only a Selector's current TCP and UDP picks, a manually pinned automatic-group member (including its custom `url`), and a non-builtin `final` node keep periodic probes while their groups are idle, and changing a selection or pin onto a suspended node probes it immediately. A node pauses periodic probes whenever every automatic group owning it is idle and no group holds it fixed; between full cycles, suspended nodes are recovered only when an owning idle automatic group has no alive member left on TCP, data UDP, or its custom `url`.

```json
{
  "outbounds": [
    { "tag": "hk", "type": "urltest", "filter": "HK", "idle_timeout": 1800 }
  ]
}
```

### interval

How often the members of the group are checked, as in a sing-box `urltest`. The value is a number of seconds or a duration string such as `"3m"`. It also covers the members of nested groups. The default is `null`: the group uses the global `check_interval_secs`, which is 30 seconds.

- A node in several groups is checked at the shortest of their intervals. A `selector` without an `interval` does not count.
- With a [`url`](#url), the interval also applies to the checks of that target.
- A failed check is repeated within the global interval, and a dead node is retried on its own schedule, so a long interval does not delay either.
- A check can run up to half a cycle early or late. A cycle lasts as long as the shortest interval in the configuration, the global one included.
- A [`score`](#score-policy) group ignores `interval` with a warning, because its evidence windows follow the global interval.

### interrupt_exist_connections

Selection changes close affected live userspace transports, using captured group identities and network.

The value is a JSON boolean, `true` or `false`.

The default is `false`.

Interruption retires transports rather than removing tracking, and shared UDP carriers keep unaffected views. LoadBalance rotation never closes connections. Only networks whose selection actually changed are interrupted, matched by the group path captured from existing traffic rather than inferred from the current leaf list. In the userspace router (Windows and `tun`) and for server inbounds, this covers TCP connections and UDP sessions; the next packet of a closed UDP session opens a new one.

```json
{
  "outbounds": [
    { "tag": "hk", "type": "selector", "filter": "HK",
      "interrupt_exist_connections": true }
  ]
}
```

### icon

Group icon served by native group reads.

The value is an absolute HTTP(S) URL with a host and no credentials, or a data URI. It is at most 2048 characters and contains no whitespace.

The default is `null`.

A value outside this form rejects the configuration. Native group reads mask listener-secret values of at least 8 bytes and never guess an icon.

```json
{
  "outbounds": [
    { "tag": "hk", "type": "selector", "filter": "HK",
      "icon": "https://example.com/icon.svg" }
  ]
}
```

## Policies

| `type` value | Behavior |
| --- | --- |
| `selector` | For TCP and UDP independently, the group uses that network's runtime choice, then `default`, then the first existing member before health filtering. Health never replaces a valid choice with a sibling. The choice may be a direct node or nested group. |
| `urltest` | Selects the alive member with the lowest halving moving average `(prev + sample) / 2`; members with recent unrecovered failures rank after all others. `tolerance` limits switching. TCP and UDP selections are independent. |
| `loadbalance` | Distributes across alive members in member order. With the default `strategy: "round-robin"`, it rotates using independent counters per group and TCP/UDP network (consecutive connections to one destination leave through different nodes, which can break session-pinned services; use `consistent-hashing`, `urltest` or `score` when sessions must persist). With `strategy: "consistent-hashing"`, it maps the target's registrable domain or IP via Jump Consistent Hash so subdomains share a backend when available, falling back to round-robin if no target context is present. |
| `fallback` | Pins the first alive member in member order independently for TCP and UDP; recovery of an earlier member does not immediately fail back. For userspace inbounds (every inbound except `ebpf`), a failed TCP dial tries the other proxy members in order at once. The pin stays until health checks or repeated failures exclude the member, and only then can a `direct` member take over. |
| `score` | Always compiled; chooses one alive member using observed reliability, fresh target quality and bounded validation. TCP/UDP and target IPv4/IPv6 evidence remain separate. |

Write the `type` value in lowercase. `roundrobin` is accepted for `loadbalance`. Any other value is read as a node protocol, so an unknown policy is an error.

Direct members come first: the names in `outbounds` in the order written, then the nodes added by `filter`, `providers` or `use_all_providers` in the order of the node list. Nested groups follow all direct members, in the order written. This order decides the Selector's first member, Fallback preference and LoadBalance rotation.

To prefer nodes in a fixed order, list them in `outbounds`. To put a group before a node, wrap the node in its own group:

```json
{
  "outbounds": [
    { "tag": "hk", "type": "urltest", "filter": "HK" },
    { "tag": "backup-only", "type": "selector", "outbounds": ["backup"] },
    { "tag": "preferred", "type": "fallback", "outbounds": ["hk", "backup-only"] }
  ]
}
```

TCP ranks by TCP probe latency, or by the group's `url` probes when set. UDP ranks by data UDP probe latency, then DNS UDP; a member without UDP measurements ranks last instead of borrowing its TCP latency. `url` does not affect UDP. Until any member has a UDP measurement, UDP reuses the group's TCP choice.

Only missing or no-longer-member choices fall through to `default` or the first declared member. An existing chosen member without an eligible leaf does not fall back to a sibling, on either TCP or UDP: the only continuations are an explicit `final` or the same-leaf TCP last-resort rule below. A chosen nested group still applies its own policy, so URLTest may select another leaf inside that group.

Each selected subgroup resolves its own explicit `final` before returning an empty result to its parent. This does not allow the parent to choose a different Selector sibling or to retry a terminal protocol refusal. For IPv6 targets, an ordinary selected leaf reachable through IPv4 proxy health is tried before a final route.

UDP selection and Score comparison require an eligible path and matching health. A TCP-only node, including VMess with UoT v2 off, can be part of a [multi-hop UDP path](#udp-through-an-exit) if it meets the path's TCP-hop requirements and the exit frames UDP. VMess can itself be that exit when UoT v2 is enabled and its network permits UDP. A Selector can proceed from an unavailable choice only through its configured `final`. Built-in `block` and target-specific UDP policy refusals remain terminal.

When distinct nodes share a display tag, name-based defaults and Clash writes bind the first matching member's `NodeId` in declaration order before health filtering. Native member IDs can select a particular direct member. Health cannot retarget either choice to a healthy same-name sibling.
Named `final` nodes likewise resolve the first matching configuration declaration; a healthy duplicate cannot replace it. Selection and final-node health registration use that same identity.

If a group has exactly one unique leaf, no `final`, and that leaf is excluded by TCP health, honk can still dial the same leaf as a last resort. It does so only when the current Selector choices lead to that leaf. This cannot bypass a chosen empty sub-group or imply a `direct` fallback. The node remains marked dead until real traffic or probes recover it; UDP keeps normal dead-member exclusion. honk logs a rate-limited warning when it serves a last resort (60s per group).

Every configured Selector TCP proxy leaf stays warm. After resolving its TCP choice, honk retains a reusable multiplexed session, a QUIC client, or one bare server TCP connection according to the leaf protocol. `direct` and `block` need no warm resource. The separate UDP warm set follows UDP selection.

Native `PUT /api/v1/groups/{groupId}/selection` accepts a direct `member_id` and a required `network: "tcp"|"udp"|"both"`. A both-network change validates and publishes in one step, and a TCP write does not change UDP. A Clash selection writes both networks and displays TCP. Both writers share the `control/reload` owner, per-network persistence and warm-up callbacks. Per-network choices survive reload and persistence, and interruption is acknowledged only after the actual closes. On an automatic group, the same write pins the member until DELETE selection or the next configuration activation clears it.

Restricted native Group PATCH edits the group's JSON source spans, but only when the group's accepted source is writable. It supports policy (`type`), default member, final, tolerance, idle timeout, interruption and check URL; it does not support icon, tag or filters. Other source bytes are unchanged. It uses the quoted accepted group/config revision, checked independently of source disk hashes; a request must carry a strong `If-Match` for the group ETag. Full validation, durable write and reload still apply, and a write is not activation success. If activation is rejected after the write, the disk contents are not rolled back. See the [group API contract](./api.md#nodes-and-groups).

### URLTest cold start

Before any member has a latency measurement, a connection routed to a URLTest group races members and keeps the first that connects. TCP starts at most three members, 200 ms apart. UDP starts members at 0, 30, 80 and 160 ms, then every further 80 ms, with at most three attempts at once, and sends no application data until one wins. A cold URLTest group nested in another group contributes one member and does not race.

### Score policy

`"type": "score"` explicitly enables Score. Score is always compiled and has no runtime tuning fields. An omitted `type` remains `selector`. Reliability protects admission, but extra historical successes alone do not exclude a less-sampled, validated faster node.

Score chooses one authoritative leaf after ordinary health filtering. Proxy-health family is independent of business-target family. First-choice utility and its `WeightedMean` performance heuristic stay unchanged. Once a candidate has enough observations, comparison uses its actual failure risk rather than the most-sampled node's lower bound. Sparse evidence gets bounded trials. Configured probe quality supplies a baseline that fresh, trustworthy target evidence can override. Equal values fall back to declaration order and stable identity. Healthy-incumbent promotion uses separate bounded comparison evidence, not the heuristic alone.

Optional trials use a budget for each retained `(group, TCP/UDP, target family)` scope:

- Initial allowance: the scope freezes member count `n` and cold allowance `B`. `B` covers all members up to four; otherwise it is `ceil(sqrt(n)) + 1`.
- Earned credit: each original business start (counted in `N`) adds `1/q`, normally with `q = 16`. It uses `q = 8` only while two conditions hold. The group's recent original business on that network (five-minute half-life) must imply at least two flows per second, and the scope must have at least three recent optional-trial outcomes with at least 80% success (ten-minute half-life; decayed weight above 2.5). Evidence needs a fixed number of trials, so busy groups whose trials pay off fund it sooner. Quiet groups keep the smaller share. Target refusals do not count as trial outcomes, and reload clears these outcomes.
- Low-yield pause: two or more recent failures pause optional trials until those failures decay. The pause applies while the ordinary selection is observed usable and every scope behind a read has recent outcomes under 20% success. With one recent failure, trials proceed one at a time. Each candidate refused by a paused scope counts in `budgetBlocked` and reads as a `budget` wait, just like exhausted credit. A member with a trial already in flight still reads `inFlight`. Without a usable selection, exploration continues so Score can escape. Recovery continuations are unaffected.
- Budget ceiling: spent trials `V` plus unbegun reservations `R` never exceed `B` plus the whole earned credit. Unspent earned credit is capped at eight.
- Counting: `N` includes chosen trials, but retries, clones and repeated nested attribution cannot multiply it. The root count deduplicates nested groups. Time, reads, new targets and evidence expiry grant no credit. Retained scopes preserve currency through reload and membership changes.
- Spending and refunds: node-specific work spends credit before DNS/admission waits, separately from the physical/logical reporter start. Releasing the last reference before work begins refunds a reservation; cancellation after work begins does not. Recovery retries are separate, budget-neutral work.
- In-flight limit: each member has at most one unanswered trial for its open question on a target. Except for recovery, a member is dispatched only while its completions plus unfinished work stay below the selection's completions.
- Failure handling: trials do not become ordinary incumbents. Real failures retain exponential backoff and three-failure normal exclusion; recovery remains possible after backoff expires.

Business reliability keeps its 30-minute half-life. Heuristic performance confidence ages on its own and expires after 120 seconds, whatever the sample count. Setup and first response publish immediately. Accepted transfer progress uses nonoverlapping 1–10 second windows, with at least 64 KiB in the measured direction, bidirectional flow progress and a response. Windows never multiply terminal outcomes. Goodput depends on the workload, not on link capacity, and silence is not congestion. Mature switching protection stays at `0.005` after eight effective completions, using the maximum separately decayed support across applicable layers. Ineligible incumbents and unresolved business failures bypass holding. Recovered historical failure mass alone does not.

Only a real switch to another leaf takes priority over optional validation. A failed incumbent that stays selected does not block a funded, actionable challenger trial, and the trial does not clear the failure or its backoff.

Promotion compares every eligible challenger in the shared serving pool against one fixed incumbent. Pool capacity k follows demand, with a √n ceiling for larger groups. Every ordinary or trial selection is in-pool, and no extra winner slot exists (see [conditional verification](../design/groups.md#conditional-verification)).

The comparison uses paired exact targets: at most eight common targets, canonically selected and response-qualified, or the same current configured-probe cohort. Common-target qualification runs before the cap and never selects by measured value. Skipped unqualified or capped matched targets leave only a partial comparison, and that member's response gap stays pending. Directional metrics intersect over the same selected response cohort.

Business proof uses four shared 15-second blocks, expiring at block start plus 60 seconds. Configured probes use four blocks of `max(15s, 2I)` for their actual interval `I`, with expiry capped by the weaker side's latest support plus `max(60s, 2I)`. Each metric still needs four distinct reporters per side, and a changed cadence cannot inherit earlier probe support.

Directional gain requires at least 10% improvement, no more than 10% regression in another known direction, response no more than 10% slower, and equal or better qualified terminal reliability. Unknown directions stay unknown. Opposing changes are reported as a tradeoff instead of being hidden by a best-direction score. Paired response and qualified reliability gains still feed the existing hold-margin decision. honk adds no Score tuning field; see [the lifecycle design](../design/groups.md#score-scoring-and-lifecycle).

Readonly pairwise relations are separate from that switching decision. They compare actual response values with symmetric 10% practical equivalence, not completion maturity or a millisecond floor, and they describe response time only. Reliability and directional protections stay with switching. A missing pair response requests budgeted comparable business traffic, not bandwidth testing. See [conditional verification](../design/groups.md#conditional-verification).

Targeted Traffic RX after setup/TX can open budgeted half-open recovery before a flow ends. Four distinct reporters in the exact cell's uninterrupted post-failure cohort clear its hard episode and grant a current 60-second qualification lease. Neither one reply nor another target's recovered aggregate suffices. Historical failures remain in utility and promotion, and no terminal successes are invented. Initial cold qualification still requires four effective useful completions. RX may renew an earned lease, but a reload alone does not grant recovery. Publication is event-driven: at most once per second per reporter, after the first eligible RX. Target-path failures affect only exact-target hard state, while numeric aggregate outcomes remain. Explicit carrier/proxy faults and unknown pre-setup failures remain node-scoped and fence dependent evidence. See [scoped recovery and optional validation](../design/groups.md#score-scoring-and-lifecycle).

Business scores remain scoped by group, transport, target family, normalized target and node identity. honk blends global, family and exact reliability without adding overlapping completions. Target performance overrides its baseline only while fresh and comparable. Probe RTT keeps separate protocol/family and normalized HTTP URI/method identity, and warm-up supplies setup quality only. Nested paths attribute a real outcome once to every traversed Score group.

Transparent TCP/UDP, supported DNS exchanges and UI downloads report actual business attempts. Configured HTTP/UDP/QUIC probes provide fresh quality without adding business successes or clearing traffic streaks. Manual Clash delay measurements keep their Alive/API history, but they do not feed a configured Score baseline or turn arbitrary target failure into real-dial demotion. Actual preparation remains warm-up evidence. Independent Score QUIC handshakes preserve existing DataUdp health recovery without inventing byte volume.

Sustained measured carrier pressure may reopen bounded comparison without adding business failures or directly changing the winner. This is honk-to-proxy advisory evidence, not end-to-end UDP loss or a first-request guarantee. Unsupported paths remain unknown. See [carrier-pressure scope](../design/groups.md#score-scoring-and-lifecycle).

Score state is memory-only and process-local, with one 4,096-entry LRU for exact node-target cells and another 4,096-entry LRU for aggregate cells. Exact-target evidence measures observed transport quality, not whether a service is semantically unlocked. When that coarse cohort is needed, use existing routing or geosite rules to select a dedicated service-specific Score group. A successful in-process reload shares the same state and removes cells for deleted groups or members; a process restart clears it. Score cells and scorer-only domain/IP keys are never logged, persisted, or returned by Clash APIs. Established connection metadata is unaffected.

For Clash compatibility, Score remains automatic but is represented as `type: "url_test"`; `now` is the current aggregate TCP winner, and `PUT /proxies/{name}` is rejected.

The separate comparison store has at most 512 cells and a 1 MiB logical-allocation limit, including owned key and vector capacity. This is not a process RSS limit; allocator overhead and other state sit outside it. Missing or evicted support remains unknown.

After a retryable TCP setup failure, a Score-owned request may try one different permitted leaf, even when ordinary ranking still prefers the failed node. Both attempts share a deadline and existing dial admission. Selector boundaries and actual primary final-edge provenance remain authoritative; honk adds no direct/final route and replays no application payload. A committed reload invalidates probe baselines but retains valid in-flight business evidence, and neutral cells stay within the existing bounded LRUs.

Each authorized applied multi-candidate rank records exactly one reason: `coldExplore`, `periodicExplore`, `incumbentIneligible`, `freshFailureBypass`, `insufficientEvidenceHeld`, `directionalTradeoffHeld`, `incumbentHeld`, `reliabilityWinner` or `performanceWinner`. `ordinarySwitch` counts committed same-scope A→B changes, excluding first choices and trials. `switchFlap` counts the subset that returns to the previous winner within eight ordinary choices. Candidate filtering and backoff counters stay separate. Peek and display/API reads are neutral. Authenticated `/stats.score.groups[]` exposes fixed group/network reason, verification and budget fields, and `/stats.score.cache` describes evidence and comparison storage. Trial outcomes and setup/elapsed costs are observations, not causal extra failure or overhead estimates. See [API reason semantics](./api.md#score-selection-reason-fields); honk exports no scorer-private node or target identities.

Sampling resolves availability, response, ordinary qualification and recovery gaps within the shared budget. Fresh equivalent cohorts stop forced sampling once qualification and recovery gaps also close. Missing transfer waits for real offered load. `scoreVerification` distinguishes provisional forwarding, observed usability, fresh pairwise `challengers` relations, the evidence `question` and `waitReason`. Aggregate reads inspect retained IPv4/IPv6 waits without spending credit. See [API verification](./api.md#score-verification). Relations are retractable empirical observations, not a guarantee of best-arm identification or future network behavior.

Each challenger's pair with the selection is judged on its own shared blocks; there is no joint alignment across challengers. One dispatch order serves optional work: untrained members first, then the most progress toward a member's open question, then the least recently selected member. Trials preserve business currency and in-flight bounds and never replay requests. Readonly `question`, `nextAction` and `waitReason` report the first member of that order without exposing target identities.

## Declarations

Each group is one `outbounds[]` entry with a group `type`. In the internal model, declarations with the same tag do not merge: the last one wins. Do not repeat a group tag to extend a definition from another configuration fragment.

## Filter resolution

1. `outbounds` adds each named node and nested group. `direct` and `block` are members only when named here. A name that matches nothing is rejected; see [Strict member selector validation](#strict-member-selector-validation).
2. `providers` limits the other nodes to those of the named subscriptions, and `use_all_providers` to those of any subscription. With `providers` set, `use_all_providers` has no effect.
3. From those nodes, `filter` keeps the names it matches and `exclude_filter` drops the names it matches. Without `providers` or `use_all_providers`, both apply to every node, including nodes written in the configuration.
4. The result of steps 2 and 3 is added to the nodes from `outbounds`; a node is a member once.
5. A group with none of these keys and no nested group has no members, and so does one whose `filter` matches nothing. Traffic sent to such a group goes to its `final`, or is dropped without one. To take every node, use `"filter": ".*"`.

Membership is rebuilt after every subscription refresh. The expressions are case-sensitive and match anywhere in the name; use `^` and `$` for a whole name and `(?i)` to ignore case.

```json
{
  "outbounds": [
    { "tag": "paid-nodes", "type": "selector",
      "providers": ["paid"], "filter": "^premium-", "exclude_filter": "Expired" },
    { "tag": "named-nodes", "type": "selector", "outbounds": ["primary", "backup"] },
    { "tag": "all-subscriptions", "type": "selector", "use_all_providers": true }
  ]
}
```

## Nested groups

Nested tags must name declared groups. An unknown tag rejects the configuration at startup or reload with `invalid-nested-group-reference`. When the group manager builds the graph, it removes each cycle-closing edge and logs a warning. Nested selection is capped at depth 8. Each nested group contributes the single leaf selected by its own policy, so every dial ends at one node.

Clash-facing group output preserves member tags: the `all` field lists direct node names and nested group tags rather than expanding nested groups. Leaf-facing health and connectivity traversal expands the real nodes below those tags.

## Exit

A group with `"exit": "E"` dials its selected leaf as a route: the leaf, then the exit of each group it was selected through, from the innermost group out.

- A regular route needs an eligible leaf, reachable exits and a usable path between them. A parent checks the whole path, even when a child returns its `final`. Selector never switches to an unchosen sibling. If no regular path remains, the configured `final` applies; `block` is terminal and never dials an exit. A root with one TCP leaf and no `final` retains its existing last-resort attempt on that selected path.
- [Exit liveness](#exit-liveness) distinguishes a failed proxy from a failed path to it. Only the outermost exit receives a confirmed fresh TCP dial's setup latency, which covers all hops up to the application exchange.
- Shared downloads (subscriptions, geodata and the external UI) and DNS upstreams using TCP, DoT, DoH or proxied UDP use the route's TCP stream. DoQ and DoH3 require an eligible node target. See [DNS outbound selection](./dns.md#outbound-selection).
- Probes, delay tests and the latency shown for the group measure the leaf alone. Flows and DNS flows report the leaf captured when the route was selected; the Clash connection chain also lists the route's hops.
- When `"final": "direct"` collapses to a single exit, the Native TCP and DNS attempt's `selection_path` ends at the built-in `direct` member, and `leaf_node_id` and `leaf_node_name` identify the exit dialed. Health and Score retry exclusion use the exit. The Clash connection chain lists the exit, then `direct`, then the groups.
- An appended exit equal to the preceding hop is not dialed twice. A later, nonadjacent occurrence is a separate hop; the leaf's own chain is unchanged.
- Validation rejects a route longer than four hops. It uses selection's limits (eight nested groups at most, each group once on a path, only the first node a `final` names) but is stricter than selection: it walks the groups before cycles are cut, starts from every declared group, shadowed namesakes included, and counts a group's exit stack even when the group has no leaf. So it can reject a route selection never dials.

### UDP through an exit

- A multi-hop UDP route follows the [chain requirements](./nodes.md#proxy-chains). Every physical hop, including the entry, must be eligible as a later TCP hop, and the exit must also support tunneled UDP. A route that collapses to one node, for example with `"final": "direct"`, uses that node's ordinary UDP transport, including source sharing where supported. Explicit `block` is an eligible terminal member and opens no carrier, including under an exit.
- UDP selection checks the selected leaf, the framing exit, the TCP health of preceding physical hops, and matching UDP hop and prefix health. A proxy needs no independent direct probe to serve as an exit. Existing health and confirmed routed faults still gate its eligibility. Automatic policies can choose another eligible member. A Selector's unavailable choice can proceed only through a configured `final`.
- A synthesized multi-hop route opens one UDP transport per flow. Honk checks the selected path at bind. If the path changes before the transport accepts the first datagram, honk cancels that send, including on a one-node collapse. Once the writer has accepted bytes or taken ownership of the datagram, it can finish the same send within its original deadline. UDP warm-up targets reusable node transports.
- A typed hop failure counts against the operation that failed on the physical proxy, either carrying the stream or framing UDP. A refusal to reach the next hop counts against the ordered prefix through that hop. Fifty independent qualifying `DataUdp` failures in the same scope and health address family make it unavailable. A shared fault counts once per scope. An ambiguous disconnect ends the affected flow. Final-target refusals, local refusals and cancellation are neutral for routed UDP health.
- A delivered reply provides positive evidence for the path it traversed. Preparing or committing a carrier, sending a datagram and receiving a TCP response leave UDP recovery evidence unchanged. A failure scoped to `A → E` leaves `B → E` and bare `E` independent. Eligibility is evaluated for the proxy-health family in use, including the ordinary IPv4 health fallback for IPv6 targets.

### How many routes

A route is composed only when a candidate is selected, and each runtime generation caches at most 4096 of them; a dial past that limit builds its route without caching it. The number of routes a configuration can produce is not linear in its size: nested exit groups multiply. Three levels of n groups, each group connected to every group of the next level and the lowest level sharing one leaf, give n³ distinct routes.

The runtime cache is not a health-state limit. honk keeps response ordering by physical path prefix, health domain and address family so late failures cannot erase newer proof. Positive-only records expire when a new configuration or group manager is published. Confirmed failures on still-admitted paths are retained.

### Exit liveness

An exit does not need to accept a direct connection from honk. If front `A` repeatedly refuses to reach exit `E`, ten qualifying TCP failures on the same health address family close routes starting with `A → E`. This does not close `B → E` or a direct dial to `E`. A fault identified at a physical proxy counts against that proxy; inside a configured chain it counts against the logical chain. A final destination's refusal, an ambiguous downstream disconnect, local admission failure or cancellation does not mark a proxy down.

TCP recovery checks use an existing HTTP health target through the authorized route. A valid response on the same health address family can reopen a failed prefix if the route traversed that prefix in order. Writes, a stream without a response, a different front and checks from a retired configuration do not qualify. Without an authorized check, the prefix stays closed until eligible traffic supplies that evidence.

Active UDP recovery requires explicitly configured [`udp_check_dns`](./global.md#udp_check_dns). An omitted or empty list authorizes no routed recovery traffic. Recovery sends a UDP DNS query through the same admitted chain or route to a configured destination in the failed health address family. A valid answer must come from the expected peer address and port and match the DNS transaction ID and question. The configuration and any Selector choice used to authorize the check must still be current. The answer can reopen only the witnessed fault scope. Ordinary node checks continue to use their effective defaults.

Removing the original chain or route ends its active UDP recovery. A reply through a different front provides no recovery evidence for that path.

### Exit validation

A configuration, reload, or subscription refresh that fails one of these checks is rejected and the running configuration stays:

| Check | Diagnostic code |
| --- | --- |
| `exit` names exactly one assembled node | `invalid-group-exit-target` when none matches, `ambiguous-group-exit-target` when several do |
| The exit is not a group, `direct`, `block` or a chain, and supports tunneled dial | `unsupported-group-exit-target` |
| No member's route is longer than four hops | `group-exit-route-too-long` |

## Related docs

- [Node reference](./nodes.md)
- [Routing reference](./routing.md)
- [Group design](../design/groups.md)

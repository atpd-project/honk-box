# honk Quick Start

Install, configure, and start honk. honk is an experimental eBPF transparent proxy engine for Linux.

> **Warning**
>
> honk is an alpha release. Real mode loads eBPF programs, attaches TC and cgroup hooks, creates `dae0`/`daens`, changes sysctls, and uses NFQUEUE 320 by default. Keep an out-of-band management path available during the first deployment.

## Linux kernel requirements

### Kernel version

```shell
uname -r
```

- Only Linux is supported. The real transparent datapath must run as `root`.
- Ordinary Linux requires `6.12+`; the Android NDK build admits `6.1+` (kernels without TCX use clsact). Startup still checks the required BPF/BTF, TCX, routing-extension and socket capabilities; a version alone does not establish support. Older kernels are rejected before attachment.
- Android supports device-local WAN interception only, disables NFQUEUE/nftables even when explicitly requested, and preserves host sysctl settings. It requires root and leaves SELinux unchanged.
- `netkit` is optional. honk falls back to veth when the kernel does not support it.

`lan_interface` intercepts traffic entering the gateway from the LAN. `wan_interface` intercepts traffic originated by the gateway itself:

- LAN only: intercept forwarded traffic only.
- WAN only: intercept locally originated traffic only.
- Both: intercept forwarded and locally originated traffic.
- `wan_interface: auto` follows the lowest-metric IPv4 default route, or on Android the active network's policy-routing table.

### Kernel configuration

Desktop and server distributions usually enable the required features. Check them explicitly on minimal systems such as OpenWrt, Armbian, and VyOS. Display the current kernel configuration with:

```shell
zcat /proc/config.gz 2>/dev/null || cat /boot/config-$(uname -r)
```

The real datapath needs at least these kernel options:

```text
CONFIG_BPF=y
CONFIG_BPF_SYSCALL=y
CONFIG_BPF_JIT=y
CONFIG_CGROUP_BPF=y
CONFIG_NET_SCHED=y
CONFIG_NET_CLS_ACT=y
CONFIG_NET_XGRESS=y
CONFIG_NET_NS=y
```

The TCX backend needs `CONFIG_NET_XGRESS`. That hidden option is selected by `CONFIG_NET_CLS_ACT`, not by legacy `CONFIG_NET_CLS_BPF` or `CONFIG_NET_SCH_INGRESS`. See [hook and qdisc ownership](./design/datapath.md#interface-hook-sets).

Held-first-packet UDP is enabled by default. It also requires:

```text
CONFIG_NF_TABLES=y|m
CONFIG_NF_TABLES_INET=y|m
CONFIG_NFT_CT=y|m
CONFIG_NFT_QUEUE=y|m
CONFIG_NETFILTER_NETLINK_QUEUE=y|m
```

honk relies on kernel module autoloading for `nfnetlink_queue` and `nft_queue`. On a system with autoloading disabled, load both with `modprobe` and list them in `/etc/modules-load.d/`.

cgroup v2 with `CONFIG_CGROUP_BPF` is required. The real datapath attaches socket-identity hooks and the TCP `sock_ops` program `honk_tcp_passive` to the root cgroup. Startup fails if either is unavailable. A legacy program with flags=0 that occupies the root cgroup's `sock_ops` slot also prevents startup, even one attached with `bpftool cgroup attach`.

`honk_tcp_passive` receives every host TCP `sock_ops` callback, several per connection. It returns immediately for sockets outside honk's namespace. TCP ownership proof needs no in-kernel BTF, ftrace, or built-in IPv6 support; an external raw BTF file is enough.

Startup always loads raw BTF. The eBPF loader needs raw BTF for its target and for the process-name and receive-trace offsets. It selects the file in this order:

1. The file specified by `HONK_VMLINUX_BTF`.
2. `/sys/kernel/btf/vmlinux` when no override is set.
3. `/usr/lib/debug/boot/vmlinux` when the preceding default path is unreadable. OpenWrt's `vmlinux-btf` package installs this file.

Only the optional `native_api` UDP receive-trace fallback attaches fentry/fexit programs. That fallback runs when UDP receive-priority ancillary metadata is unavailable. It needs the in-kernel BTF and ftrace; `HONK_VMLINUX_BTF` does not substitute. Without them it degrades:

```text
CONFIG_DEBUG_INFO_BTF=y
CONFIG_FUNCTION_TRACER=y
CONFIG_DYNAMIC_FTRACE=y
```

A missing or incompatible `udp_recvmsg` or `udpv6_recvmsg` hook disables the fallback for that socket family only. Both families require the shared `__skb_recv_udp` hook. honk does not retry a partial or failed fallback attachment when it reloads a listener. Restart honk after changing kernel or BTF support. See [receive-trace ownership](./design/control-plane.md#startup-and-shutdown).

### bpffs

eBPF maps must be pinned on bpffs, not an ordinary directory:

```shell
sudo install -d -m 0755 /sys/fs/bpf
mountpoint -q /sys/fs/bpf || sudo mount -t bpf bpf /sys/fs/bpf
mountpoint /sys/fs/bpf
```

If the system does not mount bpffs automatically, add this entry to `/etc/fstab`:

```fstab
bpf /sys/fs/bpf bpf defaults 0 0
```

## Installation

### Prebuilt binaries

Download the archive matching the platform from [GitHub Releases](https://github.com/atpd-project/honk-box/releases):

| Archive | Contents |
| --- | --- |
| `honk-box-linux-x86_64-musl.tar.gz` / `honk-box-linux-aarch64-musl.tar.gz` | Unified Linux build: static musl `honk-box` (eBPF gateway + userspace server/client), example `config.json`/`config.min.json` |
| `honk-box-windows-x86_64.zip` | Unified Windows build (`honk-box.exe`, TUN client + server, embedded Wintun/WinDivert, no eBPF) |
| `honk-box-android-arm64.tar.gz` | Android arm64 build |

```shell
pkg=honk-box-linux-x86_64-musl   # or honk-box-linux-aarch64-musl
awk -v file="$pkg.tar.gz" '$2 == file' SHA256SUMS | sha256sum -c -   # SHA256SUMS comes from the same release
tar -xzf "$pkg.tar.gz"
sudo install -m 0755 "$pkg/honk-box" /usr/local/bin/honk-box
honk-box --version
```

With the GitHub CLI installed, `gh attestation verify "$pkg.tar.gz" -R atpd-project/honk-box` also confirms that the package was built by this repository's release workflow, when the release carries attestations.

Release binaries embed the eBPF object, so `honk-ebpf` does not need to be installed separately. At runtime, the engine does not invoke `ip`, `nft`, `iptables`, or `nsenter` subprocesses.

### Distribution packages

Releases attach a Debian package of the unified Linux build for `x86_64` and `aarch64`: `honk-box-linux-x86_64.deb` / `honk-box-linux-aarch64.deb`. It installs `/usr/bin/honk-box`, the `honk-box.service` unit (with `Alias=honk-box-server.service`), and `/usr/share/doc/honk-box/config.min.json`. On fresh installs, `postinst` writes `/etc/honk-box/config.json` from that template. On upgrades from legacy `honk-box-server`, `postinst` migrates `/etc/honk-box/server.json` to `/etc/honk-box/config.json` (preserving `server.json` as backup) when `config.json` does not exist, and leaves an existing `/etc/honk-box/config.json` untouched.

```shell
sudo apt install ./honk-box-linux-x86_64.deb   # Debian, Ubuntu; edit /etc/honk-box/config.json as needed
sudo systemctl enable --now honk-box
```

> **Upgrade warning (`honk-box-server` → `honk-box`):** Upgrading from the legacy `honk-box-server` package disables and stops the old unit during package replacement and does **not** auto-enable or auto-start `honk-box.service`. After upgrading, run `sudo systemctl enable --now honk-box` once.

For tarball installations, see [Run with systemd](#run-with-systemd). honk and dae attach to the same interfaces and cannot run at the same time.

### OpenWrt

The [daeuniverse feed](https://daeuniverse.org/openwrt/) supports OpenWrt and ImmortalWrt 25.12 and later. It installs the backend as `honk` and the LuCI app as `luci-app-honk`. Its service is `/etc/init.d/honk`, and its data directory is `/etc/honk/data`. Follow the feed's enable and upgrade instructions; do not create a second service.

```shell
apk add honk@daeuniverse luci-app-honk@daeuniverse
/etc/init.d/honk enable
/etc/init.d/honk start
```

honk needs Linux `6.12+`. Official OpenWrt images also need the `vmlinux-btf` package.

Without the feed, install a musl release at `/usr/bin/honk-box`, then set `global.data_dir` to a persistent directory:

```shell
install -m 0755 honk-box /usr/bin/honk-box
/usr/bin/honk-box --version
```

```json
{
  "inbounds": [
    { "type": "ebpf", "tag": "ebpf-in", "data_dir": "/etc/honk/data" }
  ]
}
```

`/var` is volatile on OpenWrt: keep the configuration under `/etc/honk/` and the data directory at `/etc/honk/data`. The rest of this page uses `/usr/local/bin/honk-box` and `/var/lib/honk`; substitute the OpenWrt paths.

apk records a package installed from a file in `/etc/apk/world` as a file pin. Once a repository carries another version, every `apk add` fails with `breaks: world[...]`, even for unrelated packages. Install from the feed with `apk add honk@daeuniverse`, naming any other packages in the same command, or name the local file again in the same command.

### Build from source

The real-eBPF source build below uses:

- the stable Rust version in the root `rust-toolchain.toml` (`rustfmt`, `clippy`);
- the nightly in `crates/honk-ebpf/rust-toolchain.toml` (`rust-src`, `llvm-tools`);
- the `bpf-linker` version in `.github/ci/pins.env`;
- a C/C++ toolchain, CMake, Clang, LLVM, libclang, libbpf headers, binutils, pkg-config, and Git;
- network access to crates.io and GitHub.

Debian/Ubuntu:

```shell
sudo apt-get update
sudo apt-get install -y \
  build-essential clang llvm libbpf-dev pkg-config \
  cmake libclang-dev binutils git curl ca-certificates
```

Arch Linux/CachyOS:

```shell
sudo pacman -S --needed \
  base-devel clang llvm libbpf cmake pkgconf git curl ca-certificates
```

Clone the repository, then install its pinned Rust toolchains:

```shell
git clone https://github.com/atpd-project/honk-box.git
cd honk-box
rustup toolchain install $(grep -oP '^channel\s*=\s*"\K[^"]+' rust-toolchain.toml) \
  --profile minimal --component rustfmt --component clippy
rustup toolchain install $(grep -oP '^channel\s*=\s*"\K[^"]+' crates/honk-ebpf/rust-toolchain.toml) \
  --profile minimal --component rust-src --component llvm-tools
source .github/ci/pins.env
cargo install bpf-linker --version "$BPF_LINKER_VERSION"
```

Build the current `main` branch:

```shell
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS
(
  cd crates/honk-ebpf
  cargo build --release \
    -Zbuild-std=core --target bpfel-unknown-none
)

readelf -S crates/honk-ebpf/target/bpfel-unknown-none/release/honk-ebpf \
  | grep -q '\.BTF'
cargo build --release -p honk-box --features ebpf,jemalloc,tailscale,quic,naive_outbound,wireguard,cloudflared,grpc,reality,acme
sudo install -m 0755 target/release/honk-box /usr/local/bin/honk-box
```

`honk-box` uses opt-in defaults (`default = []`): a bare `cargo build` compiles only the adaptive light-protocol client+server without `jemalloc` or optional capabilities, so pass `--features ...` explicitly. The command above matches the shipped Linux eBPF recipe; see [Build features and mock mode](./design/overview.md#build-features-and-mock-mode) for the other per-platform sets.

`RUSTFLAGS` overrides the eBPF crate's BTF flags. Aya cannot load an object without `.BTF`, so do not omit the environment cleanup or the check.

## Minimal configuration

Start with a direct-only configuration to verify the datapath, then add subscriptions or proxy nodes. Replace `br-lan` with the LAN interface receiving client traffic. Remove `lan_interface` to intercept only local traffic.

```json
{
  "log": { "level": "info" },
  "inbounds": [
    {
      "type": "ebpf",
      "tag": "ebpf-in",
      "wan_interface": ["auto"],
      "lan_interface": ["br-lan"],
      "dial_mode": "domain",
      "auto_config_kernel_parameter": true
    }
  ],
  "outbounds": [
    { "type": "direct", "tag": "direct" }
  ],
  "route": { "final": "direct" }
}
```

Install the configuration:

```shell
sudo install -d -m 0700 /etc/honk /var/lib/honk
sudo install -m 0600 /path/to/config.json /etc/honk/config.json
```

The default runtime root is `/var/lib/honk`. Artifacts under the legacy `/var/share/honk` root remain usable through the documented per-path fallback. Legacy cache and subscription imports copy eligible state into `state/honk.db`. Custom `data_dir` values use the same fallback order. honk resolves a relative cache, subscription store, ECH/UI file or other read-only dependency against the directory selected by the ebpf inbound's `data_dir`, then `/var/share/honk`, then its caller-specific legacy path. It creates relative logs only below that runtime directory, never below the directory that contains the configuration file.

Start honk in the foreground:

```shell
sudo /usr/local/bin/honk-box --config /etc/honk/config.json
```

honk ships no OpenRC service script. On an OpenRC host, use this foreground start to complete the first sign-in; Ctrl+C stops the process, and the command does not enable startup at boot. Stop the foreground process before starting a service wrapper.

After `honk-core is running` appears, verify connectivity from a real LAN client before adding nodes, subscriptions, groups, routing, and DNS. To apply the minimal proxy example:

1. Keep the direct-only configuration's `inbounds` section.
2. Replace its `outbounds` with the example's outbounds below.
3. Change `route.final` from `direct` to `proxy`.
4. Replace the example address with a real node.

```json
{
  "outbounds": [
    {
      "type": "socks",
      "tag": "edge",
      "server": "proxy.example.com",
      "server_port": 1080
    },
    {
      "type": "selector",
      "tag": "proxy",
      "outbounds": ["edge"]
    },
    { "type": "direct", "tag": "direct" }
  ],
  "route": { "final": "proxy" }
}
```

When a proxy server uses a hostname, configure `route.default_domain_resolver` (pointing to a direct numeric DNS server) to avoid recursive DNS interception:

```json
{
  "dns": {
    "servers": [
      { "tag": "bootstrap", "type": "udp", "server": "1.1.1.1" }
    ]
  },
  "route": {
    "default_domain_resolver": "bootstrap"
  }
}
```

See the [configuration guide](configuration.md) for the complete configuration flow. The repository's `config.json` and `config.min.json` contain example interfaces or nodes and must be adapted before deployment.

### Side-router LAN clients

A side router forwards client traffic through honk, while another router remains the WAN gateway. Set `lan_interface` to the interface that faces the clients, then point each client's gateway and DNS server at the side router's LAN address, either on the client or in the main router's DHCP settings.

```json
{
  "inbounds": [
    {
      "type": "ebpf",
      "tag": "ebpf-in",
      "lan_interface": ["br-lan"],
      "wan_interface": ["auto"]
    }
  ]
}
```

`lan_interface: auto` does not select the LAN: it selects the IPv4 default-route interface, usually the WAN. Name the LAN interface explicitly.

This topology has a separate LAN interface. The [single-arm gateway](#single-arm-gateways) below puts the LAN and the WAN on one interface or bridge, and honk does not support that deployment.

### Single-arm gateways

honk does not support this setup, and questions and bug reports about it are not answered.

A single-arm gateway, also called a bypass router, uses one interface or bridge for `lan_interface` and the WAN. Clients use the honk host as their gateway, and the host sends their traffic back out through that interface to the upstream router. Set the three kernel parameters below on such a host. honk does not set these three, and `auto_config_kernel_parameter` does not change that; see the [global reference](reference/global.md).

- With `send_redirects` on, the kernel sends clients ICMP redirects that point them at the upstream router, and their traffic then bypasses honk. The kernel sends redirects when either the `all` or the interface value is `1`, so set both to `0`.
- honk sets `rp_filter` to `0` only on the first bound LAN interface. The kernel applies the higher of the `all` and interface values, so a value of `1` or `2` under `all` overrides it. Set `all` to `0`.

Replace `br-lan` with the interface named in `lan_interface`, then load the file:

```shell
sudo tee /etc/sysctl.d/60-honk-single-arm.conf <<'EOF'
net.ipv4.conf.all.send_redirects = 0
net.ipv4.conf.br-lan.send_redirects = 0
net.ipv4.conf.all.rp_filter = 0
EOF
sudo sysctl -p /etc/sysctl.d/60-honk-single-arm.conf
```

The file is also applied at every boot. Check the values; each should be `0`:

```shell
sysctl net.ipv4.conf.all.send_redirects net.ipv4.conf.br-lan.send_redirects net.ipv4.conf.all.rp_filter
```

A client that already received a redirect may keep the learned route for a while; reconnect it to the network before testing.

#### Direct traffic fails

Symptoms: proxied sites load, direct sites do not, `ping` fails, and the honk host itself reaches every destination. honk accepts proxied TCP and UDP on the host and opens a new connection from there. Direct traffic and ICMP are forwarded by the host instead, so a firewall that drops forwarded traffic breaks only them. Two firewall settings cause this.

Docker usually sets the default policy of the iptables `FORWARD` chain to `DROP`, which drops all forwarded traffic. Check the policy. If the first command prints `-P FORWARD DROP`, accept traffic that enters and leaves the LAN interface in Docker's `DOCKER-USER` chain:

```shell
sudo iptables -S FORWARD | head -1
sudo iptables -I DOCKER-USER -i br-lan -o br-lan -j ACCEPT
```

Other firewalls drop packets that connection tracking marks `INVALID`; OpenWrt's default zones do. The upstream router shares a subnet with the clients, so it replies to a client directly, and the host sees only one direction of each direct connection. Connection tracking then marks later packets of the connection `INVALID`. Masquerade forwarded traffic so that replies return through the host; the upstream router then sees every client as the host's address:

```shell
sudo iptables -t nat -A POSTROUTING -o br-lan -j MASQUERADE
```

On OpenWrt, enable masquerading on the LAN zone instead. Neither iptables rule persists across reboots; add the one you need to the host's firewall configuration.

### Web UI and APIs

Add one of the following blocks to the configuration, then restart honk. These examples listen only on the local machine. See the [experimental reference](reference/experimental.md) for all other fields and reverse-proxy requirements.

**Native API.** Enable `experimental.native_api` (`native_api` is always compiled in `honk-box` and `honk-core`; its listener stays off until enabled in config) to expose `/api/v1/*` and MCP for external dashboards or automation clients:

```json
{
  "experimental": {
    "native_api": {
      "enabled": true,
      "listen": "127.0.0.1:9080",
      "password_auth": true,
      "config_write": true
    }
  }
}
```

- `enabled` starts the native API listener; `listen` sets its address and port.
- `password_auth` enables password login (`POST /api/v1/auth/setup` creates the administrator account; honk stores it under `data_dir` in `state/honk.db`, not in the configuration file).
- `config_write` permits authenticated configuration writes and reloads. Sources containing listener credentials remain read-only.
- zashboard v3.30.0 or later connects with the backend type `dae`. honk does not host the page, so list its origin in [`allow_origins`](reference/experimental.md#native_apiallow_origins).

**Clash API for Clash dashboards.** The releases do not include it and refuse this configuration; build honk with `--features clash_api` added to the list above. Replace the secret with a long random string:

```json
{
  "experimental": {
    "clash_api": {
      "external_controller": "127.0.0.1:9090",
      "external_ui": "zashboard",
      "secret": "<a long random string>"
    }
  }
}
```

`external_controller` starts the Clash listener. `external_ui` selects the dashboard directory; honk downloads zashboard on first start when that directory is missing or empty. Open `http://127.0.0.1:9090/ui/` and use the configured `secret` to connect the dashboard to the API. The API uses the secret for authentication; static UI files are public.

Both APIs can run together in a build that includes `clash_api` (`native_api` is always compiled). Put `native_api` and `clash_api` beside each other inside one `experimental` object; keep their separate listen ports.

### Rule-sets for domain and IP lists

honk does not read `geoip.dat` or `geosite.dat`. To match published domain or IP lists, declare each one as a `sing-box` rule-set under `route.rule_set` and reference its tag with `rule_set` in routing or DNS rules:

```json
{
  "route": {
    "rule_set": [
      { "tag": "geosite-cn", "type": "remote", "format": "binary", "url": "https://raw.githubusercontent.com/SagerNet/sing-geosite/rule-set/geosite-cn.srs" },
      { "tag": "geoip-cn", "type": "remote", "format": "binary", "url": "https://raw.githubusercontent.com/SagerNet/sing-geoip/rule-set/geoip-cn.srs" }
    ],
    "rules": [
      { "rule_set": ["geosite-cn", "geoip-cn"], "outbound": "direct" }
    ]
  }
}
```

Merge these entries into the existing `route` object. A `local` rule-set takes a `path` to an `.srs` file instead of a `url`.

## Run with systemd

Create `/etc/systemd/system/honk-box.service`:

```ini
[Unit]
Description=honk transparent proxy engine
Wants=network-online.target
After=network-online.target
Conflicts=dae.service

[Service]
Type=notify
User=root
WorkingDirectory=/var/lib/honk
ExecStart=/usr/local/bin/honk-box --config /etc/honk/config.json --disable-timestamp
ExecReload=/usr/local/bin/honk-box reload
Restart=on-failure
RestartSec=2s
TimeoutStopSec=30s
LimitNOFILE=1048576
LimitMEMLOCK=infinity
UMask=0077

[Install]
WantedBy=multi-user.target
```

Start the service and enable it at boot:

```shell
sudo systemctl daemon-reload
sudo systemctl enable --now honk-box
sudo systemctl status honk-box
sudo journalctl -xefu honk-box
```

Do not add strict capability bounding, a read-only `/proc/sys`, or `NoNewPrivileges=yes` before validating them. Startup needs BPF, network administration, network namespace, mount, sysctl, and transparent-socket privileges.

## Run with OpenWrt procd

Create `/etc/init.d/honk-box` on a manually installed router. The [daeuniverse feed](#openwrt) already ships `/etc/init.d/honk`; do not create a second service beside it.

```shell
cat > /etc/init.d/honk-box <<'EOF'
#!/bin/sh /etc/rc.common

START=99
STOP=10
USE_PROCD=1

start_service() {
    procd_open_instance
    procd_set_param command /usr/bin/honk-box --config /etc/honk/config.json --disable-timestamp
    procd_set_param limits nofile="1048576 1048576"
    procd_set_param respawn
    procd_set_param stdout 1
    procd_set_param stderr 1
    procd_close_instance
}

reload_service() {
    /usr/bin/honk-box reload
}
EOF
chmod 0755 /etc/init.d/honk-box
```

Set `global.data_dir` to `/etc/honk/data` in the configuration. procd sends the service's stdout and stderr to `logread`.

```shell
/etc/init.d/honk-box enable
/etc/init.d/honk-box start
/etc/init.d/honk-box status
```

`status` reports `running` after startup. Stop, restart or disable the service with the same subcommands. `disable` cancels startup at boot but does not stop a running process.

A normal sysupgrade preserves the paths in the sysupgrade backup list. Confirm that the list covers the configuration, the data files and the init script:

```shell
printf '%s\n' '/etc/honk/' '/etc/init.d/honk-box' >> /etc/sysupgrade.conf
sysupgrade -l
```

The backup does not restore `/usr/bin/honk-box` or kernel modules. Install those again after the upgrade.

## Run with Docker

The repository `Dockerfile` repackages a published Linux musl release archive (`honk-box-linux-<arch>-musl.tar.gz` from [Releases](https://github.com/atpd-project/honk-box/releases)) together with the GeoIP and Geosite files pinned by the repository, checking every download against its SHA-256 checksum. The Compose file tags the locally built image `ghcr.io/atpd-project/honk-box:<version without v>`.

The container runs privileged in the host's network and PID namespaces. It needs that access because honk loads and attaches eBPF programs, creates `dae0` and the `daens` namespace, changes sysctls, and pins maps on the host's bpffs. It therefore changes the host exactly as a native installation does and provides no isolation. The host must meet the [kernel requirements](#linux-kernel-requirements), including Linux 6.12+ and a mounted bpffs.

Prepare `/etc/honk/config.json` and `/var/lib/honk` as in [Minimal configuration](#minimal-configuration), then start the repository's `docker-compose.yml` with the release version in `.env`:

```shell
git clone https://github.com/atpd-project/honk-box
cd honk-box
echo 'HONK_VERSION=<version>' > .env   # for example 0.1.0-beta.4
sudo touch /run/honk-core.lock
sudo docker compose up -d
sudo docker compose logs -f
```

The file mounts `/sys`, `/etc/honk` and `/var/lib/honk` from the host. It also mounts `/etc/localtime` read-only, which gives the container the host's time zone for log timestamps. On a host without `/etc/localtime`, remove that mount and set `TZ` in the service's `environment` to a POSIX string such as `CST-8`. The configuration mount replaces the image's direct-only default. `/var/lib/honk` keeps the runtime state across restarts and upgrades, including the native API administrator account. Reload the configuration with `sudo docker compose exec honk honk-box reload`. The image ships iproute2 and nftables. The container shares the host's network namespace, so `sudo docker compose exec honk ip rule`, `ip route show table all`, `tc filter show dev <interface> ingress` and `nft list ruleset` show the host's state.

The lock-file bind shares the native instance's `/run/honk-core.lock`, so a container cannot take over an active datapath. Leave this file in place after stopping; never delete, replace or truncate an active lock. It must exist before automatic container startup on every boot. On systemd hosts, arrange non-truncating boot-time creation:

```shell
echo 'f /run/honk-core.lock 0600 root root -' | sudo tee /etc/tmpfiles.d/honk-container.conf
sudo systemd-tmpfiles --create /etc/tmpfiles.d/honk-container.conf
```

On other init systems, create the file without truncation before the container's boot-time start. Direct `docker run` or `podman run` deployments must bind the same lock file too.

If the host uses an external raw BTF file instead of `/sys/kernel/btf/vmlinux`, save this as `docker-compose.override.yml` beside `docker-compose.yml`. Compose loads it for every command, including upgrades. Adjust `source` to the host's raw BTF file; the environment variable names the mounted path inside the container:

```yaml
services:
  honk:
    environment:
      HONK_VMLINUX_BTF: /run/honk-vmlinux
    volumes:
      - type: bind
        source: /usr/lib/debug/boot/vmlinux
        target: /run/honk-vmlinux
        read_only: true
        bind:
          create_host_path: false
```

To upgrade, change `HONK_VERSION` in `.env` and recreate the container:

```shell
git pull
sudo docker compose up -d --build
```

## Service logs

systemd writes the service output to the journal. The procd service writes to the system log, which `logread` reads.

```shell
sudo journalctl -u honk-box -e
sudo journalctl -u honk-box -f
```

```shell
logread -e honk-box
logread -f -e honk-box
```

Earlier service runs may also be in the journal. Diagnose the current start from the latest `honk-core <version> starting` line, which also reports the running version.

A successful start logs `native API listener ready` for an enabled listener, then `honk-core is running.` With a terminal attached, the last line reads `honk-core is running. Press Ctrl+C to stop.` A reachable `/api` or `/ui/` does not prove that the eBPF backend can route traffic; see [Check runtime status](#check-runtime-status).

## Check runtime status

A running process does not prove that the datapath is usable. The logs should show that the real eBPF backend, interface hooks, listeners, and control plane are all ready.

Interface binding produces the following logs:

| Interface state | Log level and frequency | Message |
| --- | --- | --- |
| Hooks are ready | `info`, once on binding | `configured interface is bound` |
| Interface is absent, or `auto` has no default route | One warning, then `debug` | `configured interface is not bound yet` |
| Attachment fails | One warning, then `debug` | `configured interface attach failed; retrying` |
| Link type is unsupported | One error | `configured interface is not supported` |

`GET /runtime` reports unbound interfaces through the `interface_binding` degradation. See the [API reference](./reference/api.md#native-api).

```shell
ip link show dae0
sudo bpftool prog show
sudo bpftool map show
sudo journalctl -u honk-box --since '5 minutes ago'
```

With an `ebpf`-feature build, run the read-only eBPF diagnosis:

```shell
cargo build --release -p honk-box --features ebpf
sudo ./target/release/honk-box api ebpf diagnose \
  --api http://127.0.0.1:9080 --pin-root /sys/fs/bpf
```

Use a real client to exercise direct and proxied TCP, UDP, and DNS traffic, plus IPv4/IPv6 where required. The presence of `dae0` or a reachable API is not an end-to-end traffic check.

## Reload and stop

```shell
sudo systemctl reload honk-box
# or
sudo /usr/local/bin/honk-box reload
```

The running process logs the outcome:

| Log message | Meaning |
| --- | --- |
| `SIGHUP reload applied` | The candidate configuration passed validation and is active. |
| `SIGHUP reload rejected` | The candidate was refused. The `stage` field and the accompanying error name the reason. A restart-required rejection means a process-scoped setting changed; edit it on the host and restart. |
| `SIGHUP reload committed with degraded datapath` | The configuration is active, but a datapath component stayed degraded. Read the accompanying errors before treating the service as healthy. |

The control plane also logs `SIGHUP reload request <id> started` and either `SIGHUP reload request <id> applied` or `SIGHUP reload request <id> rejected` for the same request.

`honk-box reload` signals the process that holds `/run/honk-core.lock`. If no process holds it, the command reports `no running honk-core instance` and exits non-zero; an instance without the kernel datapath is found [through its data directory](./reference/cli.md#reload). The command only delivers the signal: it does not prove that the candidate configuration passed validation.

| Task | systemd | OpenWrt procd |
| --- | --- | --- |
| Start | `sudo systemctl start honk-box` | `/etc/init.d/honk-box start` |
| Reload configuration | `sudo systemctl reload honk-box` | `/etc/init.d/honk-box reload` |
| Restart | `sudo systemctl restart honk-box` | `/etc/init.d/honk-box restart` |
| Stop | `sudo systemctl stop honk-box` | `/etc/init.d/honk-box stop` |
| Disable startup at boot | `sudo systemctl disable honk-box` | `/etc/init.d/honk-box disable` |

Disabling startup at boot does not stop a running service. To keep honk stopped after a reboot, run both stop and disable.

Changes to interfaces, TPROXY settings, `data_dir`, the NFQUEUE switch, DNS bind, the Clash API listener/secret, cache settings, and other process-scoped fields require a restart. An interface that appears or disappears at runtime needs no reload: the watcher binds and releases it.

Stop normally with:

```shell
sudo systemctl stop honk-box
```

Do not use `kill -9` for routine shutdown. honk closes datapath admission, fences NFQUEUE, then removes hooks and links. Only one real datapath instance may run on a host; `/run/honk-core.lock` prevents fixed-resource conflicts.

## Unprivileged development

`--mock-ebpf` can exercise configuration, API, DNS, and userspace outbounds, but it never intercepts real traffic.

Save this configuration as `/tmp/honk.json`:

```json
{
  "inbounds": [
    {
      "type": "ebpf",
      "tag": "ebpf-in",
      "data_dir": "/tmp/honk",
      "nfqueue_enable": false,
      "preconnect_node_count": 0,
      "udp_warm_node_count": 0
    }
  ],
  "outbounds": [
    { "type": "direct", "tag": "direct" }
  ],
  "route": { "final": "direct" }
}
```

```shell
cargo run --release -p honk-box --features ebpf -- \
  --config /tmp/honk.json --mock-ebpf
```

## Current capabilities and limitations

- Outbounds include Direct, Block, SOCKS5, Shadowsocks/2022, Trojan, AnyTLS, Hysteria2, TUIC, VMess, and VLESS. [Proxy chains](reference/nodes.md#proxy-chains) carry TCP through two to four supported proxies.
- UDP: Direct, SOCKS5, Shadowsocks, Trojan, AnyTLS, Hysteria2, TUIC, VMess with explicit UoT v2, and VLESS when its independent packet permission is enabled. VLESS fallback encoding and the multiplex carrier are separate choices. See the [VLESS node reference](reference/nodes.md#vless-udp-and-multiplexing).
- Groups: Selector, URLTest, LoadBalance, Fallback, and Score.
- DNS upstreams: UDP, TCP, DoT, DoH, DoH3, and DoQ, optionally through a node or group.
- `direct` and `block` are built-in nodes and must not be redeclared.
- `nfqueue_enable` defaults to enabled, always uses queue 320, and exclusively owns `inet honk_nfqueue` / `udp_decision`. Firewall managers in the same network namespace must not modify those objects.
- Mock builds and builds without the Cargo `ebpf` feature do not provide eBPF transparent proxying. Because `honk-box` uses `default = []`, a bare `cargo build --release` builds only light protocols with no optional features or `jemalloc`; pass `--features ...` explicitly (for example `-p honk-box --features ebpf` for the real datapath).
- Native VMess UDP (`CMD_UDP` or XUDP) and a rootless eBPF datapath are not currently supported. This guide covers the Linux gateway deployment; Windows TUN and Android builds are published as separate release archives, and there is no macOS datapath or release build.

## Troubleshooting

| Symptom | Action |
| --- | --- |
| `bpf-linker` is missing | Install it as shown in the source-build section and add Cargo's bin directory to PATH. |
| `no BTF parsed for object` | Clear `RUSTFLAGS` and `CARGO_ENCODED_RUSTFLAGS`, rebuild the eBPF object, and confirm `.BTF` with `readelf`. |
| The kernel or verifier rejects compiled routing | Use Linux `6.12+` with BPF/BTF and freplace support. Keep the full verifier log and the generated rule attribution; do not bypass the startup failure. |
| Pinning a map returns `Invalid argument` | `/sys/fs/bpf` is not bpffs; mount it as shown above. |
| Mock mode starts but traffic bypasses honk | This is expected. Build with the `ebpf` feature and run as root. |
| NFQUEUE is disabled or queue 320 is busy | Check nftables/NFQUEUE kernel support, the queue owner, and stale honk instances. Set `nfqueue_enable: false` only when staging is intentionally unnecessary. |
| Traffic fails after stopping OpenWrt's firewall | Stopping the firewall can remove honk's `inet honk_nfqueue` table and `udp_decision` chain. Start the firewall again, then restart the honk service. The firewall manager must leave both objects intact while honk runs. |
| The NFQUEUE startup warning says `nfnetlink_queue is unavailable; the module may need loading` | The kernel could not load the module. Run `modprobe nfnetlink_queue nft_queue` and list both in `/etc/modules-load.d/`; if the module is missing, enable `CONFIG_NETFILTER_NETLINK_QUEUE`. |
| LAN traffic is not intercepted | `lan_interface` is empty or names the wrong interface. honk does not substitute `lo`. If the interface is named correctly, see the next row. |
| `GET /runtime` shows an `interface_binding` degradation | A configured interface is not bound yet; the logs name it. `pending`: it does not exist or an `auto` entry has no IPv4 default route. `unsupported_type`: the link type is refused (for example `lo`, a VRF device or `dae0`); name a supported interface or a member. `attach_failed`: the TCX link could not be created, updated or verified; see the warning in the logs. See the [native API reference](./reference/api.md#native-api) for interface-state fields. |
| On a single-arm gateway, clients bypass honk or forwarded traffic is dropped | Set `send_redirects` to `0` for `all` and the LAN interface, and `net.ipv4.conf.all.rp_filter` to `0`. See [Single-arm gateways](#single-arm-gateways); if direct traffic still fails, see [Direct traffic fails](#direct-traffic-fails). |
| VLESS/VMess reports `No handler for protocol` | Rebuild with a current `honk-box`; the former `rprx` feature has been removed and VLESS/VMess are always compiled. |
| A rule-set rule fails to load | Check that every `rule_set` tag is declared in `route.rule_set`, that a `local` entry's `path` exists and that a `remote` entry's `url` is reachable. |
| A GNU binary does not execute on VyOS or a minimal system | Use the musl release for the same architecture. |

## Further reading

- [Configuration guide](configuration.md)
- [Global configuration](reference/global.md)
- [Nodes and protocols](reference/nodes.md)
- [Subscriptions](reference/subscription.md)
- [Group policies](reference/groups.md)
- [Routing rules](reference/routing.md)
- [DNS configuration](reference/dns.md)
- [CLI](reference/cli.md)
- [Architecture overview](design/overview.md)


Changed

- Unified shipped release recipes into one capability superset minus platform-forbidden items only (`ebpf` linux/android, `jemalloc` not windows/android): `mcp` now ships on Linux, Linux server, Windows, and Android; `v2ray_api` remains deliberately unshipped (#364). Recipe order is canonical across `build.yml`.
- Linux eBPF musl package now builds with `release-perf` like the Linux server and Windows packages (was plain `release`); `BUILD_INFO` records `profile=release-perf`.
- Added `ci/check-shipped-recipes.py` to the scripts lane: recipe drift, profile drift, `v2ray_api` shipping, or new role-named packages fail CI. The Linux server package remains the sole role-named exception until runtime entry dispatch (#358) lets the eBPF binary serve the portable CLI surface.

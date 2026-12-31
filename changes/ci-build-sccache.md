### CI

- Linux musl release builds now route rustc through pinned sccache
  (GHA cache backend, per-arch/profile isolation) so unchanged
  workspace crates are not recompiled every run. Feature branches
  read the cache only; `testing`/`main`/`stable` write it. The
  shipped profile, features, and fat-LTO final link are unchanged.

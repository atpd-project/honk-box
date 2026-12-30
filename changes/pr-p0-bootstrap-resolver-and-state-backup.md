Fixed

- Resolve `route.default_domain_resolver` DNS-server tags centrally via `Config::resolve_default_domain_resolver` across all runtime consumers (supporting IPv4/IPv6 numeric literals and plain `udp`/`tcp` server tags, and failing closed on unknown tags, unsupported protocols, hostname endpoints, and malformed literals), fixing Android bootstrap DNS resolution without `/etc/resolv.conf` (#378).
- Install and hot-reload the global bootstrap resolver on the userspace / `BoxRuntime` daemon path (`run_userspace_daemon`, `EngineCore::build_with_observation`, and `EngineCore::reload_config`) before remote rule-set fetches, subscription fetches, or outbound dials (#378).
- Create a crash-consistent, permission-preserving `honk.db.v<old_version>.bak` snapshot via SQLite's online backup API before any in-place `honk.db` schema upgrade, retaining the newest 2 backups and aborting migration fail-closed (`StateError::BackupFailed`) if the backup cannot be written (#378).

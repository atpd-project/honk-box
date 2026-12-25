Fixed

- The group reference and the configuration guide name the keys honk reads: `outbounds`, `filter`, `exclude_filter`, `providers`, `use_all_providers`, `url` and `interrupt_exist_connections`. The former `filters`, `check_url` and `interrupt_connections` were ignored at startup, so a group written that way took every node.
- The documentation no longer describes a FakeIP DNS server, which was removed, and states what an omitted `route.final` means.

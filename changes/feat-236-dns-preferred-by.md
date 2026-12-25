Added

- DNS rules accept `preferred_by`. It lists DNS servers of type `tailscale`, `hosts` or `local` and matches the names those servers know themselves, so a tailnet's names need no `domain_suffix` rule.

Fixed

- Decouple non-ephemeral Tailscale node identities from `state/honk.db` into private, schema-free `<root>/state/tailscale/<sha256>.identity.json` files (`0700`/`0600`, atomic write + directory sync) with automatic one-time migration from legacy `tailscale_state` rows, dual-write rollback mirroring (newer `updated_at` wins, ties go to file), and merged read-only `inspect_tailscale_state` reporting (#399).
- Fail closed before starting any Tailscale engine (and before submitting `auth_key`) when a non-ephemeral instance's identity is missing or corrupt despite prior state evidence (`honk.db`, `honk.db.corrupt`, `honk.db.v*.bak`, or an unreadable/unsupported database), attempting read-only recovery from the newest `honk.db.v*.bak` first (#399).

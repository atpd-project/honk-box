Fixed

- Explicit outbound groups with no `outbounds`, filters, providers, or nested groups now resolve to zero members instead of silently expanding to all non-builtin nodes, while internal `implicit_all_nodes` groups keep expanding as before.

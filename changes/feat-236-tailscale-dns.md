Added

- A `tailscale` DNS server accepts sing-box's `endpoint`, `accept_search_domain` and `accept_default_resolvers`. honk always applies the tailnet's search domains and never asks its default resolvers; an option that asks for the opposite gives a warning.

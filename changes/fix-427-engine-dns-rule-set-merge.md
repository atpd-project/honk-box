Fixed

- Subscription updates and reloads that change only nodes no longer fail when `dns.rules` use `rule_set`. The failure left every subscription at 0 nodes in userspace and TUN mode (#427).

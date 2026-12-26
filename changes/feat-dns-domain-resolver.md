Added

- `dns.servers[].domain_resolver` picks the DNS server that looks up a server's host name, as in sing-box. It used to be ignored with a warning; an undeclared tag, a `group` server or a loop now fails validation.

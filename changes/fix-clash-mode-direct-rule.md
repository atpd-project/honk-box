Fixed

- A routing rule that lists `Direct` in `clash_mode` and sends traffic to a group now keeps that group in Direct mode instead of going direct. Such a rule acts like one with `"must": true`: port-53 traffic it matches bypasses honk's DNS, and its connections are not sniffed.

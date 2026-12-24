Fixed

- `dns.disable_expire` now takes effect on the main gateway DNS cache: positive and definitive negative (NOERROR/NXDOMAIN) entries survive past their TTL without background-refresh storms or zero-lifetime projection updates, while transient negative responses (SERVFAIL, REFUSED, ...) still expire.

Fixed

- honk starts with a DNS server of `type` `https`, `h3` or `group`. Startup used to fail with "failed to derive effective DNS policy identity".
- `honk-box check` refuses a DNS server address that startup would refuse.

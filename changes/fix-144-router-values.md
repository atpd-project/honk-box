Security

- Reject invalid IP, MAC, IP version and DSCP values in route rules, and `invert` without conditions. They were dropped, so an inverted rule could match all traffic.
- Reject `source` rule sets with unsupported fields, and never match rules that depend on Wi-Fi or network state. honk used to ignore those conditions.
- `honk-box rule-set decompile` keeps path and package regexes and Wi-Fi conditions.

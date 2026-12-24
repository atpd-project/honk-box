Fixed

- A reload that changes routing rules, `dial_mode`, a rule set or a group now closes the gateway's open TCP connections and UDP sessions, so a new `block` or another exit also applies to them. Before, they kept using the old route for as long as they stayed active.
- Removing or editing a node, also through a subscription refresh, closes the connections that use it, and no others. A rejected reload and one that changes nothing relevant close none.

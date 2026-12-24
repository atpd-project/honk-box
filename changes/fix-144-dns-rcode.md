Fixed

- A DNS server group now asks its next member when one answers with a failure code such as SERVFAIL or REFUSED, with every strategy. NXDOMAIN and empty answers still count as answers. If no member can answer, the client gets the failure a member sent.
- REFUSED and other DNS failure answers are cached like SERVFAIL, for 60 seconds by default and at most 300. They no longer get the 600-second lifetime of a successful answer.

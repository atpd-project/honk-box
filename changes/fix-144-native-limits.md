Security

- The native API slows down guessing of `native_api.secret` and the MCP `secret`: after 20 different wrong values within a minute, a peer gets `429` until the minute is over.
- On Windows and in the userspace engine, the native API holds at most 64 connections, 16 of them from one peer, and closes a connection that sends no request for 30 seconds.
- Anonymous callers share 8 event, log and connection streams, so they can no longer take every slot. Over MCP they can no longer use `trace_route`, whose request quota is shared with everyone; the API already refused it.
- All replies to one MCP batch together are limited to 16 MiB.
- The external UI download refuses a redirect from `https` to `http`.
- Rejected requests to the native API log a warning at most every 10 seconds for each reason.

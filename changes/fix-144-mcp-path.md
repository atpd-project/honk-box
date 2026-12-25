Fixed

- An MCP `path` that collides with the Native API, or has a segment starting with `:` or `*`, is refused with an error instead of crashing at startup.

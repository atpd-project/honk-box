Fixed

- The eBPF packet counters no longer lose counts when several CPUs count at the same time.
- An NFQUEUE that cannot be reopened no longer leaves its nftables table behind after honk stops, and a missing netlink answer now fails after 5 seconds instead of blocking forever.
- An oversized rtnetlink message no longer blocks every later request on the same socket.
- Stopping honk keeps network namespaces that other tools registered under `/run/netns`, and cleaning up no longer deletes a `dae0` link that another tool created meanwhile.
- A runtime degradation notice can no longer deadlock when its handler changes the list.

Fixed

- A TUN whose stack keeps ending soon after it starts is started again less and less often, up to every 30 seconds, instead of about every second.
- When `auto_redirect` cannot be set up, honk removes the TUN's routes before it tries again.
- Closing waits at most 8 seconds for all TUNs together, and says so when one hangs.
- Stopping honk no longer detaches a network namespace that another tool registers under `/run/netns` at that moment.
- On Windows TUN with `cubic` or `reno`, data sent straight from the relay no longer cancels an owed duplicate ACK or window update.
- On Windows TUN with `cubic` or `reno`, data sent straight from the relay always has a retransmission timer, also when an ACK empties the flight at that moment.

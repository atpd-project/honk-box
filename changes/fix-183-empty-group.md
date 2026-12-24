Changed

- An outbound group that names no members now has none, instead of taking every node. Its traffic goes to `final`, or is dropped. honk logs a warning when such a group has no `final`.

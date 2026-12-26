Added

- `endpoints[].state_directory` of a `tailscale` endpoint keeps the keys of that instance in its own directory. It used to be ignored with a warning. Existing keys are copied there once.

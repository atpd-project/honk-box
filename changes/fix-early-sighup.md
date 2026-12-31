Fixed

- A `SIGHUP` that arrives while honk-box is still starting, for example from `honk-box reload`, no longer kills the process. The reload runs once start-up has finished.

Fixed

- Configuration files that start with a UTF-8 byte order mark, as Notepad and PowerShell 5.1 write them, load.
- `--data-dir` replaces the configured data directory for all generated state, not only for the `reload` lock. Without it, a user who cannot write to `/var/lib/honk` could not start with a remote rule set.
- Remote rule sets are stored in the working directory when honk falls back to it because the data directory is unusable.

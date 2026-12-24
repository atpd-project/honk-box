Fixed

- The release page names the files, paths and service that the packages really contain, and no longer claims an embedded web UI.
- A VLESS inbound no longer uses a full CPU core while the process is out of file descriptors.
- A TUN interface answers at most 1024 hijacked DNS queries at a time, so a flood no longer grows memory without limit.

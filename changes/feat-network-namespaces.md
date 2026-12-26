Added

- `network_namespaces` works on Linux and Android as in sing-box: `default` names an existing namespace and `unshare` makes a new one. The new `netns` option of proxy outbounds and of all inbounds except `tun` and `ebpf` puts their sockets into one, given as a tag, a path or a name below `/run/netns`. honk needs the `CAP_SYS_ADMIN` capability for it. Other systems refuse to start with the section.

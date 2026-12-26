Fixed

- XHTTP inbounds over HTTP/2 share the sessions of `stream-up` and `packet-up` between all connections of a listener. A client that sends the upload on another connection than the download, as the default `xmux` does, no longer hangs. (#303)
- XHTTP inbounds over HTTP/2 put `packet-up` uploads in the order of their sequence numbers, keep sessions that are idle for more than a minute, and refuse an upload without a session after 10 seconds instead of answering `200 OK` and dropping it.
- XHTTP inbounds end a session when its client cancels the download, after passing on what the client had sent.

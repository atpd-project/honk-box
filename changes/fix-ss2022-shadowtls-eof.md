Fixed

- The Shadowsocks 2022 inbound sends a complete response when the target closes its side without sending data, so clients no longer report an unexpected end of stream and abort an upload in progress.
- ShadowTLS connections cut in the middle of a record are reported as errors instead of a normal end of data, on both the client and the inbound.

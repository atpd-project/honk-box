Security

- QUIC session tickets are kept apart by certificate pins and by whether certificates are checked. A ticket from a connection that skipped the check could be resumed by one that requires it.
- TLS 1.3: an unencrypted `close_notify`, which anyone on the path can inject, and a connection cut inside a record are reported as errors instead of a normal end of the stream. More than 32 key updates in a row without data end the connection.
- gRPC refuses a message above 4 MiB instead of buffering whatever length the peer announces.
- `smux` and `yamux`: at most about 1 MiB per session waits for a slow carrier, where it used to grow without limit. A graceful `GOAWAY` lets open streams finish, a window update can no longer overflow the send window, and writing after the peer closed the session fails instead of losing the data.
- HTTP/3 `CONNECT`: a frame header split across packets no longer loses the frame boundary.
- The conservative and aggressive BBR profiles pass every event on to BBR. They missed most of them.

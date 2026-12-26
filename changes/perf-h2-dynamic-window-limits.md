Changed

- The gRPC and XHTTP HTTP/2 servers raise the receive window of a stream from 256 KiB to 1 MiB once a connection has sustained uploads. At most 64 connections at a time have the large window; the others keep the previous one.
- The XHTTP HTTP/2 server accepts at most 256 concurrent streams per connection, as the gRPC server already did, and both refuse request headers above 16 KiB.

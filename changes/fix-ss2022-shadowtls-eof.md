Fixed

- The Shadowsocks 2022 inbound sends a complete response when the target closes its side without sending data, so clients no longer report an unexpected end of stream and abort an upload in progress.

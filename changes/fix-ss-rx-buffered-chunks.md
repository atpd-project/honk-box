Fixed

- Shadowsocks connections no longer hang, or end with an unexpected end of stream, when the server's last data has already arrived but did not fit in one read.

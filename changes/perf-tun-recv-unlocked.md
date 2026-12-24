Changed

- Windows TUN downloads no longer hold a connection's lock while reading from its outbound socket, so one busy download does not hold up the others.

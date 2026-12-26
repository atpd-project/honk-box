Fixed

- New TUN, TPROXY and redirect connections cost less CPU with many routing rules. Deciding whether to sniff a connection stops at the first rule that needs it, and the rules no longer copy the connection's details one by one.

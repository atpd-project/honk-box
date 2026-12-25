Fixed

- The userspace TCP stack acknowledges data a peer resends after the connection closed, so that peer no longer waits several seconds to finish closing.

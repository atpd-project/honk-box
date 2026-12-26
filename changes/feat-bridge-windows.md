Added

- On Windows x64, a TUN flow that the rules send to a `bridge` outbound leaves as the packets the application sent, so TCP and `ping` work end to end. honk loads the embedded WinDivert driver for this, which needs administrator rights. Without it the flow connects directly.

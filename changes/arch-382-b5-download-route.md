Changed

- Move the routed download dialing/Score implementation (`Outbounds`, `SharedOutbounds`, `Route`, `DownloadProxy`, `Tunnel`, `admit`, `settlement`) and `ntp.rs` upward from `honk-provider` into `honk-core`, keep pure types + `fetch_direct` + `DownloadRouter`/`DownloadSession` seam in `honk-provider`, and ratchet `honk-provider` reverse-dep ceilings (`honk_outbound: 13 -> 5`, `honk_group: 6 -> 2`) (#382 B5).

Changed

- Replaced `watch::Receiver<bool>` in `honk-inbound::InboundShutdown` with a lock-free `AtomicBool` + `tokio::sync::Notify` signal and pinned `shutdown.wait()` outside hot TCP accept and per-packet UDP loops (`tproxy`, `redirect`, `direct`, `ss`, `ss2022`, `snell`, `vless`, `hysteria2`, `tuic`) with `biased;` `tokio::select!`, eliminating per-packet/per-accept `watch` `RwLock` contention, `Notify` waiter register/unlink churn, and select RNG overhead.

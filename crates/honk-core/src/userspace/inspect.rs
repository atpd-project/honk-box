//! What the control API reads of the userspace router, and how it checks a candidate.

use super::*;

impl UserspaceRouter {
    /// Configuration and compiled rules of one state.
    pub fn routing_view(&self) -> (Arc<Config>, Router) {
        let state = self.state();
        (Arc::clone(&state.config), state.router.clone())
    }

    /// Where traffic goes that ended at `action`, a rule's if `matched` and else the
    /// fallback, in the current Clash mode.
    pub fn effective_outbound(&self, action: &honk_router::RouteAction, matched: bool) -> String {
        let mode = self.mode.read().clone();
        self.override_target(&self.state(), &mode, action, matched)
    }

    /// Goes up with every configuration or subscription change that was applied.
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Relaxed)
    }

    /// The configuration whose inbounds and services run; a reload does not replace those.
    pub fn started_config(&self) -> &Config {
        &self.started
    }

    /// The configuration loaded last, without the nodes of its subscriptions.
    pub fn loaded_config(&self) -> Config {
        self.sources.lock().config.clone()
    }

    /// Sections of `cfg` a reload does not apply: their listeners and services keep the
    /// configuration they started with.
    pub fn restart_sections(&self, cfg: &Config) -> Vec<&'static str> {
        [
            ("log", self.started.log != cfg.log),
            ("inbounds", self.started.inbounds != cfg.inbounds),
            ("endpoints", self.started.endpoints != cfg.endpoints),
            (
                "experimental",
                self.started.experimental != cfg.experimental,
            ),
            (
                "http_clients",
                self.started.http_clients != cfg.http_clients,
            ),
            ("services", self.started.services != cfg.services),
            ("certificate", self.started.certificate != cfg.certificate),
            ("ntp", self.started.ntp != cfg.ntp),
            (
                "network_namespaces",
                self.started.network_namespaces != cfg.network_namespaces,
            ),
            (
                "certificate_providers",
                self.started.certificate_providers != cfg.certificate_providers,
            ),
        ]
        .into_iter()
        .filter_map(|(section, changed)| changed.then_some(section))
        .collect()
    }

    /// The inbounds that started, in that order.
    pub fn inbounds(&self) -> Vec<Arc<InboundStatus>> {
        self.inbounds.lock().clone()
    }

    /// How many nodes the subscription delivered; `None` before its first fetch.
    pub fn subscription_node_count(&self, name: &str) -> Option<usize> {
        self.sources.lock().subscribed.get(name).map(Vec::len)
    }

    /// The subscription each fetched node came from, by node name.
    pub fn node_subscriptions(&self) -> HashMap<String, String> {
        let sources = self.sources.lock();
        let mut origins = HashMap::new();
        for subscription in sources.config.subscriptions.iter().filter(|s| s.enabled) {
            for node in sources
                .subscribed
                .get(&subscription.name)
                .into_iter()
                .flatten()
            {
                origins
                    .entry(node.name.clone())
                    .or_insert_with(|| subscription.name.clone());
            }
        }
        // A configured node keeps its name; the fetched one was left out.
        for node in sources.config.nodes() {
            origins.remove(&node.name);
        }
        origins
    }

    #[cfg(feature = "tailscale")]
    pub fn tailscale_status(&self) -> Vec<crate::tailscale::TailscaleStatusSnapshot> {
        self.tailnets
            .get()
            .map(|tailnets| tailnets.manager.snapshots())
            .unwrap_or_default()
    }

    /// The outbounds of the configuration loaded last.
    pub fn shared_outbounds(&self) -> honk_provider::download_route::SharedOutbounds {
        let state = self.state();
        honk_provider::download_route::SharedOutbounds {
            router: Arc::new(tokio::sync::RwLock::new(state.router.clone())),
            config: Arc::new(tokio::sync::RwLock::new(Arc::clone(&state.config))),
            group_manager: Arc::new(parking_lot::RwLock::new(Arc::clone(&state.groups))),
            proxy_registry: Arc::clone(&self.registry),
            runtime_registry: Arc::new(parking_lot::RwLock::new(Arc::clone(&state.runtimes))),
        }
    }

    /// Checks `cfg` as a reload would, without applying it. False if a rule set was never
    /// downloaded, so that the rules could not be compiled.
    pub fn check(&self, cfg: &Config) -> anyhow::Result<bool> {
        if let Some(certificate) = &cfg.certificate {
            honk_transport::tls::configured_roots(certificate)?;
        }
        let mut merged = {
            let sources = self.sources.lock();
            let merged = sources.with_config(cfg).merged().0;
            reload_check::check(cfg, &merged, &sources)?;
            merged
        };
        let mut nodes = merged.nodes_vec();
        let _ = honk_config::node::bind_node_collection(&mut nodes)?;
        let running = self.config();
        for set in &mut merged.routing.rule_set {
            if !set.kind.eq_ignore_ascii_case("remote") {
                continue;
            }
            let known = running.routing.rule_set.iter().find(|known| {
                known.tag == set.tag && known.url == set.url && !known.path.is_empty()
            });
            let Some(known) = known else {
                return Ok(false);
            };
            set.path.clone_from(&known.path);
            set.initial_path.clear();
        }
        let modes = self.mode.read().modes().to_vec();
        let mut shared = SharedMatchers::default();
        Router::from_config_sharing(&merged.routing, &modes, &mut shared)?;
        DnsRouter::new_sharing(&servable_dns(&merged), &modes, &mut shared)?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(rules: &str) -> Config {
        Config::from_json_str(&format!(
            r#"{{
                "outbounds": [{{ "tag": "direct", "type": "direct" }}],
                "route": {{ {rules} "final": "direct" }}
            }}"#
        ))
        .unwrap()
    }

    #[tokio::test]
    async fn checking_a_configuration_does_not_apply_it() {
        let router = UserspaceRouter::from_config(&config(""), None, None).unwrap();
        let valid = r#""rules": [{ "domain": ["a.test"], "outbound": "direct" }],"#;
        assert!(router.check(&config(valid)).unwrap());
        let undeclared = r#""rules": [{ "domain": ["a.test"], "outbound": "gone" }],"#;
        assert!(router.check(&config(undeclared)).is_err());
        let remote = r#""rule_set": [{
                "tag": "r", "type": "remote", "format": "binary", "url": "https://r.test/r.srs"
            }],
            "rules": [{ "rule_set": ["r"], "outbound": "direct" }],"#;
        assert!(!router.check(&config(remote)).unwrap());
        assert_eq!(router.generation(), 1);
        assert!(router.config().routing.rules.is_empty());

        router.reload(&config(valid)).unwrap();
        assert_eq!(router.generation(), 2);
    }

    #[tokio::test]
    async fn an_inbound_that_starts_again_replaces_its_status() {
        let router = UserspaceRouter::from_config(&config(""), None, None).unwrap();
        let status = |kind, port: Option<u16>, running| InboundStatus {
            tag: "in".to_owned(),
            kind,
            listen: port.map(|port| ([127, 0, 0, 1], port).into()),
            running: Box::new(move || running),
            tun: None,
        };
        router.inbound_started(status("tun", None, false));
        router.inbound_started(status("mixed", Some(1), true));
        router.inbound_started(status("mixed", Some(2), true));
        router.inbound_started(status("tun", None, true));
        let kinds: Vec<_> = router
            .inbounds()
            .iter()
            .map(|status| (status.kind, (status.running)()))
            .collect();
        assert_eq!(kinds, [("mixed", true), ("mixed", true), ("tun", true)]);
    }
}

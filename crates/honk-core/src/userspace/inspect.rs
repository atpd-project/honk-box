//! Control API read and validation adapters over [`crate::engine::EngineCore`].
use super::UserspaceRouter;
use honk_config::Config;
use honk_inbound::InboundStatus;
use honk_router::Router;
use std::collections::HashMap;
use std::sync::Arc;

impl UserspaceRouter {
    /// Configuration and compiled rules of one state.
    pub fn routing_view(&self) -> (Arc<Config>, Router) {
        let view = self.view();
        (Arc::clone(&view.config), view.router.clone())
    }
    pub fn generation(&self) -> u64 {
        self.core.generation()
    }
    pub fn started_config(&self) -> &Config {
        &self.core.started_config
    }
    pub fn loaded_config(&self) -> Config {
        self.view().config.as_ref().clone()
    }
    pub fn restart_sections(&self, cfg: &Config) -> Vec<&'static str> {
        let started = &self.core.started_config;
        [
            ("log", started.log != cfg.log),
            ("inbounds", started.inbounds != cfg.inbounds),
            ("endpoints", started.endpoints != cfg.endpoints),
            ("experimental", started.experimental != cfg.experimental),
            ("http_clients", started.http_clients != cfg.http_clients),
            ("services", started.services != cfg.services),
            ("certificate", started.certificate != cfg.certificate),
            ("ntp", started.ntp != cfg.ntp),
            (
                "network_namespaces",
                started.network_namespaces != cfg.network_namespaces,
            ),
            (
                "certificate_providers",
                started.certificate_providers != cfg.certificate_providers,
            ),
        ]
        .into_iter()
        .filter_map(|(section, changed)| changed.then_some(section))
        .collect()
    }
    pub fn inbounds(&self) -> Vec<Arc<InboundStatus>> {
        self.core.flow_router.inbounds()
    }
    pub fn subscription_node_count(&self, name: &str) -> Option<usize> {
        let view = self.view();
        let sub = view.config.subscriptions.iter().find(|s| s.name == name)?;
        let count = view
            .config
            .nodes()
            .filter(|n| n.subscription_id == Some(sub.id))
            .count();
        let delivered = self.core.delivered_subscriptions.lock().contains(&sub.id);
        (delivered || count > 0).then_some(count)
    }
    pub fn node_subscriptions(&self) -> HashMap<String, String> {
        let view = self.view();
        let mut origins = HashMap::new();
        for node in view.config.nodes() {
            if let Some(sub_id) = node.subscription_id
                && let Some(sub) = view
                    .config
                    .subscriptions
                    .iter()
                    .find(|s| s.enabled && s.id == sub_id)
            {
                origins.insert(node.name.clone(), sub.name.clone());
            }
        }
        origins
    }
    #[cfg(feature = "tailscale")]
    pub fn tailscale_status(&self) -> Vec<crate::tailscale::TailscaleStatusSnapshot> {
        self.core.tailscale_status()
    }
    pub fn shared_outbounds(&self) -> honk_provider::download_route::SharedOutbounds {
        self.core.shared_outbounds()
    }
    /// Checks `cfg` without applying it; returns `Ok(false)` when a remote rule_set lacks a cache.
    pub async fn check(&self, cfg: &Config) -> anyhow::Result<bool> {
        self.core.check_config(cfg).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use honk_inbound::InboundRouter;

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
        assert!(router.check(&config(valid)).await.unwrap());
        let undeclared = r#""rules": [{ "domain": ["a.test"], "outbound": "gone" }],"#;
        assert!(router.check(&config(undeclared)).await.is_err());
        let remote = r#""rule_set": [{
                "tag": "r", "type": "remote", "format": "binary", "url": "https://r.test/r.srs"
            }],
            "rules": [{ "rule_set": ["r"], "outbound": "direct" }],"#;
        assert!(!router.check(&config(remote)).await.unwrap());
        assert_eq!(router.generation(), 1);
        assert!(router.config().routing.rules.is_empty());

        router.reload(&config(valid)).await.unwrap();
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

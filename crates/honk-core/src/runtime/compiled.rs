//! What this build can run, checked before startup changes any kernel state.

use honk_config::Config;
use honk_config::endpoint::EndpointType;

pub(crate) struct CompiledFeatures {
    pub(crate) tailscale: bool,
    pub(crate) wireguard: bool,
    pub(crate) quic: bool,
    pub(crate) naive_outbound: bool,
    pub(crate) acme: bool,
    pub(crate) mcp: bool,
    pub(crate) sing_api: bool,
}

impl CompiledFeatures {
    pub(crate) const THIS_BUILD: Self = Self {
        tailscale: cfg!(feature = "tailscale"),
        wireguard: cfg!(feature = "wireguard"),
        quic: cfg!(feature = "quic"),
        naive_outbound: cfg!(feature = "naive_outbound"),
        acme: cfg!(feature = "acme"),
        mcp: cfg!(feature = "mcp"),
        sing_api: cfg!(feature = "sing_api"),
    };

    /// Refuses a configuration that needs a feature this build lacks.
    pub(crate) fn admit(&self, config: &Config) -> anyhow::Result<()> {
        crate::box_runtime::admit_protocol_features_with(
            config,
            self.quic,
            self.naive_outbound,
            self.acme,
        )?;
        for endpoint in &config.endpoints {
            match endpoint.kind() {
                EndpointType::Tailscale => anyhow::ensure!(
                    self.tailscale,
                    "endpoint '{}' ({}) needs the 'tailscale' feature, which this binary was built without",
                    endpoint.tag(),
                    endpoint.kind().as_str()
                ),
                EndpointType::WireGuard => anyhow::ensure!(
                    self.wireguard,
                    "endpoint '{}' ({}) needs the 'wireguard' feature, which this binary was built without",
                    endpoint.tag(),
                    endpoint.kind().as_str()
                ),
                EndpointType::Masque => anyhow::ensure!(
                    self.wireguard,
                    "endpoint '{}' (masque) needs the 'wireguard' feature (shared netstack/Noise engine), rebuild with --features wireguard",
                    endpoint.tag()
                ),
            }
        }
        anyhow::ensure!(
            self.mcp
                || (!config.mcp().is_some_and(|m| m.enabled)
                    && !config.services.iter().any(|s| matches!(
                        s,
                        honk_config::experimental::SystemServiceConfig::Mcp(_)
                    ))),
            "mcp is not included in this build, rebuild with --features mcp"
        );
        admit_clash_api(config)?;
        anyhow::ensure!(
            self.sing_api || config.api_services().next().is_none(),
            "services[type=\"api\"] is not included in this build, rebuild with --features sing_api"
        );
        Ok(())
    }
}

/// The Clash API is gone; `default_mode` and `mode_list` configure routing and stay.
pub fn admit_clash_api(config: &Config) -> anyhow::Result<()> {
    let api = &config.experimental.clash_api;
    let modes_only = honk_config::experimental::ClashApiConfig {
        default_mode: api.default_mode.clone(),
        mode_list: api.mode_list.clone(),
        ..Default::default()
    };
    anyhow::ensure!(
        *api == modes_only,
        "honk no longer has a Clash API: replace the experimental.clash_api settings other than default_mode and mode_list with experimental.native_api"
    );
    Ok(())
}

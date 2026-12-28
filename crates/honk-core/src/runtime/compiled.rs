//! What this build can run, checked before startup changes any kernel state.

use honk_config::Config;
use honk_config::endpoint::EndpointType;

pub(crate) struct CompiledFeatures {
    pub(crate) tailscale: bool,
    pub(crate) wireguard: bool,
    pub(crate) quic: bool,
    pub(crate) naive_outbound: bool,
    pub(crate) clash_api: bool,
    pub(crate) v2ray_api: bool,
}

impl CompiledFeatures {
    pub(crate) const THIS_BUILD: Self = Self {
        tailscale: cfg!(feature = "tailscale"),
        wireguard: cfg!(feature = "wireguard"),
        quic: cfg!(feature = "quic"),
        naive_outbound: cfg!(feature = "naive_outbound"),
        clash_api: cfg!(feature = "clash_api"),
        v2ray_api: cfg!(feature = "v2ray_api"),
    };

    /// Refuses a configuration that needs a feature this build lacks.
    pub(crate) fn admit(&self, config: &Config) -> anyhow::Result<()> {
        crate::box_runtime::admit_protocol_features_with(config, self.quic, self.naive_outbound)?;
        for endpoint in &config.endpoints {
            let (feature, compiled) = match endpoint.kind() {
                EndpointType::Tailscale => ("tailscale", self.tailscale),
                EndpointType::WireGuard | EndpointType::Masque => ("wireguard", self.wireguard),
            };
            anyhow::ensure!(
                compiled,
                "endpoint '{}' ({}) needs the '{feature}' feature, which this binary was built without",
                endpoint.tag(),
                endpoint.kind().as_str()
            );
        }
        anyhow::ensure!(
            self.clash_api
                || config
                    .experimental
                    .clash_api
                    .external_controller
                    .trim()
                    .is_empty(),
            "experimental.clash_api.external_controller is configured, but this build was compiled without the clash-api feature"
        );
        anyhow::ensure!(
            self.v2ray_api || config.api_services().next().is_none(),
            "services has an entry of type 'api', but this build was compiled without the v2ray_api feature"
        );
        Ok(())
    }
}

//! What this build can run, checked before startup changes any kernel state.

use honk_config::Config;
use honk_config::endpoint::EndpointType;
use honk_config::inbound::InboundType;

pub(crate) struct CompiledFeatures {
    pub(crate) server: bool,
    pub(crate) tailscale: bool,
    pub(crate) clash_api: bool,
}

impl CompiledFeatures {
    pub(crate) const THIS_BUILD: Self = Self {
        server: cfg!(feature = "server"),
        tailscale: cfg!(feature = "tailscale"),
        clash_api: cfg!(feature = "clash_api"),
    };

    /// Refuses a configuration that needs a feature this build lacks.
    pub(crate) fn admit(&self, config: &Config) -> anyhow::Result<()> {
        for inbound in &config.inbounds {
            anyhow::ensure!(
                self.server || inbound.kind() == InboundType::Ebpf,
                "inbound '{}' ({}) needs the 'server' feature, which this binary was built without",
                inbound.tag(),
                inbound.kind().as_str()
            );
        }
        for endpoint in &config.endpoints {
            // WireGuard and MASQUE endpoints only serve userspace inbounds and
            // their own peers; a Tailscale one is an outbound of its own.
            let (feature, compiled) = match endpoint.kind() {
                EndpointType::Tailscale => ("tailscale", self.tailscale),
                EndpointType::WireGuard | EndpointType::Masque => ("server", self.server),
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
            self.clash_api || config.api_services().next().is_none(),
            "services has an entry of type 'api', but this build was compiled without the clash-api feature"
        );
        Ok(())
    }
}

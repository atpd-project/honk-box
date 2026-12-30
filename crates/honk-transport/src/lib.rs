#![recursion_limit = "256"]

//! Transport, dialer, TLS, REALITY, and core QUIC building blocks.

pub mod addr;
pub mod address_race;
pub mod admission;
pub mod bootstrap;
pub mod dialer;
pub mod error;
pub mod flow_observation;
pub mod h2_connect;
pub mod h3_wire;
pub mod headroom;
pub mod http_client;
pub mod mux;
pub mod naive_padding;
pub mod netns;
pub mod obfs;
pub mod quic;
#[cfg(feature = "reality")]
pub mod reality;
#[cfg(not(feature = "reality"))]
pub mod reality {
    use crate::tls::TlsStream;
    use boring::ssl::SslRef;
    use honk_config::node::Node;
    use std::io;
    use std::os::raw::c_int;

    const REALITY_DISABLED_MSG: &str =
        "reality is not included in this build, rebuild with --features reality";

    #[derive(Clone, Debug, Default)]
    pub struct RealityConfig {
        pub public_key: [u8; 32],
        pub short_id: [u8; 8],
        pub server_name: String,
        pub mldsa65_verify: Option<[u8; honk_config::node::MLDSA65_VERIFY_KEY_LEN]>,
        pub cipher_suites: Vec<u16>,
        #[doc(hidden)]
        pub fragment: crate::tls::fragment::NodeFragmentPolicy,
    }

    #[derive(Debug, thiserror::Error)]
    #[error("REALITY server presented a real certificate (potential MITM or redirection)")]
    pub struct RealityMaskCertificate;

    pub fn parse_reality_config(node: &Node) -> anyhow::Result<Option<RealityConfig>> {
        let Some(tls) = node.tls() else {
            return Ok(None);
        };
        if tls
            .effective_reality_public_key()
            .map_err(anyhow::Error::msg)?
            .is_none()
        {
            return Ok(None);
        }
        anyhow::bail!("{REALITY_DISABLED_MSG}")
    }

    pub async fn reality_connect<S>(
        _stream: S,
        _config: &RealityConfig,
        _chrome: bool,
    ) -> anyhow::Result<TlsStream<S>>
    where
        S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
    {
        anyhow::bail!("{REALITY_DISABLED_MSG}")
    }

    pub async fn reality_connect_with_key_shares<S>(
        _stream: S,
        _config: &RealityConfig,
        _chrome: bool,
        _hybrid: bool,
        _alpn: Option<&[u8]>,
    ) -> anyhow::Result<TlsStream<S>>
    where
        S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
    {
        anyhow::bail!("{REALITY_DISABLED_MSG}")
    }

    pub async fn reality_connect_with_key_shares_and_retainer<S>(
        _stream: S,
        _config: &RealityConfig,
        _chrome: bool,
        _hybrid: bool,
        _alpn: Option<&[u8]>,
        _retain_error: fn(&io::Error) -> Option<io::Error>,
    ) -> anyhow::Result<TlsStream<S>>
    where
        S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
    {
        anyhow::bail!("{REALITY_DISABLED_MSG}")
    }

    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    pub extern "C" fn reality_fixup_cb(
        _ssl: *mut boring_sys::SSL,
        _msg: *mut u8,
        _msg_len: usize,
    ) -> c_int {
        0
    }

    pub fn setup_reality_ssl(
        _ssl: &SslRef,
        _config: &RealityConfig,
        _hybrid: bool,
    ) -> anyhow::Result<()> {
        anyhow::bail!("{REALITY_DISABLED_MSG}")
    }

    pub fn set_allow_ed25519_sigalg_fallback(
        _builder: &mut boring::ssl::SslAcceptorBuilder,
        _enabled: bool,
    ) {
    }
}
pub mod session;
pub mod shared_error;
#[cfg(any(target_os = "linux", target_os = "android"))]
pub mod splice;
pub mod stream;
pub mod system_dns;
pub mod tasks;
#[cfg(test)]
pub(crate) mod test_support;
pub mod tls;
pub mod transport;
pub mod transport_quality;
pub mod tx_pipeline;
pub mod uot;
pub mod util;
pub mod v2ray_transport;

pub use dialer::{Dialer, OutboundDialer};
pub use honk_adapter::clock;
pub use quic::boring as quic_boring;
pub use shared_error::SharedError;
pub use stream::{
    FramePoison, FrameWrite, Http1Head, PrependStream, ProxyStream, network_allows_udp,
    read_http1_head,
};
pub use tasks::AbortOnDrop;
pub use util::{connect_marked, connect_marked_addr, connect_outbound, udp_marked_bind};

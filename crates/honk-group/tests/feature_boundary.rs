use honk_config::node::{Node, OutboundConfig, VmessConfig};
use honk_outbound::ProxyRegistry;
use honk_outbound::runtime::{OutboundRuntimeRegistry, ProtocolRuntime};
use std::sync::Arc;

#[tokio::test]
async fn parsed_vless_and_vmess_have_backends_unconditionally() {
    let vless = Node::from_share_link(
        "vless://00000000-0000-4000-8000-000000000001@127.0.0.1:9?security=none&mux=h2mux&udp=1",
    )
    .unwrap();
    let mut vmess = Node {
        name: "vmess".into(),
        host: "127.0.0.1".into(),
        port: 9,
        outbound: OutboundConfig::Vmess(VmessConfig {
            uuid: Some("00000000-0000-4000-8000-000000000001".into()),
            udp_over_tcp: true,
            ..Default::default()
        }),
        ..Default::default()
    };
    vmess.id = vmess.derive_id();

    let registry = ProxyRegistry::default_resolver().unwrap();
    assert!(registry.find(vless.protocol()).is_some());
    assert!(registry.find(vmess.protocol()).is_some());

    let generation = Arc::new(OutboundRuntimeRegistry::build(&[vless.clone(), vmess]).unwrap());
    assert!(matches!(
        generation.get(&vless.id).unwrap().runtime,
        ProtocolRuntime::Vless(_)
    ));
    generation.shutdown().await;
}

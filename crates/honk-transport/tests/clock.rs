//! The clock belongs to the process, so this test has one of its own.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use boring::ssl::{SslAcceptor, SslMethod, SslVerifyMode};
use honk_config::node::{Node, OutboundConfig, TlsOptions, TrojanConfig};
use honk_transport::quic::boring::{ServerClientAuth, configure_server_pem_and_client_auth};
use honk_transport::{clock, tls::build_connector};

#[tokio::test]
async fn certificates_are_checked_at_the_corrected_time() {
    let mut params = rcgen::CertificateParams::new(vec!["localhost".to_owned()]).unwrap();
    params.not_before = rcgen::date_time_ymd(2020, 1, 1);
    params.not_after = rcgen::date_time_ymd(2021, 1, 1);
    let key = rcgen::KeyPair::generate().unwrap();
    let cert = params.self_signed(&key).unwrap().pem();
    let key = key.serialize_pem();
    // TLS 1.2, where the client hears of a refused certificate while it connects.
    let mut acceptor = SslAcceptor::mozilla_intermediate(SslMethod::tls()).unwrap();
    configure_server_pem_and_client_auth(
        &mut acceptor,
        cert.as_bytes(),
        key.as_bytes(),
        &[],
        ServerClientAuth {
            ca_pem: Some(cert.as_bytes()),
            verify_mode: SslVerifyMode::PEER | SslVerifyMode::FAIL_IF_NO_PEER_CERT,
            accept_any: false,
        },
        "test",
    )
    .unwrap();
    let acceptor = acceptor.build();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let _ = acceptor.accept(stream.unwrap());
        }
    });

    let node = Node {
        outbound: OutboundConfig::Trojan(TrojanConfig {
            tls: TlsOptions {
                certificate: vec![cert.clone()],
                client_certificate: vec![cert],
                client_key: vec![key],
                ..Default::default()
            },
            ..Default::default()
        }),
        ..Default::default()
    };
    let connects = async || {
        let tcp = tokio::net::TcpStream::connect(address).await.unwrap();
        let connector = build_connector(&node).unwrap();
        connector.connect("localhost", tcp).await.is_ok()
    };
    assert!(!connects().await, "the certificate expired");
    let in_2020 = UNIX_EPOCH + Duration::from_secs(1_593_561_600);
    let behind = SystemTime::now().duration_since(in_2020).unwrap();
    clock::set_offset_ms(-(behind.as_millis() as i64));
    assert!(connects().await, "both sides check at the corrected time");
}

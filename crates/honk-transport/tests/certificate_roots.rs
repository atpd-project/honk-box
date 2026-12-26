//! The trusted roots belong to the process, so this test has one of its own.

use boring::x509::X509;
use honk_config::config::{CertificateConfig, CertificateStore};
use honk_transport::tls::{has_configured_roots, install_roots, root_store};

fn trusted(cert: &X509) -> bool {
    let chain = boring::stack::Stack::new().unwrap();
    boring::x509::X509StoreContext::new()
        .unwrap()
        .init(&root_store().unwrap(), cert, &chain, |context| {
            context.verify_cert()
        })
        .unwrap()
}

#[test]
fn connections_trust_what_the_certificate_section_names() {
    let own = rcgen::generate_simple_self_signed(["ca.example".to_owned()]).unwrap();
    let pem = own.cert.pem();
    let own = X509::from_pem(pem.as_bytes()).unwrap();
    let mozilla = X509::from_der(webpki_root_certs::TLS_SERVER_ROOT_CERTS[0].as_ref()).unwrap();
    let trusts = || (has_configured_roots(), trusted(&own), trusted(&mozilla));
    assert_eq!(trusts(), (false, false, true));

    let mut config = CertificateConfig {
        store: CertificateStore::None,
        certificate: vec![pem],
        ..Default::default()
    };
    install_roots(Some(&config)).unwrap();
    assert_eq!(trusts(), (true, true, false));
    config.store = CertificateStore::Mozilla;
    install_roots(Some(&config)).unwrap();
    assert_eq!(trusts(), (true, true, true));
    install_roots(None).unwrap();
    assert_eq!(trusts(), (false, false, true));
}

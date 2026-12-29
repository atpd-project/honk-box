use super::tests::{admit, fixture};
use super::*;

fn masque(cert: &str, key: &str) -> serde_json::Value {
    serde_json::json!({
        "endpoints": [{
            "tag": "masque-in",
            "type": "masque",
            "listen": "127.0.0.1",
            "listen_port": 8443,
            "address": ["10.77.0.1/24"],
            "username": "alice",
            "password": "secret",
            "tls": { "certificate_path": cert, "key_path": key }
        }]
    })
}

fn trojan(tls: serde_json::Value) -> serde_json::Value {
    let inbound = |tag: &str, port: u16| {
        serde_json::json!({
            "type": "trojan",
            "tag": tag,
            "listen": "127.0.0.1",
            "listen_port": port,
            "users": [{ "name": "alice", "password": "secret" }],
            "tls": tls
        })
    };
    serde_json::json!({
        "inbounds": [
            { "type": "ebpf", "tag": "ebpf-in", "nfqueue_enable": false, "dial_mode": "ip" },
            inbound("trojan-a", 8443),
            inbound("trojan-b", 8444)
        ]
    })
}

/// The refusal code; the text must name neither the path nor the file.
fn refused(directory: &Path, extra: serde_json::Value) -> (&'static str, String) {
    let active = fixture(directory, serde_json::json!({})).config;
    let error = admit(fixture(directory, extra), &active).err().unwrap();
    assert!(!error.to_string().contains(".pem"), "{error}");
    (error.diagnostic.code, error.diagnostic.setting.to_string())
}

fn admitted(directory: &Path, extra: serde_json::Value) -> Vec<PathBuf> {
    let active = fixture(directory, serde_json::json!({})).config;
    let admitted = admit(fixture(directory, extra), &active).unwrap();
    let data_dir = Path::new(&active.runtime().data_dir);
    assert_eq!(
        admitted.dependencies,
        admitted
            .recapture_dependencies(&active, data_dir, SourceLimits::default(), &[])
            .unwrap()
    );
    admitted
        .dependencies
        .into_iter()
        .map(|dependency| dependency.path)
        .collect()
}

#[test]
fn missing_tls_files_fail_offline_validation() {
    let temp = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(temp.path()).unwrap();
    let file = |name: &str| root.join(name).to_string_lossy().into_owned();
    let (cert, key, client_ca) = (file("cert.pem"), file("key.pem"), file("ca.pem"));
    let inbound = trojan(serde_json::json!({
        "enabled": true,
        "certificate_path": cert,
        "key_path": key,
        "client_certificate_path": [client_ca]
    }));
    let origin = serde_json::json!({
        "certificate_providers": [
            { "type": "origin_ca", "tag": "cf", "certificate_path": cert, "key_path": key }
        ]
    });
    let mut acme_files = trojan(serde_json::json!({
        "enabled": true,
        "certificate_provider": "le"
    }));
    for index in [1usize, 2] {
        acme_files["inbounds"][index]["type"] = "hysteria2".into();
    }
    // Without a user the provider starts and waits for the files.
    let acme = serde_json::json!([
        { "type": "acme", "tag": "le", "certificate_path": cert, "key_path": key }
    ]);
    assert!(admitted(&root, serde_json::json!({ "certificate_providers": acme })).is_empty());
    acme_files["certificate_providers"] = acme;
    let mut tuic = trojan(serde_json::json!({
        "enabled": false,
        "certificate_path": cert,
        "key_path": key
    }));
    for index in [1usize, 2] {
        tuic["inbounds"][index]["type"] = "tuic".into();
        tuic["inbounds"][index]["users"] = serde_json::json!([{
            "uuid": "00000000-0000-4000-8000-000000000001",
            "password": "secret"
        }]);
    }
    let cases = [
        ("endpoints", masque(&cert, &key)),
        ("inbounds", inbound.clone()),
        ("inbounds", tuic),
        ("certificate_providers", origin),
        ("certificate_providers", acme_files),
    ];
    let missing = |setting: &str| ("missing-offline-dependency", setting.to_owned());
    for (setting, config) in &cases {
        assert_eq!(refused(&root, config.clone()), missing(setting));
    }
    fs::write(&cert, "certificate").unwrap();
    for (setting, config) in &cases {
        assert_eq!(refused(&root, config.clone()), missing(setting));
    }
    fs::write(&key, "key").unwrap();
    assert_eq!(refused(&root, inbound.clone()), missing("inbounds"));
    fs::write(&client_ca, "client CA").unwrap();
    // Two inbounds share the files, which count once.
    assert_eq!(admitted(&root, inbound).len(), 3);
    for (_, config) in cases {
        assert!(admitted(&root, config).contains(&PathBuf::from(&key)));
    }
}

#[test]
fn unread_tls_files_are_not_required() {
    let temp = tempfile::tempdir().unwrap();
    let disabled = trojan(serde_json::json!({
        "enabled": false,
        "certificate_path": "/nonexistent/cert.pem",
        "key_path": "/nonexistent/key.pem"
    }));
    // This provider issues the certificate and writes the files itself.
    let acme = serde_json::json!({
        "certificate_providers": [{
            "type": "acme",
            "tag": "le",
            "domain": ["example.com"],
            "certificate_path": "/nonexistent/cert.pem",
            "key_path": "/nonexistent/key.pem"
        }]
    });
    let config = fixture(temp.path(), disabled).config;
    assert!(tls_files(&config).is_empty());
    assert!(admitted(temp.path(), acme).is_empty());
}

#[test]
fn tls_files_outside_the_roots_need_the_running_configuration_to_name_them() {
    let temp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let cert = outside.path().join("cert.pem");
    let key = outside.path().join("key.pem");
    fs::write(&cert, "certificate").unwrap();
    fs::write(&key, "key").unwrap();
    let config = masque(&cert.to_string_lossy(), &key.to_string_lossy());
    assert_eq!(
        refused(temp.path(), config.clone()),
        ("offline-dependency-denied", "endpoints".to_owned())
    );
    let loaded = fixture(temp.path(), config);
    let active = loaded.config.clone();
    assert_eq!(admit(loaded, &active).unwrap().dependencies.len(), 2);
}

#[test]
fn tls_files_leave_the_source_budget_alone() {
    let temp = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(temp.path()).unwrap();
    let providers: Vec<_> = (0..SourceLimits::DEFAULT.max_sources)
        .map(|index| {
            let cert = root.join(format!("{index}-cert.pem"));
            let key = root.join(format!("{index}-key.pem"));
            fs::write(&cert, "certificate").unwrap();
            fs::write(&key, "key").unwrap();
            serde_json::json!({
                "type": "origin_ca",
                "tag": format!("cf-{index}"),
                "certificate_path": cert,
                "key_path": key
            })
        })
        .collect();
    let files = admitted(
        &root,
        serde_json::json!({ "certificate_providers": providers }),
    );
    assert_eq!(files.len(), 2 * SourceLimits::DEFAULT.max_sources);
}

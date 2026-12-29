//! `check` on a sing-box 1.15 client configuration: parsing, validation, the
//! routing rules and the runtime assembly.

use std::process::Command;

#[test]
fn check_accepts_a_sing_box_client_configuration() {
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../honk-config/tests/fixtures/sing_box_1_15.json"
    );
    let output = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .args(["check", "--config", fixture])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    let ignored: Vec<_> = stderr
        .lines()
        .filter(|line| line.contains("[ignored-") || line.contains("[unknown-"))
        // honk resolves DNS server names with `route.default_domain_resolver`.
        .filter(|line| !line.contains("dns.servers[3].domain_resolver"))
        // Health checks of all groups use one global interval.
        .filter(|line| !line.contains("outbounds[3].interval"))
        .collect();
    assert!(ignored.is_empty(), "{ignored:?}");
}

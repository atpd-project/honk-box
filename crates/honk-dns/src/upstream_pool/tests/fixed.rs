use honk_config::dns::DnsConfig;

use super::*;
use crate::forwarder::DnsUpstreamPool;

fn query(name: &str, qtype: u16) -> Vec<u8> {
    let mut wire = vec![0x12, 0x34, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in name.split('.') {
        wire.push(label.len() as u8);
        wire.extend_from_slice(label.as_bytes());
    }
    wire.extend_from_slice(&[0, (qtype >> 8) as u8, qtype as u8, 0, 1]);
    wire
}

fn pool(config: serde_json::Value) -> UpstreamPool {
    let config: DnsConfig = serde_json::from_value(config).unwrap();
    UpstreamPool::new(&config.upstreams(), make_router()).unwrap()
}

/// `(rcode, answer count, last four bytes)` of the answer.
async fn ask(pool: &UpstreamPool, server: &str, name: &str, qtype: u16) -> (u8, u8, [u8; 4]) {
    let wire = pool.query(server, &query(name, qtype)).await.unwrap();
    assert_eq!(wire[..2], [0x12, 0x34]);
    let tail = wire[wire.len() - 4..].try_into().unwrap();
    (wire[3] & 0x0f, wire[7], tail)
}

#[tokio::test]
async fn hosts_server_answers_its_names_and_nxdomain_for_the_rest() {
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(
        file.path(),
        "192.0.2.7 file.test both.test\n2001:db8::7 six.test\n",
    )
    .unwrap();
    let pool = pool(serde_json::json!({ "servers": [{
        "type": "hosts",
        "tag": "table",
        "path": file.path(),
        "predefined": { "both.test": "192.0.2.1", "alias.test": "file.test" }
    }] }));

    assert_eq!(
        ask(&pool, "table", "FILE.test", 1).await,
        (0, 1, [192, 0, 2, 7])
    );
    assert_eq!(
        ask(&pool, "table", "both.test", 1).await,
        (0, 1, [192, 0, 2, 1])
    );
    assert_eq!(
        ask(&pool, "table", "alias.test", 1).await,
        (0, 1, [192, 0, 2, 7])
    );
    let (rcode, answers, _) = ask(&pool, "table", "six.test", 1).await;
    assert_eq!((rcode, answers), (0, 0), "the name exists in IPv6 only");
    for (name, qtype) in [("other.test", 1), ("file.test", 16)] {
        let (rcode, answers, _) = ask(&pool, "table", name, qtype).await;
        assert_eq!((rcode, answers), (3, 0), "{name} type {qtype}");
    }
}

#[tokio::test]
async fn rcode_server_answers_its_code() {
    let pool = pool(serde_json::json!({ "servers": [
        { "type": "rcode", "tag": "default" },
        { "type": "rcode", "tag": "refused", "code": "refused" },
        { "type": "rcode", "tag": "missing", "code": "name_error" }
    ] }));
    for (server, expected) in [("default", 0), ("refused", 5), ("missing", 3)] {
        let (rcode, answers, _) = ask(&pool, server, "any.test", 1).await;
        assert_eq!((rcode, answers), (expected, 0), "{server}");
    }
}

#[test]
fn hosts_server_reports_a_missing_file_and_an_alias_loop() {
    for server in [
        serde_json::json!({ "path": "/nonexistent/hosts" }),
        serde_json::json!({ "predefined": { "a.test": "b.test", "b.test": "a.test" } }),
    ] {
        let mut server = server;
        server["type"] = "hosts".into();
        server["tag"] = "table".into();
        let config: DnsConfig =
            serde_json::from_value(serde_json::json!({ "servers": [server] })).unwrap();
        let error = UpstreamPool::new(&config.upstreams(), make_router())
            .err()
            .expect("an unusable table must fail the build");
        assert!(format!("{error:#}").contains("'table'"), "{error:#}");
    }
}

#[test]
fn preferred_by_matches_the_names_of_hosts_and_local_servers() {
    use crate::routing::DnsRequestDecision;

    let config: DnsConfig = serde_json::from_value(serde_json::json!({
        "servers": [
            { "type": "udp", "tag": "remote", "server": "192.0.2.1" },
            { "type": "hosts", "tag": "table", "path": "/dev/null",
              "predefined": { "a.test": "192.0.2.2", "alias.test": "elsewhere.test" } },
            { "type": "local", "tag": "system" }
        ],
        "rules": [
            { "preferred_by": "table", "server": "table" },
            { "preferred_by": "system", "server": "system" }
        ],
        "final": "remote"
    }))
    .unwrap();
    let router = Arc::new(DnsRouter::new_from_dns_config(&config).unwrap());
    assert_eq!(
        router.select_request("a.test", 1),
        DnsRequestDecision::Upstream("remote".into()),
        "no pool answers for the servers yet"
    );
    let _pool = UpstreamPool::new(&config.upstreams(), Arc::clone(&router)).unwrap();
    for (name, server) in [
        ("A.test", "table"),
        ("alias.test", "table"),
        ("localhost", "system"),
        ("elsewhere.test", "remote"),
    ] {
        assert_eq!(
            router.select_request(name, 1),
            DnsRequestDecision::Upstream(server.into()),
            "{name}"
        );
    }
}

//! The userspace binary from a cold start: provider nodes have to reach the
//! group that uses them, and traffic has to leave through one of them.
#![cfg(not(all(unix, feature = "core")))]

use std::io::{Read as _, Write as _};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const TARGET: [u8; 4] = [192, 0, 2, 1];

fn serve(handle: impl Fn(TcpStream) -> std::io::Result<()> + Send + Sync + 'static) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let handle = std::sync::Arc::new(handle);
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let handle = std::sync::Arc::clone(&handle);
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let _ = handle(stream);
            });
        }
    });
    address
}

/// A SOCKS5 node that answers health checks and reports a request for [`TARGET`].
fn socks_node() -> (SocketAddr, mpsc::Receiver<()>) {
    let (seen, requests) = mpsc::channel();
    let address = serve(move |mut stream| {
        let mut greeting = [0; 2];
        stream.read_exact(&mut greeting)?;
        stream.read_exact(&mut vec![0; greeting[1].into()])?;
        stream.write_all(&[5, 0])?;
        let mut request = [0; 10];
        stream.read_exact(&mut request)?;
        if request[4..8] == TARGET {
            let _ = seen.send(());
        }
        stream.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0])?;
        let _ = stream.read(&mut [0; 1024])?;
        stream.write_all(b"HTTP/1.1 204 No Content\r\ncontent-length: 0\r\n\r\n")
    });
    (address, requests)
}

fn request_through(inbound: u16) -> std::io::Result<()> {
    let mut stream = TcpStream::connect(("127.0.0.1", inbound))?;
    stream.set_read_timeout(Some(Duration::from_secs(1)))?;
    stream.write_all(&[5, 1, 0])?;
    stream.read_exact(&mut [0; 2])?;
    let [a, b, c, d] = TARGET;
    stream.write_all(&[5, 1, 0, 1, a, b, c, d, 0, 80])?;
    stream.read_exact(&mut [0; 10])
}

fn assert_provider_carries_traffic(provider: &serde_json::Value, requests: &mpsc::Receiver<()>) {
    // Left over from the previous provider.
    while requests.try_recv().is_ok() {}
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("config.json");
    let log = directory.path().join("log");
    let inbound = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let source = serde_json::json!({
        "providers": [provider],
        "inbounds": [{
            "type": "mixed", "tag": "in", "listen": "127.0.0.1", "listen_port": inbound
        }],
        "outbounds": [{ "type": "selector", "tag": "pick", "providers": ["p"] }],
        "route": { "final": "pick" },
        "experimental": { "runtime": {
            "data_dir": directory.path().join("data"),
            "tcp_check_url": ["http://192.0.2.9/"]
        }}
    });
    std::fs::write(&config, source.to_string()).unwrap();
    let output = std::fs::File::create(&log).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .arg("--config")
        .arg(&config)
        .stdin(Stdio::null())
        .stderr(output.try_clone().unwrap())
        .stdout(output)
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut carried = false;
    while !carried && Instant::now() < deadline && child.try_wait().unwrap().is_none() {
        let _ = request_through(inbound);
        carried = requests.recv_timeout(Duration::from_millis(100)).is_ok();
    }
    let _ = child.kill();
    child.wait().unwrap();
    let log = String::from_utf8_lossy(&std::fs::read(&log).unwrap()).into_owned();
    assert!(carried, "{provider}\n{log}");
    assert!(!log.contains("routing is not ready yet"), "{log}");
}

#[test]
fn a_remote_provider_supplies_its_group_at_the_first_start() {
    let (node, requests) = socks_node();
    let body = format!("socks5://{node}#one\n");
    let subscription = serve(move |mut stream| {
        let _ = stream.read(&mut [0; 4096])?;
        write!(
            stream,
            "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        )
    });
    assert_provider_carries_traffic(
        &serde_json::json!({
            "type": "remote", "tag": "p", "url": format!("http://{subscription}/sub")
        }),
        &requests,
    );
}

#[test]
fn a_provider_file_supplies_the_group_without_a_download() {
    let (node, requests) = socks_node();
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("nodes.txt");
    std::fs::write(&file, format!("socks5://{node}#one\n")).unwrap();
    // Refuses every connection, like a blocked subscription host.
    let refused = "http://127.0.0.1:1/sub";
    for provider in [
        serde_json::json!({ "type": "local", "tag": "p", "path": file }),
        serde_json::json!({ "type": "remote", "tag": "p", "url": refused, "path": file }),
        serde_json::json!({ "type": "remote", "tag": "p", "url": refused, "initial_path": file }),
    ] {
        assert_provider_carries_traffic(&provider, &requests);
    }
}

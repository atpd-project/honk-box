use prost::Message;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;

use super::*;

mod websocket;

const SERVICE: &str = "/daemon.StartedService";

struct Running {
    addr: SocketAddr,
    listeners: Listeners,
    engine: Engine,
    _data: tempfile::TempDir,
}

async fn start(service: Value) -> Running {
    start_with(service, |engine| engine).await
}

async fn start_with(mut service: Value, prepare: impl FnOnce(Engine) -> Engine) -> Running {
    service["type"] = json!("api");
    service["listen_port"] = json!(1);
    let config = json!({
        "outbounds": [
            { "type": "socks", "tag": "one", "server": "192.0.2.1", "server_port": 1080 },
            { "type": "socks", "tag": "two", "server": "192.0.2.2", "server_port": 1080 },
            { "type": "selector", "tag": "group", "outbounds": ["one", "two"] },
            { "type": "urltest", "tag": "auto", "outbounds": ["one", "two"] }
        ],
        "services": [service],
        "route": { "final": "group" }
    });
    let config = Config::from_json_str(&config.to_string()).unwrap();
    config.validate().unwrap();
    let mut api = config.api_services().next().unwrap().clone();
    api.listen = "127.0.0.1:0".to_owned();
    let data = tempfile::tempdir().unwrap();
    let mut listeners = Listeners::default();
    let core =
        honk_core::engine::EngineCore::build_with_options(&config, None, None, None, false, None)
            .expect("build EngineCore for sing_api test");
    let engine = prepare(Engine::from_core(core));
    let (listener, addr) = bind_one(&api).await.unwrap();
    listeners.serve_one(&api, listener, addr, &engine, "info", data.path());
    Running {
        addr,
        listeners,
        engine,
        _data: data,
    }
}

fn framed(message: &impl Message) -> Vec<u8> {
    let message = message.encode_to_vec();
    let mut frame = vec![0];
    frame.extend_from_slice(&(message.len() as u32).to_be_bytes());
    frame.extend(message);
    frame
}

/// The head and the body of an HTTP/1.0 answer, which has no chunks.
async fn http(addr: SocketAddr, head: &str, body: &[u8]) -> (String, Vec<u8>) {
    let mut stream = TcpStream::connect(addr).await.unwrap();
    let head = format!("{head} HTTP/1.0\r\ncontent-length: {}\r\n\r\n", body.len());
    stream.write_all(head.as_bytes()).await.unwrap();
    stream.write_all(body).await.unwrap();
    let mut reply = Vec::new();
    stream.read_to_end(&mut reply).await.unwrap();
    split(reply)
}

fn split(reply: Vec<u8>) -> (String, Vec<u8>) {
    let end = reply.windows(4).position(|at| at == b"\r\n\r\n").unwrap();
    let head = String::from_utf8(reply[..end].to_vec()).unwrap();
    (head.to_ascii_lowercase(), reply[end + 4..].to_vec())
}

/// Calls `method` over gRPC-Web with extra header lines.
async fn web(
    addr: SocketAddr,
    method: &str,
    headers: &str,
    request: &impl Message,
) -> (String, Vec<u8>) {
    let mut stream = TcpStream::connect(addr).await.unwrap();
    let body = framed(request);
    let head = format!(
        "POST {SERVICE}/{method} HTTP/1.0\r\nhost: {addr}\r\n{headers}content-type: application/grpc-web+proto\r\ncontent-length: {}\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).await.unwrap();
    stream.write_all(&body).await.unwrap();
    let mut reply = Vec::new();
    stream.read_to_end(&mut reply).await.unwrap();
    split(reply)
}

/// The first message of `body`, and what follows it.
fn first<M: Message + Default>(body: &[u8]) -> (M, &[u8]) {
    assert_eq!(body[0], 0);
    let length = u32::from_be_bytes(body[1..5].try_into().unwrap()) as usize;
    (
        M::decode(&body[5..5 + length]).unwrap(),
        &body[5 + length..],
    )
}

async fn unary<M: Message + Default>(
    addr: SocketAddr,
    method: &str,
    request: &impl Message,
) -> Result<M, String> {
    let (head, body) = web(addr, method, "", request).await;
    assert!(head.starts_with("http/1.0 200"), "{head}");
    if body.is_empty() {
        let status = head.split("grpc-status: ").nth(1).unwrap();
        return Err(status.lines().next().unwrap().to_owned());
    }
    let (message, trailers) = first(&body);
    assert_eq!(trailers[0], 0x80);
    assert_eq!(&trailers[5..], b"grpc-status: 0\r\n");
    Ok(message)
}

/// The first message of a subscription over HTTP/1.0, which stays open.
async fn subscribed<M: Message + Default>(addr: SocketAddr, method: &str) -> M {
    let mut stream = TcpStream::connect(addr).await.unwrap();
    let body = framed(&proto::Empty {});
    let head = format!(
        "POST {SERVICE}/{method} HTTP/1.0\r\nhost: {addr}\r\ncontent-type: application/grpc-web\r\ncontent-length: {}\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).await.unwrap();
    stream.write_all(&body).await.unwrap();
    while !head_ends(&mut stream).await {}
    let mut prefix = [0; 5];
    stream.read_exact(&mut prefix).await.unwrap();
    let length = u32::from_be_bytes(prefix[1..].try_into().unwrap());
    let mut message = vec![0; length as usize];
    stream.read_exact(&mut message).await.unwrap();
    M::decode(&*message).unwrap()
}

/// Reads one line and says whether it was the empty one after the head.
async fn head_ends(stream: &mut TcpStream) -> bool {
    let mut length = 0;
    while stream.read_u8().await.unwrap() != b'\n' {
        length += 1;
    }
    length == 1
}

#[tokio::test]
async fn a_dashboard_lists_and_switches_outbounds() {
    let api = start(json!({})).await;
    let version: proto::Version = unary(api.addr, "GetVersion", &proto::Empty {})
        .await
        .unwrap();
    assert!(version.version.starts_with("honk "));

    let groups: proto::Groups = subscribed(api.addr, "SubscribeGroups").await;
    let [group, auto] = &groups.group[..] else {
        panic!("{groups:?}");
    };
    assert_eq!((&*group.tag, &*group.kind), ("group", "selector"));
    assert!(group.selectable && !auto.selectable);
    assert_eq!((&*group.selected, group.items.len()), ("one", 2));
    assert_eq!((&*auto.kind, &*auto.items[0].kind), ("urltest", "socks"));

    let select = async |group: &str, outbound: &str| {
        let request = proto::SelectOutboundRequest {
            group_tag: group.to_owned(),
            outbound_tag: outbound.to_owned(),
        };
        unary::<proto::Empty>(api.addr, "SelectOutbound", &request).await
    };
    select("group", "two").await.unwrap();
    let groups: proto::Groups = subscribed(api.addr, "SubscribeGroups").await;
    assert_eq!(groups.group[0].selected, "two");
    assert_eq!(select("none", "two").await.unwrap_err(), "5");
    assert_eq!(select("group", "none").await.unwrap_err(), "5");
    assert_eq!(select("auto", "two").await.unwrap_err(), "3");

    let mode = proto::ClashMode {
        mode: "Direct".to_owned(),
    };
    unary::<proto::Empty>(api.addr, "SetClashMode", &mode)
        .await
        .unwrap();
    let status: proto::ClashModeStatus = unary(api.addr, "GetClashModeStatus", &proto::Empty {})
        .await
        .unwrap();
    assert_eq!(status.current_mode, "Direct");
    assert!(status.mode_list.contains(&"Rule".to_owned()));

    let status: proto::Status = subscribed(api.addr, "SubscribeStatus").await;
    assert!(status.traffic_available);
    let connections: proto::ConnectionEvents = subscribed(api.addr, "SubscribeConnections").await;
    assert!(connections.reset);
    let missing = unary::<proto::Empty>(api.addr, "StartSTUNTest", &proto::Empty {}).await;
    assert_eq!(missing.unwrap_err(), "12");
}

#[tokio::test]
async fn a_dashboard_reads_what_the_process_logs() {
    use tracing_subscriber::layer::SubscriberExt as _;

    let (layer, handle) = honk_core::log_stream::layer();
    let subscriber = tracing_subscriber::registry().with(layer);
    let _logging = tracing::subscriber::set_default(subscriber);
    let api = start_with(json!({}), |engine| engine.with_logs(handle)).await;
    tracing::debug!("below the configured level");
    tracing::warn!("a line for the dashboard");
    let recorded = async {
        loop {
            let log: proto::Log = subscribed(api.addr, "SubscribeLog").await;
            assert!(log.reset);
            let has = |text: &str| log.messages.iter().any(|line| line.message.contains(text));
            assert!(!has("below the configured level"));
            if has("a line for the dashboard") {
                return;
            }
        }
    };
    tokio::time::timeout(std::time::Duration::from_secs(10), recorded)
        .await
        .expect("the log line never reached the dashboard");
}

#[tokio::test]
async fn native_grpc_ends_with_a_status_trailer() {
    let api = start(json!({})).await;
    let stream = TcpStream::connect(api.addr).await.unwrap();
    let (mut client, connection) = h2::client::handshake(stream).await.unwrap();
    tokio::spawn(connection);
    let request = http::Request::post(format!("http://{}{SERVICE}/GetVersion", api.addr))
        .header("content-type", "application/grpc")
        .body(())
        .unwrap();
    let (response, mut body) = client.send_request(request, false).unwrap();
    body.send_data(framed(&proto::Empty {}).into(), true)
        .unwrap();
    let mut body = response.await.unwrap().into_body();
    let mut reply = Vec::new();
    while let Some(data) = body.data().await {
        reply.extend_from_slice(&data.unwrap());
    }
    let (version, rest) = first::<proto::Version>(&reply);
    assert_eq!((version.api_version, rest.len()), (proto::API_VERSION, 0));
    let trailers = body.trailers().await.unwrap().unwrap();
    assert_eq!(trailers["grpc-status"], "0");
}

#[tokio::test]
async fn streams_end_when_the_service_stops() {
    let Running {
        addr, listeners, ..
    } = start(json!({})).await;
    let mut call = Box::pin(web(addr, "SubscribeServiceStatus", "", &proto::Empty {}));
    let wait = std::time::Duration::from_millis(300);
    assert!(tokio::time::timeout(wait, &mut call).await.is_err());
    drop(listeners);
    let wait = std::time::Duration::from_secs(10);
    let (_, body) = tokio::time::timeout(wait, call).await.unwrap();
    let (status, trailers) = first::<proto::ServiceStatus>(&body);
    assert_eq!(status.status, proto::ServiceStatus::STARTED);
    assert_eq!(trailers[0], 0x80);
}

#[tokio::test]
async fn only_admitted_clients_get_an_answer() {
    let status = async |addr, headers: &str| {
        let (head, body) = web(addr, "GetVersion", headers, &proto::Empty {}).await;
        match body.is_empty() {
            true => {
                let status = head.split("grpc-status: ").nth(1).unwrap();
                status.lines().next().unwrap().to_owned()
            }
            false => "0".to_owned(),
        }
    };
    let site = "origin: https://panel.example\r\n";

    let open = start(json!({})).await;
    assert_eq!(status(open.addr, "").await, "0");
    assert_eq!(
        status(open.addr, "origin: http://localhost:3000\r\n").await,
        "0"
    );
    assert_eq!(status(open.addr, site).await, "7");
    let listed = start(json!({ "access_control_allow_origin": "https://panel.example" })).await;
    assert_eq!(status(listed.addr, site).await, "0");

    let locked = start(json!({ "secret": "correct horse" })).await;
    assert_eq!(status(locked.addr, "").await, "16");
    let bearer = |token: &str| format!("authorization: Bearer {token}\r\n");
    assert_eq!(status(locked.addr, &bearer("wrong")).await, "16");
    assert_eq!(status(locked.addr, &bearer("correct horse")).await, "0");
}

#[tokio::test]
async fn a_page_may_read_the_grpc_status() {
    let api = start(json!({
        "secret": "correct horse",
        "access_control_allow_origin": ["https://panel.example"],
        "access_control_allow_private_network": true
    }))
    .await;
    let preflight = format!(
        "OPTIONS {SERVICE}/GetVersion HTTP/1.0\r\norigin: https://panel.example\r\naccess-control-request-method: POST\r\naccess-control-request-private-network: true\r\n\r\n"
    );
    let mut stream = TcpStream::connect(api.addr).await.unwrap();
    stream.write_all(preflight.as_bytes()).await.unwrap();
    let mut reply = Vec::new();
    stream.read_to_end(&mut reply).await.unwrap();
    let (head, _) = split(reply);
    assert!(
        head.contains("access-control-allow-origin: https://panel.example"),
        "{head}"
    );
    assert!(
        head.contains("access-control-allow-private-network: true"),
        "{head}"
    );
    assert!(head.contains("x-grpc-web"), "{head}");

    let headers = "origin: https://panel.example\r\n";
    let (head, _) = web(api.addr, "GetVersion", headers, &proto::Empty {}).await;
    assert!(
        head.contains("access-control-expose-headers: grpc-status"),
        "{head}"
    );
}

#[tokio::test]
async fn the_dashboard_is_downloaded_and_served() {
    let archive = crate::archive::tests::make_zip(&[("pages/index.html", b"<html>")]);
    let origin = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/ui.zip", origin.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = origin.accept().await {
            let _ = stream.read(&mut [0; 1024]).await;
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nETag: \"1\"\r\nConnection: close\r\n\r\n",
                archive.len()
            );
            let _ = stream.write_all(head.as_bytes()).await;
            let _ = stream.write_all(&archive).await;
        }
    });
    let api = start(json!({
        "dashboard": { "enabled": true, "download_url": url, "http_client": { "detour": "direct" } }
    }))
    .await;
    let page = async {
        loop {
            let (head, body) = http(api.addr, "GET /dashboard/", b"").await;
            if head.starts_with("http/1.0 200") {
                return body;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
    };
    let page = tokio::time::timeout(std::time::Duration::from_secs(20), page).await;
    assert_eq!(page.unwrap(), b"<html>");
    let (head, _) = http(api.addr, "GET /", b"").await;
    assert!(head.contains("location: /dashboard/"), "{head}");

    let without = start(json!({})).await;
    let (head, _) = http(without.addr, "GET /", b"").await;
    assert!(head.starts_with("http/1.0 404"), "{head}");
}

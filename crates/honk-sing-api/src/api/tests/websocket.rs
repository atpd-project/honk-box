use std::sync::atomic::Ordering;
use std::time::Duration;

use futures::SinkExt as _;
use honk_core::connection_tracker::ConnectionEntry;
use tokio::time::{Instant, timeout};
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::client::IntoClientRequest as _;
use tokio_tungstenite::tungstenite::{Error, Message as Frame};

use super::*;

const SECRET: &str = "correct horse";
const SITE: &str = "https://panel.example";

type Socket = WebSocketStream<TcpStream>;

/// The open socket, or the HTTP status that refused it.
async fn connect(addr: SocketAddr, method: &str, origin: Option<&str>) -> Result<Socket, u16> {
    let mut request = format!("ws://{addr}{SERVICE}/{method}")
        .into_client_request()
        .unwrap();
    let headers = request.headers_mut();
    headers.insert(
        "sec-websocket-protocol",
        HeaderValue::from_static("grpc-websockets"),
    );
    if let Some(origin) = origin {
        headers.insert("origin", origin.parse().unwrap());
    }
    let stream = TcpStream::connect(addr).await.unwrap();
    match tokio_tungstenite::client_async(request, stream).await {
        Ok((socket, response)) => {
            assert_eq!(
                response.headers()["sec-websocket-protocol"],
                "grpc-websockets"
            );
            Ok(socket)
        }
        Err(Error::Http(response)) => Err(response.status().as_u16()),
        Err(error) => panic!("{error}"),
    }
}

/// Sends and reads the way `GrpcWebSocketStream` of `ruaue/zashboard` does.
struct Panel {
    socket: Socket,
    buffer: Vec<u8>,
    headers_seen: bool,
}

impl Panel {
    fn new(socket: Socket) -> Self {
        Self {
            socket,
            buffer: Vec::new(),
            headers_seen: false,
        }
    }

    async fn call(addr: SocketAddr, method: &str, secret: &str, request: &impl Message) -> Self {
        let mut panel = Self::new(connect(addr, method, None).await.unwrap());
        panel.metadata(secret).await;
        panel.request(request).await;
        panel
    }

    async fn metadata(&mut self, secret: &str) {
        let mut headers =
            "content-type: application/grpc-web+proto\r\nx-grpc-web: 1\r\n".to_owned();
        if !secret.is_empty() {
            headers.extend(["authorization: Bearer ", secret, "\r\n"]);
        }
        self.send(headers.into_bytes()).await;
    }

    async fn request(&mut self, request: &impl Message) {
        let mut data = vec![0];
        data.extend(framed(request));
        self.send(data).await;
        self.send(vec![1]).await;
    }

    async fn send(&mut self, data: Vec<u8>) {
        self.socket.send(Frame::Binary(data.into())).await.unwrap();
    }

    /// The next message, or the final status; `None` when the socket closed
    /// without one.
    async fn next(&mut self) -> Result<Vec<u8>, Option<u16>> {
        loop {
            if let Some(prefix) = self.buffer.first_chunk::<5>() {
                let flag = prefix[0];
                let end = 5 + u32::from_be_bytes(prefix[1..].try_into().unwrap()) as usize;
                if self.buffer.len() >= end {
                    let rest = self.buffer.split_off(end);
                    let frame = std::mem::replace(&mut self.buffer, rest);
                    if flag & 0x80 == 0 {
                        assert!(self.headers_seen, "a message came before the headers");
                        return Ok(frame[5..].to_vec());
                    }
                    let status = std::str::from_utf8(&frame[5..])
                        .unwrap()
                        .lines()
                        .find_map(|line| line.strip_prefix("grpc-status: "))
                        .map(|code| code.parse().unwrap());
                    if status.is_none() && !self.headers_seen {
                        self.headers_seen = true;
                        continue;
                    }
                    return Err(status);
                }
            }
            match self.socket.next().await {
                Some(Ok(Frame::Binary(data))) => self.buffer.extend_from_slice(&data),
                Some(Ok(Frame::Ping(_) | Frame::Pong(_))) => {}
                _ => return Err(None),
            }
        }
    }

    async fn message<M: Message + Default>(&mut self) -> M {
        let message = timeout(Duration::from_secs(10), self.next()).await;
        M::decode(&*message.unwrap().unwrap()).unwrap()
    }
}

/// Whether the socket ends without a single frame, not even a pong or a close.
async fn ends_unanswered(socket: &mut Socket) -> bool {
    !matches!(socket.next().await, Some(Ok(_)))
}

#[tokio::test]
async fn a_panel_sees_groups_change() {
    let api = start(json!({ "secret": SECRET })).await;
    let mut panel = Panel::new(connect(api.addr, "SubscribeGroups", None).await.unwrap());
    let early = timeout(Duration::from_millis(300), panel.socket.next()).await;
    assert!(early.is_err(), "answered before the secret: {early:?}");
    panel.metadata(SECRET).await;
    panel.request(&proto::Empty {}).await;
    let groups: proto::Groups = panel.message().await;
    assert_eq!(groups.group[0].selected, "one");

    let select = proto::SelectOutboundRequest {
        group_tag: "group".to_owned(),
        outbound_tag: "two".to_owned(),
    };
    let bearer = format!("authorization: Bearer {SECRET}\r\n");
    web(api.addr, "SelectOutbound", &bearer, &select).await;
    let groups: proto::Groups = panel.message().await;
    assert_eq!(groups.group[0].selected, "two");
}

#[tokio::test]
async fn a_panel_sees_connections_come_and_go() {
    let api = start(json!({ "secret": SECRET })).await;
    let every = proto::Interval {
        nanoseconds: 100_000_000,
    };
    let mut panel = Panel::call(api.addr, "SubscribeConnections", SECRET, &every).await;
    let first: proto::ConnectionEvents = panel.message().await;
    assert!(first.reset && first.events.is_empty());

    let tracker = api.engine.core.connection_tracker();
    let entry = ConnectionEntry {
        destination: "192.0.2.9:443".to_owned(),
        ..Default::default()
    };
    let upload = Arc::clone(&entry.upload);
    let id = tracker.register(entry);
    let new: proto::ConnectionEvents = panel.message().await;
    assert_eq!(new.events[0].kind, proto::ConnectionEvent::NEW);
    let connection = new.events[0].connection.as_ref().unwrap();
    assert_eq!(connection.destination, "192.0.2.9:443");

    upload.store(42, Ordering::Relaxed);
    let moved: proto::ConnectionEvents = panel.message().await;
    assert_eq!(moved.events[0].kind, proto::ConnectionEvent::UPDATE);
    assert_eq!(moved.events[0].uplink_delta, 42);

    tracker.remove(&id);
    // The rate goes back to zero first if a look falls in between.
    let mut last: proto::ConnectionEvents = panel.message().await;
    if last.events[0].kind == proto::ConnectionEvent::UPDATE {
        last = panel.message().await;
    }
    assert_eq!(last.events[0].kind, proto::ConnectionEvent::CLOSED);
}

#[tokio::test]
async fn a_socket_needs_the_secret_in_its_first_message() {
    let api = start(json!({ "secret": SECRET })).await;
    for secret in ["", "wrong"] {
        let mut panel = Panel::call(api.addr, "SubscribeGroups", secret, &proto::Empty {}).await;
        assert_eq!(panel.next().await, Err(Some(16)), "{secret:?}");
    }
    // More than the server reads at once: it closes in order all the same, and
    // does not reset a client that is still sending.
    let mut panel = Panel::new(connect(api.addr, "GetVersion", None).await.unwrap());
    panel.metadata("wrong").await;
    panel.send(vec![0; 32 * 1024]).await;
    assert_eq!(panel.next().await, Err(Some(16)));
    let close = panel.socket.next().await;
    assert!(matches!(close, Some(Ok(Frame::Close(_)))), "{close:?}");
    let end = panel.socket.next().await;
    assert!(end.is_none(), "{end:?}");

    let mut panel = Panel::call(api.addr, "GetVersion", SECRET, &proto::Empty {}).await;
    let version: proto::Version = panel.message().await;
    assert!(version.version.starts_with("honk "));
    assert_eq!(panel.next().await, Err(Some(0)));

    let too_long = vec![b'a'; MAX_REQUEST + 2];
    for first in [
        Frame::Ping("ping".into()),
        Frame::Text(format!("authorization: Bearer {SECRET}\r\n").into()),
        Frame::Binary(too_long.into()),
    ] {
        let mut socket = connect(api.addr, "GetVersion", None).await.unwrap();
        let _ = socket.send(first).await;
        let unanswered = timeout(Duration::from_secs(5), ends_unanswered(&mut socket)).await;
        assert_eq!(unanswered, Ok(true));
    }
}

#[tokio::test]
async fn a_bidirectional_call_learns_that_it_is_not_implemented() {
    let api = start(json!({})).await;
    let method = "StartTailscaleSSHSession";
    let mut panel = Panel::new(connect(api.addr, method, None).await.unwrap());
    panel.metadata("").await;
    let mut data = vec![0];
    data.extend(framed(&proto::Empty {}));
    panel.send(data).await;
    let status = timeout(Duration::from_secs(5), panel.next()).await;
    assert_eq!(status, Ok(Err(Some(12))));
}

#[tokio::test]
async fn a_socket_from_a_foreign_page_is_refused() {
    let refused = async |addr, origin| connect(addr, "GetVersion", origin).await.err();
    let locked = start(json!({
        "secret": SECRET,
        "access_control_allow_origin": [SITE]
    }))
    .await;
    assert_eq!(refused(locked.addr, Some(SITE)).await, None);
    assert_eq!(refused(locked.addr, None).await, None);
    let other = Some("https://other.example");
    assert_eq!(refused(locked.addr, other).await, Some(403));

    let open = start(json!({})).await;
    assert_eq!(refused(open.addr, Some(SITE)).await, Some(403));
    let local = Some("http://localhost:3000");
    assert_eq!(refused(open.addr, local).await, None);

    // A name of another site that was rebound to this machine.
    let mut request = format!("ws://{}{SERVICE}/GetVersion", open.addr)
        .into_client_request()
        .unwrap();
    let headers = request.headers_mut();
    headers.insert("host", HeaderValue::from_static("panel.example"));
    headers.insert(
        "sec-websocket-protocol",
        HeaderValue::from_static("grpc-websockets"),
    );
    let stream = TcpStream::connect(open.addr).await.unwrap();
    let rebound = tokio_tungstenite::client_async(request, stream).await;
    assert!(matches!(rebound, Err(Error::Http(response)) if response.status() == 403));
}

#[tokio::test]
async fn a_silent_client_is_dropped() {
    let api = start(json!({ "secret": SECRET })).await;
    let mut silent = connect(api.addr, "GetVersion", None).await.unwrap();
    let mut unfinished = Panel::new(connect(api.addr, "GetVersion", None).await.unwrap());
    unfinished.metadata(SECRET).await;

    // The clock now jumps to the next timer whenever nothing else can run.
    tokio::time::pause();
    let began = Instant::now();
    assert!(ends_unanswered(&mut silent).await);
    let waited = began.elapsed();
    assert!((5..20).contains(&waited.as_secs()), "{waited:?}");
    assert_eq!(unfinished.next().await, Err(Some(4)));
}

#[tokio::test]
async fn a_socket_stays_open_only_while_the_client_answers_pings() {
    let api = start(json!({})).await;
    let method = "SubscribeServiceStatus";
    let mut panel = Panel::call(api.addr, method, "", &proto::Empty {}).await;
    let _: proto::ServiceStatus = panel.message().await;

    tokio::time::pause();
    for _ in 0..3 {
        let frame = panel.socket.next().await;
        assert!(matches!(frame, Some(Ok(Frame::Ping(_)))), "{frame:?}");
    }
    // Reading the next frame is what sends a pong.
    tokio::time::sleep(Duration::from_secs(65)).await;
    let frame = panel.socket.next().await;
    assert!(!matches!(frame, Some(Ok(Frame::Ping(_)))), "{frame:?}");
}

#[tokio::test]
async fn sockets_end_when_the_service_stops() {
    let Running {
        addr, listeners, ..
    } = start(json!({ "secret": SECRET })).await;
    let method = "SubscribeServiceStatus";
    let mut panel = Panel::call(addr, method, SECRET, &proto::Empty {}).await;
    let _: proto::ServiceStatus = panel.message().await;
    let mut silent = connect(addr, method, None).await.unwrap();

    drop(listeners);
    let ended = timeout(Duration::from_secs(5), async {
        (panel.next().await, ends_unanswered(&mut silent).await)
    });
    assert_eq!(ended.await, Ok((Err(Some(0)), true)));
}

//! One gRPC-Web call per WebSocket, sing-box's `grpc-websockets` subprotocol.
//!
//! A browser cannot set headers on an upgrade, so the secret comes in the first
//! message. Until it is checked the client gets no frame, not even a pong.

use std::sync::Arc;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::FromRequestParts as _;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade, close_code};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, StatusCode, Version, header};
use axum::response::{IntoResponse, Response};
use futures::StreamExt as _;
use tokio::time::{MissedTickBehavior, interval_at, sleep, timeout};

use super::grpc::{Code, MAX_REQUEST, Messages, Status, Wire};
use super::{Api, FOREIGN_PAGE};

const PROTOCOL: &str = "grpc-websockets";
/// A whole request with the byte that marks it as data. It also bounds what a
/// client may send before its secret is checked.
const MAX_MESSAGE: usize = MAX_REQUEST + 1;
/// How long the first message may take, and then the request.
const RECEIVE_TIMEOUT: Duration = Duration::from_secs(10);
/// Also how long one send may take, and a client may stay silent.
const PING_INTERVAL: Duration = Duration::from_secs(30);
/// How long a finished socket may take to close.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(1);

/// Answers an upgrade to [`PROTOCOL`]; other requests get `None`.
pub(super) async fn open(api: &Arc<Api>, parts: &mut Parts) -> Option<Response> {
    // `AccessControl` knows an upgrade by its HTTP/1.1 header.
    if parts.version > Version::HTTP_11 {
        return None;
    }
    let upgrade = WebSocketUpgrade::from_request_parts(parts, &())
        .await
        .ok()?
        .protocols([PROTOCOL]);
    upgrade.selected_protocol()?;
    if api
        .access
        .refusal(&parts.headers, !api.secret.is_empty())
        .is_some()
    {
        return Some((StatusCode::FORBIDDEN, FOREIGN_PAGE).into_response());
    }
    let api = Arc::clone(api);
    let path = parts.uri.path().to_owned();
    let response = upgrade
        .max_message_size(MAX_MESSAGE)
        .max_frame_size(MAX_MESSAGE)
        .read_buffer_size(4096)
        .write_buffer_size(0)
        .on_upgrade(move |socket| async move {
            let stopped = api.stopped();
            tokio::select! {
                () = serve(socket, &api, &path) => {}
                // The status still goes out if the client reads.
                () = async { stopped.await; sleep(CLOSE_TIMEOUT).await } => {}
            }
        });
    Some(response)
}

async fn serve(mut socket: WebSocket, api: &Api, path: &str) {
    let Ok(Some(Ok(Message::Binary(metadata)))) = timeout(RECEIVE_TIMEOUT, socket.recv()).await
    else {
        return;
    };
    let answer = match api.check_secret(authorization(&metadata)) {
        Ok(()) => call(&mut socket, api, path).await,
        Err(status) => Err(status),
    };
    if let Some(status) = respond(&mut socket, answer).await {
        let trailers = Wire::Web.metadata(&status.headers());
        let _ = send(&mut socket, Message::Binary(trailers)).await;
        let close = CloseFrame {
            code: close_code::NORMAL,
            reason: "".into(),
        };
        let _ = send(&mut socket, Message::Close(Some(close))).await;
    }
    // Closing with unread data resets the connection, which can lose the status.
    let _ = timeout(CLOSE_TIMEOUT, async {
        let mut unread = 0;
        while let Some(Ok(message)) = socket.recv().await {
            unread += message.into_data().len();
            if unread > MAX_MESSAGE {
                break;
            }
        }
    })
    .await;
}

fn authorization(metadata: &[u8]) -> Option<&[u8]> {
    metadata.split(|&byte| byte == b'\n').find_map(|line| {
        let colon = line.iter().position(|&byte| byte == b':')?;
        line[..colon]
            .eq_ignore_ascii_case(b"authorization")
            .then(|| line[colon + 1..].trim_ascii())
    })
}

async fn call(socket: &mut WebSocket, api: &Api, path: &str) -> Result<Messages, Status> {
    let body = timeout(RECEIVE_TIMEOUT, request(socket))
        .await
        .map_err(|_| Status::new(Code::DeadlineExceeded, "the request did not arrive"))??;
    api.call(path, &Wire::Web.message(body)?).await
}

/// The data messages, which start with 0, until they hold one gRPC message or a
/// message that is a 1 ends them. A bidirectional call sends no 1, and has to
/// learn that honk does not implement it.
async fn request(socket: &mut WebSocket) -> Result<Bytes, Status> {
    let invalid = || Status::new(Code::InvalidArgument, "invalid request body");
    let mut body = Vec::new();
    loop {
        match socket.recv().await {
            Some(Ok(Message::Binary(message))) => match message.split_first() {
                Some((1, _)) => return Ok(body.into()),
                Some((0, data)) if body.len() + data.len() <= MAX_REQUEST => {
                    body.extend_from_slice(data);
                    if let Some([_, length @ ..]) = body.first_chunk::<5>()
                        && body.len() - 5 >= u32::from_be_bytes(*length) as usize
                    {
                        return Ok(body.into());
                    }
                }
                None => {}
                Some(_) => return Err(invalid()),
            },
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
            _ => return Err(invalid()),
        }
    }
}

/// Sends the headers and the messages, and returns the status to end with.
/// `None` says that the client is gone.
async fn respond(socket: &mut WebSocket, answer: Result<Messages, Status>) -> Option<Status> {
    let kind = HeaderValue::from_static("application/grpc-web+proto");
    let headers = HeaderMap::from_iter([(header::CONTENT_TYPE, kind)]);
    send(socket, Message::Binary(Wire::Web.metadata(&headers))).await?;
    let mut messages = match answer {
        Ok(messages) => messages,
        Err(status) => return Some(status),
    };
    let mut ping = interval_at(tokio::time::Instant::now() + PING_INTERVAL, PING_INTERVAL);
    ping.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut heard = true;
    loop {
        tokio::select! {
            // A pong that already arrived counts before the next ping.
            biased;
            received = socket.recv() => match received {
                Some(Ok(Message::Close(_)) | Err(_)) | None => return None,
                Some(Ok(_)) => heard = true,
            },
            _ = ping.tick() => {
                if !std::mem::take(&mut heard) {
                    return None;
                }
                send(socket, Message::Ping(Bytes::new())).await?;
            }
            message = messages.next() => match message {
                Some(Ok(message)) => {
                    send(socket, Message::Binary(Wire::Web.frame(0, &message))).await?;
                }
                Some(Err(status)) => return Some(status),
                None => return Some(Status::new(Code::Ok, "")),
            },
        }
    }
}

async fn send(socket: &mut WebSocket, message: Message) -> Option<()> {
    timeout(PING_INTERVAL, socket.send(message))
        .await
        .ok()?
        .ok()
}

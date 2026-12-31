//! gRPC and gRPC-Web framing of one request and its streamed answer.

use std::convert::Infallible;

use axum::body::{Body, Bytes};
use axum::http::{HeaderMap, HeaderValue, header};
use axum::response::Response;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use futures::StreamExt as _;
use futures::stream::BoxStream;
use hyper::body::Frame;

/// No request honk answers comes near this.
pub(super) const MAX_REQUEST: usize = 64 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Status {
    pub code: Code,
    pub message: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Code {
    Ok = 0,
    Unknown = 2,
    InvalidArgument = 3,
    DeadlineExceeded = 4,
    NotFound = 5,
    PermissionDenied = 7,
    Unimplemented = 12,
    Unavailable = 14,
    Unauthenticated = 16,
}

impl Status {
    pub fn new(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn headers(&self) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert("grpc-status", HeaderValue::from(self.code as u16));
        if !self.message.is_empty() {
            let message = percent_encoding::utf8_percent_encode(
                &self.message,
                percent_encoding::NON_ALPHANUMERIC,
            );
            if let Ok(message) = HeaderValue::from_str(&message.to_string()) {
                headers.insert("grpc-message", message);
            }
        }
        headers
    }
}

/// Encoded messages; an error ends the stream.
pub(super) type Messages = BoxStream<'static, Result<Vec<u8>, Status>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Wire {
    Grpc,
    Web,
    /// gRPC-Web in base64.
    WebText,
}

impl Wire {
    pub fn of(headers: &HeaderMap) -> Option<Self> {
        let kind = headers.get(header::CONTENT_TYPE)?.to_str().ok()?;
        if kind.starts_with("application/grpc-web-text") {
            Some(Self::WebText)
        } else if kind.starts_with("application/grpc-web") {
            Some(Self::Web)
        } else {
            kind.starts_with("application/grpc").then_some(Self::Grpc)
        }
    }

    /// The one message in a request body.
    pub fn message(self, body: Bytes) -> Result<Bytes, Status> {
        let invalid = |message| Status::new(Code::InvalidArgument, message);
        let mut body = match self {
            Self::WebText => STANDARD
                .decode(&body)
                .map_err(|_| invalid("invalid base64 body"))?
                .into(),
            _ => body,
        };
        let [compressed, length @ ..] = body
            .first_chunk::<5>()
            .copied()
            .ok_or_else(|| invalid("missing request message"))?;
        if compressed != 0 {
            return Err(Status::new(
                Code::Unimplemented,
                "compressed messages are not supported",
            ));
        }
        let message = body.split_off(5);
        if message.len() != u32::from_be_bytes(length) as usize {
            return Err(invalid("expected one request message"));
        }
        Ok(message)
    }

    pub fn frame(self, flag: u8, content: &[u8]) -> Bytes {
        let mut frame = Vec::with_capacity(5 + content.len());
        frame.push(flag);
        frame.extend_from_slice(&(content.len() as u32).to_be_bytes());
        frame.extend_from_slice(content);
        match self {
            Self::WebText => STANDARD.encode(frame).into(),
            _ => frame.into(),
        }
    }

    fn end(self, status: &Status) -> Frame<Bytes> {
        let headers = status.headers();
        if self == Self::Grpc {
            return Frame::trailers(headers);
        }
        Frame::data(self.metadata(&headers))
    }

    /// The frame in which gRPC-Web carries headers or trailers.
    pub fn metadata(self, headers: &HeaderMap) -> Bytes {
        let mut lines = Vec::new();
        for (name, value) in headers {
            lines.extend_from_slice(name.as_str().as_bytes());
            lines.extend_from_slice(b": ");
            lines.extend_from_slice(value.as_bytes());
            lines.extend_from_slice(b"\r\n");
        }
        self.frame(0x80, &lines)
    }

    pub fn respond(self, answer: Result<Messages, Status>) -> Response {
        let (headers, body) = match answer {
            // Without a message the status goes into the headers.
            Err(status) => (status.headers(), Body::empty()),
            Ok(messages) => {
                let frames = futures::stream::unfold(Some(messages), move |messages| async move {
                    let mut messages = messages?;
                    let (frame, next) = match messages.next().await {
                        Some(Ok(message)) => (Frame::data(self.frame(0, &message)), Some(messages)),
                        Some(Err(status)) => (self.end(&status), None),
                        None => (self.end(&Status::new(Code::Ok, "")), None),
                    };
                    Some((Ok::<_, Infallible>(frame), next))
                });
                (
                    HeaderMap::new(),
                    Body::new(http_body_util::StreamBody::new(frames)),
                )
            }
        };
        let mut response = Response::new(body);
        *response.headers_mut() = headers;
        let kind = match self {
            Self::Grpc => "application/grpc",
            Self::Web => "application/grpc-web+proto",
            Self::WebText => "application/grpc-web-text+proto",
        };
        response
            .headers_mut()
            .insert(header::CONTENT_TYPE, HeaderValue::from_static(kind));
        response
    }
}

//! Split sessions (`stream-up`, `packet-up`) of server-side XHTTP, over HTTP/2 and HTTP/3.
//!
//! A client may send the requests of one session on several connections. An upload may
//! therefore arrive before the download request that opens its session, and `packet-up`
//! uploads may arrive out of order. Both wait for their turn here.

use std::collections::HashMap;
use std::future::Future;
use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use bytes::{Bytes, BytesMut};
use honk_adapter::AsyncReadWrite;
use http::StatusCode;
use parking_lot::Mutex;
use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream, ReadHalf, WriteHalf};
use tokio::sync::{Notify, RwLock, mpsc, oneshot, watch};
use tokio_util::sync::CancellationToken;
use tracing::debug;

/// Split sessions of one listener.
const MAX_SESSIONS: usize = 16 * 1024;
/// How long an upload waits for the download request of its session.
pub(crate) const DOWNLOAD_WAIT: Duration = Duration::from_secs(if cfg!(test) { 2 } else { 10 });
/// How long a session whose download has ended waits for more uploads. `packet-up` has no
/// other sign of its end, so every connection that its target closes stays this long.
const LATE_UPLOAD_WAIT: Duration = Duration::from_secs(2);
/// How long a session may stay without its first upload.
const FIRST_UPLOAD_WAIT: Duration = Duration::from_secs(30);
/// How long a handler may go on after its client left, and an upload after its handler ended.
/// A client that sees its upload refused may drop the rest of the response.
pub(crate) const GRACE: Duration = Duration::from_secs(30);
const BRIDGE_BYTES: usize = 256 * 1024;
const DOWNLOAD_CHUNK: usize = 16 * 1024;

/// Splits `<session>` or `<session>/<seq>` off a request path; `stream-one` has neither.
pub(crate) fn session_and_seq<'a>(
    expected_path: &str,
    path: &'a str,
) -> (
    Option<&'a str>,
    Option<Result<u64, std::num::ParseIntError>>,
) {
    let suffix = path
        .strip_prefix(expected_path)
        .unwrap_or("")
        .trim_matches('/');
    let mut segments = suffix.split('/');
    let session_id = segments.next().filter(|id| !id.is_empty());
    (session_id, segments.next().map(str::parse))
}

/// The client is gone, or broke the protocol.
pub(crate) struct ClientGone;

/// The request body of an upload.
pub(crate) trait UploadBody {
    async fn next(&mut self) -> io::Result<Option<Bytes>>;
}

/// The response body of a download. Dropping it before `finish` cancels the response.
pub(crate) trait DownloadBody {
    async fn send(&mut self, data: Bytes) -> Result<(), ClientGone>;
    async fn finish(&mut self) -> Result<(), ClientGone>;
    /// Resolves when the client no longer reads the response.
    async fn stopped(&mut self);
}

#[derive(Clone)]
pub(crate) struct Session {
    /// An empty chunk ends the upload.
    uploads: mpsc::Sender<io::Result<Bytes>>,
    /// Sequence number of the `packet-up` upload whose turn it is.
    next_upload: Arc<watch::Sender<u64>>,
    /// The first sequence number no upload has taken, so that a repeated one is not
    /// delivered twice.
    unclaimed: Arc<AtomicU64>,
    /// Read-locked by each upload whose body is being read.
    uploading: Arc<RwLock<()>>,
}

#[derive(Default)]
pub(crate) struct Sessions {
    open: Mutex<HashMap<String, Session>>,
    registered: Notify,
}

/// Removes the session when its download ends.
pub(crate) struct Registered {
    sessions: Arc<Sessions>,
    id: String,
    uploading: Arc<RwLock<()>>,
}

impl Drop for Registered {
    fn drop(&mut self) {
        // No other session can have taken the id while this one held it.
        self.sessions.open.lock().remove(&self.id);
    }
}

impl Sessions {
    /// Fails with the status that refuses the download request.
    pub(crate) fn register(
        self: &Arc<Self>,
        id: String,
    ) -> Result<(Registered, mpsc::Receiver<io::Result<Bytes>>), StatusCode> {
        let (uploads, receiver) = mpsc::channel(128);
        let uploading = Arc::<RwLock<()>>::default();
        let mut open = self.open.lock();
        if open.contains_key(&id) {
            return Err(StatusCode::CONFLICT);
        }
        // An idle session is still in use, so it never makes room for another.
        if open.len() >= MAX_SESSIONS {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
        open.insert(
            id.clone(),
            Session {
                uploads,
                next_upload: Arc::new(watch::Sender::new(0)),
                unclaimed: Arc::default(),
                uploading: Arc::clone(&uploading),
            },
        );
        drop(open);
        self.registered.notify_waiters();
        let registered = Registered {
            sessions: Arc::clone(self),
            id,
            uploading,
        };
        Ok((registered, receiver))
    }

    pub(crate) async fn wait_for(&self, id: &str) -> Option<Session> {
        let found = async {
            loop {
                let registered = self.registered.notified();
                tokio::pin!(registered);
                registered.as_mut().enable();
                let session = self.open.lock().get(id).cloned();
                if let Some(session) = session {
                    return session;
                }
                registered.await;
            }
        };
        tokio::time::timeout(DOWNLOAD_WAIT, found).await.ok()
    }
}

impl Session {
    /// Passes a request body on, in the order of `seq`. Fails with the status to answer.
    pub(crate) async fn upload(
        &self,
        body: &mut impl UploadBody,
        seq: Option<u64>,
    ) -> Result<(), StatusCode> {
        let delivered = tokio::select! {
            result = self.deliver(body, seq) => result,
            () = self.uploads.closed() => Err(StatusCode::GONE),
        };
        if delivered != Err(StatusCode::GONE) {
            return delivered;
        }
        // The session is over, which its download tells. A failed upload could make the client
        // drop the rest of that download.
        let discard = async { while let Ok(Some(_)) = body.next().await {} };
        let _ = tokio::time::timeout(GRACE, discard).await;
        Ok(())
    }

    async fn deliver(
        &self,
        body: &mut impl UploadBody,
        seq: Option<u64>,
    ) -> Result<(), StatusCode> {
        if let Some(seq) = seq {
            // shortcut: a waiting HTTP/2 body holds connection window; read it ahead if a
            // client ever sends the bodies of one session interleaved.
            let mut next = self.next_upload.subscribe();
            let in_turn = next
                .wait_for(|next| *next >= seq)
                .await
                .is_ok_and(|next| *next == seq);
            let claim = || {
                let after = seq.saturating_add(1);
                self.unclaimed
                    .compare_exchange(seq, after, Ordering::AcqRel, Ordering::Acquire)
            };
            if !in_turn || claim().is_err() {
                return Err(StatusCode::CONFLICT);
            }
        }
        let _uploading = self.uploading.read().await;
        loop {
            match body.next().await {
                Ok(Some(chunk)) => {
                    if !chunk.is_empty() && self.uploads.send(Ok(chunk)).await.is_err() {
                        return Err(StatusCode::GONE);
                    }
                }
                Ok(None) => break,
                Err(err) => {
                    // Bytes are missing, so the session cannot go on.
                    let _ = self.uploads.send(Err(err)).await;
                    return Err(StatusCode::BAD_REQUEST);
                }
            }
        }
        match seq {
            Some(seq) => {
                self.next_upload.send_replace(seq.saturating_add(1));
            }
            None => {
                let _ = self.uploads.send(Ok(Bytes::new())).await;
            }
        }
        Ok(())
    }
}

/// Our side of a logical stream. The handler runs on its own, so it still delivers what it
/// has when the client leaves, for [`GRACE`].
pub(crate) struct Bridge {
    pub(crate) from_handler: ReadHalf<DuplexStream>,
    pub(crate) to_handler: WriteHalf<DuplexStream>,
    /// Cancelled when the handler has ended.
    pub(crate) handler_end: CancellationToken,
    /// To be sent when the client got everything; dropping it means that the client left.
    pub(crate) served: oneshot::Sender<()>,
}

pub(crate) fn start_handler(
    on_stream: impl FnOnce(Box<dyn AsyncReadWrite>) -> Pin<Box<dyn Future<Output = ()> + Send>>,
) -> Bridge {
    let (logical, bridge) = tokio::io::duplex(BRIDGE_BYTES);
    let handler_end = CancellationToken::new();
    let running = handler_end.clone().drop_guard();
    let (served, client_served) = oneshot::channel::<()>();
    let handler = on_stream(Box::new(logical));
    tokio::spawn(async move {
        let _running = running;
        let abandoned = async {
            if client_served.await.is_ok() {
                std::future::pending::<()>().await;
            }
            tokio::time::sleep(GRACE).await;
        };
        tokio::select! {
            () = handler => {}
            () = abandoned => debug!("xhttp stream ended after its client left"),
        }
    });
    let (from_handler, to_handler) = tokio::io::split(bridge);
    Bridge {
        from_handler,
        to_handler,
        handler_end,
        served,
    }
}

pub(crate) async fn send_download(
    mut from: ReadHalf<DuplexStream>,
    mut to: impl DownloadBody,
) -> Result<(), ClientGone> {
    let mut buf = BytesMut::new();
    loop {
        buf.reserve(DOWNLOAD_CHUNK);
        let read = tokio::select! {
            read = from.read_buf(&mut buf) => read.map_err(|_| ClientGone)?,
            () = to.stopped() => return Err(ClientGone),
        };
        if read == 0 {
            return to.finish().await;
        }
        to.send(buf.split().freeze()).await?;
    }
}

/// Runs `copy` until it ends, or [`GRACE`] after the handler has.
pub(crate) async fn upload_while_handled(
    copy: impl Future<Output = Result<(), ClientGone>>,
    handler_end: CancellationToken,
) -> Result<(), ClientGone> {
    tokio::select! {
        // Nobody misses the upload of an ended handler, so its loss must not cancel the response.
        result = copy => if handler_end.is_cancelled() { Ok(()) } else { result },
        () = async {
            handler_end.cancelled().await;
            tokio::time::sleep(GRACE).await;
        } => Ok(()),
    }
}

/// Serves the download request that opened a session, and passes the uploads on.
pub(crate) async fn run_session(
    registered: Registered,
    mut uploads: mpsc::Receiver<io::Result<Bytes>>,
    bridge: Bridge,
    download: impl DownloadBody,
) {
    let Bridge {
        from_handler,
        mut to_handler,
        handler_end,
        served,
    } = bridge;
    let download_over = CancellationToken::new();
    let over = download_over.clone();
    let uploading = Arc::clone(&registered.uploading);
    let copy = async move {
        let mut next = tokio::time::timeout(FIRST_UPLOAD_WAIT, uploads.recv())
            .await
            .map_err(|_| ClientGone)?;
        while let Some(chunk) = next {
            let chunk = chunk.map_err(|_| ClientGone)?;
            if chunk.is_empty() {
                break;
            }
            // Discarded once the handler has ended.
            let _ = to_handler.write_all(&chunk).await;
            next = loop {
                tokio::select! {
                    next = uploads.recv() => break next,
                    () = async {
                        over.cancelled().await;
                        tokio::time::sleep(LATE_UPLOAD_WAIT).await;
                    } => {
                        // A slow upload is not over. One that ended just now left its data here.
                        if uploading.try_write().is_ok() {
                            break uploads.try_recv().ok();
                        }
                    }
                }
            };
        }
        let _ = to_handler.shutdown().await;
        Ok::<_, ClientGone>(())
    };
    let upload = upload_while_handled(copy, handler_end);
    let download = send_download(from_handler, download);
    tokio::pin!(upload);
    let served_all = {
        tokio::pin!(download);
        tokio::select! {
            uploaded = &mut upload => uploaded.is_ok() && download.await.is_ok(),
            sent = &mut download => match sent {
                Ok(()) => {
                    download_over.cancel();
                    upload.await.is_ok()
                }
                Err(ClientGone) => {
                    // A client may close as soon as it has sent everything.
                    drop(served);
                    drop(registered);
                    let _ = tokio::time::timeout(GRACE, upload).await;
                    return;
                }
            },
        }
    };
    if served_all {
        let _ = served.send(());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_id_is_free_again_once_its_download_ended() {
        let sessions = Arc::new(Sessions::default());
        let first = sessions.register("id".into()).ok().unwrap();
        assert_eq!(
            sessions.register("id".into()).err(),
            Some(StatusCode::CONFLICT)
        );
        drop(first);
        assert!(sessions.register("id".into()).is_ok());

        let _all: Vec<_> = (0..MAX_SESSIONS)
            .map(|id| sessions.register(id.to_string()).ok().unwrap())
            .collect();
        assert_eq!(
            sessions.register("one more".into()).err(),
            Some(StatusCode::TOO_MANY_REQUESTS)
        );
    }

    #[test]
    fn session_and_seq_come_from_the_rest_of_the_path() {
        assert_eq!(session_and_seq("/x", "/x"), (None, None));
        assert_eq!(session_and_seq("/x", "/x/"), (None, None));
        assert_eq!(session_and_seq("/x", "/x/id"), (Some("id"), None));
        assert_eq!(session_and_seq("/x/", "/x/id/7"), (Some("id"), Some(Ok(7))));
        assert!(matches!(
            session_and_seq("/x", "/x/id/y"),
            (Some("id"), Some(Err(_)))
        ));
    }
}

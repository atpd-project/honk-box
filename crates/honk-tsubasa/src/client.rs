//! High-level [`TsubasaClient`] reusing a shared authenticated UDP session and
//! [`StreamMux`] across concurrent TCP and UDP requests with transparent reconnect.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use honk_proto_tsubasa::crypto::Role;
use honk_proto_tsubasa::wire::OuterFrame;
use tokio::net::UdpSocket;
use tokio::sync::Mutex as AsyncMutex;
use tokio_util::sync::CancellationToken;

use crate::Error;
use crate::config::ClientConfig;
use crate::datagram::TsubasaDatagram;
use crate::link::{LinkSession, client_handshake};
use crate::mux::{MuxDriver, StreamMux, random_token};
use crate::socket::UdpSocketFactory;
use crate::stream::TsubasaStream;

struct ActiveSession {
    mux: StreamMux,
    shutdown: CancellationToken,
}

/// Asynchronous Tsubasa v2 client managing a shared UDP session & [`StreamMux`].
pub struct TsubasaClient {
    config: ClientConfig,
    socket_factory: Arc<dyn UdpSocketFactory>,
    active: AsyncMutex<Option<ActiveSession>>,
}

impl TsubasaClient {
    /// Create a new [`TsubasaClient`] using the supplied [`UdpSocketFactory`].
    pub fn new(config: ClientConfig, socket_factory: Arc<dyn UdpSocketFactory>) -> Self {
        Self {
            config,
            socket_factory,
            active: AsyncMutex::new(None),
        }
    }

    /// Open a multiplexed reliable TCP stream to `target` (`"host:port"`).
    ///
    /// Reuses the shared authenticated session across concurrent requests and
    /// transparently reconnects if the previous session went idle or closed.
    pub async fn open_tcp(&self, target: &str) -> Result<TsubasaStream, Error> {
        let mux = self.ensure_session().await?;
        mux.open_tcp(target)
    }

    /// Open a multiplexed UDP datagram flow to `target` (`"host:port"`).
    pub async fn open_udp(&self, target: &str) -> Result<TsubasaDatagram, Error> {
        let mux = self.ensure_session().await?;
        mux.open_udp(target)
    }

    /// Gracefully close the active session (sending a Tsubasa farewell frame).
    pub async fn close(&self) {
        let mut guard = self.active.lock().await;
        if let Some(sess) = guard.take() {
            sess.mux.close();
            sess.shutdown.cancel();
        }
    }

    async fn ensure_session(&self) -> Result<StreamMux, Error> {
        let mut guard = self.active.lock().await;
        if let Some(sess) = guard.as_ref()
            && !sess.mux.is_closed()
            && !sess.shutdown.is_cancelled()
        {
            return Ok(sess.mux.clone());
        }

        let bind_addr = match self.config.server_addr.ip() {
            IpAddr::V4(_) => SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0),
            IpAddr::V6(_) => SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), 0),
        };
        let socket = self
            .socket_factory
            .bind_udp(bind_addr, self.config.server_addr)
            .await?;

        let link = client_handshake(&socket, &self.config).await?;
        let token = random_token();
        let (mux, driver) = StreamMux::new(
            Role::Initiator,
            token,
            self.config.mtu,
            self.config.fec,
            link.supports_datagram_packet(),
            self.config.stream_window,
            self.config.conn_window,
            None,
        );

        let shutdown = CancellationToken::new();
        let task_shutdown = shutdown.clone();
        let keepalive = self.config.keepalive;
        let idle_timeout = self.config.idle_timeout;
        tokio::spawn(run_client_session(
            socket,
            link,
            driver,
            keepalive,
            idle_timeout,
            task_shutdown,
        ));

        *guard = Some(ActiveSession {
            mux: mux.clone(),
            shutdown,
        });
        Ok(mux)
    }
}

async fn run_client_session(
    socket: Arc<UdpSocket>,
    mut link: LinkSession,
    mut mux: MuxDriver,
    keepalive: Duration,
    idle_timeout: Duration,
    shutdown: CancellationToken,
) {
    let peer = link.peer_addr;
    let wake = mux.wake_notifier();
    let mut tick = tokio::time::interval(Duration::from_millis(5));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut recv_buf = vec![0u8; 65536];

    loop {
        tokio::select! {
            biased;

            _ = shutdown.cancelled() => {
                if let Ok(farewell) = link.build_farewell() {
                    let _ = socket.send_to(&farewell, peer).await;
                }
                break;
            }

            recv_res = socket.recv_from(&mut recv_buf) => {
                match recv_res {
                    Ok((n, from)) if from == peer => {
                        match link.open_outer(&recv_buf[..n]) {
                            Ok(outer) => {
                                match outer.frame {
                                    OuterFrame::Kem { kind, n: kn, index, seed, data } => {
                                        match link.handle_kem_frame(kind, kn, index, seed, data) {
                                            Ok(replies) => {
                                                for r in replies {
                                                    let _ = socket.send_to(&r, peer).await;
                                                }
                                            }
                                            Err(err) => {
                                                tracing::warn!(
                                                    sid = link.session_id,
                                                    peer = %peer,
                                                    error = %err,
                                                    "tsubasa client KEM frame error"
                                                );
                                            }
                                        }
                                    }
                                    _ => {
                                        if let Err(err) = mux.on_outer_packet(outer) {
                                            tracing::warn!(
                                                sid = link.session_id,
                                                peer = %peer,
                                                %err,
                                                "tsubasa client mux on_outer_packet failed"
                                            );
                                        }
                                    }
                                }
                                if link.farewell_received || mux.is_closed() {
                                    break;
                                }
                            }
                            Err(err) => {
                                tracing::debug!(
                                    sid = link.session_id,
                                    peer = %peer,
                                    len = n,
                                    error = %err,
                                    "tsubasa client open_outer error"
                                );
                            }
                        }
                    }
                    Ok(_) => {}
                    Err(_) => break,
                }
            }

            _ = wake.notified() => {}

            _ = tick.tick() => {
                if link.last_activity.elapsed() >= idle_timeout {
                    if link.is_ready()
                        && let Ok(farewell) = link.build_farewell()
                    {
                        let _ = socket.send_to(&farewell, peer).await;
                    }
                    break;
                }
                if let Ok(Some(kem_req)) = link.poll_kem_retry() {
                    let _ = socket.send_to(&kem_req, peer).await;
                }
                if link.is_ready()
                    && link.last_tx.elapsed() >= keepalive
                    && let Ok(ka) = link.build_keepalive()
                {
                    let _ = socket.send_to(&ka, peer).await;
                }
            }
        }

        // §6: never send non-KEM frames (OPEN/STREAM/DATA) until ML-KEM-768 completes.
        if link.is_ready() {
            match mux.poll_outbound() {
                Ok(pkts) => {
                    if mux.take_tally_sent() {
                        link.owe_report();
                    }
                    for pkt in pkts {
                        if let Ok(wire) = link.seal_outer(pkt) {
                            let _ = socket.send_to(&wire, peer).await;
                        }
                    }
                }
                Err(_) => break,
            }
            if let Ok(Some(wire)) = link.poll_standalone_report() {
                let _ = socket.send_to(&wire, peer).await;
            }
        }

        if mux.is_closed() {
            if link.is_ready()
                && let Ok(farewell) = link.build_farewell()
            {
                let _ = socket.send_to(&farewell, peer).await;
            }
            break;
        }
    }

    mux.shutdown_all();
    shutdown.cancel();
}

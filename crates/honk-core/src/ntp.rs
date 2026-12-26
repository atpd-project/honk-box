//! The `ntp` section: asks a time server and corrects the clock honk uses.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context as _, ensure};
use honk_adapter::{Lifecycle, StartStage, UdpSocketTransport, clock};
use honk_config::ntp::NtpConfig;
use honk_outbound::proxy::PacketTransport;
use honk_provider::download_route::{Route, SharedOutbounds};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

const REPLY_TIMEOUT: Duration = Duration::from_secs(3);
/// For the name, the way to the server and its answer.
const UPDATE_TIMEOUT: Duration = Duration::from_secs(15);
const RETRY: Duration = Duration::from_secs(60);
/// Unix time starts this many seconds after NTP time.
const UNIX_EPOCH_IN_NTP: i64 = 2_208_988_800;

type OutboundsNow = Arc<dyn Fn() -> SharedOutbounds + Send + Sync>;

/// Keeps the clock right while it runs. `outbounds` gives those of the latest reload.
pub struct NtpComponent {
    config: NtpConfig,
    outbounds: OutboundsNow,
    task: parking_lot::Mutex<Option<JoinHandle<()>>>,
}

impl NtpComponent {
    pub fn new(
        config: NtpConfig,
        outbounds: impl Fn() -> SharedOutbounds + Send + Sync + 'static,
    ) -> Self {
        Self {
            config,
            outbounds: Arc::new(outbounds),
            task: parking_lot::Mutex::new(None),
        }
    }
}

#[async_trait::async_trait]
impl Lifecycle for NtpComponent {
    fn name(&self) -> &str {
        "ntp"
    }

    async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
        if stage == StartStage::Initialize {
            let outbounds = Arc::clone(&self.outbounds);
            let (task, updated) = spawn(self.config.clone(), move || outbounds());
            *self.task.lock() = Some(task);
            // What starts next may already need the right time.
            let _ = tokio::time::timeout(REPLY_TIMEOUT, updated).await;
        }
        Ok(())
    }

    async fn close(&self) -> anyhow::Result<()> {
        let task = self.task.lock().take();
        honk_adapter::stop_task(task).await;
        clock::set_offset_ms(0);
        Ok(())
    }
}

/// The receiver hears of the end of the first question, answered or not.
pub fn spawn(
    config: NtpConfig,
    outbounds: impl Fn() -> SharedOutbounds + Send + 'static,
) -> (JoinHandle<()>, oneshot::Receiver<()>) {
    let (first, updated) = oneshot::channel();
    (tokio::spawn(run(config, outbounds, first)), updated)
}

async fn run(
    config: NtpConfig,
    outbounds: impl Fn() -> SharedOutbounds + Send + 'static,
    first: oneshot::Sender<()>,
) {
    let mut first = Some(first);
    let interval = Duration::from_secs(config.interval_secs());
    let (mut works, mut writes) = (None, true);
    loop {
        let shared = outbounds();
        let measured = tokio::time::timeout(UPDATE_TIMEOUT, measure(&config, &shared))
            .await
            .unwrap_or_else(|_| Err(anyhow::anyhow!("no answer in time")));
        let ok = measured.is_ok();
        match measured {
            Ok(offset_ms) => {
                clock::set_offset_ms(offset_ms);
                if config.write_to_system {
                    match set_system_clock(offset_ms) {
                        Ok(()) => {
                            clock::set_offset_ms(0);
                            writes = true;
                        }
                        Err(error) if writes => {
                            tracing::warn!(%error, "ntp.write_to_system: cannot set the system clock; only honk uses the measured time");
                            writes = false;
                        }
                        Err(_) => {}
                    }
                }
                if works != Some(true) {
                    tracing::info!(offset_ms, "the time server answered");
                } else {
                    tracing::debug!(offset_ms, "the time server answered");
                }
            }
            Err(error) if works != Some(false) => {
                tracing::warn!(error = %format_args!("{error:#}"), "cannot ask the ntp server; honk keeps the time it has");
            }
            Err(error) => {
                tracing::debug!(error = %format_args!("{error:#}"), "cannot ask the ntp server");
            }
        }
        works = Some(ok);
        if let Some(first) = first.take() {
            let _ = first.send(());
        }
        tokio::time::sleep(if ok { interval } else { interval.min(RETRY) }).await;
    }
}

/// How many milliseconds the system clock is behind the time server.
async fn measure(config: &NtpConfig, shared: &SharedOutbounds) -> anyhow::Result<i64> {
    let (host, port) = config.target();
    let host = host.trim_matches(['[', ']']);
    let decision = shared
        .outbounds()
        .decide_udp(
            Some(config.detour()),
            "ntp.detour",
            "time request",
            (host, port),
        )
        .await?;
    let addresses = match host.parse::<IpAddr>() {
        Ok(ip) => Ok(vec![ip]),
        Err(_) => honk_transport::bootstrap::resolve(host).await,
    };
    match decision.route {
        Route::Block => anyhow::bail!("ntp.detour blocks the request"),
        Route::Proxy { proxy, .. } => {
            // The far end of a proxy can look the name up itself.
            let ip = addresses
                .ok()
                .and_then(|addresses| addresses.first().copied());
            let target = SocketAddr::new(ip.unwrap_or(Ipv4Addr::UNSPECIFIED.into()), port);
            let name = host.parse::<IpAddr>().is_err().then_some(host);
            let transport = proxy
                .dial_udp(&shared.proxy_registry, target, name, UPDATE_TIMEOUT)
                .await?;
            exchange(&*transport).await
        }
        Route::Direct { .. } => {
            let mut last = anyhow::anyhow!("{host} has no address");
            for ip in addresses.with_context(|| format!("look up {host}"))? {
                match ask_directly(SocketAddr::new(ip, port)).await {
                    Ok(offset) => return Ok(offset),
                    Err(error) => last = error.context(format!("ask {ip}")),
                }
            }
            Err(last)
        }
    }
}

async fn ask_directly(server: SocketAddr) -> anyhow::Result<i64> {
    let bind = honk_transport::util::udp_bind_addr(server)?;
    let socket = honk_transport::udp_marked_bind(bind).await?;
    exchange(&UdpSocketTransport::new(Arc::new(socket), server)).await
}

async fn exchange(transport: &dyn PacketTransport) -> anyhow::Result<i64> {
    let mut request = [0u8; 48];
    // Version 4, client.
    request[0] = 0x23;
    // The server repeats it, so an answer without it is somebody else's.
    let nonce: [u8; 8] = rand::random();
    request[40..].copy_from_slice(&nonce);
    let sent_at = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis())?;
    let started = Instant::now();
    transport.send_packet(&request).await?;
    let mut reply = [0u8; 512];
    tokio::time::timeout(REPLY_TIMEOUT, async {
        loop {
            let (len, _) = transport.recv_packet(&mut reply).await?;
            let waited = started.elapsed().as_millis() as i64;
            if len >= 48 && reply[24..32] == nonce {
                return offset_ms(&reply[..len], sent_at, sent_at + waited);
            }
        }
    })
    .await
    .context("no answer")?
}

/// RFC 4330 section 5, from an answer of at least 48 bytes.
fn offset_ms(reply: &[u8], sent_at: i64, received_at: i64) -> anyhow::Result<i64> {
    let (leap, mode, stratum) = (reply[0] >> 6, reply[0] & 7, reply[1]);
    ensure!(
        mode == 4 && leap != 3 && (1..16).contains(&stratum),
        "the server has no valid time (leap {leap}, mode {mode}, stratum {stratum})"
    );
    ensure!(
        reply[32..40] != [0; 8] && reply[40..48] != [0; 8],
        "the server left out the time"
    );
    let (arrived, answered) = (unix_ms(&reply[32..40]), unix_ms(&reply[40..48]));
    Ok(((arrived - sent_at) + (answered - received_at)) / 2)
}

fn unix_ms(timestamp: &[u8]) -> i64 {
    let part = |at: usize| {
        i64::from(u32::from_be_bytes([
            timestamp[at],
            timestamp[at + 1],
            timestamp[at + 2],
            timestamp[at + 3],
        ]))
    };
    let (seconds, fraction) = (part(0), part(4));
    // The 32-bit counter starts again in 2036; its upper half began in 1968.
    let era = if seconds < 1 << 31 { 1 << 32 } else { 0 };
    (seconds + era - UNIX_EPOCH_IN_NTP) * 1000 + ((fraction * 1000) >> 32)
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn set_system_clock(offset_ms: i64) -> anyhow::Result<()> {
    let now = clock::shifted(SystemTime::now(), offset_ms).duration_since(UNIX_EPOCH)?;
    nix::time::clock_settime(nix::time::ClockId::CLOCK_REALTIME, now.into())?;
    Ok(())
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn set_system_clock(_: i64) -> anyhow::Result<()> {
    anyhow::bail!("not implemented on this system")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ntp_time(unix_ms: i64) -> [u8; 8] {
        let seconds = (unix_ms / 1000 + UNIX_EPOCH_IN_NTP) as u32;
        // Rounded up, because reading it rounds down.
        let fraction = (((unix_ms % 1000) << 32) as u64).div_ceil(1000) as u32;
        let mut out = [0; 8];
        out[..4].copy_from_slice(&seconds.to_be_bytes());
        out[4..].copy_from_slice(&fraction.to_be_bytes());
        out
    }

    fn answer(request: &[u8], arrived: i64, answered: i64) -> [u8; 48] {
        let mut reply = [0; 48];
        (reply[0], reply[1]) = (0x24, 2);
        reply[24..32].copy_from_slice(&request[40..48]);
        reply[32..40].copy_from_slice(&ntp_time(arrived));
        reply[40..].copy_from_slice(&ntp_time(answered));
        reply
    }

    #[test]
    fn the_offset_leaves_out_the_time_on_the_way() {
        // 2026 and, after the counter started again, 2040.
        for sent in [1_800_000_000_123, 2_210_000_000_123] {
            for behind in [5_000, -5_000] {
                let reply = answer(&[0; 48], sent + behind + 40, sent + behind + 50);
                assert_eq!(offset_ms(&reply, sent, sent + 90).unwrap(), behind);
            }
        }
        let good = answer(&[0; 48], 1_800_000_000_000, 1_800_000_000_000);
        for (at, value) in [(0, 0xe4), (0, 0x23), (1, 0), (1, 16)] {
            let mut bad = good;
            bad[at] = value;
            assert!(offset_ms(&bad, 0, 0).is_err(), "{at} {value:#x}");
        }
    }

    #[tokio::test]
    async fn an_answer_to_another_request_is_ignored() {
        let server = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let address = server.local_addr().unwrap();
        let answers = tokio::spawn(async move {
            let mut request = [0; 48];
            let (_, client) = server.recv_from(&mut request).await.unwrap();
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
            let later = now.as_millis() as i64 + 7_200_000;
            let forged = answer(&[0; 48], 0, 0);
            server.send_to(&forged, client).await.unwrap();
            let reply = answer(&request, later, later);
            server.send_to(&reply, client).await.unwrap();
        });
        let offset = ask_directly(address).await.unwrap();
        answers.await.unwrap();
        assert!((7_195_000..7_205_000).contains(&offset), "{offset}");
    }
}

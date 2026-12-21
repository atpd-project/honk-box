//! Zero-copy bidirectional TCP relay via Linux `splice(2)`.
//!
//! Moves bytes directly between two plain `TcpStream` sockets through kernel
//! pipes without copying into userspace. Falls back losslessly to userspace
//! `copy_bidirectional_with_sizes` if `splice(2)` or `pipe2(2)` is unavailable.

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};

use honk_transport::splice::{
    SpliceFFlags, SplicePipe, is_unsupported_errno, raw_splice, shutdown_write,
};
use tokio::io::Interest;
use tokio::net::TcpStream;
use tracing::{debug, warn};

const PIPE_SIZE: usize = 1024 * 1024;
const MAX_COPY_BYTES_PER_YIELD: usize = 16 * 1024 * 1024;

const SPLICE_UNKNOWN: u8 = 0;
const SPLICE_SUPPORTED: u8 = 1;
const SPLICE_UNSUPPORTED: u8 = 2;
static SPLICE_STATE: AtomicU8 = AtomicU8::new(SPLICE_UNKNOWN);

fn probe(src: &TcpStream, pipe: &SplicePipe) -> Result<usize, io::Error> {
    match raw_splice(
        src,
        &pipe.write,
        pipe.capacity,
        SpliceFFlags::SPLICE_F_NONBLOCK,
    ) {
        Ok(n) => Ok(n),
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(0),
        Err(e) => Err(e),
    }
}

async fn pump_lazy(
    src: &TcpStream,
    dst: &TcpStream,
    initial: Option<(SplicePipe, usize)>,
    counter: Option<&AtomicU64>,
) -> io::Result<()> {
    let (mut pipe_opt, mut staged) = match initial {
        Some((p, n)) => (Some(p), n),
        None => (None, 0),
    };

    let mut copied = 0usize;
    let res: io::Result<()> = async {
        loop {
            if staged == 0 {
                if copied >= MAX_COPY_BYTES_PER_YIELD {
                    copied = 0;
                    tokio::task::yield_now().await;
                }
                let pipe = match pipe_opt.as_ref() {
                    Some(p) => p,
                    None => {
                        src.readable().await?;
                        pipe_opt.insert(SplicePipe::acquire_pooled(PIPE_SIZE)?)
                    }
                };
                match src.try_io(Interest::READABLE, || {
                    raw_splice(
                        src,
                        &pipe.write,
                        pipe.capacity,
                        SpliceFFlags::SPLICE_F_NONBLOCK,
                    )
                }) {
                    Ok(0) => {
                        shutdown_write(dst);
                        return Ok(());
                    }
                    Ok(n) => staged = n,
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                        src.readable().await?;
                        continue;
                    }
                    Err(e) => return Err(e),
                }
            }
            let pipe = pipe_opt.as_ref().expect("pipe acquired when staged > 0");
            while staged > 0 {
                match dst.try_io(Interest::WRITABLE, || {
                    raw_splice(
                        &pipe.read,
                        dst,
                        staged,
                        SpliceFFlags::SPLICE_F_NONBLOCK | SpliceFFlags::SPLICE_F_MOVE,
                    )
                }) {
                    Ok(n) => {
                        staged -= n;
                        copied += n;
                        if let Some(c) = counter
                            && n > 0
                        {
                            c.fetch_add(n as u64, Ordering::Relaxed);
                        }
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                        dst.writable().await?;
                    }
                    Err(e) => return Err(e),
                }
            }
        }
    }
    .await;

    if res.is_ok()
        && staged == 0
        && let Some(pipe) = pipe_opt
    {
        pipe.release_pooled();
    }
    res
}

async fn run_parallel_splice(
    a: TcpStream,
    b: TcpStream,
    initial_ab: Option<(SplicePipe, usize)>,
    counters: Option<&(Arc<AtomicU64>, Arc<AtomicU64>)>,
    label: &str,
) {
    let (upload, download) = match counters {
        Some((u, d)) => (Some(u.as_ref()), Some(d.as_ref())),
        None => (None, None),
    };
    let res = tokio::task::coop::unconstrained(async {
        tokio::try_join!(
            pump_lazy(&a, &b, initial_ab, upload),
            pump_lazy(&b, &a, None, download)
        )
    })
    .await;
    if let Err(err) = res {
        debug!(inbound = label, error = %err, "inbound TCP splice ended with error");
    }
}

pub(crate) async fn relay_tcp_splice(a: TcpStream, b: TcpStream, label: &str) {
    relay_tcp_splice_tracked(a, b, None, label).await;
}

pub(crate) async fn relay_tcp_splice_tracked(
    mut a: TcpStream,
    mut b: TcpStream,
    counters: Option<(Arc<AtomicU64>, Arc<AtomicU64>)>,
    label: &str,
) {
    let state = SPLICE_STATE.load(Ordering::Relaxed);
    if state == SPLICE_SUPPORTED {
        run_parallel_splice(a, b, None, counters.as_ref(), label).await;
        return;
    }
    if state == SPLICE_UNKNOWN
        && let Ok(pipe_ab) = SplicePipe::acquire_pooled(PIPE_SIZE)
    {
        match probe(&a, &pipe_ab) {
            Ok(staged_ab) => {
                SPLICE_STATE.store(SPLICE_SUPPORTED, Ordering::Relaxed);
                run_parallel_splice(a, b, Some((pipe_ab, staged_ab)), counters.as_ref(), label)
                    .await;
                return;
            }
            Err(err) if is_unsupported_errno(&err) => {
                SPLICE_STATE.store(SPLICE_UNSUPPORTED, Ordering::Relaxed);
                debug!(
                    inbound = label,
                    "splice(2) unsupported on this host; falling back to copy relay"
                );
            }
            Err(err) => {
                debug!(inbound = label, error = %err, "inbound TCP splice probe failed");
                return;
            }
        }
    }

    if let Err(err) =
        tokio::io::copy_bidirectional_with_sizes(&mut a, &mut b, 256 * 1024, 256 * 1024).await
    {
        warn!(inbound = label, error = %err, "inbound TCP relay ended with error");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn splice_bidirectional_transfers_1mib_exact() {
        let l1 = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let l2 = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let a1 = l1.local_addr().unwrap();
        let a2 = l2.local_addr().unwrap();

        let (c_client, r_client) = tokio::join!(TcpStream::connect(a1), l1.accept());
        let (c_up, r_up) = tokio::join!(TcpStream::connect(a2), l2.accept());
        let mut client = c_client.unwrap();
        let relay_in = r_client.unwrap().0;
        let relay_out = c_up.unwrap();
        let mut upstream = r_up.unwrap().0;

        let relay = tokio::spawn(relay_tcp_splice(relay_in, relay_out, "test-splice"));

        let payload_c2u: Vec<u8> = (0..(1024 * 1024u32)).map(|i| (i % 251) as u8).collect();
        let payload_u2c: Vec<u8> = (0..(1024 * 1024u32))
            .map(|i| ((i * 7 + 3) % 251) as u8)
            .collect();
        let exp_c2u = payload_c2u.clone();
        let exp_u2c = payload_u2c.clone();

        let (mut cr, mut cw) = client.split();
        let (mut ur, mut uw) = upstream.split();

        let t1 = async {
            cw.write_all(&payload_c2u).await.unwrap();
            cw.shutdown().await.unwrap();
        };
        let t2 = async {
            let mut got = Vec::with_capacity(exp_c2u.len());
            ur.read_to_end(&mut got).await.unwrap();
            assert_eq!(got, exp_c2u);
        };
        let t3 = async {
            uw.write_all(&payload_u2c).await.unwrap();
            uw.shutdown().await.unwrap();
        };
        let t4 = async {
            let mut got = Vec::with_capacity(exp_u2c.len());
            cr.read_to_end(&mut got).await.unwrap();
            assert_eq!(got, exp_u2c);
        };

        tokio::time::timeout(std::time::Duration::from_secs(5), async {
            tokio::join!(t1, t2, t3, t4);
        })
        .await
        .expect("splice bidirectional transfer timed out");

        relay.await.unwrap();
    }
}

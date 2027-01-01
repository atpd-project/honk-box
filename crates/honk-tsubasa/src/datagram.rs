//! Multiplexed UDP datagram flow (`TsubasaDatagram`) over `OPEN "udp:host:port"`
//! with `DatagramFragment` fragmentation and reassembly (§10 / §5.13).

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use bytes::Bytes;
use honk_proto_tsubasa::stream_wire::{
    DatagramFragment, decode_datagram_fragment, encode_datagram_fragment,
};
use tokio::sync::{Mutex as AsyncMutex, Notify, mpsc};

use crate::Error;
use crate::mux::{MuxCommand, RESET_NOT_GIVEN};

const FRAG_REASSEMBLY_TTL: Duration = Duration::from_secs(5);
const MAX_ACTIVE_FRAGMENTS: usize = 64;

/// Multiplexed UDP datagram flow over a Tsubasa v2 session.
pub struct TsubasaDatagram {
    pub(crate) id: u64,
    pub(crate) chunk: Arc<AtomicUsize>,
    pub(crate) next_frag_id: AtomicU8,
    pub(crate) cmd_tx: mpsc::UnboundedSender<MuxCommand>,
    pub(crate) wake: Arc<Notify>,
    pub(crate) rx: AsyncMutex<mpsc::UnboundedReceiver<Result<Bytes, Error>>>,
    pub(crate) closed: Arc<AtomicBool>,
}

impl std::fmt::Debug for TsubasaDatagram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TsubasaDatagram")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

impl TsubasaDatagram {
    /// Stream identifier within its [`crate::StreamMux`].
    #[inline]
    pub fn stream_id(&self) -> u64 {
        self.id
    }

    /// Send a UDP datagram, automatically fragmenting with [`DatagramFragment`]
    /// when `data.len()` exceeds the per-packet payload budget.
    pub async fn send(&self, data: &[u8]) -> Result<(), Error> {
        if self.closed.load(Ordering::Acquire) {
            return Err(Error::Closed);
        }

        let chunk = self.chunk.load(Ordering::Relaxed);
        if data.len() <= chunk {
            let encoded = encode_datagram_fragment(&DatagramFragment::Whole(data))?;
            self.cmd_tx
                .send(MuxCommand::SendDatagram {
                    id: self.id,
                    payload: Bytes::from(encoded),
                })
                .map_err(|_| Error::Closed)?;
            self.wake.notify_one();
            return Ok(());
        }

        let chunks: Vec<&[u8]> = data.chunks(chunk).collect();
        if chunks.len() > usize::from(u8::MAX) {
            return Err(Error::DatagramTooLarge(data.len()));
        }
        let count = chunks.len() as u8;
        let frag_id = self.alloc_frag_id();

        for (i, chunk) in chunks.into_iter().enumerate() {
            let encoded = encode_datagram_fragment(&DatagramFragment::Piece {
                id: frag_id,
                index: i as u8,
                count,
                data: chunk,
            })?;
            self.cmd_tx
                .send(MuxCommand::SendDatagram {
                    id: self.id,
                    payload: Bytes::from(encoded),
                })
                .map_err(|_| Error::Closed)?;
        }
        self.wake.notify_one();
        Ok(())
    }

    /// Receive the next complete (possibly reassembled) UDP datagram.
    pub async fn recv(&self) -> Result<Bytes, Error> {
        let mut rx = self.rx.lock().await;
        match rx.recv().await {
            Some(res) => res,
            None => Err(Error::Closed),
        }
    }

    /// Close the datagram flow and notify the peer.
    pub fn close(&self) {
        self.reset(RESET_NOT_GIVEN);
    }

    /// Reset the datagram flow with an explicit Tsubasa error code.
    pub fn reset(&self, code: u8) {
        if !self.closed.swap(true, Ordering::AcqRel) {
            let _ = self.cmd_tx.send(MuxCommand::Reset { id: self.id, code });
            self.wake.notify_one();
        }
    }

    fn alloc_frag_id(&self) -> u8 {
        loop {
            let prev = self.next_frag_id.fetch_add(1, Ordering::Relaxed);
            let next = prev.wrapping_add(1);
            if next != 0 {
                return next;
            }
        }
    }
}

impl Drop for TsubasaDatagram {
    fn drop(&mut self) {
        self.close();
    }
}

struct PendingFrag {
    count: usize,
    received: usize,
    pieces: Vec<Option<Vec<u8>>>,
    created: Instant,
}

/// Per-stream [`DatagramFragment`] reassembler.
#[derive(Default)]
pub(crate) struct DatagramReassembler {
    pending: HashMap<u8, PendingFrag>,
}

impl DatagramReassembler {
    pub(crate) fn push(&mut self, raw: &[u8]) -> Option<Bytes> {
        let frag = decode_datagram_fragment(raw).ok()?;
        match frag {
            DatagramFragment::Whole(data) => Some(Bytes::copy_from_slice(data)),
            DatagramFragment::Piece {
                id,
                index,
                count,
                data,
            } => {
                let now = Instant::now();
                self.pending
                    .retain(|_, v| now.saturating_duration_since(v.created) < FRAG_REASSEMBLY_TTL);
                if self.pending.len() >= MAX_ACTIVE_FRAGMENTS && !self.pending.contains_key(&id) {
                    // Evict oldest entry.
                    if let Some(&oldest_id) = self
                        .pending
                        .iter()
                        .min_by_key(|(_, v)| v.created)
                        .map(|(k, _)| k)
                    {
                        self.pending.remove(&oldest_id);
                    }
                }

                let count_usize = usize::from(count);
                let idx_usize = usize::from(index);
                let entry = self.pending.entry(id).or_insert_with(|| PendingFrag {
                    count: count_usize,
                    received: 0,
                    pieces: vec![None; count_usize],
                    created: now,
                });

                if entry.count != count_usize {
                    // Conflicting fragment count for rolling ID -> reset slot.
                    *entry = PendingFrag {
                        count: count_usize,
                        received: 0,
                        pieces: vec![None; count_usize],
                        created: now,
                    };
                }

                if entry.pieces[idx_usize].is_none() {
                    entry.pieces[idx_usize] = Some(data.to_vec());
                    entry.received += 1;
                }

                if entry.received == entry.count {
                    let done = self.pending.remove(&id)?;
                    let total_len: usize = done
                        .pieces
                        .iter()
                        .filter_map(|p| p.as_ref().map(Vec::len))
                        .sum();
                    let mut out = Vec::with_capacity(total_len);
                    for p in done.pieces.into_iter().flatten() {
                        out.extend_from_slice(&p);
                    }
                    Some(Bytes::from(out))
                } else {
                    None
                }
            }
        }
    }
}

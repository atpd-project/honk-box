//! Multiplexed UDP datagram flow (`TsubasaDatagram`) over `OPEN "udp:host:port"`
//! and the reassembly of long ones (§5.1 / §5.13).

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use bytes::Bytes;
use tokio::sync::{Mutex as AsyncMutex, Notify, mpsc};

use crate::Error;
use crate::mux::{MuxCommand, RESET_NOT_GIVEN};

const FRAG_REASSEMBLY_TTL: Duration = Duration::from_secs(5);
const MAX_ACTIVE_DATAGRAMS: usize = 64;
const MAX_PIECES: usize = 256;
/// The longest datagram whose length, with what goes in front of it (§5.13), fits `total`.
const MAX_DATAGRAM: usize = 65520;

/// Multiplexed UDP datagram flow over a Tsubasa v2 session.
pub struct TsubasaDatagram {
    pub(crate) id: u64,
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

    /// Send a UDP datagram. One longer than a packet holds goes in pieces.
    pub async fn send(&self, data: &[u8]) -> Result<(), Error> {
        if self.closed.load(Ordering::Acquire) {
            return Err(Error::Closed);
        }
        if data.len() > MAX_DATAGRAM {
            return Err(Error::DatagramTooLarge(data.len()));
        }
        self.cmd_tx
            .send(MuxCommand::SendDatagram {
                id: self.id,
                payload: Bytes::copy_from_slice(data),
            })
            .map_err(|_| Error::Closed)?;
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
}

impl Drop for TsubasaDatagram {
    fn drop(&mut self) {
        self.close();
    }
}

struct PendingFrag {
    total: u16,
    received: usize,
    /// By offset.
    pieces: BTreeMap<u16, Vec<u8>>,
    created: Instant,
}

/// Puts application datagrams sent as `FRAG` frames together again (§5.1).
#[derive(Default)]
pub(crate) struct FragReassembler {
    /// By `message` and `seq`.
    pending: HashMap<(u16, u32), PendingFrag>,
}

impl FragReassembler {
    /// Returns the datagram `id` once the last of its pieces is there.
    pub(crate) fn push(
        &mut self,
        id: (u16, u32),
        offset: u16,
        total: u16,
        data: Vec<u8>,
    ) -> Option<Vec<u8>> {
        if data.is_empty() || usize::from(offset) + data.len() > usize::from(total) {
            return None;
        }
        let now = Instant::now();
        self.pending
            .retain(|_, v| now.saturating_duration_since(v.created) < FRAG_REASSEMBLY_TTL);
        if self.pending.len() >= MAX_ACTIVE_DATAGRAMS
            && !self.pending.contains_key(&id)
            && let Some(&oldest) = (self.pending.iter())
                .min_by_key(|(_, v)| v.created)
                .map(|(k, _)| k)
        {
            self.pending.remove(&oldest);
        }
        let entry = self.pending.entry(id).or_insert_with(|| PendingFrag {
            total,
            received: 0,
            pieces: BTreeMap::new(),
            created: now,
        });
        if entry.total != total || entry.pieces.contains_key(&offset) {
            return None;
        }
        entry.received += data.len();
        entry.pieces.insert(offset, data);
        if entry.received < usize::from(total) && entry.pieces.len() < MAX_PIECES {
            return None;
        }
        let done = self.pending.remove(&id)?;
        let mut out = Vec::with_capacity(usize::from(total));
        for (offset, piece) in done.pieces {
            if usize::from(offset) != out.len() {
                return None;
            }
            out.extend_from_slice(&piece);
        }
        (out.len() == usize::from(total)).then_some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: (u16, u32) = (3, 9);

    #[test]
    fn pieces_make_one_datagram_in_any_order() {
        let mut frags = FragReassembler::default();
        assert_eq!(frags.push(ID, 3, 6, vec![4, 5, 6]), None);
        assert_eq!(frags.push(ID, 3, 6, vec![4, 5, 6]), None, "one came twice");
        assert_eq!(frags.push((4, 9), 0, 6, vec![9; 4]), None);
        assert_eq!(frags.push((3, 8), 0, 6, vec![9; 4]), None);
        let whole = frags.push(ID, 0, 6, vec![1, 2, 3]);
        assert_eq!(whole, Some(vec![1, 2, 3, 4, 5, 6]));
    }

    #[test]
    fn pieces_that_do_not_fit_make_none() {
        let mut frags = FragReassembler::default();
        assert_eq!(frags.push(ID, 0, 4, vec![]), None);
        assert_eq!(frags.push(ID, 3, 4, vec![1, 2]), None);
        assert_eq!(frags.push(ID, u16::MAX, u16::MAX, vec![1]), None);
        assert!(frags.pending.is_empty());

        assert_eq!(frags.push(ID, 0, 4, vec![1, 2]), None);
        assert_eq!(frags.push(ID, 2, 5, vec![3, 4, 5]), None, "another total");
        assert_eq!(frags.push(ID, 1, 4, vec![2, 3]), None, "they overlap");
        assert!(frags.pending.is_empty());
    }

    #[test]
    fn unfinished_datagrams_take_little_room() {
        let mut frags = FragReassembler::default();
        for n in 0..1000 {
            assert_eq!(frags.push((n, 0), 0, 2, vec![1]), None);
        }
        assert_eq!(frags.pending.len(), MAX_ACTIVE_DATAGRAMS);
        assert_eq!(frags.push((999, 0), 1, 2, vec![2]), Some(vec![1, 2]));

        let old = Instant::now().checked_sub(FRAG_REASSEMBLY_TTL).unwrap();
        frags.pending.values_mut().for_each(|v| v.created = old);
        assert_eq!(frags.push((1000, 0), 0, 2, vec![1]), None);
        assert_eq!(frags.pending.len(), 1);

        let mut frags = FragReassembler::default();
        for n in 0..1000 {
            assert_eq!(frags.push(ID, n, 2000, vec![1]), None);
            assert!(frags.pending.values().all(|v| v.pieces.len() < MAX_PIECES));
        }
    }
}

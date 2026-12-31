use std::collections::{HashMap, VecDeque};
use std::task::Waker;

use parking_lot::Mutex;

/// Shared connection-wide send flow-control window (`id = 0` `MAXDATA`).
pub(crate) struct ConnSendWindow {
    inner: Mutex<ConnSendWindowInner>,
}

struct ConnSendWindowInner {
    used: u64,
    max: u64,
    closed: bool,
    wakers: Vec<Waker>,
}

impl ConnSendWindow {
    pub(crate) fn new(initial_max: u64) -> Self {
        Self {
            inner: Mutex::new(ConnSendWindowInner {
                used: 0,
                max: initial_max,
                closed: false,
                wakers: Vec::new(),
            }),
        }
    }

    pub(crate) fn try_reserve(&self, want: u64, waker: &Waker) -> u64 {
        let mut inner = self.inner.lock();
        if inner.closed {
            return 0;
        }
        let avail = inner.max.saturating_sub(inner.used);
        if avail == 0 {
            inner.wakers.push(waker.clone());
            return 0;
        }
        let grant = want.min(avail);
        inner.used += grant;
        grant
    }

    pub(crate) fn update_max(&self, new_max: u64) {
        let wakers = {
            let mut inner = self.inner.lock();
            if new_max > inner.max {
                inner.max = new_max;
                std::mem::take(&mut inner.wakers)
            } else {
                Vec::new()
            }
        };
        for w in wakers {
            w.wake();
        }
    }

    pub(crate) fn close(&self) {
        let wakers = {
            let mut inner = self.inner.lock();
            inner.closed = true;
            std::mem::take(&mut inner.wakers)
        };
        for w in wakers {
            w.wake();
        }
    }
}

/// How many streams that ended early are remembered for data still on its way.
const MAX_RETIRED_STREAMS: usize = 4096;

/// Receive side of the connection window. The peer paid for every byte it sent, so every byte
/// must be given back once, whether it was read or not.
pub(crate) struct ConnRecvWindow {
    size: u64,
    consumed: u64,
    advertised: u64,
    /// Highest offset already given back for each stream that was reset.
    retired: HashMap<u64, u64>,
    retired_order: VecDeque<u64>,
}

impl ConnRecvWindow {
    pub(crate) fn new(size: u64) -> Self {
        Self {
            size,
            consumed: 0,
            advertised: size,
            retired: HashMap::new(),
            retired_order: VecDeque::new(),
        }
    }

    /// Limit last announced to the peer.
    pub(crate) fn advertised(&self) -> u64 {
        self.advertised
    }

    /// Give back `bytes`; returns the new limit when it is worth announcing.
    pub(crate) fn consume(&mut self, bytes: u64) -> Option<u64> {
        self.consumed = self.consumed.saturating_add(bytes);
        let max = self.consumed.saturating_add(self.size);
        let threshold = (self.size / 4).clamp(1, 128 * 1024);
        (max - self.advertised >= threshold).then(|| {
            self.advertised = max;
            max
        })
    }

    /// Remember a stream that was reset after receiving data up to `high`.
    pub(crate) fn retire(&mut self, id: u64, high: u64) {
        if let Some(known) = self.retired.get_mut(&id) {
            *known = high.max(*known);
            return;
        }
        self.retired.insert(id, high);
        self.retired_order.push_back(id);
        if self.retired_order.len() > MAX_RETIRED_STREAMS
            && let Some(oldest) = self.retired_order.pop_front()
        {
            self.retired.remove(&oldest);
        }
    }

    pub(crate) fn is_retired(&self, id: u64) -> bool {
        self.retired.contains_key(&id)
    }

    /// Bytes up to `end` not given back yet, or `None` if the stream was not reset.
    pub(crate) fn late_data(&mut self, id: u64, end: u64) -> Option<u64> {
        let high = self.retired.get_mut(&id)?;
        let new = end.saturating_sub(*high);
        *high += new;
        Some(new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_data_is_given_back_once() {
        let mut window = ConnRecvWindow::new(4000);
        assert_eq!(window.late_data(1, 500), None);
        window.retire(1, 1000);
        assert_eq!(window.late_data(1, 900), Some(0));
        assert_eq!(window.late_data(1, 1500), Some(500));
        assert_eq!(window.late_data(1, 1500), Some(0));
        window.retire(1, 0);
        assert_eq!(window.late_data(1, 1500), Some(0));
    }

    #[test]
    fn only_the_oldest_reset_streams_are_forgotten() {
        let mut window = ConnRecvWindow::new(4000);
        // A stream opened early can be reset late: order by reset, not by ID.
        for id in (1..=MAX_RETIRED_STREAMS as u64 + 1).rev() {
            window.retire(id, 0);
        }
        assert!(!window.is_retired(MAX_RETIRED_STREAMS as u64 + 1));
        assert!(window.is_retired(MAX_RETIRED_STREAMS as u64));
        assert!(window.is_retired(1));
    }
}

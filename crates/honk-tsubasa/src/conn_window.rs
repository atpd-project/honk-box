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

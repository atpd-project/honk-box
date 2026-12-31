//! Path report (`0x01`/`0x05`), size-probe (`0x04`/`0x05`), and `sizes` (`0x11`)
//! wire helpers (`PROTOCOL.md` §5.3–§5.4).
//!
//! Re-exported from [`crate::wire`] so all public wire types remain in one module.

use crate::Error;
use crate::wire::{OuterField, OuterFrame, OuterPacket};

/// `PROBE` round `0`: unsolicited drop-window hint (§5.4).
pub const PROBE_ROUND_UNSOLICITED: u32 = 0;

/// `PROBE` round `0xFFFF_FFFF`: unsolicited MTU discovery probe (§5.4, `CAP_PROBED`).
pub const PROBE_ROUND_MTU: u32 = 0xFFFF_FFFF;

/// Sentinel `held_lo` value (`2^24 - 1`) in [`ShortReportField`] meaning the
/// hold time overflowed 24 bits and no timing sample should be taken (§5.3).
pub const SHORT_REPORT_HELD_OVERFLOW: u32 = 0x00FF_FFFF;

impl OuterFrame {
    /// Build a `PROBEREQ` (`0x04`) frame (§5.4).
    #[inline]
    pub fn probe_req(round: u32, entries: Vec<(u16, u8)>) -> Self {
        Self::ProbeReq { round, entries }
    }

    /// Build a `PROBE` (`0x05`) frame (§5.4).
    #[inline]
    pub const fn probe(round: u32, size: u16) -> Self {
        Self::Probe { round, size }
    }

    /// Build an unsolicited drop-window hint `PROBE` (`round = 0`, §5.4).
    #[inline]
    pub const fn unsolicited_probe(size: u16) -> Self {
        Self::Probe {
            round: PROBE_ROUND_UNSOLICITED,
            size,
        }
    }

    /// Build an unsolicited MTU discovery `PROBE` (`round = 0xFFFF_FFFF`, §5.4).
    #[inline]
    pub const fn mtu_probe(size: u16) -> Self {
        Self::Probe {
            round: PROBE_ROUND_MTU,
            size,
        }
    }

    /// True if this is an unsolicited drop-window hint `PROBE` (`round == 0`).
    #[inline]
    pub const fn is_unsolicited_probe(&self) -> bool {
        matches!(
            self,
            Self::Probe {
                round: PROBE_ROUND_UNSOLICITED,
                ..
            }
        )
    }

    /// True if this is an unsolicited MTU discovery `PROBE` (`round == 0xFFFF_FFFF`).
    #[inline]
    pub const fn is_mtu_probe(&self) -> bool {
        matches!(
            self,
            Self::Probe {
                round: PROBE_ROUND_MTU,
                ..
            }
        )
    }
}

impl OuterPacket {
    /// Build an unsolicited MTU discovery `PROBE` packet (`round = 0xFFFF_FFFF`),
    /// optionally setting bit 6 to request an immediate report (§5.4).
    pub fn mtu_probe_packet(size: u16, request_report: bool) -> Self {
        Self {
            frame: OuterFrame::mtu_probe(size),
            report_requested: request_report,
            fields: Vec::new(),
        }
    }
}

/// Full path report field (`0x01`, §5.2–§5.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReportField {
    pub path: u8,
    pub counter: u64,
    pub packets: u64,
    pub bytes: u64,
    pub received_at_us: u64,
    pub held_us: u32,
    pub came: Option<[u64; 2]>,
}

/// Compact path report field (`0x05`, §5.2–§5.3, requires `CAP_SHORT_REPORT`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShortReportField {
    pub path: u8,
    /// Low 24 bits of `counter`.
    pub counter_lo: u32,
    /// Low 24 bits of `packets`.
    pub packets_lo: u32,
    /// Low 32 bits of `bytes`.
    pub bytes_lo: u32,
    /// Low 24 bits of `received_at_us`.
    pub received_at_lo: u32,
    /// 24-bit `held_us` (`0x00FF_FFFF` means overflow / unmeasurable).
    pub held_lo: u32,
    pub came: Option<[u64; 2]>,
}

impl ShortReportField {
    /// Compact a full [`ReportField`] into wire `ShortReportField` form (§5.3).
    #[inline]
    pub const fn from_report(r: &ReportField) -> Self {
        let held_lo = if r.held_us > SHORT_REPORT_HELD_OVERFLOW {
            SHORT_REPORT_HELD_OVERFLOW
        } else {
            r.held_us
        };
        Self {
            path: r.path,
            counter_lo: (r.counter as u32) & 0x00FF_FFFF,
            packets_lo: (r.packets as u32) & 0x00FF_FFFF,
            bytes_lo: r.bytes as u32,
            received_at_lo: (r.received_at_us as u32) & 0x00FF_FFFF,
            held_lo,
            came: r.came,
        }
    }

    /// True if `held_lo` saturated at `2^24 - 1` (`0x00FF_FFFF`, §5.3).
    #[inline]
    pub const fn is_held_overflow(&self) -> bool {
        (self.held_lo & 0x00FF_FFFF) == SHORT_REPORT_HELD_OVERFLOW
    }

    /// Reconstruct a full [`ReportField`] from this compact report per `PROTOCOL.md` §5.3.
    ///
    /// - `last_sent_counter`: highest full 64-bit counter sent on this path (preserving
    ///   key phase and path bits in the upper byte).
    /// - `prev`: previous reconstructed report on this path, if any.
    /// - `now_us`: reader's estimate of the peer's current clock in microseconds (or
    ///   local monotonic clock once anchored on the first report; `0` falls back to
    ///   `prev.received_at_us + prev.held_us`).
    pub fn reconstruct(
        &self,
        last_sent_counter: u64,
        prev: Option<&ReportField>,
        now_us: u64,
    ) -> ReportField {
        const MASK_24: u64 = 0x00FF_FFFF;
        const PERIOD_24: u64 = 1u64 << 24;
        const NUMBER_MASK: u64 = (1u64 << 56) - 1;

        // `counter`: the last counter sent on this path whose number ends in `counter_lo`.
        let upper_flags = last_sent_counter & !NUMBER_MASK;
        let last_sent_num = last_sent_counter & NUMBER_MASK;
        let counter_lo = u64::from(self.counter_lo) & MASK_24;
        let mut number = (last_sent_num & !MASK_24) | counter_lo;
        if number > last_sent_num && number >= PERIOD_24 {
            number -= PERIOD_24;
        }
        let counter = upper_flags | number;

        // `packets`: nearest to `number - (number' - packets')`, or `number` when no `prev`.
        let expected_packets = match prev {
            Some(p) => {
                let prev_number = p.counter & NUMBER_MASK;
                let est = (number as i128) - ((prev_number as i128) - (p.packets as i128));
                if est < 0 { 0 } else { est as u64 }
            }
            None => number,
        };
        let packets = crate::crypto::reconstruct_truncated(
            u64::from(self.packets_lo) & MASK_24,
            expected_packets,
            24,
        );

        // `bytes`: nearest to previous report's `bytes`, or 0.
        let expected_bytes = prev.map_or(0, |p| p.bytes);
        let bytes =
            crate::crypto::reconstruct_truncated(u64::from(self.bytes_lo), expected_bytes, 32);

        // `held`: 24-bit unsigned value (`0x00FF_FFFF` = overflow).
        let held_us = self.held_lo & 0x00FF_FFFF;

        // `received-at`: nearest to peer clock now less `held`.
        let peer_now_est = if now_us == 0 {
            prev.map_or(0, |p| p.received_at_us.saturating_add(u64::from(p.held_us)))
        } else {
            now_us
        };
        let expected_rx = if held_us == SHORT_REPORT_HELD_OVERFLOW {
            peer_now_est
        } else {
            peer_now_est.saturating_sub(u64::from(held_us))
        };
        let received_at_us = crate::crypto::reconstruct_truncated(
            u64::from(self.received_at_lo) & MASK_24,
            expected_rx,
            24,
        );

        ReportField {
            path: self.path,
            counter,
            packets,
            bytes,
            received_at_us,
            held_us,
            came: self.came,
        }
    }
}

/// Validated `sizes` (`0x11`) declaration helper (`PROTOCOL.md` §5.4).
///
/// Senders avoid UDP payload sizes in `[low..=high]` (when non-zero) and any
/// size strictly greater than `largest` (when non-zero).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SizesField {
    pub version: u16,
    pub low: u16,
    pub high: u16,
    pub largest: u16,
}

impl SizesField {
    /// Construct and validate a [`SizesField`] (`low <= high`; zeroes mean no range).
    pub fn new(version: u16, low: u16, high: u16, largest: u16) -> Result<Self, Error> {
        let field = Self {
            version,
            low,
            high,
            largest,
        };
        field.validate()?;
        Ok(field)
    }

    /// Validate that `low <= high` and the drop range is not half-zero (`low == 0 && high > 0`).
    pub fn validate(&self) -> Result<(), Error> {
        if self.low > self.high {
            return Err(Error::Malformed("sizes field has low > high"));
        }
        if self.low == 0 && self.high != 0 {
            return Err(Error::Malformed(
                "sizes field has low == 0 with non-zero high",
            ));
        }
        Ok(())
    }

    /// True if `udp_payload_len` falls inside the avoided `[low..=high]` drop
    /// range or exceeds `largest` (when non-zero).
    #[inline]
    pub const fn avoids(&self, udp_payload_len: u16) -> bool {
        let in_drop_window =
            self.low > 0 && udp_payload_len >= self.low && udp_payload_len <= self.high;
        let exceeds_largest = self.largest > 0 && udp_payload_len > self.largest;
        in_drop_window || exceeds_largest
    }

    /// Convert into an [`OuterField::Sizes`].
    #[inline]
    pub const fn to_outer_field(self) -> OuterField {
        OuterField::Sizes {
            version: self.version,
            low: self.low,
            high: self.high,
            largest: self.largest,
        }
    }

    /// Extract and validate a [`SizesField`] from an [`OuterField::Sizes`].
    pub fn from_outer_field(field: &OuterField) -> Result<Option<Self>, Error> {
        match *field {
            OuterField::Sizes {
                version,
                low,
                high,
                largest,
            } => Ok(Some(Self::new(version, low, high, largest)?)),
            _ => Ok(None),
        }
    }
}

impl From<SizesField> for OuterField {
    #[inline]
    fn from(value: SizesField) -> Self {
        value.to_outer_field()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_report_reconstruct_modular_wraparound() {
        // Path 3, phase 1, crossing 24-bit counter/packets/received_at and 32-bit bytes boundaries.
        let prev_counter = crate::crypto::pack_counter(true, 3, 0x00FF_FF00).unwrap();
        let prev = ReportField {
            path: 3,
            counter: prev_counter,
            packets: 0x00FF_FE80, // 128 packets lost before prev
            bytes: 0x0000_0001_FFFF_FC00,
            received_at_us: 0x0000_0002_00FF_F000,
            held_us: 500,
            came: None,
        };

        // Advance past 2^24 in counter, packets, and received_at_us, and past 2^32 in bytes.
        let next_counter = crate::crypto::pack_counter(true, 3, 0x0100_0120).unwrap();
        let expected = ReportField {
            path: 3,
            counter: next_counter,
            packets: 0x0100_0098, // 8 more lost out of 0x220 sent
            bytes: 0x0000_0002_0000_1400,
            received_at_us: 0x0000_0002_0100_2000,
            held_us: 1_200,
            came: Some([0xDEAD_BEEF, 0x0123_4567]),
        };

        let short = ShortReportField::from_report(&expected);
        assert!(!short.is_held_overflow());

        // Last sent counter is slightly ahead of the reported counter.
        let last_sent = crate::crypto::pack_counter(true, 3, 0x0100_0150).unwrap();
        let now_us = expected.received_at_us + u64::from(expected.held_us) + 15_000;
        let reconstructed = short.reconstruct(last_sent, Some(&prev), now_us);
        assert_eq!(reconstructed, expected);

        // Counter wraparound where last_sent already crossed 2^24 while report is just below it.
        let below_wrap = crate::crypto::pack_counter(true, 3, 0x00FF_FFF0).unwrap();
        let short_old = ShortReportField {
            path: 3,
            counter_lo: (below_wrap & 0x00FF_FFFF) as u32,
            packets_lo: 0x00FF_FF70,
            bytes_lo: 0xFFFF_FE00,
            received_at_lo: 0x00FF_F800,
            held_lo: SHORT_REPORT_HELD_OVERFLOW,
            came: None,
        };
        assert!(short_old.is_held_overflow());
        let rec_old = short_old.reconstruct(last_sent, Some(&prev), now_us);
        assert_eq!(rec_old.counter, below_wrap);
        assert_eq!(rec_old.held_us, SHORT_REPORT_HELD_OVERFLOW);

        // First report (`prev = None`) reconstructs cleanly from 0-based counters.
        let first_counter = crate::crypto::pack_counter(false, 0, 42).unwrap();
        let first_full = ReportField {
            path: 0,
            counter: first_counter,
            packets: 43,
            bytes: 54_321,
            received_at_us: 1_000_000,
            held_us: 250,
            came: None,
        };
        let first_short = ShortReportField::from_report(&first_full);
        let first_rec = first_short.reconstruct(first_counter + 2, None, 1_000_500);
        assert_eq!(first_rec, first_full);
    }

    #[test]
    fn probe_and_sizes_field_validation_and_round_trip() {
        let req = OuterPacket::new(OuterFrame::probe_req(7, vec![(600, 3), (1200, 2)]));
        let decoded_req = OuterPacket::decode(&req.encode(0).unwrap()).unwrap();
        assert_eq!(decoded_req, req);

        let unsolicited = OuterFrame::unsolicited_probe(900);
        assert!(unsolicited.is_unsolicited_probe());
        assert!(!unsolicited.is_mtu_probe());

        let mtu_pkt = OuterPacket::mtu_probe_packet(1350, true);
        assert!(mtu_pkt.frame.is_mtu_probe());
        assert!(mtu_pkt.report_requested);
        let decoded_mtu = OuterPacket::decode(&mtu_pkt.encode(1350).unwrap()).unwrap();
        assert_eq!(decoded_mtu, mtu_pkt);

        // SizesField validation
        assert!(SizesField::new(1, 700, 600, 1400).is_err());
        assert!(SizesField::new(1, 0, 600, 1400).is_err());

        let sizes = SizesField::new(4, 500, 650, 1380).unwrap();
        assert!(!sizes.avoids(499));
        assert!(sizes.avoids(500));
        assert!(sizes.avoids(650));
        assert!(!sizes.avoids(651));
        assert!(!sizes.avoids(1380));
        assert!(sizes.avoids(1381));

        let pkt = OuterPacket {
            frame: OuterFrame::None,
            report_requested: false,
            fields: vec![sizes.into()],
        };
        let decoded = OuterPacket::decode(&pkt.encode(0).unwrap()).unwrap();
        let extracted = SizesField::from_outer_field(&decoded.fields[0])
            .unwrap()
            .unwrap();
        assert_eq!(extracted, sizes);
    }
}

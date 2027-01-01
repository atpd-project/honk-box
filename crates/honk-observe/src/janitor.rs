//! What the datapath map janitor did, for the APIs that report it.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::time::SystemTime;

#[derive(Debug, Clone, Default)]
pub struct JanitorTelemetrySnapshot {
    pub sweeps_total: u64,
    pub last_sweep_at: Option<SystemTime>,
    pub last_duration_ms: u64,
    pub conn_state_scanned: u64,
    pub conn_state_deleted: u64,
    pub redirect_scanned: u64,
    pub redirect_deleted: u64,
    pub handoff_scanned: u64,
    pub handoff_deleted: u64,
    pub pressure_active: bool,
    pub admission_pressure: bool,
    pub pressure_transitions: u64,
    pub cadence_mode: &'static str,
}

#[derive(Debug, Default)]
pub struct JanitorTelemetry {
    sweeps_total: AtomicU64,
    last_sweep_at: parking_lot::Mutex<Option<SystemTime>>,
    last_duration_ms: AtomicU64,
    conn_state_scanned: AtomicU64,
    conn_state_deleted: AtomicU64,
    redirect_scanned: AtomicU64,
    redirect_deleted: AtomicU64,
    handoff_scanned: AtomicU64,
    handoff_deleted: AtomicU64,
    pressure_active: AtomicBool,
    admission_pressure: AtomicBool,
    pressure_transitions: AtomicU64,
    cadence_mode: AtomicU8,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct JanitorSweepSample {
    pub duration_ms: u64,
    pub conn_scanned: u64,
    pub conn_deleted: u64,
    pub redirect_scanned: u64,
    pub redirect_deleted: u64,
    pub handoff_scanned: u64,
    pub handoff_deleted: u64,
}

impl JanitorTelemetry {
    pub fn record_tick(&self, pressure_active: bool, admission_pressure: bool, cadence: u8) {
        let prev = self
            .pressure_active
            .swap(pressure_active, Ordering::Relaxed);
        if prev != pressure_active {
            self.pressure_transitions.fetch_add(1, Ordering::Relaxed);
        }
        self.admission_pressure
            .store(admission_pressure, Ordering::Relaxed);
        self.cadence_mode.store(cadence, Ordering::Relaxed);
    }

    pub fn record_sweep(&self, sample: JanitorSweepSample) {
        self.sweeps_total.fetch_add(1, Ordering::Relaxed);
        self.last_duration_ms
            .store(sample.duration_ms, Ordering::Relaxed);
        self.conn_state_scanned
            .fetch_add(sample.conn_scanned, Ordering::Relaxed);
        self.conn_state_deleted
            .fetch_add(sample.conn_deleted, Ordering::Relaxed);
        self.redirect_scanned
            .fetch_add(sample.redirect_scanned, Ordering::Relaxed);
        self.redirect_deleted
            .fetch_add(sample.redirect_deleted, Ordering::Relaxed);
        self.handoff_scanned
            .fetch_add(sample.handoff_scanned, Ordering::Relaxed);
        self.handoff_deleted
            .fetch_add(sample.handoff_deleted, Ordering::Relaxed);
        *self.last_sweep_at.lock() = Some(SystemTime::now());
    }

    pub fn snapshot(&self) -> JanitorTelemetrySnapshot {
        let cadence_mode = match self.cadence_mode.load(Ordering::Relaxed) {
            2 => "pressure_2s",
            1 => "elevated_15s",
            _ => "steady_60s",
        };
        JanitorTelemetrySnapshot {
            sweeps_total: self.sweeps_total.load(Ordering::Relaxed),
            last_sweep_at: *self.last_sweep_at.lock(),
            last_duration_ms: self.last_duration_ms.load(Ordering::Relaxed),
            conn_state_scanned: self.conn_state_scanned.load(Ordering::Relaxed),
            conn_state_deleted: self.conn_state_deleted.load(Ordering::Relaxed),
            redirect_scanned: self.redirect_scanned.load(Ordering::Relaxed),
            redirect_deleted: self.redirect_deleted.load(Ordering::Relaxed),
            handoff_scanned: self.handoff_scanned.load(Ordering::Relaxed),
            handoff_deleted: self.handoff_deleted.load(Ordering::Relaxed),
            pressure_active: self.pressure_active.load(Ordering::Relaxed),
            admission_pressure: self.admission_pressure.load(Ordering::Relaxed),
            pressure_transitions: self.pressure_transitions.load(Ordering::Relaxed),
            cadence_mode,
        }
    }
}

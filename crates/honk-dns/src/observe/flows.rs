//! Userspace flow store re-exports plus DNS-pipeline task-local instrumentation.

pub use honk_observe::flows::{
    ConnectionEvidence, Filters, FlowGuard, FlowMissing, FlowStore, MAX_RECORDS, MAX_RULE_VALUES,
    MAX_STEPS, MAX_TEXT, PageRefusal, SNAPSHOT_TTL, TERMINAL_TTL, record,
};

pub mod dns;
pub mod producer;

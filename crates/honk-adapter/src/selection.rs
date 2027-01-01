//! What a group selection and a health probe report, for readers that do not
//! depend on the group policies. No target keys, scorer cells or live state.

use std::time::{Duration, SystemTime};

use honk_config::types::IpVersion;
use uuid::Uuid;

/// Timing captured at the successful exchange, before retries or cleanup.
#[derive(Debug, Clone, Copy)]
pub struct ProbeMeasurement {
    pub latency: Duration,
    pub observed_at: SystemTime,
}

#[derive(Clone, Debug)]
pub struct SelectionObservation {
    pub decisions: Vec<GroupDecision>,
    pub truncated: bool,
}

#[derive(Clone, Debug)]
pub struct GroupDecision {
    pub group_name: String,
    pub policy: &'static str,
    pub reason: &'static str,
    pub health_family: IpVersion,
    pub applied: bool,
    pub selected_member: Option<ObservedMember>,
    pub previous_member: Option<ObservedMember>,
    pub previous_leaf_node_id: Option<Uuid>,
    pub metric: Option<&'static str>,
    pub tolerance_ms: Option<f64>,
    pub candidates: Vec<ObservedCandidate>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ObservedMember {
    Node { id: Uuid, name: Option<String> },
    Group { name: String },
}

#[derive(Clone, Debug)]
pub struct ObservedCandidate {
    pub member: ObservedMember,
    pub leaf_node_id: Option<Uuid>,
    pub leaf_node_name: Option<String>,
    pub eligible: Option<bool>,
    pub sorting_latency_ms: Option<f64>,
    pub score: Option<f64>,
    pub selected: bool,
    pub reason: &'static str,
}

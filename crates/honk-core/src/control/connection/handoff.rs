use super::context::ControlPlaneHandle;
use super::observation::ConnectionObservation;
use super::routing::RoutingDecision;
use super::tcp_flow::TcpFlowGuard;
use super::udp_group::UdpGroupProof;
use crate::control::reload::OutboundConstraint;
use honk_ebpf_common::{OutboundIndex, RoutingHandoffEntry, TuplesKey};
use std::sync::Arc;
use tokio::net::TcpStream;

/// Build the eBPF conntrack key for a flow: IPs as 16-byte v4-mapped
/// addresses, ports in host byte order, `l4proto` as the IANA number.
fn lookup_proc_net_uid(network: &str, local_port: u16) -> Option<u32> {
    let paths: &[&str] = match network {
        "tcp" => &["/proc/net/tcp", "/proc/net/tcp6"],
        "udp" => &["/proc/net/udp", "/proc/net/udp6"],
        _ => return None,
    };
    let mut fallback_zero = false;
    for path in paths {
        let Ok(content) = std::fs::read_to_string(path) else {
            continue;
        };
        for line in content.lines().skip(1) {
            let mut parts = line.split_whitespace();
            let Some(local_addr) = parts.nth(1) else {
                continue;
            };
            let Some((_, port_hex)) = local_addr.rsplit_once(':') else {
                continue;
            };
            let Ok(port) = u16::from_str_radix(port_hex, 16) else {
                continue;
            };
            if port != local_port {
                continue;
            }
            let Some(uid_str) = parts.nth(5) else {
                continue;
            };
            let Ok(uid) = uid_str.parse::<u32>() else {
                continue;
            };
            if uid > 0 {
                return Some(uid);
            }
            fallback_zero = true;
        }
    }
    fallback_zero.then_some(0)
}

pub(crate) fn build_tuples_key(
    dst_ip: std::net::IpAddr,
    dst_port: u16,
    src_ip: std::net::IpAddr,
    src_port: u16,
    l4proto: u8,
) -> TuplesKey {
    let mut key = TuplesKey::default();
    match dst_ip {
        std::net::IpAddr::V4(ip) => {
            key.dst_ip[10] = 0xff;
            key.dst_ip[11] = 0xff;
            key.dst_ip[12..16].copy_from_slice(&ip.octets());
        }
        std::net::IpAddr::V6(ip) => key.dst_ip.copy_from_slice(&ip.octets()),
    }
    match src_ip {
        std::net::IpAddr::V4(ip) => {
            key.src_ip[10] = 0xff;
            key.src_ip[11] = 0xff;
            key.src_ip[12..16].copy_from_slice(&ip.octets());
        }
        std::net::IpAddr::V6(ip) => key.src_ip.copy_from_slice(&ip.octets()),
    }
    key.dst_port = dst_port;
    key.src_port = src_port;
    key.l4proto = l4proto;
    key
}

/// Result from the eBPF routing handoff map lookup.
#[derive(Debug, Clone)]
pub(in crate::control) struct HandoffResult {
    pub(super) outbound: u8,
    pub(super) mark: u32,
    pub(super) must: u8,
    pub(super) decision_token: u32,
    pub(super) routing_generation: u64,
    pub(super) dscp: u8,
    pub(super) mac: [u8; 6],
    pub(super) pname: [u8; 16],
    pub(super) pid: u32,
    pub(super) trace_id: u32,
    #[cfg(feature = "ebpf")]
    pub(super) capture: Option<honk_ebpf_runtime::kernel::CapturedKernelRoute>,
    #[cfg(not(feature = "ebpf"))]
    pub(super) capture: Option<()>,
    pub(super) capture_gap: Option<&'static str>,
}

impl From<RoutingHandoffEntry> for HandoffResult {
    fn from(entry: RoutingHandoffEntry) -> Self {
        Self {
            outbound: entry.result.outbound,
            mark: entry.result.mark,
            must: entry.result.must,
            decision_token: entry.result.decision_token,
            routing_generation: entry.routing_generation,
            dscp: entry.result.dscp,
            mac: entry.result.mac,
            pname: entry.result.pname,
            pid: entry.result.pid,
            trace_id: entry.trace_id,
            capture: None,
            capture_gap: Some("kernel_trace_not_captured"),
        }
    }
}

impl HandoffResult {
    fn captured(
        backend: &dyn honk_ebpf_runtime::ebpf::EbpfBackend,
        key: &TuplesKey,
        entry: RoutingHandoffEntry,
        observation: &ConnectionObservation,
    ) -> Self {
        let handoff = Self::from(entry);
        #[cfg(feature = "ebpf")]
        if !observation.is_recording() {
            return handoff;
        }
        #[cfg(feature = "ebpf")]
        let handoff = {
            let mut handoff = handoff;
            match backend.capture_kernel_route(key, (&entry).into()) {
                Ok(mut capture) => {
                    if key.dst_port != 53
                        && !(key.l4proto == 17
                            && honk_ebpf_common::conn::is_stateless_udp_ports(
                                key.src_port,
                                key.dst_port,
                            ))
                    {
                        let state = backend.conn_state_lookup(key);
                        if !state.ok().flatten().is_some_and(|state| {
                            state.incarnation == entry.incarnation
                                && state.trace_id == entry.trace_id
                                && state.decision_token == entry.result.decision_token
                        }) {
                            capture.gap = Some("kernel_trace_conn_incarnation_mismatch");
                            capture.ambiguous = true;
                        }
                    }
                    handoff.capture_gap = capture.gap;
                    handoff.capture = Some(capture);
                }
                Err(gap) => {
                    handoff.capture_gap = Some(gap);
                }
            }
            handoff
        };
        #[cfg(not(feature = "ebpf"))]
        let _ = (observation, backend, key);
        handoff
    }
    /// Convert the eBPF process name byte array to an optional string: bytes
    /// up to the first NUL (or the whole array), lossily decoded and trimmed.
    pub(super) fn process_name(&self) -> Option<String> {
        let end = self
            .pname
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(self.pname.len());
        let name = String::from_utf8_lossy(&self.pname[..end]);
        let trimmed = name.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    }

    /// Resolve the process executable path from /proc. The process may have
    /// exited between the cgroup hook and now — any failure just omits the
    /// field. Off the runtime workers: even a /proc readlink is blocking I/O.
    #[cfg(test)]
    pub(super) async fn process_path(&self) -> Option<String> {
        if self.pid == 0 {
            return None;
        }
        let pid = self.pid;
        tokio::task::spawn_blocking(move || {
            std::fs::read_link(format!("/proc/{pid}/exe"))
                .ok()
                .map(|p| p.to_string_lossy().into_owned())
        })
        .await
        .ok()
        .flatten()
    }

    /// Convert the eBPF MAC address to canonical lower-case colon form.
    pub(super) fn mac_address(&self) -> Option<String> {
        use std::fmt::Write as _;

        if self.mac == [0u8; 6] {
            return None;
        }
        let mut mac = String::with_capacity(17);
        write!(
            mac,
            "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
            self.mac[0], self.mac[1], self.mac[2], self.mac[3], self.mac[4], self.mac[5]
        )
        .expect("writing to a String cannot fail");
        Some(mac)
    }
}

pub(super) struct ModeDecision {
    pub(super) name: String,
    pub(super) constraint: crate::control::reload::OutboundConstraint,
    pub(super) group_id: Option<String>,
}

impl ControlPlaneHandle {
    /// `/proc/<pid>/exe` and socket UID are display-only enrichment. Never hold
    /// first-packet delivery behind the blocking pool used to resolve them.
    pub(super) fn spawn_process_path_enrichment(
        &self,
        conn_id: String,
        handoff: Option<&HandoffResult>,
    ) {
        let pid = handoff.map(|h| h.pid).unwrap_or(0);
        let want_uid_fallback = self.connection_tracker.native_enabled();
        let source_network = want_uid_fallback
            .then(|| self.connection_tracker.source_and_network(&conn_id))
            .flatten();
        if pid == 0 && source_network.is_none() {
            return;
        }
        let tracker = Arc::clone(&self.connection_tracker);
        tokio::spawn(async move {
            let (process_path, uid) = tokio::task::spawn_blocking(move || {
                let mut resolved_path: Option<String> = None;
                let mut resolved_uid: Option<u32> = None;
                if pid != 0 {
                    resolved_path = std::fs::read_link(format!("/proc/{pid}/exe"))
                        .ok()
                        .map(|p| p.to_string_lossy().into_owned());
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::MetadataExt;
                        resolved_uid = std::fs::metadata(format!("/proc/{pid}"))
                            .ok()
                            .map(|meta| meta.uid());
                    }
                }
                if resolved_uid.is_none()
                    && let Some((source, network)) = source_network
                    && let Ok(addr) = source.parse::<std::net::SocketAddr>()
                {
                    resolved_uid = lookup_proc_net_uid(&network, addr.port());
                }
                (resolved_path, resolved_uid)
            })
            .await
            .unwrap_or((None, None));
            if let Some(path) = process_path {
                tracker.update_process_path(&conn_id, path);
            }
            if let Some(uid) = uid {
                tracker.update_uid(&conn_id, uid);
            }
        });
    }

    /// Read immutable UDP admission metadata without consuming tuple ownership.
    /// The caller carries its original incarnation through deferred admission.
    pub(super) async fn lookup_udp_handoff(
        &self,
        tuples: &TuplesKey,
        owner: honk_ebpf_runtime::ebpf::UdpFlowOwner,
        observation: &ConnectionObservation,
    ) -> anyhow::Result<(Option<HandoffResult>, Option<UdpGroupProof>)> {
        let backend = self.ebpf.read().await;
        let (entry, cached_group) = backend.verify_udp_admission(tuples, owner)?;
        let entry = entry.filter(|entry| {
            tuples.dst_port != 53
                || owner.token != 0
                || (entry.result.outbound == OutboundIndex::ControlPlaneRouting as u8
                    && entry.result.must == 0)
        });
        let Some(entry) = entry else {
            // No auxiliary record means no generation proof. Do not manufacture a handoff.
            let group = cached_group
                .map(|slot| self.capture_udp_group(backend.as_ref(), slot, 0))
                .transpose()?;
            return Ok((None, group));
        };
        let group = if (OutboundIndex::UserBase as u8..OutboundIndex::MustRules as u8)
            .contains(&entry.result.outbound)
        {
            Some(self.capture_udp_group(
                backend.as_ref(),
                entry.result.outbound,
                entry.routing_generation,
            )?)
        } else {
            None
        };
        let handoff = HandoffResult::captured(backend.as_ref(), tuples, entry, observation);
        Ok((Some(handoff), group))
    }

    /// sock_ops publishes a child's proof after the kernel queued it; measured on x86 the gap is
    /// under 20 us, so a few millisecond-granular retries cover it without delaying a real refusal.
    pub(super) const CHILD_PROOF_RETRIES: u32 = 3;
    const CHILD_PROOF_RETRY_DELAY: std::time::Duration = std::time::Duration::from_millis(1);

    pub(in crate::control) async fn adopt_tcp_flow(
        &self,
        stream: TcpStream,
        tuples: TuplesKey,
        observation: &ConnectionObservation,
    ) -> anyhow::Result<(TcpFlowGuard, Option<HandoffResult>)> {
        use std::os::fd::AsFd;
        let mut retries = Self::CHILD_PROOF_RETRIES;
        let (backend, adoption) = loop {
            let backend = self.ebpf.read().await;
            match backend.adopt_tcp(
                stream.as_fd(),
                &tuples,
                Arc::clone(&self.retirement.pin_errors),
            ) {
                Err(error)
                    if retries > 0
                        && error.is::<honk_ebpf_runtime::ebpf::TcpChildProofPending>() =>
                {
                    retries -= 1;
                    drop(backend);
                    tokio::time::sleep(Self::CHILD_PROOF_RETRY_DELAY).await;
                }
                result => break (backend, result?),
            }
        };
        // The local pin joins the native pin before releasing backendR.
        let flow = TcpFlowGuard::new(
            stream,
            tuples,
            adoption.incarnation,
            Arc::clone(&self.tcp_flow_pins),
            Arc::clone(&self.connection_tracker),
            Arc::clone(&self.retirement),
            adoption.pin,
        );
        let handoff = adoption
            .handoff
            .map(|entry| HandoffResult::captured(backend.as_ref(), &tuples, entry, observation));
        Ok((flow, handoff))
    }

    pub(super) async fn outbound_index_to_name(&self, index: u8) -> String {
        match OutboundIndex::from_user(index as u32) {
            OutboundIndex::Direct => "direct".into(),
            OutboundIndex::Block => "block".into(),
            OutboundIndex::MustRules => "must_rules".into(),
            OutboundIndex::ControlPlaneRouting => "control_plane_routing".into(),
            _ => {
                let routing = self.active_routing_plan.read();
                routing
                    .plan
                    .group_name(index)
                    .map(str::to_owned)
                    .unwrap_or_else(|| {
                        tracing::warn!(
                            index,
                            slot_count = routing.plan.group_slots.len(),
                            "kernel outbound group index out of range; failing closed to block"
                        );
                        "block".into()
                    })
            }
        }
    }

    /// Clash mode override (approximate clash semantics), applied after the
    /// eBPF handoff / userspace Router produced an outbound and before
    /// the outbound dial plan is resolved:
    ///
    /// - mode `Direct` forces `direct`;
    /// - mode `Global` forces the current GLOBAL selection (a group or node
    ///   name, resolved via the normal path; when it resolves to nothing the
    ///   original routing result is kept);
    /// - `block` results and `must` results (dae `(must)` rules / eBPF
    ///   handoff must flag) are never overridden — both are final routing
    ///   decisions that mode switches must not bypass.
    ///
    /// The route's rule mark survives only on a routed `direct` flow that
    /// remains `direct`.
    pub(super) async fn apply_mode_override(
        &self,
        route: &mut RoutingDecision,
        constraint: OutboundConstraint,
        mode: Option<crate::mode::ModeState>,
    ) -> ModeDecision {
        let decision = self
            .mode_override(route.outbound.clone(), route.must, constraint, mode)
            .await;
        if matches!(constraint, OutboundConstraint::Group) {
            route.mark = None;
        }
        let replacement = (decision.name != route.outbound).then(|| decision.name.clone());
        route.apply_final_outbound(replacement);
        decision
    }

    /// The mode snapshot one flow routes with: its `clash_mode()` input and
    /// its Global/Direct override come from the same read.
    pub(super) fn mode_snapshot(&self) -> Option<crate::mode::ModeState> {
        self.mode_state.as_ref().map(|state| state.read().clone())
    }

    /// Preserve exact native target identity until the selected generation is pinned.
    async fn mode_override(
        &self,
        outbound_name: String,
        must: bool,
        constraint: OutboundConstraint,
        mode: Option<crate::mode::ModeState>,
    ) -> ModeDecision {
        let mut result = ModeDecision {
            name: outbound_name,
            constraint,
            group_id: None,
        };
        let Some(state) = mode else {
            return result;
        };
        if must || result.name == "block" {
            return result;
        }
        if state.is_native() {
            let config = self.config.read().await;
            // Native targets are validated against the config read under this lock.
            let state = self
                .mode_state
                .as_ref()
                .map_or(state, |mode_state| mode_state.read().clone());
            let Some(native) = &self.native else {
                result.name = "block".into();
                result.constraint = OutboundConstraint::Any;
                return result;
            };
            let catalog = native.catalog.snapshot();
            match state.native_override(&result.name, must, &config, &catalog.groups) {
                crate::mode::ModeOverride::Unchanged => {}
                crate::mode::ModeOverride::Direct => {
                    result.name = "direct".into();
                    result.constraint = OutboundConstraint::Any;
                }
                crate::mode::ModeOverride::Block => {
                    result.name = "block".into();
                    result.constraint = OutboundConstraint::Any;
                }
                crate::mode::ModeOverride::Node(id) => {
                    result.name = config
                        .nodes()
                        .find(|node| node.id == id)
                        .expect("validated mode target")
                        .name
                        .clone();
                    result.constraint = crate::control::reload::OutboundConstraint::Node(id);
                }
                crate::mode::ModeOverride::Group(name) => {
                    result.group_id = catalog.groups.get(&name).cloned();
                    // The validated catalog target supersedes any incoming handoff.
                    result.constraint = OutboundConstraint::Any;
                    result.name = name;
                }
            }
            return result;
        }
        let selection = state.global_selection();
        let selection_resolvable = if state.is_global() && !selection.is_empty() {
            let config = self.config.read().await;
            matches!(selection, "direct" | "block")
                || config.groups().any(|group| group.name == selection)
                || config.nodes().any(|node| node.name == selection)
        } else {
            false
        };
        result.name = state.override_outbound(&result.name, false, selection_resolvable);
        if state.is_direct() || selection_resolvable || result.name == "block" {
            result.constraint = OutboundConstraint::Any;
        }
        result
    }
}

#[cfg(test)]
#[test]
fn handoff_capture_follows_admission_without_changing_authority() {
    let backend = honk_ebpf_runtime::ebpf::mock::MockEbpfBackend::new();
    let entry = RoutingHandoffEntry {
        result: honk_ebpf_common::RoutingResult {
            outbound: 2,
            mark: 0x42,
            must: 1,
            ..Default::default()
        },
        routing_generation: 9,
        ..Default::default()
    };
    for admitted in [false, true] {
        let core = crate::observe::Observation::for_test(&honk_config::Config::default());
        core.flows.set_recording(admitted);
        let observation = ConnectionObservation::begin(
            Some(&core),
            crate::observe::vocab::Network::Tcp,
            "127.0.0.1:31000".parse().unwrap(),
            "127.0.0.1:443".parse().unwrap(),
        );
        core.flows.set_recording(!admitted);
        let result = HandoffResult::captured(&backend, &TuplesKey::default(), entry, &observation);
        assert_eq!(result.capture_gap, Some("kernel_trace_not_captured"));
        assert_eq!(
            (
                result.outbound,
                result.mark,
                result.must,
                result.routing_generation
            ),
            (2, 0x42, 1, 9)
        );
    }
}

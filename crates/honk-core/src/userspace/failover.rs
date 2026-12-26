//! Another group member takes a TCP connection the selected one could not open.

use super::*;

/// A connection through a member other than the selected one.
pub(super) struct Replacement {
    pub(super) stream: ProxyStream,
    pub(super) target: OwnedTarget,
    /// The groups on the path to `target`, outermost first.
    pub(super) groups: Vec<String>,
}

impl UserspaceRouter {
    /// Dials the alternatives to `failed`, which was selected through `groups`.
    /// No application byte was sent yet, so another member can take the connection.
    /// Which member later connections try first stays a matter of health.
    pub(super) async fn dial_other_member(
        &self,
        state: &UserspaceState,
        failed: &OwnedTarget,
        groups: &[String],
        dial_target: &TargetAddr,
        src_addr: SocketAddr,
        family: IpVersion,
    ) -> Option<Replacement> {
        for (target, chain) in state.groups.other_members(failed, groups, family) {
            let dialed = self
                .dial_node(state, &target, dial_target, src_addr, family)
                .await;
            if let Ok(stream) = dialed {
                return Some(Replacement {
                    stream,
                    target,
                    groups: groups_on_path(&state.groups, &chain),
                });
            }
        }
        None
    }
}

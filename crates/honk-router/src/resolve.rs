use std::net::IpAddr;

use honk_config::routing::ResolveOptions;

use super::{CompiledCondition, ConnectionInfo, Facts, Router};

/// The addresses one `resolve` rule found for the destination name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedName {
    /// Index of the first compiled route that sees them.
    position: usize,
    addrs: Vec<IpAddr>,
    route_only: bool,
}

/// The addresses to dial in place of the name, or `None` to dial the name.
pub fn dial_addrs(resolved: &[ResolvedName]) -> Option<&[IpAddr]> {
    let last = resolved.iter().rfind(|found| !found.route_only)?;
    Some(&last.addrs)
}

/// What the route or rule at `position` knows of the name's addresses.
pub(super) fn seen_from(resolved: &[ResolvedName], position: usize) -> &[IpAddr] {
    resolved
        .iter()
        .rfind(|found| found.position <= position)
        .map_or(&[], |found| &found.addrs)
}

#[derive(Debug, Clone)]
pub struct CompiledResolve {
    /// Index of the first compiled route evaluated after it.
    pub(super) position: usize,
    pub(super) conditions: Vec<CompiledCondition>,
    pub(super) invert: bool,
    pub(super) options: ResolveOptions,
}

impl CompiledResolve {
    pub(super) fn new(
        position: usize,
        conditions: Vec<CompiledCondition>,
        invert: bool,
        options: &ResolveOptions,
    ) -> Self {
        Self {
            position,
            conditions,
            invert,
            options: options.clone(),
        }
    }

    /// The DNS server to ask, or `None` to follow the DNS rules.
    pub fn server(&self) -> Option<&str> {
        self.options.server.as_deref()
    }

    pub fn found(&self, addrs: Vec<IpAddr>) -> ResolvedName {
        ResolvedName {
            position: self.position,
            addrs,
            route_only: self.options.route_only,
        }
    }
}

impl Router {
    pub fn has_resolve_rules(&self) -> bool {
        !self.resolves.is_empty()
    }

    /// The first `resolve` rule, from the `from`th on, that `conn` reaches
    /// before it is routed. The caller looks the name up, adds the answer to
    /// `conn.resolved` and asks again from the next one: the answer can change
    /// what later rules match.
    pub fn next_resolve(
        &self,
        conn: &ConnectionInfo,
        from: usize,
    ) -> Option<(usize, &CompiledResolve)> {
        let pending = self
            .resolves
            .get(from..)
            .filter(|rules| !rules.is_empty())?;
        let facts = Facts::new(conn);
        let routed_at = self
            .routes
            .iter()
            .position(|route| self.matches_route(route, &facts, None, |_, _| {}))
            .unwrap_or(usize::MAX);
        pending
            .iter()
            .enumerate()
            .take_while(|(_, rule)| rule.position <= routed_at)
            .find(|(_, rule)| {
                rule.conditions.is_empty()
                    || self.matches_conditions(
                        &rule.conditions,
                        rule.invert,
                        rule.position,
                        &facts,
                        None,
                        |_, _| {},
                    )
            })
            .map(|(offset, rule)| (from + offset, rule))
    }
}

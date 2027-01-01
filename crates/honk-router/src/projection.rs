use std::sync::Arc;

/// The router one DNS generation projects its answers through.
#[derive(Debug, Clone)]
pub struct RoutingProjectionSnapshot {
    generation: u64,
    pub matcher: Arc<crate::Router>,
}

impl RoutingProjectionSnapshot {
    pub fn new(generation: u64, matcher: Arc<crate::Router>) -> Self {
        Self {
            generation,
            matcher,
        }
    }

    pub const fn generation(&self) -> u64 {
        self.generation
    }

    pub fn bitmap_for(&self, domain: &str) -> Option<crate::DomainRouting> {
        self.matcher.domain_bitmap(domain)
    }
}

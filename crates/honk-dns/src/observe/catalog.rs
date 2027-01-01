//! Process-local group identities.

pub use honk_observe::catalog::{
    Catalog, CatalogIdentity, check_url, interrupt_connections, normalized_check_url, revision_for,
    tolerance,
};

#[cfg(test)]
pub(crate) mod tests;

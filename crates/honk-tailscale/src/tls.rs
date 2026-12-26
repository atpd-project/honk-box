//! TLS trust shared by the control and DERP connections.

use std::sync::LazyLock;

use boring::error::ErrorStack;
use boring::ssl::{SslConnector, SslConnectorBuilder, SslMethod, SslRef};
use boring::x509::X509;
use boring::x509::store::{X509Store, X509StoreBuilder};
use parking_lot::RwLock;

/// The CA certificates of the `certificate` section, instead of the Mozilla roots.
static CONFIGURED: RwLock<Option<(Vec<X509>, X509Store)>> = RwLock::new(None);

/// Trust `roots` only; `None` is the built-in Mozilla list.
pub fn install_roots(roots: Option<Vec<X509>>) -> Result<(), ErrorStack> {
    let configured = match roots {
        Some(roots) => Some((roots.clone(), store_of(roots)?)),
        None => None,
    };
    *CONFIGURED.write() = configured;
    Ok(())
}

fn store_of(roots: impl IntoIterator<Item = X509>) -> Result<X509Store, ErrorStack> {
    let mut builder = X509StoreBuilder::new()?;
    for root in roots {
        builder.add_cert(root)?;
    }
    Ok(builder.build())
}

/// Mozilla roots, parsed once. Every live connection keeps its context's
/// store, so a per-dial store would keep one parsed copy per connection.
fn root_store() -> Result<X509Store, ErrorStack> {
    static ROOTS: LazyLock<Option<X509Store>> = LazyLock::new(|| build_store(&[]).ok());
    if let Some((_, store)) = &*CONFIGURED.read() {
        return Ok(store.clone());
    }
    match &*ROOTS {
        Some(store) => Ok(store.clone()),
        None => build_store(&[]),
    }
}

fn build_store(extra_roots: &[Vec<u8>]) -> Result<X509Store, ErrorStack> {
    let mut roots = match &*CONFIGURED.read() {
        Some((roots, _)) => roots.clone(),
        None => webpki_root_certs::TLS_SERVER_ROOT_CERTS
            .iter()
            .filter_map(|der| X509::from_der(der.as_ref()).ok())
            .collect(),
    };
    for der in extra_roots {
        roots.push(X509::from_der(der)?);
    }
    store_of(roots)
}

/// A connector trusting the installed roots plus `extra_roots` (DER).
///
/// Replacing the store, rather than adding to `cert_store_mut`, also drops
/// the copy of the system bundle `SslConnector::builder` loads.
pub(crate) fn connector(extra_roots: &[Vec<u8>]) -> Result<SslConnectorBuilder, ErrorStack> {
    let mut builder = SslConnector::builder(SslMethod::tls())?;
    builder.set_cert_store(if extra_roots.is_empty() {
        root_store()?
    } else {
        build_store(extra_roots)?
    });
    Ok(builder)
}

/// Verify certificates at the time the `ntp` section measured.
pub(crate) fn use_clock(ssl: &mut SslRef) {
    if let Some(time) = honk_adapter::clock::verify_time() {
        ssl.verify_param_mut().set_time(time);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trusted(extra: &[Vec<u8>], cert: &X509) -> bool {
        let connector = connector(extra).unwrap().build();
        let chain = boring::stack::Stack::new().unwrap();
        boring::x509::X509StoreContext::new()
            .unwrap()
            .init(connector.context().cert_store(), cert, &chain, |context| {
                context.verify_cert()
            })
            .unwrap()
    }

    // One test, because the installed roots belong to the process.
    #[test]
    fn connectors_share_the_installed_root_store() {
        let first = connector(&[]).unwrap().build();
        let second = connector(&[]).unwrap().build();
        assert!(std::ptr::eq(
            first.context().cert_store(),
            second.context().cert_store()
        ));

        let [own, other] =
            [0, 1].map(|index| webpki_root_certs::TLS_SERVER_ROOT_CERTS[index].to_vec());
        let [own_cert, other_cert] = [&own, &other].map(|der| X509::from_der(der).unwrap());
        assert!(trusted(&[], &own_cert) && trusted(&[], &other_cert));
        install_roots(Some(vec![own_cert.clone()])).unwrap();
        assert!(trusted(&[], &own_cert) && !trusted(&[], &other_cert));
        assert!(trusted(&[other], &other_cert));
        install_roots(None).unwrap();
        assert!(trusted(&[], &other_cert));
    }
}

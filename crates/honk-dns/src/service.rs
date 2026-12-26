use std::future::Future;
use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::Context as _;
use tokio::sync::{Mutex, watch};

use super::cache::DnsCache;
use super::forwarder::DnsForwarder;
use super::outcome::DnsOutcome;
use super::planner::PlanError;
use super::query::{DnsRequestMeta, IngressProfile};
use super::runtime::{DnsServiceProvider, RuntimeLease};

mod cache_control;
#[cfg(feature = "inspect")]
mod diagnostic;
mod name_resolution;
#[cfg(feature = "inspect")]
pub use diagnostic::{DiagnosticError, DiagnosticFailure};
#[cfg(feature = "native_api")]
pub use name_resolution::PinnedNameResolver;

#[derive(Clone)]
pub struct DnsService {
    backend: Arc<DnsServiceBackend>,
    flush_generation: watch::Sender<u64>,
    pub observer: crate::observe::DnsObserver,
    pub audit: crate::audit::DnsAudit,
    /// Off until the owner of the configuration turns it on.
    pub reverse: crate::ReverseMapping,
}

enum DnsServiceBackend {
    Runtime(Arc<DnsServiceProvider>),
    Standalone(Arc<DnsForwarder>),
}

struct OperationToken {
    generation: u64,
    updates: watch::Receiver<u64>,
    observer: crate::observe::DnsOperation,
}

#[derive(Debug, thiserror::Error)]
#[error("DNS operation cancelled by cache flush at generation {generation}")]
struct OperationCancelled {
    generation: u64,
}

impl OperationToken {
    async fn run<T>(
        &mut self,
        operation: impl Future<Output = T>,
    ) -> Result<T, OperationCancelled> {
        if *self.updates.borrow() != self.generation {
            return Err(OperationCancelled {
                generation: self.generation,
            });
        }
        let operation = self.observer.scope(operation);
        tokio::pin!(operation);
        // Operation first avoids a watch waiter per ready query; a flush
        // published before completion was observed still cancels it.
        tokio::select! {
            biased;
            result = &mut operation => match self.updates.has_changed() {
                Ok(false) => Ok(result),
                Ok(true) | Err(_) => Err(OperationCancelled {
                    generation: self.generation,
                }),
            },
            _ = self.updates.changed() => Err(OperationCancelled {
                generation: self.generation,
            }),
        }
    }
}

impl DnsService {
    #[cfg(feature = "native_api")]
    pub fn attach_observer(&self, observer: std::sync::Weak<crate::observe::DnsRecorder>) {
        self.observer.attach(observer);
    }

    #[cfg(feature = "native_api")]
    pub fn observation_enabled(&self) -> bool {
        self.observer.recording()
    }

    pub fn with_forwarder(forwarder: Arc<DnsForwarder>) -> Self {
        let (flush_generation, _) = watch::channel(0);
        Self {
            backend: Arc::new(DnsServiceBackend::Standalone(forwarder)),
            flush_generation,
            observer: Default::default(),
            audit: Default::default(),
            reverse: crate::ReverseMapping::new(false),
        }
    }

    pub fn with_provider(provider: Arc<DnsServiceProvider>) -> Self {
        let (flush_generation, _) = watch::channel(0);
        Self {
            backend: Arc::new(DnsServiceBackend::Runtime(provider)),
            flush_generation,
            observer: Default::default(),
            audit: Default::default(),
            reverse: crate::ReverseMapping::new(false),
        }
    }

    pub async fn resolve(
        &self,
        raw_query: &[u8],
        ingress: IngressProfile,
    ) -> anyhow::Result<Vec<u8>> {
        self.resolve_with_context(raw_query, DnsRequestMeta::EMPTY, ingress)
            .await
    }

    pub async fn resolve_with_context(
        &self,
        raw_query: &[u8],
        metadata: DnsRequestMeta,
        ingress: IngressProfile,
    ) -> anyhow::Result<Vec<u8>> {
        let mut operation = self.operation();
        match self.backend.as_ref() {
            DnsServiceBackend::Runtime(provider) => {
                let lease = provider.try_acquire()?;
                operation
                    .run(lease.run(std::pin::pin!(lease
                            .runtime()
                            .forwarder()
                            .resolve_strict_with_context_and_profile(
                                raw_query, metadata, ingress,
                            ))))
                    .await??
            }
            DnsServiceBackend::Standalone(forwarder) => {
                operation
                    .run(
                        forwarder
                            .resolve_strict_with_context_and_profile(raw_query, metadata, ingress),
                    )
                    .await?
            }
        }
    }

    /// Answers a query an inbound intercepted from `source`; `stream` lifts the size limit of a
    /// datagram.
    pub async fn answer_client(
        &self,
        raw_query: &[u8],
        source: SocketAddr,
        stream: bool,
    ) -> anyhow::Result<Vec<u8>> {
        let ingress = super::query::validate_exact_dns_query(raw_query)
            .context("not exactly one DNS query")?
            .ingress();
        let ingress = if stream { IngressProfile::Tcp } else { ingress };
        let metadata = DnsRequestMeta::new(Some(source.ip()), None);
        let result = self
            .resolve_with_context(raw_query, metadata, ingress)
            .await;
        match result {
            // `as_is` means the server the client chose, but that may be honk's own address.
            Err(error)
                if error.chain().any(|cause| {
                    matches!(
                        cause.downcast_ref(),
                        Some(PlanError::MissingOriginalDestination)
                    )
                }) =>
            {
                super::transport::special::answer_from_system(raw_query, ingress).await
            }
            result => result,
        }
    }

    pub async fn resolve_client_outcome_with_runtime(
        &self,
        runtime: &RuntimeLease,
        raw_query: &[u8],
        metadata: DnsRequestMeta,
        ingress: IngressProfile,
        evidence: Option<&mut crate::outcome::RouteSource>,
    ) -> anyhow::Result<DnsOutcome> {
        let mut operation = self.operation();
        operation
            .run(
                runtime.run(std::pin::pin!(runtime.runtime().forwarder().resolve_inner(
                    raw_query,
                    metadata,
                    ingress,
                    &crate::forwarder::ResolveOptions::default(),
                    crate::forwarder::ResolveMode::Strict,
                    evidence,
                ))),
            )
            .await??
            .map_err(Into::into)
    }

    pub async fn try_resolve_client_outcome_local_with_runtime(
        &self,
        runtime: &RuntimeLease,
        raw_query: &[u8],
        metadata: DnsRequestMeta,
        ingress: IngressProfile,
        evidence: Option<&mut crate::outcome::RouteSource>,
    ) -> anyhow::Result<Option<DnsOutcome>> {
        let options = crate::forwarder::ResolveOptions {
            local_only: true,
            ..Default::default()
        };
        let mut operation = self.operation();
        match operation
            .run(
                runtime.run(std::pin::pin!(runtime.runtime().forwarder().resolve_inner(
                    raw_query,
                    metadata,
                    ingress,
                    &options,
                    crate::forwarder::ResolveMode::Strict,
                    evidence,
                ))),
            )
            .await??
        {
            Ok(outcome) => Ok(Some(outcome)),
            Err(error)
                if matches!(
                    error.unshared(),
                    crate::forwarder::DnsForwardError::LocalMiss
                ) =>
            {
                Ok(None)
            }
            Err(error) => Err(error.into()),
        }
    }

    pub async fn flush_cache(&self) -> anyhow::Result<bool> {
        Ok(self
            .invalidate_cache(crate::cache::CacheInvalidation::All)
            .await?
            .persistent)
    }

    pub fn cache(&self) -> Arc<Mutex<DnsCache>> {
        match self.backend.as_ref() {
            DnsServiceBackend::Runtime(provider) => provider.current().cache(),
            DnsServiceBackend::Standalone(forwarder) => forwarder.cache(),
        }
    }

    pub fn provider(&self) -> Option<Arc<DnsServiceProvider>> {
        match self.backend.as_ref() {
            DnsServiceBackend::Runtime(provider) => Some(Arc::clone(provider)),
            DnsServiceBackend::Standalone(_) => None,
        }
    }

    pub fn try_acquire_runtime(&self) -> Result<RuntimeLease, super::runtime::DnsUnavailable> {
        match self.backend.as_ref() {
            DnsServiceBackend::Runtime(provider) => provider.try_acquire(),
            DnsServiceBackend::Standalone(_) => {
                unreachable!("runtime admission requires a runtime DNS service")
            }
        }
    }

    pub fn forwarder(&self) -> Arc<DnsForwarder> {
        match self.backend.as_ref() {
            DnsServiceBackend::Runtime(provider) => Arc::clone(provider.current().forwarder()),
            DnsServiceBackend::Standalone(forwarder) => Arc::clone(forwarder),
        }
    }

    fn operation(&self) -> OperationToken {
        let updates = self.flush_generation.subscribe();
        let generation = *updates.borrow();
        OperationToken {
            generation,
            updates,
            observer: self.observer.operation(),
        }
    }
}

//! Concrete lifecycle managers owned by [`super::BoxRuntime`] for
//! [`honk_adapter::HttpClientSpec`] and [`honk_adapter::Provider`] instances.

use std::collections::HashMap;
use std::sync::Arc;

use honk_adapter::{HttpClientSpec, Provider, StartStage, record_close};

/// Manages named HTTP clients mirroring `sing-box/adapter/http.go` (`HTTPClientManager`).
#[derive(Debug, Default, Clone)]
pub struct HttpClientManager {
    order: Vec<String>,
    by_tag: HashMap<String, HttpClientSpec>,
    default_tag: Option<String>,
}

impl HttpClientManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, spec: HttpClientSpec) -> anyhow::Result<()> {
        if spec.tag.is_empty() {
            anyhow::bail!("http_client tag must not be empty");
        }
        if self.by_tag.contains_key(&spec.tag) {
            anyhow::bail!("duplicate http_client tag '{}'", spec.tag);
        }
        if self.default_tag.is_none() {
            self.default_tag = Some(spec.tag.clone());
        }
        self.order.push(spec.tag.clone());
        self.by_tag.insert(spec.tag.clone(), spec);
        Ok(())
    }

    pub fn get(&self, tag: &str) -> Option<&HttpClientSpec> {
        self.by_tag.get(tag)
    }

    pub fn default_client(&self) -> Option<&HttpClientSpec> {
        self.default_tag.as_deref().and_then(|t| self.by_tag.get(t))
    }

    pub fn tags(&self) -> &[String] {
        &self.order
    }

    pub fn len(&self) -> usize {
        self.order.len()
    }

    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }
}

/// Manages registered [`Provider`] instances with atomic 4-stage lifecycle.
#[derive(Default)]
pub struct ProviderManager {
    order: Vec<String>,
    by_tag: HashMap<String, Arc<dyn Provider>>,
}

impl ProviderManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, provider: Arc<dyn Provider>) -> anyhow::Result<()> {
        let tag = provider.tag().to_owned();
        if tag.is_empty() {
            anyhow::bail!("provider tag must not be empty");
        }
        if self.by_tag.contains_key(&tag) {
            anyhow::bail!("duplicate provider tag '{tag}'");
        }
        self.order.push(tag.clone());
        self.by_tag.insert(tag, provider);
        Ok(())
    }

    pub fn get(&self, tag: &str) -> Option<Arc<dyn Provider>> {
        self.by_tag.get(tag).cloned()
    }

    pub fn tags(&self) -> &[String] {
        &self.order
    }

    pub fn len(&self) -> usize {
        self.order.len()
    }

    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    pub async fn start_stage(&self, stage: StartStage) -> anyhow::Result<()> {
        for tag in &self.order {
            self.by_tag[tag].start(stage).await?;
        }
        Ok(())
    }

    pub async fn start_all(&self) -> anyhow::Result<()> {
        for stage in StartStage::ALL {
            if let Err(err) = self.start_stage(stage).await {
                let _ = self.close_all().await;
                return Err(err);
            }
        }
        Ok(())
    }

    pub async fn close_all(&self) -> anyhow::Result<()> {
        let mut result = Ok(());
        for tag in self.order.iter().rev() {
            if let Some(p) = self.by_tag.get(tag) {
                record_close(tag, p.close().await, &mut result);
            }
        }
        result
    }
}

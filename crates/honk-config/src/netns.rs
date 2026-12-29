//! The `network_namespaces` section: names for the `netns` of outbounds and inbounds.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NetworkNamespaceType {
    /// One that exists, at `path`.
    #[default]
    #[serde(alias = "")]
    Default,
    /// A new one that lives as long as honk.
    Unshare,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NetworkNamespaceConfig {
    #[serde(rename = "type", default)]
    pub kind: NetworkNamespaceType,
    pub tag: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub path: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub pid_file: String,
}

pub(crate) fn validate(namespaces: &[NetworkNamespaceConfig]) -> Result<(), &'static str> {
    for (index, namespace) in namespaces.iter().enumerate() {
        if namespace.tag.trim().is_empty() {
            return Err("network_namespaces: every entry needs a tag");
        }
        if namespaces[..index]
            .iter()
            .any(|earlier| earlier.tag == namespace.tag)
        {
            return Err("network_namespaces: two entries have the same tag");
        }
        let (path, pid_file) = (
            !namespace.path.trim().is_empty(),
            !namespace.pid_file.trim().is_empty(),
        );
        match namespace.kind {
            NetworkNamespaceType::Default if !path => {
                return Err("network_namespaces: an entry of type 'default' needs a path");
            }
            NetworkNamespaceType::Default if pid_file => {
                return Err("network_namespaces: pid_file is only for entries of type 'unshare'");
            }
            NetworkNamespaceType::Unshare if path => {
                return Err("network_namespaces: path is only for entries of type 'default'");
            }
            _ => {}
        }
    }
    Ok(())
}

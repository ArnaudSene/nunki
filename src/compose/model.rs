//! The slice of the Compose format `nunki` emits (SPEC 4.2).
//!
//! Not a Compose implementation: only the keys the generator writes, in a
//! fixed order, so that regenerating an unchanged plan yields the same bytes.
//! What the project itself declares is typed elsewhere, in the closed model
//! of [`super::services`], and arrives here as that model's rendering.

use std::collections::BTreeMap;

use serde::{Serialize, Serializer};

use crate::yaml::{Mapping, Value};

/// A generated Compose file.
#[derive(Debug, Clone, Serialize)]
pub struct Document {
    /// The stable project name: the same one for every profile of a slot, so
    /// that switching profiles leaves the project's services untouched.
    pub name: String,
    /// Insertion-ordered so the generated file reads the way it was built:
    /// the firewall, the agent, the proof container, nunki's prober when
    /// there is one, then the
    /// project's own services as nunki rendered them.
    #[serde(serialize_with = "in_order")]
    pub services: Vec<(String, Entry)>,
    #[serde(skip_serializing_if = "Mapping::is_empty")]
    pub volumes: Mapping,
    /// nunki's internal network for the project's services, when there are
    /// any. Never the project's: a services file declares no network.
    #[serde(skip_serializing_if = "Mapping::is_empty")]
    pub networks: Mapping,
}

/// A service of the generated file: one `nunki` writes itself, or one of
/// the project's, as its rendering reads back, fenced.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum Entry {
    Own(Box<Service>),
    Lifted(Value),
}

fn in_order<S: Serializer>(entries: &[(String, Entry)], out: S) -> Result<S::Ok, S::Error> {
    out.collect_map(entries.iter().map(|(name, entry)| (name, entry)))
}

/// A service `nunki` writes itself.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Service {
    pub image: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub working_dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_mode: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cap_drop: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cap_add: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub security_opt: Vec<String>,
    /// Only ever set on the firewall: Compose refuses `networks` and
    /// `network_mode` on one service, and the agent has the latter.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub networks: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depends_on: Option<Mapping>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub healthcheck: Option<Healthcheck>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub volumes: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tmpfs: Vec<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub environment: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub init: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restart: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub command: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Healthcheck {
    pub test: Vec<String>,
    pub interval: String,
    pub timeout: String,
    pub retries: u32,
    pub start_period: String,
}

/// `depends_on: { <service>: { condition: service_healthy } }` — the shape
/// that makes "a sidecar that fails is an agent that does not start" true
/// (SPEC 4.1 bis, rule 2).
pub fn depends_on_healthy(service: &str) -> Mapping {
    let mut condition = Mapping::new();
    condition.insert(Value::from("condition"), Value::from("service_healthy"));
    let mut deps = Mapping::new();
    deps.insert(Value::from(service), Value::Mapping(condition));
    deps
}

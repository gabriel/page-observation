//! Read structured observations of rendered pages and render a tree for an agent.
//!
//! A browser host supplies the ordered nodes and resolves element references.
//! Deserialize a snapshot to inspect observed properties and their sources, or
//! call [`PageObservation::render_tree`] for a compact view.
//!
//! ```
//! use page_observation::PageObservation;
//!
//! let json = std::fs::read("tests/checkout.json")?;
//! let page: PageObservation = serde_json::from_slice(&json)?;
//! assert_eq!(page.nodes[0].role.value, "form");
//! assert!(page.render_tree()?.contains(r#"button "Place order" [ref="e14"]"#));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod ffi;
mod tree;

/// The wire format identifier. Serialized as the JSON string `"2"`.
#[derive(Debug, Serialize, Deserialize)]
pub enum SnapshotVersion {
    #[serde(rename = "2")]
    V2,
}

/// A single browser-host capture in reading order.
#[derive(Debug, Serialize, Deserialize)]
pub struct PageObservation {
    pub version: SnapshotVersion,
    /// Fresh host-issued identity for this capture and its element references.
    pub snapshot_id: String,
    pub url: String,
    pub title: String,
    /// Root nodes in capture order.
    pub nodes: Vec<Node>,
    /// True when the host could only capture part of the requested scope.
    pub truncated: bool,
}

/// Child order is meaningful. Omitted properties are unknown or inapplicable.
#[derive(Debug, Serialize, Deserialize)]
pub struct Node {
    /// Observed semantic role, such as `button` or `heading`.
    pub role: Fact<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Fact<String>>,
    /// Host handle scoped to the enclosing snapshot, encoded as `ref` in JSON.
    #[serde(rename = "ref", skip_serializing_if = "Option::is_none")]
    pub element_ref: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<Fact<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<Fact<PropertyValue>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub states: BTreeMap<String, Fact<PropertyValue>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Node>,
}

/// Observed control value or state, encoded directly as its JSON type.
#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PropertyValue {
    Bool(bool),
    Number(serde_json::Number),
    String(String),
    Strings(Vec<String>),
}

/// A captured property and the source used to determine its value.
#[derive(Debug, Serialize, Deserialize)]
pub struct Fact<T> {
    pub value: T,
    pub source: Source,
}

/// How the browser host obtained a fact.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    VisibleText,
    Html,
    Aria,
    Accessibility,
}

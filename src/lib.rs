//! Read a host-supplied observation of a rendered page.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod ffi;
mod tree;
pub use tree::agent_tree;

/// The host captures the page and owns any live element references.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "version")]
pub enum PageObservation {
    #[serde(rename = "1")]
    V1(LegacyObservation),
    #[serde(rename = "2")]
    V2(TreeObservation),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TreeObservation {
    pub snapshot_id: String,
    pub url: String,
    pub title: String,
    pub nodes: Vec<Node>,
    /// True when the host could only capture part of the requested scope.
    pub truncated: bool,
}

/// Child order is meaningful. Omitted properties are unknown or inapplicable.
#[derive(Debug, Serialize, Deserialize)]
pub struct Node {
    pub role: Fact<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Fact<String>>,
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

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PropertyValue {
    Bool(bool),
    Number(serde_json::Number),
    String(String),
    Strings(Vec<String>),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LegacyObservation {
    pub url: String,
    pub title: String,
    pub content: Vec<Block>,
    pub controls: Vec<Control>,
    pub truncated: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Block {
    pub kind: BlockKind,
    pub text: String,
    pub context: Option<String>,
    pub level: Option<u8>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockKind {
    Heading,
    Paragraph,
    ListItem,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Control {
    pub context: Option<String>,
    pub role: Fact<String>,
    pub name: Fact<String>,
    pub destination: Option<String>,
    #[serde(default)]
    pub states: BTreeMap<String, Fact<bool>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Fact<T> {
    pub value: T,
    pub source: Source,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    VisibleText,
    Html,
    Aria,
    Accessibility,
}

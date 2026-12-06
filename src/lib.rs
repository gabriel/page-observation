//! Read a host-supplied observation of a rendered page.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod ffi;
mod markdown;
pub use markdown::semantic_markdown;

/// Version one of the portable snapshot format.
#[derive(Debug, Serialize, Deserialize)]
pub struct PageObservation {
    pub version: Version,
    pub url: String,
    pub title: String,
    pub content: Vec<Block>,
    pub controls: Vec<Control>,
    /// True when the host could only capture part of the requested scope.
    pub truncated: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Version {
    #[serde(rename = "1")]
    V1,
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
    /// A missing state is unknown. An explicit false is an observed value.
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

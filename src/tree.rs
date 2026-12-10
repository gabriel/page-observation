use crate::{Node, PageObservation};
use serde::Serialize;
use std::collections::HashSet;

// All callers supply strings or JSON-compatible property values.
fn literal<T: Serialize + ?Sized>(value: &T) -> String {
    serde_json::to_string(value).expect("snapshot property must serialize as JSON")
}

fn label(text: &str) -> String {
    if !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        text.to_owned()
    } else {
        literal(text)
    }
}

fn property<T: Serialize + ?Sized>(out: &mut String, key: &str, value: &T) {
    out.push_str(&format!(" [{key}={}]", literal(value)));
}

fn render_nodes<'a>(
    nodes: &'a [Node],
    depth: usize,
    refs: &mut HashSet<&'a str>,
    out: &mut String,
) -> Result<(), &'static str> {
    for node in nodes {
        out.push('\n');
        out.push_str(&"  ".repeat(depth));
        out.push_str(&label(&node.role.value));
        if let Some(name) = &node.name {
            out.push(' ');
            out.push_str(&literal(&name.value));
        }
        if let Some(id) = &node.element_ref {
            if id.trim().is_empty() || !refs.insert(id) {
                return Err("element references must be nonempty and unique within a snapshot");
            }
            property(out, "ref", id);
        }
        if let Some(text) = &node.text {
            property(out, "text", text);
        }
        if let Some(description) = &node.description {
            property(out, "description", &description.value);
        }
        if let Some(level) = node.level {
            property(out, "level", &level);
        }
        if let Some(destination) = &node.destination {
            property(out, "url", destination);
        }
        if let Some(value) = &node.value {
            property(out, "value", &value.value);
        }
        for (key, state) in &node.states {
            property(out, &format!("state.{}", label(key)), &state.value);
        }
        render_nodes(&node.children, depth + 1, refs, out)?;
    }
    Ok(())
}

impl PageObservation {
    /// Render the page header and every supplied node in capture order.
    /// Indentation encodes parentage. Typed values use JSON literals.
    ///
    /// # Errors
    ///
    /// Returns an error if the snapshot ID is blank or any supplied element
    /// reference is blank or repeated, including across different subtrees.
    pub fn render_tree(&self) -> Result<String, &'static str> {
        if self.snapshot_id.trim().is_empty() {
            return Err("snapshot_id must be nonempty");
        }
        let mut out = format!("page {}", literal(&self.title));
        property(&mut out, "url", &self.url);
        if self.truncated {
            property(&mut out, "truncated", &true);
        }
        property(&mut out, "snapshot", &self.snapshot_id);
        render_nodes(&self.nodes, 1, &mut HashSet::new(), &mut out)?;
        Ok(out)
    }
}

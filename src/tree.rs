use crate::{BlockKind, Node, PageObservation};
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

fn header(title: &str, url: &str, truncated: bool) -> String {
    let mut out = format!("page {}", literal(title));
    property(&mut out, "url", url);
    if truncated {
        property(&mut out, "truncated", &true);
    }
    out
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

/// Render every supplied node. Returns an error for ambiguous or empty v2 references
/// or a missing snapshot identity. Fact sources remain available in the JSON.
pub fn agent_tree(page: &PageObservation) -> Result<String, &'static str> {
    match page {
        PageObservation::V2(page) => {
            if page.snapshot_id.trim().is_empty() {
                return Err("snapshot_id must be nonempty");
            }
            let mut out = header(&page.title, &page.url, page.truncated);
            property(&mut out, "snapshot", &page.snapshot_id);
            render_nodes(&page.nodes, 1, &mut HashSet::new(), &mut out)?;
            Ok(out)
        }
        PageObservation::V1(page) => {
            let mut out = header(&page.title, &page.url, page.truncated);
            for block in &page.content {
                let role = match block.kind {
                    BlockKind::Heading => "heading",
                    BlockKind::Paragraph => "paragraph",
                    BlockKind::ListItem => "listitem",
                };
                out.push_str(&format!("\n  {role}"));
                property(&mut out, "text", &block.text);
                if let Some(level) = block.level {
                    property(&mut out, "level", &level);
                }
                if let Some(context) = &block.context {
                    property(&mut out, "context", context);
                }
            }
            for control in &page.controls {
                out.push_str(&format!(
                    "\n  {} {}",
                    label(&control.role.value),
                    literal(&control.name.value)
                ));
                if let Some(context) = &control.context {
                    property(&mut out, "context", context);
                }
                if let Some(destination) = &control.destination {
                    property(&mut out, "url", destination);
                }
                for (key, state) in &control.states {
                    property(&mut out, &format!("state.{}", label(key)), &state.value);
                }
            }
            Ok(out)
        }
    }
}

use crate::{BlockKind, PageObservation};
use std::collections::{BTreeSet, HashSet};

const MAX_CHARS: usize = 12_000;
const MAX_SECTIONS: usize = 100;

fn escape(text: &str) -> String {
    let mut result = String::new();
    for ch in text.trim().chars() {
        if "\\*_[]`".contains(ch) {
            result.push('\\');
        }
        result.push(if ch.is_control() { ' ' } else { ch });
    }
    result
}

fn url(text: &str) -> String {
    text.trim()
        .replace('<', "%3C")
        .replace('>', "%3E")
        .replace(['\r', '\n'], "")
}

fn sample(count: usize, limit: usize) -> impl Iterator<Item = usize> {
    let slots = count.min(limit);
    (0..slots).map(move |i| i * (count - 1) / slots.saturating_sub(1).max(1))
}

struct Output {
    text: String,
    remaining: usize,
}

impl Output {
    fn append(&mut self, block: &str, excerpt: bool) -> bool {
        let separator = if self.text.is_empty() { "" } else { "\n\n" };
        let available = self.remaining.saturating_sub(separator.len());
        let length = block.chars().take(available + 1).count();
        if length > available || self.remaining < separator.len() {
            if excerpt && available >= 2 {
                self.text.push_str(separator);
                self.text.extend(block.chars().take(available - 1));
                self.text.push('…');
                self.remaining = 0;
            }
            return false;
        }
        self.text.push_str(separator);
        self.text.push_str(block);
        self.remaining -= separator.len() + length;
        true
    }
}

/// Produce a compact reading view, bounded to 12,000 Unicode scalar values.
pub fn semantic_markdown(page: &PageObservation) -> String {
    let mut out = Output {
        text: String::new(),
        remaining: MAX_CHARS,
    };
    let title = if page.title.trim().is_empty() {
        &page.url
    } else {
        &page.title
    };
    out.append(&format!("# {}", escape(title)), true);
    out.append(&format!("Source: <{}>", url(&page.url)), false);
    let headings: Vec<_> = page
        .content
        .iter()
        .enumerate()
        .filter_map(|(i, b)| (b.kind == BlockKind::Heading).then_some(i))
        .collect();
    if !headings.is_empty() && out.append("## Page outline", false) {
        for slot in sample(headings.len(), 16) {
            let block = &page.content[headings[slot]];
            let indent = "  ".repeat(usize::from(block.level.unwrap_or(2).clamp(2, 6) - 2));
            if !out.append(&format!("{indent}- {}", escape(&block.text)), false) {
                break;
            }
        }
    }

    let count = page.content.len();
    let mut indices = BTreeSet::new();
    if count > MAX_SECTIONS {
        indices.extend([0, count - 1]);
        indices.extend(sample(headings.len(), 8).map(|i| headings[i]));
    }
    for i in sample(count, MAX_SECTIONS).chain(0..count) {
        if indices.len() == MAX_SECTIONS {
            break;
        }
        indices.insert(i);
    }
    let mut previous = None;
    for i in indices {
        let block = &page.content[i];
        let key = (
            &block.kind,
            block.level,
            &block.context,
            block.text.split_whitespace().collect::<Vec<_>>(),
        );
        if previous.as_ref() == Some(&key) {
            continue;
        }
        previous = Some(key);
        let text = escape(&block.text);
        let mut line = match block.kind {
            BlockKind::Heading => format!(
                "{} {text}",
                "#".repeat(usize::from(block.level.unwrap_or(2).clamp(2, 6)))
            ),
            BlockKind::ListItem => format!("- {text}"),
            BlockKind::Paragraph => text,
        };
        if let Some(context) = block.context.as_deref().filter(|s| !s.trim().is_empty()) {
            line.push_str(&format!("\n\nContext: {}", escape(context)));
        }
        if !out.append(&line, true) {
            break;
        }
    }
    let mut seen = HashSet::new();
    for control in &page.controls {
        let Some(dest) = control
            .destination
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let name = control.name.value.trim();
        if !seen.insert((name, dest)) {
            continue;
        }
        if seen.len() == 1 && !out.append("## Links", false) {
            break;
        }
        let label = if name.is_empty() { dest } else { name };
        if !out.append(&format!("- [{}](<{}>)", escape(label), url(dest)), false)
            || seen.len() == MAX_SECTIONS
        {
            break;
        }
    }
    out.text
}

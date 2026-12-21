//! Compact text outline of a snapshot tree for an LLM's context: one indented line per node,
//! carrying the role, name, local ref and the fields an agent acts on, and omitting the
//! identity and capability plumbing the JSON snapshot keeps.

use crate::AccessibilityNode;
use std::fmt::Write;

/// Renders `root` and its subtree as an indented outline whose first line names the snapshot.
/// Every node line starts with `- `, children indent two spaces, and string values are JSON
/// strings so a newline or quote in a name cannot break a line.
pub fn render(root: &AccessibilityNode, snapshot_id: &str) -> String {
    let mut out = format!("snapshot @{snapshot_id}");
    write_node(root, 0, &mut out);
    out
}

fn local_ref(ref_id: &str) -> &str {
    ref_id.rsplit_once(':').map_or(ref_id, |(_, local)| local)
}

fn write_node(node: &AccessibilityNode, depth: usize, out: &mut String) {
    out.push('\n');
    for _ in 0..depth {
        out.push_str("  ");
    }
    out.push_str("- ");
    out.push_str(&node.role);
    if let Some(name) = node.identity.name.as_deref() {
        out.push(' ');
        push_string(out, name);
    }
    let has_states = !node.presentation.states.is_empty();
    if node.ref_id.is_some() || has_states {
        out.push_str(" [");
        let mut first = true;
        if let Some(ref_id) = node.ref_id.as_deref() {
            let _ = write!(out, "ref={}", local_ref(ref_id));
            first = false;
        }
        for state in &node.presentation.states {
            if !first {
                out.push_str(", ");
            }
            out.push_str(state);
            first = false;
        }
        out.push(']');
    }
    if let Some(value) = node.identity.value.as_deref() {
        push_field(out, "value", value);
    }
    if let Some(description) = node.identity.description.as_deref() {
        push_field(out, "description", description);
    }
    let descriptors = &node.presentation.descriptors;
    push_optional(out, "placeholder", descriptors.placeholder.as_deref());
    push_optional(out, "shortcut", descriptors.shortcut.as_deref());
    push_optional(out, "subrole", descriptors.subrole.as_deref());
    push_optional(
        out,
        "role_description",
        descriptors.role_description.as_deref(),
    );
    if let Some(rows) = descriptors.row_count {
        let _ = write!(out, " rows={rows}");
    }
    if let Some(columns) = descriptors.column_count {
        let _ = write!(out, " cols={columns}");
    }
    if let Some(bounds) = node.presentation.bounds {
        let _ = write!(
            out,
            " bounds={},{},{},{}",
            bounds.x, bounds.y, bounds.width, bounds.height
        );
    }
    if let Some(count) = node.children_count {
        let _ = write!(out, " children={count}");
    }
    if node.subtree_truncated {
        out.push_str(" truncated");
    }
    for child in &node.children {
        write_node(child, depth + 1, out);
    }
}

fn push_string(out: &mut String, value: &str) {
    match serde_json::to_string(value) {
        Ok(quoted) => out.push_str(&quoted),
        Err(_) => out.push_str("\"\""),
    }
}

fn push_field(out: &mut String, key: &str, value: &str) {
    let _ = write!(out, " {key}=");
    push_string(out, value);
}

fn push_optional(out: &mut String, key: &str, value: Option<&str>) {
    if let Some(value) = value {
        push_field(out, key, value);
    }
}

#[cfg(test)]
#[path = "outline_tests.rs"]
mod tests;

//! Declaring the permissions a guarded route names in the schema's permission vocabulary.
//!
//! `metaphor schema doctor` reports a route guarded with a permission the module's vocabulary does
//! not hold. The vocabulary is the module-level `authorization: permissions:` block of
//! `schema/models/index.model.yaml`, a map of resource to its actions. `make` adds the permissions
//! of the routes it generates with a line-based edit that keeps the file as it was.

use std::fs;
use std::path::PathBuf;

use super::layout::Layout;
use super::plan::{file_of, PlannedFile};
use super::templates::{self, render};

const INDEX: &str = "index.model.yaml";

/// The index with `resource: [actions]` declared, or `None` when the crate has no model index, or
/// the resource already holds the actions, or its entry is written in a form this edit does not
/// handle (the follow-up line then names the declaration).
pub(super) fn declare_permissions(
    layout: &Layout,
    resource: &str,
    actions: &[&str],
) -> Option<PlannedFile> {
    let dir = PathBuf::from("schema/models");
    let text = fs::read_to_string(layout.root().join(&dir).join(INDEX)).ok()?;
    let updated = add_permissions(&text, resource, actions)?;
    Some(PlannedFile {
        replaces_existing: true,
        content: updated,
        ..file_of(&templates::PERMISSIONS_ENTRY, &dir, INDEX, &[])
    })
}

/// The `[a, b]` actions of an inline entry `    resource: [a, b]`.
fn inline_actions(line: &str) -> Option<Vec<String>> {
    let (_, list) = line.split_once(':')?;
    let list = list.split('#').next()?.trim();
    let inner = list.strip_prefix('[')?.strip_suffix(']')?;
    Some(
        inner
            .split(',')
            .map(|a| a.trim().to_string())
            .filter(|a| !a.is_empty())
            .collect(),
    )
}

fn add_permissions(text: &str, resource: &str, actions: &[&str]) -> Option<String> {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let entry = |actions: &[String]| {
        render(
            &templates::PERMISSIONS_ENTRY,
            &[("RESOURCE", resource), ("ACTIONS", &actions.join(", "))],
        )
        .trim_end()
        .to_string()
    };
    let wanted: Vec<String> = actions.iter().map(|a| (*a).to_string()).collect();
    let finish = |lines: Vec<String>| {
        let mut out = lines.join(eol);
        if text.ends_with('\n') || text.is_empty() {
            out.push_str(eol);
        }
        Some(out)
    };

    let Some(auth) = lines.iter().position(|l| l.starts_with("authorization:")) else {
        let mut out = lines;
        out.push(String::new());
        out.push("authorization:".to_string());
        out.push("  permissions:".to_string());
        out.push(entry(&wanted));
        return finish(out);
    };
    // The block runs to the next top-level key.
    let end = lines
        .iter()
        .enumerate()
        .skip(auth + 1)
        .find(|(_, l)| !l.trim().is_empty() && !l.starts_with(' ') && !l.starts_with('#'))
        .map_or(lines.len(), |(i, _)| i);
    let Some(perms) = (auth + 1..end).find(|i| lines[*i].trim_end() == "  permissions:") else {
        lines.insert(auth + 1, "  permissions:".to_string());
        lines.insert(auth + 2, entry(&wanted));
        return finish(lines);
    };
    // The entries of `permissions:` are indented four spaces; a shallower line ends them.
    let mut last = perms;
    let mut existing = None;
    for (i, line) in lines.iter().enumerate().take(end).skip(perms + 1) {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if indent <= 2 {
            break;
        }
        if indent == 4 {
            last = i;
            if line.trim_start().starts_with(&format!("{resource}:")) {
                existing = Some(i);
            }
        } else {
            last = i;
        }
    }
    if let Some(i) = existing {
        let mut have = inline_actions(&lines[i])?;
        let before = have.len();
        for action in &wanted {
            if !have.contains(action) {
                have.push(action.clone());
            }
        }
        if have.len() == before {
            return None;
        }
        lines[i] = entry(&have);
        return finish(lines);
    }
    lines.insert(last + 1, entry(&wanted));
    finish(lines)
}

#[cfg(test)]
#[path = "permissions_tests.rs"]
mod tests;

//! Declaring what `make` wrote in `metaphor.codegen.yaml`.
//!
//! In a crate whose code is partly generated, the manifest's `user_owned:` list names the
//! hand-written files the generator must never overwrite or delete, and the schema tool's
//! `undeclared` audit fails on a hand-written file the list does not cover. A file `make` writes
//! is hand-written by definition, so `make` adds it to the list, with a minimal line-based edit
//! that keeps the rest of the file (comments, quoting, order) as it was. Entries the list already
//! covers (a `src/**/*_tests.rs` glob, say) are not added again.

use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// The manifest at the crate root.
const MANIFEST: &str = "metaphor.codegen.yaml";

/// What happened to the manifest.
#[derive(Debug, PartialEq, Eq)]
pub enum Declared {
    /// The crate has no manifest, or its manifest has no `user_owned:` list: nothing to do.
    NotUsed,
    /// Every path was already covered by the list.
    AlreadyCovered,
    /// These entries were appended to the list.
    Added(Vec<String>),
    /// The list is written in a form this edit does not handle (inline `[...]`): add these by hand.
    ByHand(Vec<String>),
}

/// Add `paths` (relative to `root`) to the manifest's `user_owned:` list when it has one.
///
/// # Errors
///
/// Fails when the manifest cannot be read or written.
pub fn declare(root: &Path, paths: &[PathBuf]) -> Result<Declared> {
    let manifest = root.join(MANIFEST);
    if !manifest.is_file() {
        return Ok(Declared::NotUsed);
    }
    let text =
        fs::read_to_string(&manifest).with_context(|| format!("reading {}", manifest.display()))?;
    let wanted: Vec<String> = paths
        .iter()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .collect();
    match add_entries(&text, "user_owned:", &wanted, glob_matches) {
        Edit::NotUsed => Ok(Declared::NotUsed),
        Edit::Unchanged => Ok(Declared::AlreadyCovered),
        Edit::ByHand(entries) => Ok(Declared::ByHand(entries)),
        Edit::Changed { text, added } => {
            fs::write(&manifest, text)
                .with_context(|| format!("writing {}", manifest.display()))?;
            Ok(Declared::Added(added))
        }
    }
}

pub(super) enum Edit {
    NotUsed,
    Unchanged,
    ByHand(Vec<String>),
    Changed { text: String, added: Vec<String> },
}

/// Whether the list entry `pattern` covers `wanted`.
pub(super) type Covers = fn(&str, &str) -> bool;

/// The pattern an item line holds, unquoted and without a trailing comment.
fn item_pattern(line: &str) -> Option<String> {
    let rest = line.trim_start().strip_prefix('-')?;
    let rest = rest.trim_start();
    for quote in ['"', '\''] {
        if let Some(inner) = rest.strip_prefix(quote) {
            return inner.split(quote).next().map(str::to_string);
        }
    }
    Some(rest.split(" #").next().unwrap_or(rest).trim().to_string())
}

pub(super) fn add_entries(text: &str, key_name: &str, wanted: &[String], covers: Covers) -> Edit {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let Some(key) = lines.iter().position(|l| l.starts_with(key_name)) else {
        return Edit::NotUsed;
    };
    let inline = lines
        .get(key)
        .and_then(|l| l.get(key_name.len()..))
        .map_or("", str::trim);
    let missing = |patterns: &[String]| -> Vec<String> {
        wanted
            .iter()
            .filter(|path| !patterns.iter().any(|p| covers(p, path)))
            .cloned()
            .collect()
    };
    if !inline.is_empty() && !inline.starts_with('#') {
        let patterns: Vec<String> = Vec::new();
        return Edit::ByHand(missing(&patterns));
    }
    // The list runs to the next top-level key; comments and blank lines belong to it.
    let mut last_item = None;
    let mut patterns = Vec::new();
    for (i, line) in lines.iter().enumerate().skip(key + 1) {
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if !line.starts_with(' ') && !line.starts_with('-') {
            break;
        }
        if let Some(pattern) = item_pattern(line) {
            patterns.push(pattern);
            last_item = Some(i);
        }
    }
    let new = missing(&patterns);
    if new.is_empty() {
        return Edit::Unchanged;
    }
    let (indent, quote) = last_item.map_or_else(
        || ("  ".to_string(), "\""),
        |i| {
            let line = lines.get(i).map_or("", String::as_str);
            let indent: String = line.chars().take_while(|c| *c == ' ').collect();
            let after_dash = line.trim_start().trim_start_matches('-').trim_start();
            let quote = if after_dash.starts_with('\'') {
                "'"
            } else if after_dash.starts_with('"') {
                "\""
            } else {
                ""
            };
            (indent, quote)
        },
    );
    let at = last_item.unwrap_or(key) + 1;
    let inserted: Vec<String> = new
        .iter()
        .map(|path| format!("{indent}- {quote}{path}{quote}"))
        .collect();
    lines.splice(at..at, inserted);
    let mut out = lines.join(eol);
    if text.ends_with('\n') {
        out.push_str(eol);
    }
    Edit::Changed {
        text: out,
        added: new,
    }
}

/// Whether `pattern` (the `globset` syntax the manifest uses) covers `path`. Only `*`, `**` and
/// `?` are understood; a pattern with a class or an alternation covers nothing here, so the path
/// is declared explicitly rather than skipped by mistake.
pub(super) fn glob_matches(pattern: &str, path: &str) -> bool {
    if pattern.contains(['[', '{']) {
        return false;
    }
    matches_from(pattern.as_bytes(), path.as_bytes())
}

fn matches_from(pattern: &[u8], path: &[u8]) -> bool {
    match pattern {
        [] => path.is_empty(),
        [b'*', b'*', b'/', rest @ ..] => {
            matches_from(rest, path)
                || path.iter().enumerate().any(|(i, c)| {
                    *c == b'/'
                        && path
                            .get(i + 1..)
                            .is_some_and(|tail| matches_from(rest, tail))
                })
        }
        [b'*', b'*', rest @ ..] => {
            (0..=path.len()).any(|i| path.get(i..).is_some_and(|tail| matches_from(rest, tail)))
        }
        [b'*', rest @ ..] => {
            let run = path.iter().take_while(|c| **c != b'/').count();
            (0..=run).any(|i| path.get(i..).is_some_and(|tail| matches_from(rest, tail)))
        }
        [b'?', rest @ ..] => path
            .split_first()
            .is_some_and(|(c, tail)| *c != b'/' && matches_from(rest, tail)),
        [literal, rest @ ..] => path
            .split_first()
            .is_some_and(|(c, tail)| c == literal && matches_from(rest, tail)),
    }
}

#[cfg(test)]
#[path = "user_owned_tests.rs"]
mod tests;

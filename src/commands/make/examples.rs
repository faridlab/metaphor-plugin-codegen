//! The repository's worked example of each pattern: after `make` prints its steps, it names the
//! real file of the crate to copy the filled-in shape from.
//!
//! The examples live in a Markdown page, `docs/patterns/examples.md` by default, or the path the
//! manifest's `pattern_examples:` key names (relative to the crate root). The page holds a table
//! whose header names a `Kind`, a `Start from` and an `Example` column, and optionally a column
//! whose header starts with `Why`. A row belongs to a command when its `Start from` cell names
//! `` `metaphor make <command> ...` ``; its example is the backticked path that opens the
//! `Example` cell, so a cell that starts with words (`none yet: ...`) names no example. A crate
//! with no page, or a page with no such table, prints nothing.

use std::path::Path;

/// Where the examples page is when the manifest names none, relative to the crate root.
pub const DEFAULT_PAGE: &str = "docs/patterns/examples.md";

/// The manifest key that names another page.
const MANIFEST_KEY: &str = "pattern_examples:";

/// One worked example of a pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkedExample {
    /// The kind the page files it under.
    pub kind: String,
    /// The file, relative to the crate root (a `#` anchor kept as written).
    pub path: String,
    /// Why this file was chosen; empty when the page has no `Why` column.
    pub why: String,
}

/// The page the manifest's text names, or [`DEFAULT_PAGE`].
#[must_use]
pub fn page_path(manifest: Option<&str>) -> String {
    manifest
        .into_iter()
        .flat_map(str::lines)
        .find_map(|line| line.strip_prefix(MANIFEST_KEY))
        .map(|value| value.split(" #").next().unwrap_or_default().trim())
        .map(|value| value.trim_matches(|c| c == '"' || c == '\''))
        .filter(|value| !value.is_empty())
        .map_or_else(|| DEFAULT_PAGE.to_string(), str::to_string)
}

/// The cells of a table row, trimmed; `None` for a line that is not a row.
fn cells(line: &str) -> Option<Vec<String>> {
    let inner = line.trim().strip_prefix('|')?;
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    Some(inner.split('|').map(|c| c.trim().to_string()).collect())
}

/// Whether `cell` names `` `metaphor make <command>`` as a whole word.
fn starts_from(cell: &str, command: &str) -> bool {
    let marker = format!("`metaphor make {command}");
    cell.match_indices(&marker).any(|(i, m)| {
        let rest = &cell[i + m.len()..];
        rest.starts_with([' ', '`'])
    })
}

/// The backticked path that opens `cell`, if it opens with one.
fn opening_path(cell: &str) -> Option<String> {
    let rest = cell.strip_prefix('`')?;
    let (path, _) = rest.split_once('`')?;
    (!path.is_empty() && !path.contains(' ')).then(|| path.to_string())
}

/// The examples `page` files for `command` (`refusal`, `value-object`, ...), in page order.
#[must_use]
pub fn examples_for(command: &str, page: &str) -> Vec<WorkedExample> {
    let mut out = Vec::new();
    let mut columns: Option<(usize, usize, usize, Option<usize>)> = None;
    for line in page.lines() {
        let Some(row) = cells(line) else {
            columns = None;
            continue;
        };
        let Some((kind, start, example, why)) = columns else {
            let find = |name: &str| row.iter().position(|c| c.eq_ignore_ascii_case(name));
            if let (Some(k), Some(s), Some(e)) = (find("Kind"), find("Start from"), find("Example"))
            {
                let w = row
                    .iter()
                    .position(|c| c.to_ascii_lowercase().starts_with("why"));
                columns = Some((k, s, e, w));
            }
            continue;
        };
        let cell = |i: usize| row.get(i).map_or("", String::as_str);
        if !starts_from(cell(start), command) {
            continue;
        }
        if let Some(path) = opening_path(cell(example)) {
            out.push(WorkedExample {
                kind: cell(kind).to_string(),
                path,
                why: why.map_or_else(String::new, |w| cell(w).to_string()),
            });
        }
    }
    out
}

/// The examples the crate at `root` files for `command`; empty when it has no page.
#[must_use]
pub fn find(root: &Path, command: &str) -> Vec<WorkedExample> {
    let manifest = std::fs::read_to_string(root.join("metaphor.codegen.yaml")).ok();
    let page = page_path(manifest.as_deref());
    std::fs::read_to_string(root.join(&page))
        .map(|text| examples_for(command, &text))
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "examples_tests.rs"]
mod tests;

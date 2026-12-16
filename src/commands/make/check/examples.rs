//! `--examples`: the crate's worked example of each kind still exists and carries every mark.

use super::judge::{departure, marks_of};
use super::kinds::{Failure, Kind};
use super::report::{Context, Sink};
use super::rules::Rules;
use super::tree::Tree;

/// Kinds that have a worked example but no marks the check reads: `make repository`'s port,
/// `make hook-rule` and `make ext`.
pub const EXTRA_KINDS: [&str; 3] = ["repository_port", "hook_rule", "ext"];

const NONE_YET: &str = "none yet";

/// kind -> its example cell, in page order (a later row of the same kind replaces the cell).
#[must_use]
pub fn example_rows(rules: &Rules, page: &str) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = Vec::new();
    for c in rules.example_row.captures_iter(page) {
        let (Some(kind), Some(cell)) = (c.get(1), c.get(2)) else {
            continue;
        };
        let (kind, cell) = (kind.as_str(), cell.as_str());
        if kind.eq_ignore_ascii_case("kind") || cell.chars().all(|ch| matches!(ch, '-' | ':' | ' '))
        {
            continue;
        }
        match rows.iter_mut().find(|(k, _)| k == kind) {
            Some(row) => row.1 = cell.to_string(),
            None => rows.push((kind.to_string(), cell.to_string())),
        }
    }
    rows
}

fn declares_rule(body: &str, anchor: &str) -> bool {
    let pattern = format!(r"(?m)^\s*-\s*id:\s*{}\s*$", regex::escape(anchor));
    regex::Regex::new(&pattern).is_ok_and(|re| re.is_match(body))
}

/// What is wrong with the row of a known kind that names an example, if anything.
fn judge_row(rules: &Rules, tree: &dyn Tree, kind: &str, cell: &str) -> Option<(Failure, String)> {
    let named = rules
        .backticked
        .captures(cell)
        .and_then(|c| c.get(1))
        .map_or("", |m| m.as_str());
    let (path, anchor) = named.split_once('#').unwrap_or((named, ""));
    let body = if path.is_empty() {
        None
    } else {
        tree.read(path)
    };
    let Some(body) = body else {
        let shown = if path.is_empty() {
            "(none named)"
        } else {
            path
        };
        return Some((
            Failure::ExampleMissing,
            format!("{kind}: the example {shown} does not exist"),
        ));
    };
    if let Some(scaffold) = Kind::from_name(kind) {
        let missing: Vec<String> = match departure(rules, &body) {
            Some(reason) => vec![format!("departs ({reason})")],
            None => marks_of(rules, scaffold, path, &body, tree)
                .iter()
                .map(|m| m.name().to_string())
                .collect(),
        };
        return (!missing.is_empty()).then(|| {
            (
                Failure::ExampleMarks,
                format!(
                    "{kind}: the example {path} no longer carries: {}",
                    missing.join(", ")
                ),
            )
        });
    }
    if kind == "hook_rule" && (anchor.is_empty() || !declares_rule(&body, anchor)) {
        let shown = if anchor.is_empty() {
            "(no #R0000 named)"
        } else {
            anchor
        };
        return Some((
            Failure::ExampleRuleMissing,
            format!("hook_rule: {path} declares no rule {shown}"),
        ));
    }
    None
}

/// Judge the examples page of `tree`; the exit status (0 or 1).
pub fn check_examples(rules: &Rules, tree: &dyn Tree, ctx: &Context, sink: &mut dyn Sink) -> u8 {
    let page = &ctx.examples_page;
    let Some(text) = tree.read(page) else {
        sink.err(&format!("FAIL scaffold examples: {page} is missing"));
        ctx.fix_lines(sink, &[Failure::ExamplesPageMissing]);
        return 1;
    };
    let rows = example_rows(rules, &text);
    let mut failed = Vec::new();
    let mut fail = |sink: &mut dyn Sink, failure: Failure, message: String| {
        sink.err(&format!("FAIL scaffold examples: {message}"));
        failed.push(failure);
    };
    let known: Vec<&str> = Kind::ALL
        .iter()
        .map(|k| k.name())
        .chain(EXTRA_KINDS)
        .chain(ctx.extra_kinds.iter().map(String::as_str))
        .collect();
    for kind in &known {
        if !rows.iter().any(|(k, _)| k == kind) {
            fail(
                sink,
                Failure::ExampleRowMissing,
                format!("{page} has no row for the kind {kind}"),
            );
        }
    }
    let mut waiting = Vec::new();
    for (kind, cell) in &rows {
        if !known.contains(&kind.as_str()) {
            fail(
                sink,
                Failure::ExampleKindUnknown,
                format!("{page}: the row {kind} names no kind the check knows"),
            );
            continue;
        }
        if cell.starts_with(NONE_YET) {
            waiting.push(kind.as_str());
            continue;
        }
        if let Some((failure, message)) = judge_row(rules, tree, kind, cell) {
            fail(sink, failure, message);
        }
    }
    if !failed.is_empty() {
        ctx.fix_lines(sink, &failed);
        return 1;
    }
    let tail = if waiting.is_empty() {
        String::new()
    } else {
        format!("; none yet for {}", waiting.join(", "))
    };
    sink.out(&format!(
        "ok   scaffold examples: {} worked examples carry their marks{tail}",
        rows.len() - waiting.len()
    ));
    0
}

#[cfg(test)]
#[path = "examples_tests.rs"]
mod tests;

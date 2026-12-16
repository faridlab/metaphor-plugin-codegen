//! Judging a list of files and printing what was found, with the `fix:` and `see:` lines.

use std::collections::HashSet;
use std::path::Path;

use super::judge::{judge, Verdict};
use super::kinds::Failure;
use super::rules::Rules;
use super::tree::{added_since, generated, git, RevTree, RunError, Tree};

/// Where the check's lines go: standard output for notes and the summary, standard error for
/// failures.
pub trait Sink {
    fn out(&mut self, line: &str);
    fn err(&mut self, line: &str);
}

/// Prints each line as it comes.
#[derive(Debug, Default)]
pub struct Console;

impl Sink for Console {
    fn out(&mut self, line: &str) {
        println!("{line}");
    }
    fn err(&mut self, line: &str) {
        eprintln!("{line}");
    }
}

/// Keeps the lines, for tests.
#[derive(Debug, Default, Clone)]
pub struct Captured {
    pub out: String,
    pub err: String,
}

impl Sink for Captured {
    fn out(&mut self, line: &str) {
        self.out.push_str(line);
        self.out.push('\n');
    }
    fn err(&mut self, line: &str) {
        self.err.push_str(line);
        self.err.push('\n');
    }
}

/// What the failure lines point to.
#[derive(Debug, Clone)]
pub struct Context {
    /// The `see:` page of every failure but the examples page's.
    pub see: String,
    /// The crate's worked examples page, relative to the root.
    pub examples_page: String,
    /// The `see:` page of the examples page's failures.
    pub examples_see: String,
    /// Kinds that must have a worked example beyond the scaffolded ones.
    pub extra_kinds: Vec<String>,
}

impl Context {
    /// The `fix:` and `see:` lines of each failure, once per failure, in the order first seen.
    pub fn fix_lines(&self, sink: &mut dyn Sink, failures: &[Failure]) {
        let mut seen = HashSet::new();
        for failure in failures {
            if !seen.insert(*failure) {
                continue;
            }
            let see = if failure.is_example() {
                &self.examples_see
            } else {
                &self.see
            };
            sink.err(&format!("  fix: {}", failure.fix(&self.examples_page)));
            sink.err(&format!("  see: {see}"));
        }
    }
}

/// The verdicts on `paths`. With `hand` (the gate's list of hand-written files), a Rust file is
/// judged only when the list holds it; without it, a generated Rust file is skipped.
#[must_use]
#[allow(
    clippy::implicit_hasher,
    reason = "callers pass `None` or the set `hand_list` builds; a hasher parameter would only make them name a type"
)]
pub fn verdicts(
    rules: &Rules,
    paths: &[String],
    tree: &dyn Tree,
    hand: Option<&HashSet<String>>,
) -> Vec<Verdict> {
    let manifest = tree.read("metaphor.codegen.yaml");
    let mut sorted: Vec<&String> = paths.iter().collect();
    sorted.sort();
    let mut out = Vec::new();
    for path in sorted {
        if Path::new(path).extension().is_some_and(|e| e == "rs") {
            match hand {
                Some(hand) if !hand.contains(path) => continue,
                None => {
                    let text = tree.read(path);
                    if text.is_some_and(|t| generated(rules, path, &t, manifest.as_deref())) {
                        continue;
                    }
                }
                Some(_) => {}
            }
        }
        out.extend(judge(rules, path, tree));
    }
    out
}

/// Print the departures and the missing marks; the number of files that lack a mark.
pub fn report(found: &[Verdict], ctx: &Context, sink: &mut dyn Sink) -> usize {
    for v in found {
        if let Some(why) = &v.departure {
            sink.out(&format!(
                "note scaffold-departure {} ({}): {why}",
                v.path,
                v.kind.name()
            ));
        }
    }
    let misses: Vec<&Verdict> = found.iter().filter(|v| !v.missing.is_empty()).collect();
    for v in &misses {
        for mark in &v.missing {
            sink.err(&format!(
                "FAIL scaffold {} ({}): {}: {}",
                v.path,
                v.kind.name(),
                mark.name(),
                mark.hint()
            ));
        }
        sink.err(&format!(
            "     start from: {}, or state `// scaffold-departure: <why>` at its top",
            v.kind.command()
        ));
    }
    let failures: Vec<Failure> = misses
        .iter()
        .flat_map(|v| v.missing.iter().map(|m| Failure::Mark(*m)))
        .collect();
    ctx.fix_lines(sink, &failures);
    misses.len()
}

/// Replay the check over each first-parent commit of `base` in the last `days` days, judged as a
/// branch of its own; prints every finding and passes (for tuning).
///
/// # Errors
///
/// Fails when git does.
pub fn history(
    rules: &Rules,
    root: &Path,
    base: &str,
    days: u32,
    ctx: &Context,
    sink: &mut dyn Sink,
) -> Result<u8, RunError> {
    let since = format!("--since={days} days ago");
    let log = git(
        root,
        &["log", "--first-parent", &since, "--format=%H %s", base],
    )?;
    let commits: Vec<&str> = log.lines().collect();
    let (mut judged, mut failed) = (0, 0);
    for line in &commits {
        let (sha, subject) = line.split_once(' ').unwrap_or((line, ""));
        let parents = git(root, &["rev-list", "--parents", "-n1", sha])?;
        if !parents.contains(' ') {
            continue;
        }
        let parent = git(root, &["rev-parse", &format!("{sha}^1")])?;
        let paths = added_since(root, parent.trim(), Some(sha))?;
        let found = verdicts(rules, &paths, &RevTree::new(root, sha), None);
        judged += found.len();
        if found
            .iter()
            .any(|v| !v.missing.is_empty() || v.departure.is_some())
        {
            sink.out(&format!("== {} {subject}", sha.get(..9).unwrap_or(sha)));
            failed += report(&found, ctx, sink);
        }
    }
    sink.out(&format!(
        "make check --history {days}: {} commits, {judged} new scaffolded files, {failed} missing a mark",
        commits.len()
    ));
    Ok(0)
}

#[cfg(test)]
#[path = "report_tests.rs"]
mod tests;

//! `make check`: new files show they started from the scaffold `make` writes.
//!
//! Only files a branch ADDS are judged (against the merge base with `--base`), so code that
//! predates the check is never touched. Each added hand-written file is sorted by its path and
//! shape into a kind a `make` command writes, and must carry the marks that command's template
//! carries, or state `// scaffold-departure: <why>` at its top. `--examples` judges the crate's
//! worked examples page instead, and `--history <days>` replays the check over past merges. The
//! kinds and marks are in [`kinds`]; the tests render every template through [`super::plan`] and
//! prove each rendered file passes, so the check and the templates cannot drift.

pub mod blank;
pub mod examples;
pub mod judge;
pub mod kinds;
pub mod report;
pub mod rules;
pub mod tree;

use clap::Parser;
use std::fmt;
use std::path::{Path, PathBuf};

pub use judge::{judge, kind_of, Verdict};
pub use kinds::{Failure, Kind, Mark, DEFAULT_SEE};
pub use report::{report, verdicts, Captured, Console, Context, Sink};
pub use rules::Rules;
pub use tree::{FsTree, MemTree, Overlay, Tree};

use super::examples::page_path;

/// The options of `make check`.
#[derive(Parser, Debug)]
#[command(
    name = "metaphor make check",
    about = "Judge the files a branch adds against the marks of the scaffold that writes their kind",
    after_help = kinds::HELP_TABLE,
    disable_version_flag = true
)]
pub struct CheckArgs {
    /// The crate root to judge (default: the current directory)
    #[arg(long, value_name = "DIR")]
    pub root: Option<PathBuf>,

    /// The gate's file list (`<path>\t<hand|generated>` rows): only `hand` Rust files are judged
    #[arg(long, value_name = "FILES_TSV")]
    pub files: Option<PathBuf>,

    /// Judge these files as if the branch added them, instead of asking git
    #[arg(long, num_args = 0.., value_name = "FILE")]
    pub paths: Option<Vec<String>>,

    /// Replay: each first-parent commit of the base in the last <DAYS> days, judged as a branch;
    /// prints every finding and exits 0 (for tuning)
    #[arg(long, value_name = "DAYS")]
    pub history: Option<u32>,

    /// Judge the worked examples page (docs/patterns/examples.md, or metaphor.codegen.yaml's
    /// `pattern_examples:`) instead of the added files
    #[arg(long)]
    pub examples: bool,

    /// The ref the branch is compared with (its merge base with HEAD), or the history replays
    #[arg(long, value_name = "REF", default_value = "origin/main")]
    pub base: String,

    /// The page every `see:` line names, but the examples page's own failures (they name the
    /// page's first heading)
    #[arg(long, value_name = "PAGE")]
    pub see: Option<String>,

    /// A kind the examples page must also have a row for (repeatable)
    #[arg(long = "extra-kind", value_name = "KIND")]
    pub extra_kinds: Vec<String>,
}

/// `make check` finished with a non-zero exit status; what it found is already printed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckFailed(pub u8);

impl fmt::Display for CheckFailed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "make check exited with status {}", self.0)
    }
}

impl std::error::Error for CheckFailed {}

/// The anchor GitHub gives a heading: lower case, spaces to `-`, punctuation other than `-` and
/// `_` dropped.
#[must_use]
pub fn github_slug(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

/// The page with the anchor of its first heading outside a code fence, or the bare page.
fn page_with_heading(page: &str, text: Option<&str>) -> String {
    let mut fenced = false;
    for line in text.unwrap_or_default().lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        let hashes = trimmed.chars().take_while(|c| *c == '#').count();
        if fenced || !(1..=6).contains(&hashes) {
            continue;
        }
        let rest = trimmed.get(hashes..).unwrap_or_default();
        if rest.starts_with([' ', '\t']) {
            let heading = rest.trim().trim_end_matches('#').trim();
            return format!("{page}#{}", github_slug(heading));
        }
    }
    page.to_string()
}

/// The `--see` value among raw arguments, for a usage error's own `see:` line.
fn see_in(args: &[String]) -> Option<String> {
    args.iter().enumerate().find_map(|(i, a)| {
        a.strip_prefix("--see=")
            .map(str::to_string)
            .or_else(|| (a == "--see").then(|| args.get(i + 1).cloned()).flatten())
    })
}

/// Run `make check` with its raw arguments from `cwd`; the exit status: 0 every added file carries
/// its marks, 1 a mark is missing, 2 the check could not run.
pub fn run(cwd: &Path, args: &[String], sink: &mut dyn Sink) -> u8 {
    let command_line =
        std::iter::once("metaphor make check".to_string()).chain(args.iter().cloned());
    let parsed = match CheckArgs::try_parse_from(command_line) {
        Ok(parsed) => parsed,
        Err(e) if e.kind() == clap::error::ErrorKind::DisplayHelp => {
            sink.out(e.render().to_string().trim_end());
            return 0;
        }
        Err(e) => {
            sink.err(e.render().to_string().trim_end());
            let ctx = Context {
                see: see_in(args).unwrap_or_else(|| DEFAULT_SEE.to_string()),
                examples_page: String::new(),
                examples_see: String::new(),
                extra_kinds: Vec::new(),
            };
            ctx.fix_lines(sink, &[Failure::Usage]);
            return 2;
        }
    };
    run_parsed(cwd, &parsed, sink)
}

/// Run `make check` with parsed options; the exit status as for [`run`].
pub fn run_parsed(cwd: &Path, args: &CheckArgs, sink: &mut dyn Sink) -> u8 {
    let root = args
        .root
        .as_ref()
        .map_or_else(|| cwd.to_path_buf(), |r| cwd.join(r));
    let fs = FsTree::new(&root);
    let examples_page = page_path(fs.read("metaphor.codegen.yaml").as_deref());
    let ctx = Context {
        see: args.see.clone().unwrap_or_else(|| DEFAULT_SEE.to_string()),
        examples_see: page_with_heading(&examples_page, fs.read(&examples_page).as_deref()),
        examples_page,
        extra_kinds: args.extra_kinds.clone(),
    };
    let rules = match Rules::new() {
        Ok(rules) => rules,
        Err(e) => return could_not_run(&ctx, sink, &e.to_string()),
    };
    if args.examples {
        return examples::check_examples(&rules, &fs, &ctx, sink);
    }
    if let Some(days) = args.history {
        return history_or_fail(&rules, &root, args, days, &ctx, sink);
    }
    let paths = match &args.paths {
        Some(paths) => paths.clone(),
        None => match tree::added_since(&root, &args.base, None) {
            Ok(paths) => paths,
            Err(e) => return could_not_run(&ctx, sink, &e.0),
        },
    };
    let hand = match args.files.as_ref().map(|f| tree::hand_list(&cwd.join(f))) {
        Some(Ok(hand)) => Some(hand),
        Some(Err(e)) => return could_not_run(&ctx, sink, &e.0),
        None => None,
    };
    let found = verdicts(&rules, &paths, &fs, hand.as_ref());
    if report(&found, &ctx, sink) > 0 {
        return 1;
    }
    let departed = found.iter().filter(|v| v.departure.is_some()).count();
    let tail = if departed > 0 {
        format!(", {departed} departing with a reason (listed above)")
    } else {
        String::new()
    };
    sink.out(&format!(
        "ok   scaffold guard: {} new scaffolded file(s) carry their marks{tail}",
        found.len()
    ));
    0
}

fn history_or_fail(
    rules: &Rules,
    root: &Path,
    args: &CheckArgs,
    days: u32,
    ctx: &Context,
    sink: &mut dyn Sink,
) -> u8 {
    report::history(rules, root, &args.base, days, ctx, sink)
        .unwrap_or_else(|e| could_not_run(ctx, sink, &e.0))
}

fn could_not_run(ctx: &Context, sink: &mut dyn Sink, why: &str) -> u8 {
    sink.err(&format!("FAIL scaffold check could not run: {why}"));
    ctx.fix_lines(sink, &[Failure::CouldNotRun]);
    2
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;

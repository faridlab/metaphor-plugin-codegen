//! `make snippets`: VS Code snippets for the small fragments a whole-file `make` does not cover,
//! cut from the same template files `make` renders.
//!
//! A fragment is a run of lines of a template (a refusal variant, one rule of a hook file, a
//! guarded route), found by the text its first and last line start with. Its `{{KEY}}` placeholders
//! and the sample words it shows become tab stops and choices, so the snippet reads `${1:Name}`
//! where the template reads `{{NAME}}`. Nothing here is typed in by hand as snippet text: when a
//! template changes, the snippet changes with it, and a fragment whose lines have moved fails the
//! render instead of producing something stale. `--check` fails when the written file differs from
//! a fresh render.

use anyhow::{bail, Context, Result};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use super::error_helper;
use super::layout::resolve_crate;
use super::templates::{self, Template};

/// The file the snippets are written to, inside the folder `--out` names.
pub const FILE_NAME: &str = "metaphor.code-snippets";

/// Every prefix starts with this, so a snippet is told apart from the user's own, and so the
/// command can tell a file it wrote from a file someone else wrote.
const PREFIX: &str = "mk_";

/// The helper path the error-answer fragment is cut from; it is never written into a snippet.
const SAMPLE_HELPER: &str = "crate::shared::error_response";

/// Where a fragment's lines come from.
#[derive(Clone, Copy)]
pub enum Source {
    /// Lines of a template file: from the first line that starts with `from` to the first line at
    /// or after it that starts with `to`, both included. Leading whitespace is ignored when
    /// matching, and a `from` of several lines matches that run of lines. With `comment`, the
    /// lines are `//` comments that show the code, and the comment marker is dropped.
    Template {
        /// The template the lines are cut from.
        template: Template,
        /// The text the first line starts with.
        from: &'static str,
        /// The text the last line starts with.
        to: &'static str,
        /// Whether the lines are commented-out code.
        comment: bool,
    },
    /// The block a handler answers a refusal with when it answers through the crate's shared error
    /// helper, as `make handler --error-helper` renders it.
    ErrorAnswer,
}

/// A word of the fragment that becomes a tab stop: a template placeholder (`{{KEY}}`) or a word
/// the template shows as a sample. Every occurrence in the fragment is the same stop, so the
/// repeats mirror what is typed at the first.
#[derive(Clone, Copy)]
pub struct Stop {
    /// The text in the fragment that the stop replaces.
    pub find: &'static str,
    /// What the stop holds until something is typed; the first choice when there are choices.
    pub default: &'static str,
    /// The values on offer, or none for free text.
    pub choices: &'static [&'static str],
    /// Text kept before and after the stop, where `find` holds more than the word.
    pub around: (&'static str, &'static str),
}

impl Stop {
    const fn new(find: &'static str, default: &'static str) -> Self {
        Self {
            find,
            default,
            choices: &[],
            around: ("", ""),
        }
    }

    const fn choosing(mut self, choices: &'static [&'static str]) -> Self {
        self.choices = choices;
        self
    }

    const fn around(mut self, before: &'static str, after: &'static str) -> Self {
        self.around = (before, after);
        self
    }

    /// The value the stop shows by default.
    fn value(&self) -> &'static str {
        self.choices.first().copied().unwrap_or(self.default)
    }
}

/// One editor snippet.
#[derive(Clone, Copy)]
pub struct Snippet {
    /// The name VS Code lists it under.
    pub name: &'static str,
    /// What is typed to get it; unique, and starts with `mk_`.
    pub prefix: &'static str,
    /// The language it is offered in.
    pub scope: &'static str,
    /// What it is for and where it goes.
    pub description: &'static str,
    /// Where its lines come from.
    pub source: Source,
    /// The words that become tab stops, in any order: the tab order follows the text.
    pub stops: &'static [Stop],
}

/// The words that name a refusal variant and its code in the refusal template.
const VARIANT: Stop = Stop::new("InputInvalid", "Variant");

const SNIPPETS: &[Snippet] = &[
    Snippet {
        name: "metaphor: refusal variant",
        prefix: "mk_refusal_variant",
        scope: "rust",
        description: "A new variant of a refusal enum, with the doc line the scaffold gives it. Then add its arm to code() and message(), its entry to ALL, and a test (mk_refusal_arm, mk_test_code).",
        source: Source::Template {
            template: templates::REFUSAL,
            from: "/// The request's own input is wrong",
            to: "InputInvalid,",
            comment: false,
        },
        stops: &[
            Stop::new(
                "The request's own input is wrong: a value that is missing, malformed or out of range.",
                "Why the call is refused, in one sentence.",
            ),
            VARIANT,
        ],
    },
    Snippet {
        name: "metaphor: refusal arm",
        prefix: "mk_refusal_arm",
        scope: "rust",
        description: "One arm of the match in a refusal's code() (the stable error code) or message() (the sentence for the reader): the variant and its text.",
        source: Source::Template {
            template: templates::REFUSAL,
            from: "Self::InputInvalid => \"{{REFUSAL_NAME_SNAKE}}",
            to: "Self::InputInvalid =>",
            comment: false,
        },
        stops: &[
            VARIANT,
            Stop::new("{{REFUSAL_NAME_SNAKE}}_input_invalid", "refusal_variant"),
        ],
    },
    Snippet {
        name: "metaphor: hook rule",
        prefix: "mk_hook_rule",
        scope: "yaml",
        description: "One write-path rule for the rules: list of a schema/hooks file. Fill in the assert sentence, the enforced_by pointer (file.rs::function) and the justification: a rule whose enforced_by names nothing counts as not enforced.",
        source: Source::Template {
            template: templates::HOOK_RULE,
            from: "- id:",
            to: "justification:",
            comment: false,
        },
        stops: &[
            Stop::new("{{RULE_ID}}", "R0000"),
            Stop::new("{{RULE_NAME}}", "a_snake_case_sentence_of_three_words"),
            Stop::new("{{RULE_ENTITY}}", "Entity"),
            Stop::new("{{RULE_WHEN}}", "create").choosing(&["create", "update", "delete", "read"]),
            Stop::new("{{RULE_ERROR_CODE}}", "error_code"),
            Stop::new(
                "Replace this sentence with the invariant in words: what the write path demands, and the refusal a client gets when it does not hold",
                "The invariant in words: what the write path demands, and the refusal a client gets when it does not hold",
            ),
            Stop::new(
                "src/replace/with/the/enforcing/file.rs::function_name",
                "src/path/to/the/enforcing/file.rs::function_name",
            ),
            Stop::new(
                "Replace this sentence with why the rule exists and which tests prove it.",
                "Why the rule exists and which tests prove it.",
            ),
        ],
    },
    Snippet {
        name: "metaphor: sibling tests declaration",
        prefix: "mk_sibling_tests",
        scope: "rust",
        description: "The end of a source file: its tests live in the sibling <name>_tests.rs file, never in an inline test module.",
        source: Source::Template {
            template: templates::REFUSAL,
            from: "#[cfg(test)]",
            to: "mod tests;",
            comment: false,
        },
        stops: &[Stop::new("{{REFUSAL_NAME_SNAKE}}_refusal", "name")],
    },
    Snippet {
        name: "metaphor: test that pins a code",
        prefix: "mk_test_code",
        scope: "rust",
        description: "A test for a *_tests.rs file that pins one refusal's stable error code, named by what it proves.",
        source: Source::Template {
            template: templates::SERVICE_TESTS,
            from: "#[test]\nfn the_refusal_has_a_stable_code",
            to: "}",
            comment: false,
        },
        stops: &[
            Stop::new("the_refusal_has_a_stable_code", "a_refusal_has_a_stable_code"),
            Stop::new("{{SERVICE_NAME}}Error::EmptyInput", "NameRefusal::Variant"),
            Stop::new("{{SERVICE_NAME_SNAKE}}_empty_input", "name_variant"),
        ],
    },
    Snippet {
        name: "metaphor: extension declaration",
        prefix: "mk_ext_declaration",
        scope: "rust",
        description: "For a folder's mod.ext.rs: declare a hand-written file and re-export what it holds. A file that nothing declares is not compiled.",
        source: Source::Template {
            template: templates::EXT_MOD,
            from: "//     pub mod my_hand_written_file;",
            to: "//     pub use my_hand_written_file",
            comment: true,
        },
        stops: &[
            Stop::new("my_hand_written_file", "my_hand_written_file"),
            Stop::new("MyType", "MyType"),
        ],
    },
    Snippet {
        name: "metaphor: guarded route",
        prefix: "mk_guarded_route",
        scope: "rust",
        description: "One route in a handler's routes(), wrapped in the guard: no session is 401, no permission is 403, before the handler runs. Name the permission (resource:action) and grant it to a role.",
        source: Source::Template {
            template: templates::HANDLER,
            from: ".route(",
            to: ")",
            comment: false,
        },
        stops: &[
            Stop::new("{{COLLECTION}}", "items"),
            Stop::new("get(", "get")
                .choosing(&["get", "post", "put", "patch", "delete"])
                .around("", "("),
            Stop::new("read)", "read").around("", ")"),
            Stop::new("{{HANDLER_NAME_SNAKE}}", "resource"),
            Stop::new(":read\"", "read").around(":", "\""),
        ],
    },
    Snippet {
        name: "metaphor: natural key of a consumer",
        prefix: "mk_once_by",
        scope: "rust",
        description: "The ONCE_BY constant of a consumer that is once-only by its effect's own natural key: the unique constraint, or the columns it covers. make check reads it, and a key that states nothing fails.",
        source: Source::Template {
            template: templates::CONSUMER_NK_STORE,
            from: "/// What makes this consumer's effect once-only",
            to: "pub const ONCE_BY",
            comment: false,
        },
        stops: &[Stop::new("{{ONCE_BY}}", "uq_table_natural_key")],
    },
    Snippet {
        name: "metaphor: answer through the shared error helper",
        prefix: "mk_error_answer",
        scope: "rust",
        description: "How a handler answers a refusal when the crate keeps one error body: through error_response and error_response_with, never a private function or a hand-built body. `field` is the request field at fault, if any.",
        source: Source::ErrorAnswer,
        stops: &[
            Stop::new("status", "status"),
            Stop::new("code", "code"),
            Stop::new("message", "message"),
        ],
    },
];

/// Every snippet, in the order they are listed in the file's documentation.
#[must_use]
pub fn all() -> &'static [Snippet] {
    SNIPPETS
}

/// The lines `from` starts and `to` ends, as one text with the common indent removed.
fn cut(template: &Template, from: &str, to: &str, comment: bool, snippet: &str) -> Result<String> {
    let lines: Vec<&str> = template.content.lines().collect();
    let span = from.lines().count();
    let start = (0..lines.len())
        .find(|&i| {
            let window = lines[i..(i + span).min(lines.len())].join("\n");
            window.trim_start().starts_with(from)
        })
        .with_context(|| {
            format!(
                "snippet {snippet}: no line of {} starts with `{}`; the template changed, so update the snippet",
                template.id,
                from.replace('\n', "\\n")
            )
        })?;
    let end = (start..lines.len())
        .find(|&i| i + 1 >= start + span && lines[i].trim_start().starts_with(to))
        .with_context(|| {
            format!(
                "snippet {snippet}: no line of {} after `{}` starts with `{to}`",
                template.id,
                lines[start].trim()
            )
        })?;
    let picked: Vec<String> = lines[start..=end]
        .iter()
        .map(|line| {
            if comment {
                line.trim_start()
                    .strip_prefix("//")
                    .map_or_else(|| (*line).to_string(), str::to_string)
            } else {
                (*line).to_string()
            }
        })
        .collect();
    Ok(dedent(&picked))
}

/// The lines joined with the indent they all share removed.
fn dedent(lines: &[String]) -> String {
    let indent = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);
    lines
        .iter()
        .map(|l| l.get(indent..).unwrap_or("").trim_end())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The text a snippet is made from, before any tab stop is put in.
fn fragment(snippet: &Snippet) -> Result<String> {
    match snippet.source {
        Source::Template {
            template,
            from,
            to,
            comment,
        } => cut(&template, from, to, comment, snippet.name),
        Source::ErrorAnswer => {
            let values = error_helper::values(Some(SAMPLE_HELPER));
            let answer = values
                .iter()
                .find(|(key, _)| *key == "ERROR_ANSWER")
                .map(|(_, text)| text.as_str())
                .context("make handler has no ERROR_ANSWER value")?;
            // The handler writes the answer after four spaces of its own indent.
            let lines: Vec<String> = answer
                .lines()
                .enumerate()
                .map(|(i, line)| {
                    if i == 0 {
                        line.to_string()
                    } else {
                        line.strip_prefix("    ").unwrap_or(line).to_string()
                    }
                })
                .collect();
            Ok(lines.join("\n"))
        }
    }
}

/// How a piece of text is written.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// As VS Code snippet syntax: tab stops, choices, escapes.
    Snippet,
    /// As the text a person gets when they accept every default.
    Defaults,
}

enum Piece {
    Text(String),
    Stop(usize),
}

/// The fragment as text and stops.
fn split(text: &str, stops: &[Stop], snippet: &str) -> Result<Vec<Piece>> {
    let mut pieces = Vec::new();
    let mut plain = String::new();
    let mut seen = vec![false; stops.len()];
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        let hit = stops
            .iter()
            .enumerate()
            .filter(|(_, stop)| rest.starts_with(stop.find))
            .max_by_key(|(_, stop)| stop.find.len());
        if let Some((index, stop)) = hit {
            if !plain.is_empty() {
                pieces.push(Piece::Text(std::mem::take(&mut plain)));
            }
            pieces.push(Piece::Stop(index));
            seen[index] = true;
            at += stop.find.len();
        } else if let Some(c) = rest.chars().next() {
            plain.push(c);
            at += c.len_utf8();
        }
    }
    if !plain.is_empty() {
        pieces.push(Piece::Text(plain));
    }
    for piece in &pieces {
        if let Piece::Text(plain) = piece {
            if plain.contains("{{") && plain.contains("}}") {
                bail!("snippet {snippet}: a template placeholder is left without a tab stop");
            }
        }
    }
    if let Some(index) = seen.iter().position(|s| !s) {
        bail!(
            "snippet {snippet}: `{}` is not in the fragment; the template changed, so update the snippet",
            stops[index].find
        );
    }
    Ok(pieces)
}

/// Escape plain text for VS Code: `$` and `\` would start a tab stop or an escape.
fn escape_text(text: &str, out: &mut String) {
    for c in text.chars() {
        if matches!(c, '$' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
}

/// Escape the text of a tab stop's default, where `}` ends the stop as well.
fn escape_default(text: &str, out: &mut String) {
    for c in text.chars() {
        if matches!(c, '$' | '\\' | '}') {
            out.push('\\');
        }
        out.push(c);
    }
}

/// Escape one value on offer: `,` and `|` separate the values.
fn escape_choice(text: &str, out: &mut String) {
    for c in text.chars() {
        if matches!(c, '$' | '\\' | ',' | '|') {
            out.push('\\');
        }
        out.push(c);
    }
}

/// The fragment with its stops, written in `mode`. Tab stops are numbered in the order they first
/// appear in the text; a stop that appears again mirrors the first.
fn expand(text: &str, stops: &[Stop], mode: Mode, snippet: &str) -> Result<String> {
    let pieces = split(text, stops, snippet)?;
    let mut numbers: Vec<Option<usize>> = vec![None; stops.len()];
    let mut next = 1;
    let mut out = String::new();
    for piece in &pieces {
        match piece {
            Piece::Text(plain) => {
                if mode == Mode::Snippet {
                    escape_text(plain, &mut out);
                } else {
                    out.push_str(plain);
                }
            }
            Piece::Stop(index) => {
                let stop = &stops[*index];
                if mode == Mode::Defaults {
                    out.push_str(stop.around.0);
                    out.push_str(stop.value());
                    out.push_str(stop.around.1);
                    continue;
                }
                escape_text(stop.around.0, &mut out);
                if let Some(number) = numbers[*index] {
                    write!(out, "${{{number}}}")?;
                } else {
                    let number = next;
                    next += 1;
                    numbers[*index] = Some(number);
                    if stop.choices.is_empty() {
                        write!(out, "${{{number}:")?;
                        escape_default(stop.default, &mut out);
                    } else {
                        write!(out, "${{{number}|")?;
                        for (i, choice) in stop.choices.iter().enumerate() {
                            if i > 0 {
                                out.push(',');
                            }
                            escape_choice(choice, &mut out);
                        }
                        out.push('|');
                    }
                    out.push('}');
                }
                escape_text(stop.around.1, &mut out);
            }
        }
    }
    Ok(out)
}

/// What a snippet puts in the editor when every default is accepted: its fragment with the tab
/// stops filled in with their defaults.
///
/// # Errors
///
/// Fails when the template no longer holds the fragment or a word of it.
pub fn expansion(snippet: &Snippet) -> Result<String> {
    let text = fragment(snippet)?;
    expand(&text, snippet.stops, Mode::Defaults, snippet.name)
}

/// One entry of the `.code-snippets` file.
#[derive(Serialize)]
struct Entry {
    prefix: &'static str,
    scope: &'static str,
    body: Vec<String>,
    description: &'static str,
}

/// The `.code-snippets` file, rendered from the templates: deterministic JSON ending in a newline.
///
/// # Errors
///
/// Fails when a snippet's fragment or one of its words is no longer in its template, when a
/// placeholder is left without a tab stop, or when two snippets share a prefix.
pub fn render() -> Result<String> {
    let mut entries = BTreeMap::new();
    let mut prefixes = BTreeMap::new();
    for snippet in all() {
        if !snippet.prefix.starts_with(PREFIX) {
            bail!(
                "snippet {}: its prefix must start with `{PREFIX}`",
                snippet.name
            );
        }
        if let Some(other) = prefixes.insert(snippet.prefix, snippet.name) {
            bail!(
                "snippets {other} and {} share the prefix {}",
                snippet.name,
                snippet.prefix
            );
        }
        let text = fragment(snippet)?;
        let body = expand(&text, snippet.stops, Mode::Snippet, snippet.name)?;
        let entry = Entry {
            prefix: snippet.prefix,
            scope: snippet.scope,
            body: body.lines().map(str::to_string).collect(),
            description: snippet.description,
        };
        if entries.insert(snippet.name, entry).is_some() {
            bail!("two snippets are named {}", snippet.name);
        }
    }
    let mut json = serde_json::to_string_pretty(&entries)?;
    json.push('\n');
    Ok(json)
}

/// Whether `text` is a snippets file `make snippets` could have written: a JSON object whose
/// every snippet has a prefix that starts with `mk_`. A file with a snippet of the user's own, or
/// one that is not JSON (comments are allowed in a snippets file, which this does not read), is
/// not.
fn is_generated(text: &str) -> bool {
    let Ok(serde_json::Value::Object(entries)) = serde_json::from_str::<serde_json::Value>(text)
    else {
        return false;
    };
    entries.values().all(|entry| {
        entry
            .get("prefix")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|prefix| prefix.starts_with(PREFIX))
    })
}

/// Where the file goes: `out`, or with `vscode` the `.vscode` folder of the crate `cwd` is in.
fn target(cwd: &Path, out: Option<&Path>, vscode: bool) -> Result<PathBuf> {
    let dir = match (out, vscode) {
        (Some(out), false) => cwd.join(out),
        (None, true) => resolve_crate(cwd, None)?.join(".vscode"),
        _ => bail!(
            "name the folder with --out <dir>, or use --vscode for the crate's .vscode folder"
        ),
    };
    Ok(dir.join(FILE_NAME))
}

/// Write the snippets file, or with `check` compare it with the one on disk.
///
/// The file goes to `out`, or with `vscode` into the `.vscode` folder of the crate. A file that is
/// there already is replaced only when `make snippets` wrote it (every prefix starts with `mk_`)
/// or `force` is given: the user's own snippets are never overwritten by default.
///
/// # Errors
///
/// Fails when no target is named, a snippet no longer matches its template, a file of the user's
/// is in the way and `force` is not given, or the file cannot be written. With `check`, fails
/// when the file is missing or differs from a fresh render.
pub fn run(cwd: &Path, out: Option<&Path>, vscode: bool, check: bool, force: bool) -> Result<()> {
    let path = target(cwd, out, vscode)?;
    let fresh = render()?;
    let on_disk = fs::read_to_string(&path).ok();
    let count = all().len();
    let regenerate = format!(
        "metaphor make snippets {}",
        if vscode {
            "--vscode".to_string()
        } else {
            format!(
                "--out {}",
                path.parent().unwrap_or(Path::new(".")).display()
            )
        }
    );
    if check {
        return match on_disk {
            Some(text) if text == fresh => {
                println!("the {count} snippets in {} are current", path.display());
                Ok(())
            }
            Some(_) => bail!(
                "{} differs from a fresh render; run `{regenerate}`",
                path.display()
            ),
            None => bail!("{} is missing; run `{regenerate}`", path.display()),
        };
    }
    match on_disk {
        Some(text) if text == fresh => {
            println!("the {count} snippets in {} are current", path.display());
            return Ok(());
        }
        Some(text) if !force && !is_generated(&text) => bail!(
            "{} holds snippets that `make snippets` did not write, so it is left as it is; \
             move them to another file, or pass --force to replace it",
            path.display()
        ),
        _ => {}
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    }
    fs::write(&path, fresh).with_context(|| format!("writing {}", path.display()))?;
    println!("wrote {count} snippets to {}", path.display());
    Ok(())
}

#[cfg(test)]
#[path = "snippets_tests.rs"]
mod tests;

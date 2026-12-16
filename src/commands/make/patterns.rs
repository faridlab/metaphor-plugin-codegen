//! `make patterns`: one Markdown page per `make` command, rendered from the templates themselves.
//!
//! A page holds the pattern's hand-written intro (`PATTERN.md` beside the command's templates),
//! the exact command line, every file the command writes with sample names, and the steps `make`
//! prints. Because the files are rendered by the same code a user runs, a page cannot drift from
//! its template; `--check` fails when a committed page differs from a fresh render.

use anyhow::{bail, Context, Result};
use chrono::{TimeZone, Utc};
use clap::Parser;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use super::layout::Layout;
use super::plan::{follow_up, plan, PlannedFile};
use super::MakeAction;

/// One command line shown on a pattern's page.
pub struct Example {
    /// What the line shows (a heading on the page); empty for the only example.
    pub title: &'static str,
    /// The command as a person types it, without the `metaphor make` prefix.
    pub command: &'static str,
}

/// A `make` command's pattern page.
pub struct Pattern {
    /// The page's file stem and the command's name.
    pub slug: &'static str,
    /// The hand-written intro, from the command's `PATTERN.md`.
    pub intro: &'static str,
    /// The command lines rendered on the page.
    pub examples: &'static [Example],
}

macro_rules! intro {
    ($dir:literal) => {
        include_str!(concat!("../../templates/make/", $dir, "/PATTERN.md"))
    };
}

const fn one(command: &'static str) -> Example {
    Example { title: "", command }
}

const PATTERNS: &[Pattern] = &[
        Pattern {
            slug: "value-object",
            intro: intro!("value_object"),
            examples: &[one("value-object CartQuantity")],
        },
        Pattern {
            slug: "refusal",
            intro: intro!("refusal"),
            examples: &[one("refusal cart")],
        },
        Pattern {
            slug: "state-spec-support",
            intro: intro!("state_spec"),
            examples: &[one("state-spec-support")],
        },
        Pattern {
            slug: "spec",
            intro: intro!("specification"),
            examples: &[one("spec CartIsOpen")],
        },
        Pattern {
            slug: "event",
            intro: intro!("event"),
            examples: &[one("event CartCheckedOut --entity Cart")],
        },
        Pattern {
            slug: "aggregate",
            intro: intro!("aggregate"),
            examples: &[one("aggregate Cart")],
        },
        Pattern {
            slug: "service",
            intro: intro!("service"),
            examples: &[one("service PricingCalculator")],
        },
        Pattern {
            slug: "command",
            intro: intro!("command"),
            examples: &[one("command CheckOutCart --entity Cart")],
        },
        Pattern {
            slug: "query",
            intro: intro!("query"),
            examples: &[one("query ListCarts --entity Cart")],
        },
        Pattern {
            slug: "repository",
            intro: intro!("repository"),
            examples: &[one("repository Cart")],
        },
        Pattern {
            slug: "handler",
            intro: intro!("handler"),
            examples: &[
                Example {
                    title: "One route",
                    command: "handler cart",
                },
                Example {
                    title: "The five standard operations",
                    command: "handler cart --crud",
                },
                Example {
                    title: "Answering through the service's shared error helper",
                    command: "handler cart --error-helper crate::shared::error_response",
                },
            ],
        },
        Pattern {
            slug: "flow",
            intro: intro!("flow"),
            examples: &[one("flow cart --entity Cart --verb set_line")],
        },
        Pattern {
            slug: "consumer",
            intro: intro!("consumer"),
            examples: &[
                Example {
                    title: "Claiming the event in the inbox",
                    command: "consumer commission --event CartCheckedOut",
                },
                Example {
                    title: "Once-only by the effect's own natural key (session-scoped tenancy)",
                    command: "consumer commission --event CartCheckedOut --once-by uq_commissions_cart_payee",
                },
                Example {
                    title: "The same, answering with the crate's own DeliveryError",
                    command: "consumer payout --event CartCheckedOut --once-by uq_payouts_cart_payee --delivery-error crate::presentation::messaging",
                },
            ],
        },
        Pattern {
            slug: "migration",
            intro: intro!("migration"),
            examples: &[
                Example {
                    title: "A new table",
                    command: "migration create_carts --create carts",
                },
                Example {
                    title: "A new table behind a fence",
                    command: "migration create_carts --create sales.carts --rls org",
                },
                Example {
                    title: "Fence a table that exists",
                    command: "migration fence_notes --table notes --rls actor",
                },
            ],
        },
        Pattern {
            slug: "hook-rule",
            intro: intro!("hook_rule"),
            examples: &[
                Example {
                    title: "A rule in an existing hook file",
                    command: "hook-rule cart --id R1647 --name a_cart_line_needs_a_price --error-code item_not_priced --entity Cart",
                },
                Example {
                    title: "A rule in a new hook file",
                    command: "hook-rule delivery-note --id R1648 --name a_delivery_note_names_a_recipient --error-code recipient_missing --entity DeliveryNote --when create",
                },
            ],
        },
        Pattern {
            slug: "ext",
            intro: intro!("ext"),
            examples: &[
                Example {
                    title: "Beside a generated item file",
                    command: "ext src/application/service/order_service.rs",
                },
                Example {
                    title: "Beside a generated module file",
                    command: "ext src/domain/mod.rs",
                },
                Example {
                    title: "Beside a generated lib.rs",
                    command: "ext src/lib.rs",
                },
            ],
        },
];

/// Every pattern, in the order the index lists them.
#[must_use]
pub fn all() -> &'static [Pattern] {
    PATTERNS
}

#[derive(Parser)]
#[command(name = "make", no_binary_name = true)]
struct SampleLine {
    #[command(subcommand)]
    action: MakeAction,
}

/// The files the commands read, so that `ext`, `hook-rule` and the permission declaration have
/// something to extend. Paths are relative to the sample crate.
const FIXTURE: &[(&str, &str)] = &[
    (
        "src/shared/error_response.rs",
        "//! The error body every JSON handler answers with, kept in one place.\n",
    ),
    (
        "src/presentation/messaging/mod.rs",
        "//! The consumers' outcome type, kept in one place.\n",
    ),
    (
        "src/application/service/order_service.rs",
        "//! Generated by metaphor-schema. Do not edit manually.\n",
    ),
    (
        "src/domain/mod.rs",
        "//! Generated by metaphor-schema. Do not edit manually.\n",
    ),
    (
        "src/lib.rs",
        "//! Generated by metaphor-schema. Do not edit manually.\n",
    ),
    (
        "schema/hooks/cart.hook.yaml",
        "# Cart hooks\n\nmodule: sample-service\nversion: 2\n\nrules:\n  - id: R1646\n    name: a_cart_has_an_owner\n    entity: Cart\n    when: create\n    assert: \"a cart is made for one buyer\"\n    error_code: cart_owner_missing\n    enforced_by: \"src/domain/entities/cart.rs::check_owner\"\n    justification: \"Tested in src/domain/entities/cart_tests.rs.\"\n",
    ),
    (
        "schema/hooks/index.hook.yaml",
        "module: sample-service\nversion: 2\n\nimports:\n  - cart.hook.yaml\n",
    ),
    (
        "schema/models/index.model.yaml",
        "module: sample-service\nversion: 2\n\nimports:\n  - cart.model.yaml\n",
    ),
    ("migrations.manifest", "# Generated by scripts/gen-migration-manifest.sh\n"),
    ("scripts/gen-migration-manifest.sh", "#!/bin/sh\n"),
    ("scripts/rls_app_role.sql", "-- roles\n"),
];

fn lang(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("rs") => "rust",
        Some("sql") => "sql",
        Some("yaml") => "yaml",
        _ => "text",
    }
}

/// A code fence long enough that nothing inside it can close it.
fn fenced(language: &str, body: &str) -> String {
    let longest = body
        .lines()
        .map(|l| l.chars().take_while(|c| *c == '`').count())
        .max()
        .unwrap_or(0);
    let fence = "`".repeat(longest.max(2) + 1);
    format!("{fence}{language}\n{}{fence}\n", with_newline(body))
}

fn with_newline(text: &str) -> String {
    if text.ends_with('\n') {
        text.to_string()
    } else {
        format!("{text}\n")
    }
}

/// How a planned file is introduced on the page.
fn caption(file: &PlannedFile) -> String {
    let note = if file.replaces_existing {
        " (the file after the change)"
    } else if file.keep_existing {
        " (written only when the crate does not have it)"
    } else {
        ""
    };
    format!("**`{}`**{note}\n", file.path.display())
}

fn render_example(root: &Path, example: &Example) -> Result<String> {
    let words = example.command.split_whitespace();
    let parsed = SampleLine::try_parse_from(words)
        .with_context(|| format!("the sample `make {}` does not parse", example.command))?;
    let layout = Layout::new(root);
    let now = Utc
        .with_ymd_and_hms(2026, 1, 2, 3, 4, 5)
        .single()
        .context("a valid sample date")?;
    let files = plan(&parsed.action, &layout, now)?;
    let steps = follow_up(&parsed.action, &layout);
    let mut out = String::new();
    if !example.title.is_empty() {
        write!(out, "### {}\n\n", example.title)?;
    }
    out.push_str(&fenced(
        "bash",
        &format!("metaphor make {}", example.command),
    ));
    out.push_str("\nIt writes:\n\n");
    for file in &files {
        out.push_str(&caption(file));
        out.push('\n');
        out.push_str(&fenced(lang(&file.path), &file.content));
        out.push('\n');
    }
    if !steps.is_empty() {
        out.push_str("Then `make` prints what it leaves to you:\n\n");
        for step in &steps {
            writeln!(out, "- {step}")?;
        }
        out.push('\n');
    }
    Ok(out)
}

fn render_page(root: &Path, pattern: &Pattern) -> Result<String> {
    let mut page = pattern.intro.trim_end().to_string();
    page.push_str("\n\n## The command\n\n");
    page.push_str(
        "Every file below is rendered by `make patterns` from the command's own templates, with the sample names shown. Each new source file is declared in its folder's module file and, in a crate with generated code, added to `user_owned` in `metaphor.codegen.yaml`.\n\n",
    );
    for example in pattern.examples {
        page.push_str(&render_example(root, example)?);
    }
    Ok(page.trim_end().to_string() + "\n")
}

/// The title and the first sentence of "Use it when", for the index.
fn summary(intro: &str) -> (String, String) {
    let title = intro
        .lines()
        .next()
        .map_or("", |l| l.trim_start_matches('#').trim())
        .to_string();
    let use_it = intro
        .split("## Use it when")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .map_or("", str::trim);
    let first = use_it
        .split_inclusive(". ")
        .next()
        .map_or(use_it, str::trim)
        .to_string();
    (title, first)
}

fn render_index() -> Result<String> {
    let mut out = String::from(
        "# Patterns\n\nStart a change from a correct example. Each page below is rendered by `make patterns` from the command's own templates, so it cannot drift from what the command writes. Regenerate the pages with `make patterns --out <dir>` and check them with `--check`.\n\n| Pattern | Command | Use it when |\n|---|---|---|\n",
    );
    for pattern in all() {
        let (title, first) = summary(pattern.intro);
        writeln!(
            out,
            "| [{title}]({slug}.md) | `metaphor make {slug}` | {first} |",
            slug = pattern.slug
        )?;
    }
    out.push_str(
        "\nA fragment inside a file that exists (a refusal variant, a hook rule, a guarded route) is not a whole-file pattern, so it has no page. `make snippets` renders such fragments from the same templates as VS Code snippets: `make snippets --out <dir>` writes `metaphor.code-snippets`, `--vscode` writes it into the crate's `.vscode` folder, and `--check` fails when the file is out of date.\n",
    );
    Ok(out)
}

/// Every page, by file name: one per pattern and the index. Deterministic: fixed sample names,
/// a fixed time for migrations, and a fixed sample crate.
///
/// # Errors
///
/// Fails when a sample does not parse or cannot be planned.
pub fn render_pages() -> Result<BTreeMap<String, String>> {
    // Unique per call, so renders running side by side never share a sample crate.
    static CALLS: AtomicU64 = AtomicU64::new(0);
    let root = std::env::temp_dir().join(format!(
        "metaphor-patterns-{}-{}",
        std::process::id(),
        CALLS.fetch_add(1, Ordering::Relaxed)
    ));
    if root.exists() {
        fs::remove_dir_all(&root).with_context(|| format!("clearing {}", root.display()))?;
    }
    for (path, text) in FIXTURE {
        let target = root.join(path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&target, text)?;
    }
    let rendered = (|| {
        let mut pages = BTreeMap::new();
        for pattern in all() {
            pages.insert(format!("{}.md", pattern.slug), render_page(&root, pattern)?);
        }
        pages.insert("README.md".to_string(), render_index()?);
        Ok::<_, anyhow::Error>(pages)
    })();
    if let Err(error) = fs::remove_dir_all(&root) {
        eprintln!("could not remove {}: {error}", root.display());
    }
    rendered
}

/// Write the pages into `out`, or with `check` compare them with the files there.
///
/// # Errors
///
/// With `check`, fails naming every page that is missing, differs, or has no pattern behind it.
pub fn run(out: &Path, check: bool) -> Result<()> {
    let pages = render_pages()?;
    if !check {
        fs::create_dir_all(out).with_context(|| format!("creating {}", out.display()))?;
        for (name, text) in &pages {
            fs::write(out.join(name), text).with_context(|| format!("writing {name}"))?;
        }
        println!("wrote {} pages to {}", pages.len(), out.display());
        return Ok(());
    }
    let mut problems = Vec::new();
    for (name, text) in &pages {
        match fs::read_to_string(out.join(name)) {
            Ok(on_disk) if on_disk == *text => {}
            Ok(_) => problems.push(format!("{name}: differs from a fresh render")),
            Err(_) => problems.push(format!("{name}: missing")),
        }
    }
    if let Ok(entries) = fs::read_dir(out) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if Path::new(&name).extension().is_some_and(|e| e == "md") && !pages.contains_key(&name)
            {
                problems.push(format!("{name}: no pattern renders it"));
            }
        }
    }
    problems.sort();
    if problems.is_empty() {
        println!("the {} pages in {} are current", pages.len(), out.display());
        return Ok(());
    }
    bail!(
        "pattern pages are out of date; run `metaphor make patterns --out {}`:\n  {}",
        out.display(),
        problems.join("\n  ")
    )
}

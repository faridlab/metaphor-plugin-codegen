//! The `make` templates must not teach a rule violation.
//!
//! Every command is planned with sample names (the same code path a user runs), the output is
//! checked against the house Rust rules, and any template that is not embedded, or is never
//! rendered, fails too. It is fast and needs only `rustfmt`, which ships with the toolchain.
//! Compiling the output against the real crates is a separate, ignored test in
//! `template_compile.rs`.

use chrono::{TimeZone, Utc};
use metaphor_codegen::commands::make::{all_templates, plan, Layout, MakeAction, PlannedFile};
use regex::Regex;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap_or_else(|e| panic!("bad pattern {pattern}: {e}"))
}

// ---------------------------------------------------------------------------------------------
// Every command, with sample names
// ---------------------------------------------------------------------------------------------

/// The shared error helper module the sample crate carries (see `write_fixture`).
const ERROR_HELPER: &str = "crate::shared::error_response";

/// The natural key the sample natural-key consumers state.
const ONCE_BY: &str = "uq_widgets_order_payee";

/// The module that holds the sample crate's `DeliveryError` (see `write_fixture`).
const DELIVERY_ERROR: &str = "crate::presentation::messaging";

/// Every command that writes files, for one sample name pair. Two pairs run: a one-word and a
/// two-word name, because a template can be right for `Widget` and wrong for `WidgetLine`.
fn sample_actions(name: &str, entity: &str) -> Vec<MakeAction> {
    let n = || name.to_string();
    let e = || entity.to_string();
    vec![
        MakeAction::Command {
            name: format!("Create{name}"),
            module: None,
            entity: e(),
        },
        MakeAction::Query {
            name: format!("Get{name}"),
            module: None,
            entity: e(),
        },
        MakeAction::Repository {
            name: n(),
            module: None,
            database: "postgres".to_string(),
        },
        MakeAction::Handler {
            name: n(),
            module: None,
            crud: false,
            error_helper: None,
        },
        MakeAction::Handler {
            name: n(),
            module: None,
            crud: true,
            error_helper: None,
        },
        MakeAction::Handler {
            name: n(),
            module: None,
            crud: false,
            error_helper: Some(ERROR_HELPER.to_string()),
        },
        MakeAction::Handler {
            name: n(),
            module: None,
            crud: true,
            error_helper: Some(ERROR_HELPER.to_string()),
        },
        MakeAction::Aggregate {
            name: n(),
            module: None,
        },
        MakeAction::Refusal {
            name: n(),
            module: None,
        },
    ]
    .into_iter()
    .chain(shape_actions(name, entity))
    .collect()
}

/// The shapes that read the disk or write more than one layer: `ext`, `hook-rule`, `flow` and the like.
fn shape_actions(name: &str, entity: &str) -> Vec<MakeAction> {
    vec![
        MakeAction::StateSpecSupport { module: None },
        MakeAction::Ext {
            path: "src/application/service/order_service.rs".to_string(),
            module: None,
            declarations: false,
        },
        MakeAction::Ext {
            path: "src/domain/mod.rs".to_string(),
            module: None,
            declarations: false,
        },
        MakeAction::Ext {
            path: "src/lib.rs".to_string(),
            module: None,
            declarations: false,
        },
        MakeAction::Ext {
            path: "src/lib.rs".to_string(),
            module: None,
            declarations: true,
        },
    ]
    .into_iter()
    .chain(natural_key_consumers(name))
    .chain(disk_actions(name, entity))
    .collect()
}

/// The commands that read or edit files on disk: `hook-rule`, `migration --rls` and the like.
fn disk_actions(name: &str, entity: &str) -> Vec<MakeAction> {
    let n = || name.to_string();
    let e = || entity.to_string();
    vec![
        MakeAction::HookRule {
            file_stem: "widget".to_string(),
            module: None,
            id: "R9001".to_string(),
            name: "a_widget_line_needs_a_price".to_string(),
            error_code: "item_not_priced".to_string(),
            entity: None,
            when: "update".to_string(),
        },
        MakeAction::HookRule {
            file_stem: "existing".to_string(),
            module: None,
            id: "R9002".to_string(),
            name: "a_widget_may_not_be_archived_twice".to_string(),
            error_code: "widget_archived".to_string(),
            entity: Some("Widget".to_string()),
            when: "delete".to_string(),
        },
        MakeAction::Consumer {
            name: n(),
            module: None,
            event: format!("{name}Created"),
            once_by: None,
            delivery_error: None,
        },
        MakeAction::Flow {
            name: n(),
            module: None,
            entity: e(),
            verb: "set_line".to_string(),
        },
        MakeAction::Service {
            name: format!("{name}Checker"),
            module: None,
        },
        MakeAction::Event {
            name: format!("{name}Created"),
            module: None,
            entity: Some(e()),
        },
        MakeAction::Event {
            name: format!("{name}Archived"),
            module: None,
            entity: None,
        },
        MakeAction::Migration {
            name: "change".to_string(),
            module: None,
            create: None,
            table: None,
            rls: None,
        },
        MakeAction::Migration {
            name: "create_things".to_string(),
            module: None,
            create: Some(e()),
            table: None,
            rls: None,
        },
        MakeAction::Migration {
            name: "alter_things".to_string(),
            module: None,
            create: None,
            table: Some(e()),
            rls: None,
        },
        MakeAction::Migration {
            name: "fence_things".to_string(),
            module: None,
            create: Some(entity.to_string()),
            table: None,
            rls: Some("org".to_string()),
        },
        MakeAction::Migration {
            name: "fence_company_things".to_string(),
            module: None,
            create: Some(format!("sales.{entity}")),
            table: None,
            rls: Some("company".to_string()),
        },
        MakeAction::Migration {
            name: "fence_existing".to_string(),
            module: None,
            create: None,
            table: Some(entity.to_string()),
            rls: Some("actor".to_string()),
        },
        MakeAction::ValueObject {
            name: format!("{name}Code"),
            module: None,
        },
        MakeAction::Specification {
            name: format!("{name}IsActive"),
            module: None,
        },
    ]
}

/// The natural-key consumer, with the `DeliveryError` written for the crate and with one it names.
fn natural_key_consumers(name: &str) -> Vec<MakeAction> {
    [None, Some(DELIVERY_ERROR.to_string())]
        .into_iter()
        .map(|delivery_error| MakeAction::Consumer {
            name: name.to_string(),
            module: None,
            event: format!("{name}Created"),
            once_by: Some(ONCE_BY.to_string()),
            delivery_error,
        })
        .collect()
}

/// A crate with generated files, for the commands that read the disk (`ext`).
fn write_fixture(root: &Path) {
    let banner = "//! Generated by metaphor-schema. Do not edit manually.\n\npub mod a;\n";
    for path in [
        "src/application/service/order_service.rs",
        "src/domain/mod.rs",
        "src/lib.rs",
    ] {
        let target = root.join(path);
        fs::create_dir_all(target.parent().expect("a parent")).expect("create dirs");
        fs::write(target, banner).expect("write a generated file");
    }
    let outcome = root.join("src/presentation/messaging/mod.rs");
    fs::create_dir_all(outcome.parent().expect("a parent")).expect("create the messaging folder");
    fs::write(outcome, "//! The consumers' outcome type.\n").expect("write the messaging module");
    let helper = root.join("src/shared/error_response.rs");
    fs::create_dir_all(helper.parent().expect("a parent")).expect("create the shared folder");
    fs::write(helper, "//! The shared error body.\n").expect("write the error helper");
    fs::create_dir_all(root.join("schema/models")).expect("create the models folder");
    fs::write(
        root.join("schema/models/index.model.yaml"),
        "module: sample\nversion: 2\n\nauthorization:\n  permissions:\n    employee: [read_confidential]\n\nimports:\n  - a.model.yaml\n",
    )
    .expect("write the model index");
    fs::create_dir_all(root.join("schema/hooks")).expect("create the hooks folder");
    fs::write(root.join("schema/hooks/existing.hook.yaml"), HOOK_FIXTURE)
        .expect("write a hook file");
    fs::write(
        root.join("schema/hooks/index.hook.yaml"),
        "module: sample\nversion: 2\n\nimports:\n  - existing.hook.yaml\n",
    )
    .expect("write the hook index");
}

const HOOK_FIXTURE: &str = "\
# An existing hook file.
module: sample
version: 2

rules:
  - id: R1
    name: a_widget_needs_a_name
    entity: Widget
    when: create
    assert: \"a widget is refused without a name\"
    error_code: widget_name_missing
    enforced_by: \"src/widget.rs::check\"
    justification: \"Tested in src/widget_tests.rs.\"

state_machines: []
";

/// What each command writes, one set per command and sample name, so the files of one command
/// (a source file and its tests) are checked together and two commands that write the same path
/// (`handler` and `handler --crud`) never hide each other.
fn render_all() -> Vec<Vec<PlannedFile>> {
    let root = tempfile::tempdir().expect("a temp dir");
    write_fixture(root.path());
    let layout = Layout::new(root.path());
    let now = Utc
        .with_ymd_and_hms(2026, 1, 2, 3, 4, 5)
        .single()
        .expect("a valid date");
    let mut sets = Vec::new();
    for (name, entity) in [("Widget", "Widget"), ("WidgetLine", "WidgetLine")] {
        for action in sample_actions(name, entity) {
            sets.push(plan(&action, &layout, now).unwrap_or_else(|e| panic!("{action:?}: {e}")));
        }
    }
    sets
}

// ---------------------------------------------------------------------------------------------
// Reading Rust the way the house guards do
// ---------------------------------------------------------------------------------------------

static STRING_OPEN: LazyLock<Regex> = LazyLock::new(|| re(r#"^(?:b|c)?r(#*)"|^(?:b|c)?""#));
static CHAR_LITERAL: LazyLock<Regex> =
    LazyLock::new(|| re(r"^b?'(\\(u\{[0-9a-fA-F_]*\}|x[0-9a-fA-F]{2}|.)|[^\\'\n])'"));

/// `src` with comments blanked, and strings too when `strings` is true (newlines kept), so a
/// word in prose or in a message never counts as code.
fn blank(src: &str, strings: bool) -> String {
    let b = src.as_bytes();
    let mut out = src.as_bytes().to_vec();
    let mut i = 0;
    let clear = |out: &mut Vec<u8>, from: usize, to: usize| {
        for byte in out.iter_mut().take(to.min(b.len())).skip(from) {
            if *byte != b'\n' {
                *byte = b' ';
            }
        }
    };
    while i < b.len() {
        let rest = &src[i..];
        if rest.starts_with("//") {
            let end = rest.find('\n').map_or(b.len(), |n| i + n);
            clear(&mut out, i, end);
            i = end;
        } else if rest.starts_with("/*") {
            let (mut depth, mut j) = (1, i + 2);
            while j < b.len() && depth > 0 {
                if src[j..].starts_with("/*") {
                    depth += 1;
                    j += 2;
                } else if src[j..].starts_with("*/") {
                    depth -= 1;
                    j += 2;
                } else {
                    j += 1;
                }
            }
            clear(&mut out, i, j);
            i = j;
        } else if let Some(m) = STRING_OPEN
            .captures(rest)
            .filter(|_| i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_'))
        {
            let open = m.get(0).map_or(1, |g| g.end());
            let end = if let Some(hashes) = m.get(1) {
                let closing = format!("\"{}", hashes.as_str());
                rest[open..]
                    .find(&closing)
                    .map_or(b.len(), |n| i + open + n + closing.len())
            } else {
                let mut j = i + open;
                while j < b.len() && b[j] != b'"' {
                    j += if b[j] == b'\\' { 2 } else { 1 };
                }
                (j + 1).min(b.len())
            };
            if strings {
                clear(&mut out, i, end);
            }
            i = end;
        } else if let Some(m) = CHAR_LITERAL.find(rest) {
            if strings {
                clear(&mut out, i, i + m.end());
            }
            i += m.end();
        } else {
            i += 1;
        }
    }
    String::from_utf8(out).expect("blanking keeps UTF-8 boundaries")
}

// ---------------------------------------------------------------------------------------------
// The rules
// ---------------------------------------------------------------------------------------------

struct Found(Vec<String>);

impl Found {
    fn add(&mut self, file: &PlannedFile, rule: &str, detail: impl std::fmt::Display) {
        self.0
            .push(format!("{}  [{rule}]  {detail}", file.path.display()));
    }
}

fn is_rust(f: &PlannedFile) -> bool {
    f.path.extension().is_some_and(|e| e == "rs")
}

/// A test file, or test support: a `*_test_support.rs` module is declared under `#[cfg(test)]`
/// (the conformance test checks the line `make` registers), so it is test code, and a panic is
/// how it fails the test that called it.
fn is_test_file(f: &PlannedFile) -> bool {
    let path = f.path.to_string_lossy();
    let support = path.ends_with("_test_support.rs")
        && f.registers.iter().any(|r| r.contains("#[cfg(test)]"));
    path.ends_with("_tests.rs") || support
}

fn in_layer(f: &PlannedFile, layers: &[&str]) -> bool {
    let p = f.path.to_string_lossy();
    layers.iter().any(|l| p.starts_with(l))
}

fn hits(pattern: &Regex, text: &str) -> Vec<String> {
    pattern
        .find_iter(text)
        .map(|m| m.as_str().trim().to_string())
        .collect()
}

fn check_everywhere(f: &PlannedFile, found: &mut Found) {
    if f.content.contains("{{") {
        found.add(f, "placeholder", "an unreplaced {{...}} marker is left");
    }
    // A rule id is data the user passed in, not session jargon.
    let ids = if f.path.extension().is_some_and(|e| e == "yaml") {
        ""
    } else {
        r"|\bR\d{4}\b"
    };
    let jargon = Regex::new(&format!(
        r"(?i)\b(reelay|serpa|bersihir|logia|etalase)\b|\bTODO\b|\bFIXME\b|\bwave\s*\d|\bH-\d|\bW\d\s*P\d|\bphase\s*\d|\bDIT\s*#?\d|generated\s+by\s+(metaphor|backbone){ids}"
    ))
    .expect("a valid pattern");
    for hit in hits(&jargon, &f.content) {
        found.add(
            f,
            "neutral",
            format!("product name, session jargon or generator banner: {hit}"),
        );
    }
}

fn check_sql(f: &PlannedFile, all: &[PlannedFile], found: &mut Found) {
    let name = f.path.to_string_lossy().into_owned();
    if let Some(stem) = name.strip_suffix(".up.sql") {
        let down = all
            .iter()
            .find(|o| o.path.to_string_lossy() == format!("{stem}.down.sql"));
        let Some(down) = down else {
            found.add(f, "migration", "an up migration without its down file");
            return;
        };
        check_migration_pair(f, down, found);
    }
}

/// The down file undoes what the up file made, and a fenced table is fenced for real.
fn check_migration_pair(up: &PlannedFile, down: &PlannedFile, found: &mut Found) {
    let (u, d) = (&up.content, &down.content);
    let table_dropped = d.contains("DROP TABLE");
    for cap in re(r"CREATE TABLE IF NOT EXISTS\s+([\w.]+)").captures_iter(u) {
        if !d.contains(&format!("DROP TABLE IF EXISTS {}", &cap[1])) {
            found.add(
                down,
                "migration",
                format!("does not drop the table {} the up file creates", &cap[1]),
            );
        }
    }
    for cap in re(r"CREATE POLICY\s+(\w+)").captures_iter(u) {
        if !d.contains(&format!("DROP POLICY IF EXISTS {}", &cap[1])) {
            found.add(
                down,
                "migration",
                format!("does not drop the policy {}", &cap[1]),
            );
        }
    }
    for cap in re(r"CREATE (?:UNIQUE )?INDEX IF NOT EXISTS\s+(\w+)").captures_iter(u) {
        if !table_dropped && !d.contains(&cap[1]) {
            found.add(
                down,
                "migration",
                format!("does not drop the index {}", &cap[1]),
            );
        }
    }
    for cap in re(r"CREATE TRIGGER\s+(\w+)").captures_iter(u) {
        if !d.contains(&format!("DROP TRIGGER IF EXISTS {}", &cap[1])) && !table_dropped {
            found.add(
                down,
                "migration",
                format!("does not drop the trigger {}", &cap[1]),
            );
        }
    }
    if u.contains("POLICY") || up.template.contains("rls_") {
        // A policy with no ENABLE and FORCE guards nothing, and one with no WITH CHECK lets a
        // write put a row outside the fence.
        for needed in [
            "ENABLE ROW LEVEL SECURITY",
            "FORCE ROW LEVEL SECURITY",
            "USING (",
            "WITH CHECK (",
        ] {
            if !u.contains(needed) {
                found.add(up, "rls", format!("a fenced table needs `{needed}`"));
            }
        }
        if !re(r"current_setting\('app\.[a-z_]+', true\)").is_match(u) {
            found.add(up, "rls", "the fence must read a request setting with current_setting(..., true), so it fails closed");
        }
        if !table_dropped && !d.contains("DISABLE ROW LEVEL SECURITY") {
            found.add(
                down,
                "rls",
                "the down file must turn row-level security off again when it keeps the table",
            );
        }
    }
}

/// The permissions a command's guarded routes name must be declared in the schema's vocabulary,
/// or `schema doctor` reports the route.
fn check_permissions_declared(files: &[PlannedFile], found: &mut Found) {
    let literal = re(r#""([a-z0-9_]+):([a-z0-9_]+)""#);
    let index = files
        .iter()
        .find(|f| f.path.to_string_lossy().ends_with("index.model.yaml"));
    for f in files
        .iter()
        .filter(|f| in_layer(f, &["src/presentation/"]) && !is_test_file(f))
    {
        for cap in re(r#"guarded\(\s*[a-z]+\([a-z]+\),\s*"[^"]+""#).find_iter(&f.content) {
            let Some(perm) = literal.captures(cap.as_str()) else {
                continue;
            };
            let declared = index.is_some_and(|i| {
                i.content.lines().any(|l| {
                    l.trim_start().starts_with(&format!("{}: [", &perm[1]))
                        && l.split(['[', ']', ',']).any(|a| a.trim() == &perm[2])
                })
            });
            if !declared {
                found.add(
                    f,
                    "guard",
                    format!(
                        "guards with `{}:{}`, which no authorization.permissions entry declares",
                        &perm[1], &perm[2]
                    ),
                );
            }
        }
    }
}

/// A hook rule: every key the house ledger reads is there, and a new file has its header keys.
fn check_yaml(f: &PlannedFile, found: &mut Found) {
    let text = &f.content;
    if f.path.to_string_lossy().ends_with("index.model.yaml") {
        for key in ["authorization:", "  permissions:"] {
            if !text.lines().any(|l| l.starts_with(key)) {
                found.add(
                    f,
                    "yaml",
                    format!("the model index has no `{}`", key.trim()),
                );
            }
        }
        return;
    }
    if f.path.to_string_lossy().ends_with("index.hook.yaml") {
        if !text.contains("imports:") {
            found.add(f, "yaml", "the hook index lost its imports list");
        }
        return;
    }
    for key in ["module:", "version: 2", "rules:"] {
        if !text.lines().any(|l| l.starts_with(key)) {
            found.add(f, "yaml", format!("the hook file has no top-level `{key}`"));
        }
    }
    let rules: Vec<&str> = text
        .lines()
        .filter(|l| l.trim_start().starts_with("- id: "))
        .collect();
    if rules.is_empty() {
        found.add(f, "yaml", "no rule was written");
    }
    // The last rule is the one just written: it must carry every key the ledger needs.
    let tail = text.rsplit("- id: ").next().unwrap_or_default();
    for key in [
        "name:",
        "entity:",
        "when:",
        "assert:",
        "error_code:",
        "enforced_by:",
        "justification:",
    ] {
        if !tail.lines().any(|l| l.trim_start().starts_with(key)) {
            found.add(f, "yaml", format!("the new rule has no `{key}`"));
        }
    }
    let name = tail
        .lines()
        .find_map(|l| l.trim_start().strip_prefix("name: "))
        .unwrap_or_default();
    if name.split('_').count() < 3
        || name
            .chars()
            .any(|c| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'))
    {
        found.add(
            f,
            "yaml",
            format!("the rule name `{name}` is not a snake_case sentence"),
        );
    }
}

fn check_rust(f: &PlannedFile, all: &[PlannedFile], found: &mut Found) {
    let code = blank(&f.content, true);
    let no_comments = blank(&f.content, false);
    let test_file = is_test_file(f);

    // The file explains itself.
    // A `mod.ext.rs` is included in the middle of its generated module, where an inner doc comment
    // is not allowed; it opens with a plain comment instead.
    let included = f.path.ends_with("mod.ext.rs");
    if !test_file && !included && !f.content.trim_start().starts_with("//!") {
        found.add(
            f,
            "docs",
            "the file does not open with a `//!` module comment",
        );
    }

    // Typed errors, never anyhow (NS03); a pure core does no I/O, clock or env (NS06).
    check_no_unguarded_marker(f, found);
    // `lib.ext.rs` answers the generated build with `anyhow::Result`, as ADR-0031 fixes it.
    if code.contains("anyhow") && !f.path.ends_with("lib.ext.rs") {
        found.add(f, "NS03", "uses anyhow; a typed error is required");
    }
    if in_layer(f, &["src/domain/", "src/application/"]) && !test_file {
        let effects = re(
            r"\b(?:Utc|Local|SystemTime|Instant)\s*::\s*now\s*\(|(?:^|[^\w:])(?:::)?(?:sqlx|axum|reqwest)\s*::|\buse\s+(?:sqlx|axum|reqwest)\b|\bstd\s*::\s*env\b",
        );
        for hit in hits(&effects, &code) {
            found.add(
                f,
                "NS06",
                format!("domain/application code reaches an effect: {hit}"),
            );
        }
    }

    // Never panic on input (NS02), never swallow a failure (NS03).
    if !test_file {
        let panics = re(
            r"\.unwrap\(\)|\.expect\(|\bpanic!|\btodo!|\bunimplemented!|\bdbg!|\bunwrap_or_default\b|\blet\s+_\s*=",
        );
        for hit in hits(&panics, &code) {
            found.add(f, "NS02/NS03", format!("`{hit}` outside a test file"));
        }
    }

    // No lossy numeric `as` casts: convert with try_from or from.
    let casts = re(r"\bas\s+(?:u8|u16|u32|u64|u128|usize|i8|i16|i32|i64|i128|isize|f32|f64)\b");
    for hit in hits(&casts, &code) {
        found.add(f, "casts", format!("`{hit}`: use From or try_from"));
    }

    // Every #[allow] says why (NS12).
    let allow = re(r"#!?\[allow\([^\]]*\)\]");
    for hit in hits(&allow, &no_comments) {
        if !hit.contains("reason") {
            found.add(f, "NS12", format!("{hit} has no reason"));
        }
    }

    // Tests live in a sibling file, wired with #[path]; never an inline `mod tests { }`.
    let inline =
        re(r"#\s*\[\s*cfg\s*\(\s*test\s*\)\s*\]\s*(?:#\s*\[[^\]]*\]\s*)*(?:pub\s+)?mod\s+\w+\s*\{");
    if inline.is_match(&code) {
        found.add(
            f,
            "tests",
            "an inline `#[cfg(test)] mod tests { }`; tests go in a sibling `_tests.rs` file",
        );
    }
    let wired = re(r#"#\[cfg\(test\)\]\s*#\[path\s*=\s*"([^"]+)"\]\s*mod\s+tests;"#);
    for cap in wired.captures_iter(&f.content) {
        let sibling = f.path.with_file_name(&cap[1]);
        if !all.iter().any(|o| o.path == sibling) {
            found.add(
                f,
                "tests",
                format!("declares {} but make does not write it", &cap[1]),
            );
        }
        let stem = f
            .path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        if cap[1] != format!("{stem}_tests.rs") {
            found.add(
                f,
                "tests",
                format!("the test file is {}, expected {stem}_tests.rs", &cap[1]),
            );
        }
    }

    // A public error enum implements Display and std::error::Error by hand or with thiserror,
    // so what the template generates compiles in a crate with no error library.
    let error_enum = re(r"pub\s+enum\s+(\w*Error)\b");
    for cap in error_enum.captures_iter(&code) {
        let name = &cap[1];
        let display = Regex::new(&format!(r"Display\s+for\s+{name}\b")).expect("valid");
        let error = Regex::new(&format!(r"Error\s+for\s+{name}\b")).expect("valid");
        if !(display.is_match(&code) && error.is_match(&code)) {
            found.add(
                f,
                "NS03",
                format!("{name} lacks `impl Display` or `impl std::error::Error`"),
            );
        }
    }

    if !test_file {
        check_docs(f, &no_comments_keep_docs(&f.content), found);
    }
}

/// The lines of a file with `//` comments dropped but `///` doc lines kept.
fn no_comments_keep_docs(src: &str) -> Vec<String> {
    src.lines().map(str::to_string).collect()
}

fn check_docs(f: &PlannedFile, lines: &[String], found: &mut Found) {
    let item = re(
        r"^(?:pub(?:\s*\([^)]*\))?\s+)(?:(?:async|const|unsafe)\s+)*(fn|struct|enum|trait|type|const|static|mod)\s+(\w+)",
    );
    let public_field = re(r"^\s{4}pub\s+\w+\s*:");
    let trait_fn = re(r"^\s{4}(?:async\s+)?fn\s+(\w+)");
    let variant = re(r"^\s{4}[A-Z]\w*\s*(?:[({,]|$)");
    let returns_result = re(r"->\s*\w*Result\s*<");
    let mut in_pub_trait = false;
    let mut in_pub_enum = false;
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        let top = !line.starts_with(' ');
        if top && (trimmed.starts_with('}') || trimmed.is_empty()) {
            in_pub_trait = false;
            in_pub_enum = false;
        }
        let mut needs_doc: Option<String> = None;
        let mut fn_like = false;
        if top {
            if let Some(cap) = item.captures(line) {
                if &cap[1] != "mod" {
                    needs_doc = Some(format!("{} {}", &cap[1], &cap[2]));
                    fn_like = &cap[1] == "fn";
                }
                in_pub_trait = &cap[1] == "trait";
                in_pub_enum = &cap[1] == "enum";
            }
        } else if public_field.is_match(line) {
            needs_doc = Some(format!(
                "field `{}`",
                trimmed.split(':').next().unwrap_or(trimmed)
            ));
        } else if in_pub_trait {
            if let Some(cap) = trait_fn.captures(line) {
                needs_doc = Some(format!("trait method {}", &cap[1]));
                fn_like = true;
            }
        } else if in_pub_enum && variant.is_match(line) {
            needs_doc = Some(format!("variant `{}`", trimmed.trim_end_matches(',')));
        }
        let Some(what) = needs_doc else { continue };
        // Walk up over attributes to the doc block.
        let mut j = i;
        let mut doc: Vec<&str> = Vec::new();
        while j > 0 {
            let above = lines[j - 1].trim_start();
            if above.starts_with("#[") && doc.is_empty() {
                j -= 1;
            } else if above.starts_with("///") {
                doc.push(above);
                j -= 1;
            } else {
                break;
            }
        }
        if doc.is_empty() {
            found.add(
                f,
                "NS08",
                format!("public {what} has no doc comment (line {})", i + 1),
            );
        } else if fn_like {
            let mut signature = String::new();
            for l in &lines[i..] {
                signature.push_str(l);
                if l.contains('{') || l.trim_end().ends_with(';') {
                    break;
                }
            }
            if returns_result.is_match(&signature) && !doc.iter().any(|d| d.contains("# Errors")) {
                found.add(f, "NS08", format!("public {what} returns a Result but its docs have no `# Errors` section (line {})", i + 1));
            }
        }
    }
}

fn check_infrastructure(f: &PlannedFile, found: &mut Found) {
    if !in_layer(f, &["src/infrastructure/"]) || is_test_file(f) {
        return;
    }
    let code = blank(&f.content, true);
    if !re(r"sqlx\s*::\s*query").is_match(&code) {
        return;
    }
    let uses_scoped = [
        "fetch_optional_row_scoped",
        "fetch_all_rows_scoped",
        "execute_scoped",
    ]
    .iter()
    .filter(|helper| code.contains(**helper))
    .count();
    if !code.contains("backbone_orm::org_scope") || uses_scoped == 0 {
        found.add(f, "tenancy", "a Postgres repository must run its queries through backbone_orm::org_scope's scoped helpers");
    }
    let direct = re(
        r"\.(?:fetch_one|fetch_all|fetch_optional|fetch|execute)\s*\(\s*&?\s*(?:\*\s*)?(?:self\s*\.\s*)?pool\b|sqlx\s*::\s*query(?:_as|_scalar)?!",
    );
    for hit in hits(&direct, &code) {
        found.add(
            f,
            "tenancy",
            format!("a query that bypasses the org-fenced helpers: {hit}"),
        );
    }
}

fn check_handler(f: &PlannedFile, found: &mut Found) {
    if !in_layer(f, &["src/presentation/"]) || is_test_file(f) {
        return;
    }
    for status in ["BAD_REQUEST", "CONFLICT", "NOT_FOUND"] {
        if !f.content.contains(&format!("StatusCode::{status}")) {
            found.add(f, "handler", format!("the error mapping lacks {status}: bad input is 400, a refusing state is 409, outside the caller's scope is 404"));
        }
    }
    if f.content.contains(&format!("use {ERROR_HELPER}::")) {
        check_shared_error_helper(f, found);
    } else if !f.content.contains("\"code\"") {
        found.add(f, "handler", "the error body has no stable `code`");
    }
    check_routes_guarded(f, found);
}

/// A handler told to answer through the service's shared error helper must hold no error body of
/// its own: the service's boundary ratchet counts a private `fn error_response..` and a
/// hand-built `json!({"error": ..})` outside the helper's file, and the whole point of the option
/// is that a fresh scaffold adds to neither count. It must also really call the helper, passing
/// the stable `code` and the field at fault.
fn check_shared_error_helper(f: &PlannedFile, found: &mut Found) {
    let code = blank(&f.content, false);
    let private_fn = re(r"\bfn\s+error_\w*");
    for hit in hits(&private_fn, &code) {
        found.add(
            f,
            "error-helper",
            format!("a private error function beside the shared helper: {hit}"),
        );
    }
    let hand_built = re(r#"\bjson!\s*[({\[]\s*\{\s*"error"\s*:|\br#+"\s*\{\s*"error"\s*:"#);
    for hit in hits(&hand_built, &blank(&f.content, false)) {
        found.add(
            f,
            "error-helper",
            format!("a hand-built error body beside the shared helper: {hit}"),
        );
    }
    if !code.contains("error_response(status, code, message)") {
        found.add(f, "error-helper", "the refusal is not answered through `error_response` with the status, the stable code and the message");
    }
    if !code.contains("error_response_with(") || !code.contains("\"field\"") {
        found.add(
            f,
            "error-helper",
            "a bad-input refusal does not carry its field through `error_response_with`",
        );
    }
}

/// Every `.route(` call wraps its handler in `guarded(route, "<resource>:<action>")`, with a
/// permission named `<resource>:<action>`, so a generated route is closed until it is granted.
fn check_routes_guarded(f: &PlannedFile, found: &mut Found) {
    let code = blank(&f.content, false);
    let literal = re(r#""[a-z0-9_]+:[a-z0-9_]+""#);
    let mut routes = 0;
    for m in code.match_indices(".route(") {
        routes += 1;
        let open = m.0 + m.1.len() - 1;
        let mut depth = 0_usize;
        let mut end = code.len();
        for (i, c) in code[open..].char_indices() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = open + i + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        let call = &code[open..end];
        if !call.contains("guarded(") || !literal.is_match(call) {
            found.add(
                f,
                "guard",
                format!(
                    "a route is not wrapped in guarded(route, \"<resource>:<action>\"): {}",
                    call.split_whitespace().collect::<Vec<_>>().join(" ")
                ),
            );
        }
    }
    if routes == 0 {
        found.add(
            f,
            "guard",
            "a presentation file with no `.route(` call to check",
        );
    }
}

/// A generated file never opens a route: `// unguarded: <why>` is a deliberate hand act. Doc
/// comments may mention it.
fn check_no_unguarded_marker(f: &PlannedFile, found: &mut Found) {
    let marker = re(r"//\s*unguarded");
    for line in f.content.lines() {
        let doc = line.trim_start().starts_with("//!") || line.trim_start().starts_with("///");
        if !doc && marker.is_match(line) {
            found.add(
                f,
                "guard",
                format!("emits an unguarded marker: {}", line.trim()),
            );
        }
    }
}

fn check_rustfmt(files: &[PlannedFile], found: &mut Found) {
    let root = tempfile::tempdir().expect("a temp dir");
    for f in files {
        let target = root.path().join(&f.path);
        fs::create_dir_all(target.parent().expect("a parent")).expect("create dirs");
        fs::write(&target, &f.content).expect("write");
    }
    for f in files.iter().filter(|f| is_rust(f)) {
        let out = Command::new("rustfmt")
            .args(["--edition", "2021", "--emit", "stdout"])
            .arg(root.path().join(&f.path))
            .output()
            .expect("rustfmt must be installed (it ships with the Rust toolchain)");
        if !out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout).to_string()
                + &String::from_utf8_lossy(&out.stderr);
            let first: Vec<&str> = text
                .lines()
                .filter(|l| !l.trim().is_empty())
                .take(6)
                .collect();
            found.add(f, "parse", format!("does not parse: {}", first.join(" | ")));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The tests
// ---------------------------------------------------------------------------------------------

fn templates_on_disk() -> BTreeSet<String> {
    fn walk(dir: &Path, base: &Path, out: &mut BTreeSet<String>) {
        for entry in fs::read_dir(dir)
            .expect("read the template folder")
            .flatten()
        {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, base, out);
            } else if let Ok(rel) = path.strip_prefix(base) {
                // The pattern intros are documentation, not templates; make_patterns.rs checks them.
                if path.file_name().is_some_and(|n| n == "PATTERN.md") {
                    continue;
                }
                out.insert(rel.to_string_lossy().into_owned());
            }
        }
    }
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/templates/make");
    let mut out = BTreeSet::new();
    walk(&base, &base, &mut out);
    out
}

#[test]
fn every_template_file_is_embedded_and_rendered() {
    let on_disk = templates_on_disk();
    let embedded: BTreeSet<String> = all_templates().iter().map(|t| t.id.to_string()).collect();
    let rendered: BTreeSet<String> = render_all()
        .iter()
        .flatten()
        .map(|f| f.template.to_string())
        .collect();
    let mut problems = Vec::new();
    for id in on_disk.difference(&embedded) {
        problems.push(format!("{id}: a template file that make never embeds"));
    }
    for id in embedded.difference(&on_disk) {
        problems.push(format!("{id}: embedded but the file is gone"));
    }
    for id in embedded.difference(&rendered) {
        problems.push(format!(
            "{id}: embedded but no command renders it, so nothing checks it"
        ));
    }
    assert!(problems.is_empty(), "\n{}\n", problems.join("\n"));
}

#[test]
fn rendered_templates_follow_the_house_rules() {
    let sets = render_all();
    let mut found = Found(Vec::new());
    for files in &sets {
        for f in files {
            check_everywhere(f, &mut found);
            if is_rust(f) {
                check_rust(f, files, &mut found);
                check_infrastructure(f, &mut found);
                check_handler(f, &mut found);
            }
            if f.path.extension().is_some_and(|e| e == "sql") {
                check_sql(f, files, &mut found);
            }
            if f.path.extension().is_some_and(|e| e == "yaml") {
                check_yaml(f, &mut found);
            }
        }
        check_permissions_declared(files, &mut found);
        check_rustfmt(files, &mut found);
    }
    found.0.sort();
    found.0.dedup();
    assert!(
        found.0.is_empty(),
        "\n{} template rule violation(s):\n{}\n",
        found.0.len(),
        found.0.join("\n")
    );
}

// ---------------------------------------------------------------------------------------------
// The shared error helper option
// ---------------------------------------------------------------------------------------------

fn handler_source(root: &Path, crud: bool, flag: Option<&str>) -> String {
    let action = MakeAction::Handler {
        name: "Widget".to_string(),
        module: None,
        crud,
        error_helper: flag.map(str::to_string),
    };
    let now = Utc
        .with_ymd_and_hms(2026, 1, 2, 3, 4, 5)
        .single()
        .expect("a valid date");
    let files = plan(&action, &Layout::new(root), now).expect("a handler plan");
    files
        .into_iter()
        .find(|f| f.path.to_string_lossy().ends_with("widget_handler.rs"))
        .expect("the handler file")
        .content
}

#[test]
fn a_handler_answers_through_the_shared_helper_when_one_is_named() {
    let root = tempfile::tempdir().expect("a temp dir");
    write_fixture(root.path());
    for crud in [false, true] {
        let own = handler_source(root.path(), crud, None);
        let shared = handler_source(root.path(), crud, Some(ERROR_HELPER));
        assert!(
            own.contains("fn error_body("),
            "the default keeps its own body"
        );
        assert!(!own.contains(ERROR_HELPER), "the default names no helper");
        assert!(!shared.contains("fn error_body("));
        assert!(shared.contains(&format!(
            "use {ERROR_HELPER}::{{error_response, error_response_with}};"
        )));
        let mut found = Found(Vec::new());
        let file = PlannedFile {
            template: "handler",
            path: PathBuf::from("src/presentation/http/widget_handler.rs"),
            content: shared,
            registers: Vec::new(),
            keep_existing: false,
            replaces_existing: false,
        };
        check_shared_error_helper(&file, &mut found);
        assert!(found.0.is_empty(), "{:?}", found.0);
    }
}

#[test]
fn the_crate_setting_picks_the_helper_when_no_flag_is_given() {
    let root = tempfile::tempdir().expect("a temp dir");
    write_fixture(root.path());
    fs::write(
        root.path().join("metaphor.codegen.yaml"),
        format!("error_helper: {ERROR_HELPER}\n"),
    )
    .expect("write the manifest");
    let source = handler_source(root.path(), false, None);
    assert!(source.contains(&format!("use {ERROR_HELPER}::")));
    assert!(!source.contains("fn error_body("));
}

#[test]
fn the_helper_check_rejects_a_private_error_body_beside_the_helper() {
    let root = tempfile::tempdir().expect("a temp dir");
    write_fixture(root.path());
    let good = handler_source(root.path(), false, Some(ERROR_HELPER));
    let own_fn = format!("{good}\nfn error_body() -> Response {{ todo_body() }}\n");
    let hand_built = format!(
        "{good}\nfn failure_body() -> serde_json::Value {{ serde_json::json!({{ \"error\": 1 }}) }}\n"
    );
    let no_call = good.replace("error_response_with(", "other_response(");
    for (twin, rule) in [
        (own_fn, "a private error function"),
        (hand_built, "a hand-built error body"),
        (no_call, "error_response_with"),
    ] {
        let file = PlannedFile {
            template: "handler",
            path: PathBuf::from("src/presentation/http/widget_handler.rs"),
            content: twin,
            registers: Vec::new(),
            keep_existing: false,
            replaces_existing: false,
        };
        let mut found = Found(Vec::new());
        check_shared_error_helper(&file, &mut found);
        assert!(
            found.0.iter().any(|line| line.contains(rule)),
            "{rule}: {:?}",
            found.0
        );
    }
}

// ---------------------------------------------------------------------------------------------
// The natural-key consumer (`make consumer --once-by`)
// ---------------------------------------------------------------------------------------------

fn consumer_files(
    root: &Path,
    once_by: Option<&str>,
    delivery_error: Option<&str>,
) -> Vec<PlannedFile> {
    let action = MakeAction::Consumer {
        name: "Widget".to_string(),
        module: None,
        event: "WidgetCreated".to_string(),
        once_by: once_by.map(str::to_string),
        delivery_error: delivery_error.map(str::to_string),
    };
    let now = Utc
        .with_ymd_and_hms(2026, 1, 2, 3, 4, 5)
        .single()
        .expect("a valid date");
    plan(&action, &Layout::new(root), now).expect("a consumer plan")
}

fn file_ending<'a>(files: &'a [PlannedFile], end: &str) -> &'a PlannedFile {
    files
        .iter()
        .find(|f| f.path.to_string_lossy().ends_with(end))
        .unwrap_or_else(|| panic!("no file ends with {end}"))
}

/// What a natural-key consumer must be: no inbox claim and no transaction of its own, the stated
/// key written where the claim would have been, and the crate's one `DeliveryError` as its answer.
fn check_natural_key_consumer(
    files: &[PlannedFile],
    key: &str,
    module: Option<&str>,
) -> Vec<String> {
    let mut problems = Vec::new();
    let consumer = file_ending(files, "widget_consumer.rs");
    let store = file_ending(files, "widget_consumer_store.rs");
    for f in files.iter().filter(|f| is_rust(f)) {
        let code = blank(&f.content, true);
        if re(r"\binbox\b|\bclaim\w*\b").is_match(&code) {
            problems.push(format!("{}: an inbox claim", f.path.display()));
        }
    }
    let store_code = blank(&store.content, true);
    if re(r"\.begin\s*\(|\bTransaction\b").is_match(&store_code) {
        problems.push(
            "the adapter opens a transaction: the claim and the effect would share it".to_string(),
        );
    }
    if !store
        .content
        .contains(&format!("pub const ONCE_BY: &str = \"{key}\";"))
    {
        problems.push("the adapter does not state the natural key in ONCE_BY".to_string());
    }
    if !consumer.content.contains(&format!("`{key}`")) {
        problems.push("the consumer does not name the natural key in its docs".to_string());
    }
    let consumer_code = blank(&consumer.content, true);
    if re(r"\benum\s+\w*Error\b").is_match(&consumer_code) {
        problems.push("the consumer defines an error enum of its own".to_string());
    }
    let import = match module {
        Some(module) => format!("use {module}::DeliveryError;"),
        None => "use crate::application::services::delivery_error::DeliveryError;".to_string(),
    };
    for f in [consumer, store] {
        if !f.content.contains(&import) {
            problems.push(format!("{}: does not import `{import}`", f.path.display()));
        }
    }
    let shared = files
        .iter()
        .filter(|f| f.path.to_string_lossy().contains("delivery_error"))
        .count();
    match (module, shared) {
        (None, 0) => {
            problems.push("no DeliveryError is written for a crate that has none".to_string())
        }
        (Some(_), n) if n > 0 => {
            problems.push("a second DeliveryError is written beside the crate's own".to_string());
        }
        _ => {}
    }
    if files
        .iter()
        .any(|f| f.path.to_string_lossy().contains("delivery_error") && !f.keep_existing)
    {
        problems.push("the shared DeliveryError overwrites one that exists".to_string());
    }
    problems
}

#[test]
fn a_natural_key_consumer_claims_nothing_and_states_its_key() {
    let root = tempfile::tempdir().expect("a temp dir");
    write_fixture(root.path());
    let generated = consumer_files(root.path(), Some(ONCE_BY), None);
    assert_eq!(
        check_natural_key_consumer(&generated, ONCE_BY, None),
        Vec::<String>::new()
    );
    let named = consumer_files(root.path(), Some(ONCE_BY), Some(DELIVERY_ERROR));
    assert_eq!(
        check_natural_key_consumer(&named, ONCE_BY, Some(DELIVERY_ERROR)),
        Vec::<String>::new()
    );
}

#[test]
fn the_default_consumer_is_unchanged_by_the_variant() {
    let root = tempfile::tempdir().expect("a temp dir");
    write_fixture(root.path());
    let files = consumer_files(root.path(), None, None);
    let paths: Vec<String> = files.iter().map(|f| f.path.display().to_string()).collect();
    assert_eq!(
        paths,
        [
            "src/application/services/widget_consumer.rs",
            "src/application/services/widget_consumer_tests.rs",
            "src/infrastructure/persistence/widget_consumer_store.rs",
        ]
    );
    assert!(file_ending(&files, "widget_consumer_store.rs")
        .content
        .contains("inbox::once(&mut *self.tx, INBOX_SCHEMA, CONSUMER, event_id)"));
    let consumer = &file_ending(&files, "widget_consumer.rs").content;
    assert!(consumer.contains("fn claim(&mut self, event_id: Uuid)"));
    assert!(consumer.contains("pub enum WidgetError"));
    assert!(!files.iter().any(|f| f.content.contains("ONCE_BY")));
}

#[test]
fn the_natural_key_check_rejects_each_way_of_skipping_the_key() {
    let root = tempfile::tempdir().expect("a temp dir");
    write_fixture(root.path());
    let good = consumer_files(root.path(), Some(ONCE_BY), None);
    let edit = |end: &str, old: &str, new: &str| {
        let mut files = good.clone();
        let target = files
            .iter_mut()
            .find(|f| f.path.to_string_lossy().ends_with(end))
            .expect("the file");
        assert!(
            target.content.contains(old),
            "{end} no longer holds {old:?}"
        );
        target.content = target.content.replace(old, new);
        files
    };
    let twins = [
        (
            edit(
                "widget_consumer_store.rs",
                "pub const ONCE_BY",
                "pub const OTHER",
            ),
            "does not state the natural key",
        ),
        (
            edit(
                "widget_consumer_store.rs",
                "async fn apply(&self,",
                "async fn claim(&self, id: Uuid) { inbox::once(id); }\n    async fn apply(&self,",
            ),
            "an inbox claim",
        ),
        (
            edit(
                "widget_consumer_store.rs",
                "write(&self.pool, event)",
                "{ let _tx = self.pool.begin(); write(&self.pool, event) }",
            ),
            "opens a transaction",
        ),
        (
            edit(
                "widget_consumer.rs",
                "pub enum Handled",
                "pub enum WidgetError { Retry, Rejected }\npub enum Handled",
            ),
            "an error enum of its own",
        ),
        (
            edit(
                "widget_consumer.rs",
                "use crate::application::services::delivery_error::DeliveryError;",
                "",
            ),
            "does not import",
        ),
    ];
    for (files, rule) in twins {
        let found = check_natural_key_consumer(&files, ONCE_BY, None);
        assert!(
            found.iter().any(|line| line.contains(rule)),
            "{rule}: {found:?}"
        );
    }
    // A crate that names its own DeliveryError gets no second one; one that has none gets one.
    let mut with_shared = consumer_files(root.path(), Some(ONCE_BY), None);
    with_shared.retain(|f| !f.path.to_string_lossy().contains("delivery_error"));
    assert!(check_natural_key_consumer(&with_shared, ONCE_BY, None)
        .iter()
        .any(|line| line.contains("no DeliveryError is written")));
}

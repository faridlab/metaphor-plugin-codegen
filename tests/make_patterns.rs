//! The pattern pages: every command has an intro, the render is deterministic, and `--check`
//! tells a page that drifted from one that is current.

use metaphor_codegen::commands::make::{all_patterns, render_pages, run_patterns};
use std::fs;
use std::path::PathBuf;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn make_templates() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/templates/make")
}

/// The command folders that hold templates: each one is a pattern, except the shared helpers.
const NOT_A_COMMAND: [&str; 1] = ["permissions"];

#[test]
fn every_command_has_an_intro_and_every_intro_is_embedded() -> TestResult {
    let mut on_disk: Vec<String> = Vec::new();
    for entry in fs::read_dir(make_templates())? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.path().is_dir() && !NOT_A_COMMAND.contains(&name.as_str()) {
            if !entry.path().join("PATTERN.md").is_file() {
                return Err(format!("the command folder {name} has no PATTERN.md").into());
            }
            on_disk.push(name);
        }
    }
    assert_eq!(
        on_disk.len(),
        all_patterns().len(),
        "one pattern per command folder: {on_disk:?}"
    );
    Ok(())
}

#[test]
fn an_intro_has_every_part_and_nothing_product_specific() {
    let product = regex::Regex::new(
        r"(?i)\b(reelay|serpa|bersihir|logia|etalase)\b|\bTODO\b|\bFIXME\b|\bDIT\s*#?\d",
    )
    .expect("a valid pattern");
    let handbook = "https://github.com/faridlab/metaphora/blob/main/docs/handbook/";
    let mut problems = Vec::new();
    for pattern in all_patterns() {
        let text = pattern.intro;
        let slug = pattern.slug;
        if !text.starts_with("# ") {
            problems.push(format!("{slug}: no one-line title"));
        }
        for part in [
            "## Use it when",
            "## Not when",
            "## The rules it embodies",
            "## The wrong version",
        ] {
            if !text.contains(part) {
                problems.push(format!("{slug}: no `{part}` section"));
            }
        }
        if !text.contains("```") || !text.contains("✕ Breaks") {
            problems.push(format!(
                "{slug}: the wrong version has no snippet or no broken rule"
            ));
        }
        let rules = text
            .lines()
            .filter(|l| l.starts_with("- [") && l.contains(handbook))
            .count();
        if rules == 0 {
            problems.push(format!("{slug}: no rule cited with a link to the handbook"));
        }
        for hit in product.find_iter(text) {
            problems.push(format!("{slug}: product name or jargon `{}`", hit.as_str()));
        }
    }
    assert!(problems.is_empty(), "\n{}\n", problems.join("\n"));
}

#[test]
fn the_render_is_deterministic_and_carries_no_placeholder_or_local_path() -> TestResult {
    let first = render_pages()?;
    let second = render_pages()?;
    assert_eq!(first, second);
    assert_eq!(
        first.len(),
        all_patterns().len() + 1,
        "a page each, and the index"
    );
    for (name, text) in &first {
        assert!(!text.contains("{{"), "{name} holds a placeholder");
        assert!(
            !text.contains("metaphor-patterns-"),
            "{name} leaks the sample crate's path"
        );
        assert!(text.ends_with('\n') && !text.ends_with("\n\n"), "{name}");
    }
    Ok(())
}

#[test]
fn each_page_shows_its_command_its_files_and_the_intro() -> TestResult {
    let pages = render_pages()?;
    for pattern in all_patterns() {
        let page = pages
            .get(&format!("{}.md", pattern.slug))
            .ok_or("a page per pattern")?;
        assert!(
            page.starts_with(pattern.intro.trim_end()),
            "{}",
            pattern.slug
        );
        for example in pattern.examples {
            assert!(
                page.contains(&format!("metaphor make {}", example.command)),
                "{} shows its command line",
                pattern.slug
            );
        }
        assert!(page.contains("It writes:"), "{}", pattern.slug);
    }
    let index = pages.get("README.md").ok_or("an index")?;
    for pattern in all_patterns() {
        assert!(index.contains(&format!("({}.md)", pattern.slug)));
    }
    assert!(
        index.contains("`make snippets --out <dir>`"),
        "the index points to the editor snippets"
    );
    Ok(())
}

#[test]
fn check_passes_on_a_fresh_render_and_names_every_page_that_drifted() -> TestResult {
    let dir = tempfile::tempdir()?;
    run_patterns(dir.path(), false)?;
    run_patterns(dir.path(), true)?;

    fs::write(dir.path().join("flow.md"), "# changed by hand\n")?;
    fs::remove_file(dir.path().join("query.md"))?;
    fs::write(
        dir.path().join("stale.md"),
        "# a pattern that was removed\n",
    )?;
    let message = run_patterns(dir.path(), true)
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(message.contains("flow.md: differs"), "{message}");
    assert!(message.contains("query.md: missing"), "{message}");
    assert!(
        message.contains("stale.md: no pattern renders it"),
        "{message}"
    );
    assert!(
        !message.contains("command.md"),
        "a current page is not named: {message}"
    );

    run_patterns(dir.path(), false)?;
    fs::remove_file(dir.path().join("stale.md"))?;
    run_patterns(dir.path(), true)?;
    Ok(())
}

#[test]
fn the_consumer_page_shows_both_shapes() -> TestResult {
    let pages = render_pages()?;
    let page = pages.get("consumer.md").ok_or("the consumer page")?;
    // The inbox shape is still the first thing the page teaches.
    assert!(page.contains("inbox::once(&mut *self.tx, INBOX_SCHEMA, CONSUMER, event_id)"));
    // The natural-key shape: its command lines, its stated key, and the shared outcome.
    assert!(page.contains("metaphor make consumer commission --event CartCheckedOut --once-by uq_commissions_cart_payee"));
    assert!(page.contains("pub const ONCE_BY: &str = \"uq_commissions_cart_payee\";"));
    assert!(page.contains("use crate::application::services::delivery_error::DeliveryError;"));
    assert!(page.contains("use crate::presentation::messaging::DeliveryError;"));
    assert!(
        page.contains("Session-scoped tenancy"),
        "the intro explains when to use it"
    );
    Ok(())
}

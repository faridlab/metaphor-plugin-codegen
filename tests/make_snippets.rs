//! The editor snippets: valid VS Code snippet JSON, rendered from the templates, with a drift check
//! that fails both ways and a write that never replaces the user's own file.

use metaphor_codegen::commands::make::{
    all_snippets, render_snippets, run_snippets, snippet_expansion, SNIPPETS_FILE,
};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn parsed() -> Result<serde_json::Map<String, Value>, Box<dyn std::error::Error>> {
    match serde_json::from_str(&render_snippets()?)? {
        Value::Object(map) => Ok(map),
        other => Err(format!("the file is not an object: {other}").into()),
    }
}

fn crate_root(dir: &Path) -> TestResult {
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )?;
    Ok(())
}

const USERS_OWN: &str =
    "{\n  \"log\": { \"prefix\": \"log\", \"body\": [\"println!(\\\"$1\\\");\"] }\n}\n";

#[test]
fn the_file_is_the_json_vs_code_reads_one_entry_per_snippet() -> TestResult {
    let file = parsed()?;
    assert_eq!(file.len(), all_snippets().len());
    let mut prefixes = BTreeSet::new();
    for (name, entry) in &file {
        let prefix = entry
            .get("prefix")
            .and_then(Value::as_str)
            .ok_or(format!("{name}: no prefix"))?;
        assert!(prefix.starts_with("mk_"), "{name}: {prefix}");
        assert!(
            prefixes.insert(prefix),
            "{name}: the prefix {prefix} is not unique"
        );
        let scope = entry
            .get("scope")
            .and_then(Value::as_str)
            .unwrap_or_default();
        assert!(["rust", "yaml"].contains(&scope), "{name}: scope {scope}");
        let body = entry
            .get("body")
            .and_then(Value::as_array)
            .ok_or(format!("{name}: the body is not an array"))?;
        assert!(!body.is_empty(), "{name}: empty body");
        assert!(
            body.iter().all(Value::is_string),
            "{name}: a line is not a string"
        );
        assert!(
            entry
                .get("description")
                .and_then(Value::as_str)
                .is_some_and(|d| d.len() > 20),
            "{name}: no description"
        );
    }
    Ok(())
}

#[test]
fn every_snippet_has_tab_stops_and_no_placeholder_or_product_name() -> TestResult {
    let product = regex::Regex::new(
        r"(?i)\b(reelay|serpa|bersihir|logia|etalase)\b|\bTODO\b|\bFIXME\b|\bDIT\s*#?\d",
    )?;
    let text = render_snippets()?;
    assert!(
        !text.contains("{{"),
        "a template placeholder is left in the file"
    );
    assert!(
        product.find(&text).is_none(),
        "a product name or jargon: {text}"
    );
    for (name, entry) in parsed()? {
        let body = entry["body"]
            .as_array()
            .map(|lines| {
                lines
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default();
        assert!(body.contains("${1"), "{name} has no first tab stop: {body}");
    }
    Ok(())
}

#[test]
fn the_default_expansion_has_no_snippet_syntax_left() -> TestResult {
    for snippet in all_snippets() {
        let text = snippet_expansion(snippet)?;
        assert!(!text.contains("${"), "{}: {text}", snippet.name);
        assert!(!text.contains("{{"), "{}: {text}", snippet.name);
        assert!(!text.trim().is_empty(), "{}", snippet.name);
    }
    Ok(())
}

#[test]
fn the_render_is_deterministic() -> TestResult {
    assert_eq!(render_snippets()?, render_snippets()?);
    assert!(render_snippets()?.ends_with("}\n"));
    Ok(())
}

#[test]
fn check_passes_on_a_fresh_write_and_fails_on_a_missing_or_edited_file() -> TestResult {
    let dir = tempfile::tempdir()?;
    let out = Path::new("snippets");
    let missing = run_snippets(dir.path(), Some(out), false, true, false)
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(missing.contains("is missing"), "{missing}");
    assert!(!dir.path().join(out).exists(), "--check writes nothing");

    run_snippets(dir.path(), Some(out), false, false, false)?;
    let file = dir.path().join(out).join(SNIPPETS_FILE);
    assert_eq!(fs::read_to_string(&file)?, render_snippets()?);
    run_snippets(dir.path(), Some(out), false, true, false)?;

    // The file drifts from the templates: a hand edit.
    let edited = fs::read_to_string(&file)?.replace("mk_hook_rule", "mk_hook_rules");
    fs::write(&file, &edited)?;
    let differs = run_snippets(dir.path(), Some(out), false, true, false)
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(differs.contains("differs from a fresh render"), "{differs}");
    assert_eq!(fs::read_to_string(&file)?, edited, "--check never rewrites");

    // Writing again brings it back, since the file is one this command wrote.
    run_snippets(dir.path(), Some(out), false, false, false)?;
    run_snippets(dir.path(), Some(out), false, true, false)?;
    Ok(())
}

#[test]
fn a_file_older_than_the_templates_is_replaced_without_a_flag() -> TestResult {
    let dir = tempfile::tempdir()?;
    let file = dir.path().join(SNIPPETS_FILE);
    fs::write(
        &file,
        "{ \"old\": { \"prefix\": \"mk_old\", \"body\": [\"x\"] } }\n",
    )?;
    run_snippets(dir.path(), Some(Path::new(".")), false, false, false)?;
    assert_eq!(fs::read_to_string(&file)?, render_snippets()?);
    Ok(())
}

#[test]
fn the_users_own_snippets_are_never_replaced_without_force() -> TestResult {
    let dir = tempfile::tempdir()?;
    let file = dir.path().join(SNIPPETS_FILE);
    fs::write(&file, USERS_OWN)?;
    let refused = run_snippets(dir.path(), Some(Path::new(".")), false, false, false)
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(refused.contains("--force"), "{refused}");
    assert_eq!(fs::read_to_string(&file)?, USERS_OWN);

    // A file that is not plain JSON (a comment is allowed in a snippets file) is the user's too.
    let commented = format!("// mine\n{USERS_OWN}");
    fs::write(&file, &commented)?;
    assert!(run_snippets(dir.path(), Some(Path::new(".")), false, false, false).is_err());
    assert_eq!(fs::read_to_string(&file)?, commented);

    run_snippets(dir.path(), Some(Path::new(".")), false, false, true)?;
    assert_eq!(fs::read_to_string(&file)?, render_snippets()?);
    Ok(())
}

#[test]
fn vscode_writes_into_the_crates_dot_vscode_and_nothing_is_written_without_it() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    // Writing the pattern pages or running any other command leaves .vscode alone.
    assert!(!dir.path().join(".vscode").exists());
    assert!(run_snippets(dir.path(), None, false, false, false).is_err());
    assert!(!dir.path().join(".vscode").exists());

    run_snippets(dir.path(), None, true, false, false)?;
    let file = dir.path().join(".vscode").join(SNIPPETS_FILE);
    assert_eq!(fs::read_to_string(&file)?, render_snippets()?);
    run_snippets(dir.path(), None, true, true, false)?;
    Ok(())
}

#[test]
fn vscode_outside_a_crate_is_a_clear_error() -> TestResult {
    let dir = tempfile::tempdir()?;
    let message = run_snippets(dir.path(), None, true, false, false)
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(message.contains("no crate found"), "{message}");
    assert!(!dir.path().join(".vscode").exists());
    Ok(())
}

fn run_binary(dir: &Path, args: &[&str]) -> Result<std::process::Output, std::io::Error> {
    Command::new(env!("CARGO_BIN_EXE_metaphor-codegen"))
        .current_dir(dir)
        .args(["make", "snippets"])
        .args(args)
        .output()
}

#[test]
fn the_command_needs_a_target_and_refuses_flags_that_contradict() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    for args in [
        &[][..],
        &["--out", "x", "--vscode"],
        &["--vscode", "--check", "--force"],
    ] {
        let output = run_binary(dir.path(), args)?;
        assert!(!output.status.success(), "{args:?} should be refused");
    }
    assert!(!dir.path().join(".vscode").exists());
    assert!(!dir.path().join("x").exists());

    assert!(run_binary(dir.path(), &["--vscode"])?.status.success());
    assert!(run_binary(dir.path(), &["--vscode", "--check"])?
        .status
        .success());
    fs::write(dir.path().join(".vscode").join(SNIPPETS_FILE), "{}\n")?;
    assert!(!run_binary(dir.path(), &["--vscode", "--check"])?
        .status
        .success());
    Ok(())
}

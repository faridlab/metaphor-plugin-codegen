//! How `make` finds its crate and writes files: layouts, registration, and never overwriting.

use chrono::{TimeZone, Utc};
use metaphor_codegen::commands::make::{plan, resolve_crate, write_all, Layout, MakeAction};
use std::fs;
use std::path::Path;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn crate_root(dir: &Path) -> TestResult {
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )?;
    Ok(())
}

fn value_object(name: &str) -> MakeAction {
    MakeAction::ValueObject {
        name: name.to_string(),
        module: None,
    }
}

fn now() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5)
        .single()
        .unwrap_or_default()
}

#[test]
fn a_single_crate_repository_is_scaffolded_from_its_root() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    assert_eq!(resolve_crate(dir.path(), None)?, dir.path());
    Ok(())
}

#[test]
fn a_module_under_libs_modules_wins_over_the_current_directory() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    let module = dir.path().join("libs/modules/payments");
    fs::create_dir_all(&module)?;
    assert_eq!(resolve_crate(dir.path(), Some("payments"))?, module);
    Ok(())
}

#[test]
fn a_module_name_without_a_module_folder_falls_back_to_the_current_crate() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    assert_eq!(resolve_crate(dir.path(), Some("payments"))?, dir.path());
    Ok(())
}

#[test]
fn no_crate_is_a_clear_error() -> TestResult {
    let dir = tempfile::tempdir()?;
    let message = resolve_crate(dir.path(), Some("payments"))
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(message.contains("libs/modules/payments"), "{message}");
    assert!(message.contains("Cargo.toml"), "{message}");
    let message = resolve_crate(dir.path(), None)
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(message.contains("no crate found"), "{message}");
    Ok(())
}

#[test]
fn a_workspace_manifest_is_not_a_crate() -> TestResult {
    let dir = tempfile::tempdir()?;
    fs::write(dir.path().join("Cargo.toml"), "[workspace]\nmembers = []\n")?;
    let message = resolve_crate(dir.path(), None)
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(message.contains("workspace manifest"), "{message}");
    Ok(())
}

#[test]
fn a_new_file_is_added_to_the_folders_module_file() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    let layout = Layout::new(dir.path());
    let files = plan(&value_object("CartQuantity"), &layout, now())?;
    let report = write_all(dir.path(), &files)?;
    assert_eq!(report.created.len(), 2, "the source file and its tests");
    let registered = fs::read_to_string(dir.path().join("src/domain/value_object/mod.rs"))?;
    assert!(
        registered.contains("pub mod cart_quantity;"),
        "{registered}"
    );
    Ok(())
}

#[test]
fn a_folder_with_a_hand_written_module_extension_gets_the_line_there() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    let folder = dir.path().join("src/domain/value_object");
    fs::create_dir_all(&folder)?;
    fs::write(folder.join("mod.rs"), "// generated\n")?;
    fs::write(folder.join("mod.ext.rs"), "pub mod existing;")?;
    let files = plan(
        &value_object("CartQuantity"),
        &Layout::new(dir.path()),
        now(),
    )?;
    write_all(dir.path(), &files)?;
    let generated = fs::read_to_string(folder.join("mod.rs"))?;
    assert_eq!(
        generated, "// generated\n",
        "the generated mod.rs stays untouched"
    );
    let extension = fs::read_to_string(folder.join("mod.ext.rs"))?;
    assert_eq!(extension, "pub mod existing;\npub mod cart_quantity;\n");
    Ok(())
}

#[test]
fn an_existing_folder_name_wins_over_the_default() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    fs::create_dir_all(dir.path().join("src/domain/value_objects"))?;
    let files = plan(
        &value_object("CartQuantity"),
        &Layout::new(dir.path()),
        now(),
    )?;
    assert!(files
        .iter()
        .any(|f| f.path.starts_with("src/domain/value_objects")));
    Ok(())
}

#[test]
fn nothing_is_overwritten() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    let layout = Layout::new(dir.path());
    let files = plan(&value_object("CartQuantity"), &layout, now())?;
    write_all(dir.path(), &files)?;
    let source = dir.path().join("src/domain/value_object/cart_quantity.rs");
    fs::write(&source, "// edited by hand\n")?;
    let again = write_all(dir.path(), &files);
    assert!(again.is_err(), "a second run must refuse");
    assert_eq!(fs::read_to_string(&source)?, "// edited by hand\n");
    Ok(())
}

#[test]
fn a_migration_is_stamped_with_the_given_time() -> TestResult {
    let dir = tempfile::tempdir()?;
    let action = MakeAction::Migration {
        name: "create_widgets".to_string(),
        module: None,
        create: Some("widgets".to_string()),
        table: None,
    };
    let files = plan(&action, &Layout::new(dir.path()), now())?;
    let names: Vec<String> = files.iter().map(|f| f.path.display().to_string()).collect();
    assert_eq!(
        names,
        [
            "migrations/20260102030405_create_widgets.up.sql",
            "migrations/20260102030405_create_widgets.down.sql"
        ]
    );
    Ok(())
}

#[test]
fn a_crate_that_already_has_the_repository_error_keeps_its_own() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    let ports = dir.path().join("src/domain/repository");
    fs::create_dir_all(&ports)?;
    fs::write(ports.join("repository_error.rs"), "// the crate's own\n")?;
    let action = MakeAction::Repository {
        name: "Order".to_string(),
        module: None,
        database: "postgres".to_string(),
    };
    let files = plan(&action, &Layout::new(dir.path()), now())?;
    let report = write_all(dir.path(), &files)?;
    assert_eq!(
        fs::read_to_string(ports.join("repository_error.rs"))?,
        "// the crate's own\n"
    );
    assert!(report
        .kept
        .iter()
        .any(|p| p.ends_with("repository_error.rs")));
    let port = fs::read_to_string(ports.join("order_repository.rs"))?;
    assert!(
        port.contains("use crate::domain::repository::RepoResult;"),
        "the port imports the result from the folder the crate uses"
    );
    Ok(())
}

#[test]
fn a_repository_for_another_database_is_refused() -> TestResult {
    let dir = tempfile::tempdir()?;
    let action = MakeAction::Repository {
        name: "Order".to_string(),
        module: None,
        database: "mongodb".to_string(),
    };
    assert!(plan(&action, &Layout::new(dir.path()), now()).is_err());
    Ok(())
}

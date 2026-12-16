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
    assert_eq!(
        report.created.len(),
        3,
        "the source file, its tests and the folder's new module file"
    );
    assert_eq!(
        report.manual.len(),
        1,
        "the crate has no domain module file to declare the new folder in"
    );
    let registered = fs::read_to_string(dir.path().join("src/domain/value_objects/mod.rs"))?;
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
    fs::create_dir_all(dir.path().join("src/domain/value_object"))?;
    let files = plan(
        &value_object("CartQuantity"),
        &Layout::new(dir.path()),
        now(),
    )?;
    assert!(files
        .iter()
        .all(|f| f.path.starts_with("src/domain/value_object/")));
    Ok(())
}

#[test]
fn nothing_is_overwritten() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    let layout = Layout::new(dir.path());
    let files = plan(&value_object("CartQuantity"), &layout, now())?;
    write_all(dir.path(), &files)?;
    let source = dir.path().join("src/domain/value_objects/cart_quantity.rs");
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
        rls: None,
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

// ---------------------------------------------------------------------------------------------
// A crate shaped like a service whose code is partly generated
// ---------------------------------------------------------------------------------------------

const GENERATED_DOMAIN_MOD: &str = "\
//! Domain layer
//!
//! Generated by metaphor-schema. Enhanced with runtime implementations.

pub mod entity;

// This directory's extension (hand-written).
include!(\"mod.ext.rs\");
";

const MANIFEST: &str = "\
# Declares files the generator must never touch.
crud_mount: \"\"

user_owned:
  # Hand-written wiring.
  - \"src/main.rs\"

  # Unit tests live in a sibling file.
  - \"src/**/*_tests.rs\"
  - \"**/*.ext.rs\"

other_key: 1
";

fn generated_shaped_crate(dir: &Path) -> TestResult {
    crate_root(dir)?;
    fs::create_dir_all(dir.join("src/domain"))?;
    fs::write(dir.join("src/domain/mod.rs"), GENERATED_DOMAIN_MOD)?;
    fs::write(dir.join("src/domain/mod.ext.rs"), "pub mod entities;\n")?;
    fs::write(dir.join("metaphor.codegen.yaml"), MANIFEST)?;
    Ok(())
}

async fn make_value_object(dir: &Path, name: &str) -> TestResult {
    metaphor_codegen::commands::make::run(dir, &value_object(name)).await?;
    Ok(())
}

#[tokio::test]
async fn in_a_generated_crate_the_documented_folder_is_used_and_nothing_generated_is_edited(
) -> TestResult {
    let dir = tempfile::tempdir()?;
    generated_shaped_crate(dir.path())?;
    make_value_object(dir.path(), "DeliveryNote").await?;

    // The documented plural folder, not the singular one.
    assert!(dir
        .path()
        .join("src/domain/value_objects/delivery_note.rs")
        .is_file());
    assert!(!dir.path().join("src/domain/value_object").exists());

    // The new folder is declared in the parent's extension; the generated mod.rs is untouched.
    assert_eq!(
        fs::read_to_string(dir.path().join("src/domain/mod.rs"))?,
        GENERATED_DOMAIN_MOD
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("src/domain/mod.ext.rs"))?,
        "pub mod entities;\npub mod value_objects;\n"
    );
    // The new folder's own module file is hand-written and declares the file.
    assert_eq!(
        fs::read_to_string(dir.path().join("src/domain/value_objects/mod.rs"))?,
        "pub mod delivery_note;\n"
    );
    Ok(())
}

#[tokio::test]
async fn in_a_generated_crate_every_new_hand_written_file_is_declared_user_owned() -> TestResult {
    let dir = tempfile::tempdir()?;
    generated_shaped_crate(dir.path())?;
    make_value_object(dir.path(), "DeliveryNote").await?;
    let manifest = fs::read_to_string(dir.path().join("metaphor.codegen.yaml"))?;
    // The two files the list did not cover are added, in the list's own style; the sibling test
    // file is covered by the `*_tests.rs` glob, so it is not added.
    let expected = MANIFEST.replace(
        "  - \"**/*.ext.rs\"\n",
        "  - \"**/*.ext.rs\"\n  - \"src/domain/value_objects/delivery_note.rs\"\n  - \"src/domain/value_objects/mod.rs\"\n",
    );
    assert_eq!(manifest, expected);
    Ok(())
}

#[tokio::test]
async fn a_second_file_in_the_same_folder_adds_only_what_is_new() -> TestResult {
    let dir = tempfile::tempdir()?;
    generated_shaped_crate(dir.path())?;
    make_value_object(dir.path(), "DeliveryNote").await?;
    make_value_object(dir.path(), "TrackingCode").await?;
    let manifest = fs::read_to_string(dir.path().join("metaphor.codegen.yaml"))?;
    assert_eq!(manifest.matches("value_objects/mod.rs").count(), 1);
    assert!(manifest.contains("value_objects/tracking_code.rs"));
    let extension = fs::read_to_string(dir.path().join("src/domain/mod.ext.rs"))?;
    assert_eq!(extension.matches("pub mod value_objects;").count(), 1);
    Ok(())
}

#[tokio::test]
async fn a_generated_module_file_without_an_extension_hook_is_reported_not_edited() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    let folder = dir.path().join("src/domain/value_objects");
    fs::create_dir_all(&folder)?;
    let generated = "//! Generated by metaphor-schema. Do not edit manually.\n\npub mod a;\n";
    fs::write(folder.join("mod.rs"), generated)?;
    let files = plan(
        &value_object("DeliveryNote"),
        &Layout::new(dir.path()),
        now(),
    )?;
    let report = write_all(dir.path(), &files)?;
    assert_eq!(fs::read_to_string(folder.join("mod.rs"))?, generated);
    assert_eq!(report.manual.len(), 1);
    assert_eq!(
        report.manual.first().map(|m| m.lines.clone()),
        Some(vec!["pub mod delivery_note;".to_string()])
    );
    Ok(())
}

#[tokio::test]
async fn a_crate_without_a_manifest_is_left_without_one() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    make_value_object(dir.path(), "DeliveryNote").await?;
    assert!(!dir.path().join("metaphor.codegen.yaml").exists());
    Ok(())
}

/// The schema tool's own audit, when it is installed: it must accept what `make` wrote.
#[tokio::test]
#[ignore = "needs the installed metaphor-schema; run weekly"]
async fn the_schema_tools_undeclared_audit_accepts_what_make_wrote() -> TestResult {
    let tool = std::env::var_os("HOME")
        .map(|home| Path::new(&home).join(".metaphor/bin/metaphor-schema"))
        .filter(|path| path.is_file());
    let Some(tool) = tool else {
        eprintln!("metaphor-schema is not installed; nothing to check");
        return Ok(());
    };
    let dir = tempfile::tempdir()?;
    generated_shaped_crate(dir.path())?;
    // A minimal schema, so the audit has a module to read.
    let models = dir.path().join("schema/models");
    fs::create_dir_all(&models)?;
    fs::write(
        models.join("thing.model.yaml"),
        "models:\n  - name: Thing\n    collection: things\n    fields:\n      id:\n        type: uuid\n        attributes: [\"@id\", \"@default(uuid)\"]\n",
    )?;
    make_value_object(dir.path(), "DeliveryNote").await?;
    let output = std::process::Command::new(&tool)
        .args(["undeclared", "."])
        .current_dir(dir.path())
        .output()?;
    let text = String::from_utf8_lossy(&output.stdout).to_string()
        + &String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "undeclared failed:\n{text}");
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// make ext
// ---------------------------------------------------------------------------------------------

fn ext(path: &str, declarations: bool) -> MakeAction {
    MakeAction::Ext {
        path: path.to_string(),
        module: None,
        declarations,
    }
}

fn write_generated(dir: &Path, path: &str, text: &str) -> TestResult {
    let target = dir.join(path);
    fs::create_dir_all(target.parent().ok_or("a parent")?)?;
    fs::write(target, text)?;
    Ok(())
}

const GENERATED: &str =
    "//! Generated by metaphor-schema. Do not edit manually.\n\npub struct A;\n";

#[test]
fn ext_names_the_extension_file_after_the_generated_file() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    for path in [
        "src/application/service/order_service.rs",
        "src/domain/mod.rs",
        "src/lib.rs",
    ] {
        write_generated(dir.path(), path, GENERATED)?;
    }
    let layout = Layout::new(dir.path());
    let name = |action: &MakeAction| -> Result<String, Box<dyn std::error::Error>> {
        let files = plan(action, &layout, now())?;
        Ok(files
            .first()
            .map(|f| f.path.display().to_string())
            .unwrap_or_default())
    };
    assert_eq!(
        name(&ext("src/application/service/order_service.rs", false))?,
        "src/application/service/order_service.ext.rs"
    );
    assert_eq!(
        name(&ext("src/domain/mod.rs", false))?,
        "src/domain/mod.ext.rs"
    );
    assert_eq!(name(&ext("src/lib.rs", false))?, "src/lib.ext.rs");
    assert_eq!(name(&ext("src/lib.rs", true))?, "src/mod.ext.rs");
    Ok(())
}

#[test]
fn ext_refuses_a_file_without_the_generator_banner() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    write_generated(dir.path(), "src/hand.rs", "//! Written by hand.\n")?;
    let refused = plan(&ext("src/hand.rs", false), &Layout::new(dir.path()), now())
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(refused.contains("banner"), "{refused}");
    Ok(())
}

#[test]
fn ext_refuses_a_missing_file_an_extension_and_a_path_outside_the_crate() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    write_generated(dir.path(), "src/a.ext.rs", GENERATED)?;
    let layout = Layout::new(dir.path());
    for path in [
        "src/missing.rs",
        "src/a.ext.rs",
        "../outside.rs",
        "Cargo.toml",
    ] {
        assert!(plan(&ext(path, false), &layout, now()).is_err(), "{path}");
    }
    Ok(())
}

#[tokio::test]
async fn ext_leaves_the_generated_file_alone_and_declares_the_extension() -> TestResult {
    let dir = tempfile::tempdir()?;
    generated_shaped_crate(dir.path())?;
    write_generated(dir.path(), "src/domain/order_service.rs", GENERATED)?;
    metaphor_codegen::commands::make::run(dir.path(), &ext("src/domain/order_service.rs", false))
        .await?;
    assert_eq!(
        fs::read_to_string(dir.path().join("src/domain/order_service.rs"))?,
        GENERATED
    );
    assert!(dir.path().join("src/domain/order_service.ext.rs").is_file());
    // The manifest's `**/*.ext.rs` glob already covers it: nothing is added.
    assert_eq!(
        fs::read_to_string(dir.path().join("metaphor.codegen.yaml"))?,
        MANIFEST
    );
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// make hook-rule
// ---------------------------------------------------------------------------------------------

fn hook_rule(stem: &str, id: &str, name: &str) -> MakeAction {
    MakeAction::HookRule {
        file_stem: stem.to_string(),
        module: None,
        id: id.to_string(),
        name: name.to_string(),
        error_code: "item_not_priced".to_string(),
        entity: None,
        when: "update".to_string(),
    }
}

fn hooks_crate(dir: &Path) -> TestResult {
    crate_root(dir)?;
    write_generated(
        dir,
        "schema/hooks/cart.hook.yaml",
        "# Cart hooks\n\nmodule: sample-service\nversion: 2\n\nrules:\n  - id: R1\n    name: a_cart_needs_an_owner\n    entity: Cart\n    when: create\n    assert: \"x\"\n    error_code: none\n    enforced_by: \"src/a.rs::b\"\n    justification: \"y\"\n\nstate_machines: []\n",
    )?;
    write_generated(
        dir,
        "schema/hooks/index.hook.yaml",
        "module: sample-service\nversion: 2\n\n# Import all hook files.\nimports:\n  - cart.hook.yaml\n\nconfig: {}\n",
    )?;
    Ok(())
}

#[tokio::test]
async fn a_rule_is_appended_to_the_rules_list_before_the_next_key() -> TestResult {
    let dir = tempfile::tempdir()?;
    hooks_crate(dir.path())?;
    metaphor_codegen::commands::make::run(
        dir.path(),
        &hook_rule("cart", "R2", "a_cart_line_needs_a_price"),
    )
    .await?;
    let text = fs::read_to_string(dir.path().join("schema/hooks/cart.hook.yaml"))?;
    let new_rule = text.find("- id: R2").ok_or("the rule is there")?;
    let next_key = text
        .find("state_machines:")
        .ok_or("the next key is there")?;
    assert!(new_rule < next_key, "{text}");
    assert!(text.starts_with("# Cart hooks\n"), "the header is kept");
    assert!(
        text.contains("    entity: Cart\n    when: update\n"),
        "{text}"
    );
    assert!(text.contains("    error_code: item_not_priced\n"));
    // Nothing about the first rule changed.
    assert!(text.contains("  - id: R1\n    name: a_cart_needs_an_owner\n"));
    Ok(())
}

#[tokio::test]
async fn a_missing_hook_file_is_created_and_imported_by_the_index() -> TestResult {
    let dir = tempfile::tempdir()?;
    hooks_crate(dir.path())?;
    metaphor_codegen::commands::make::run(
        dir.path(),
        &hook_rule("delivery-note", "R7", "a_note_needs_a_recipient"),
    )
    .await?;
    let text = fs::read_to_string(dir.path().join("schema/hooks/delivery-note.hook.yaml"))?;
    assert!(
        text.contains("module: sample-service\nversion: 2\n\nrules:\n  # Written by"),
        "{text}"
    );
    assert!(
        text.contains("    entity: DeliveryNote\n"),
        "the entity defaults to the stem"
    );
    let index = fs::read_to_string(dir.path().join("schema/hooks/index.hook.yaml"))?;
    assert_eq!(
        index,
        "module: sample-service\nversion: 2\n\n# Import all hook files.\nimports:\n  - cart.hook.yaml\n  - delivery-note.hook.yaml\n\nconfig: {}\n"
    );
    Ok(())
}

#[test]
fn a_rule_id_that_exists_in_any_hook_file_is_refused() -> TestResult {
    let dir = tempfile::tempdir()?;
    hooks_crate(dir.path())?;
    write_generated(
        dir.path(),
        "schema/hooks/other.hook.yaml",
        "rules:\n  - id: \"R5\"\n    name: x\n",
    )?;
    let layout = Layout::new(dir.path());
    for id in ["R1", "R5"] {
        let message = plan(
            &hook_rule("cart", id, "a_cart_line_needs_a_price"),
            &layout,
            now(),
        )
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
        assert!(message.contains("already declared"), "{id}: {message}");
    }
    Ok(())
}

#[test]
fn a_name_that_is_not_a_snake_case_sentence_is_refused() -> TestResult {
    let dir = tempfile::tempdir()?;
    hooks_crate(dir.path())?;
    let layout = Layout::new(dir.path());
    for name in [
        "Cart needs a price",
        "cart",
        "two_words",
        "a__b_c",
        "a_cart_line_",
    ] {
        assert!(
            plan(&hook_rule("cart", "R9", name), &layout, now()).is_err(),
            "{name:?} should be refused"
        );
    }
    for id in ["", "r9", "9", "R", "R9x"] {
        assert!(
            plan(
                &hook_rule("cart", id, "a_cart_line_needs_a_price"),
                &layout,
                now()
            )
            .is_err(),
            "id {id:?} should be refused"
        );
    }
    Ok(())
}

#[test]
fn a_hook_file_that_keeps_its_rules_in_a_map_is_not_edited() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    write_generated(
        dir.path(),
        "schema/hooks/cart.hook.yaml",
        "name: Cart\nrules:\n  needs_owner:\n    when: [create]\n",
    )?;
    let message = plan(
        &hook_rule("cart", "R2", "a_cart_line_needs_a_price"),
        &Layout::new(dir.path()),
        now(),
    )
    .err()
    .map(|e| e.to_string())
    .unwrap_or_default();
    assert!(message.contains("map"), "{message}");
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// make migration --rls
// ---------------------------------------------------------------------------------------------

fn rls_migration(create: Option<&str>, table: Option<&str>, fence: &str) -> MakeAction {
    MakeAction::Migration {
        name: "fence_things".to_string(),
        module: None,
        create: create.map(str::to_string),
        table: table.map(str::to_string),
        rls: Some(fence.to_string()),
    }
}

fn texts(action: &MakeAction) -> Result<(String, String), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let files = plan(action, &Layout::new(dir.path()), now())?;
    let find = |suffix: &str| {
        files
            .iter()
            .find(|f| f.path.to_string_lossy().ends_with(suffix))
            .map(|f| f.content.clone())
            .unwrap_or_default()
    };
    Ok((find(".up.sql"), find(".down.sql")))
}

#[test]
fn an_org_fenced_table_has_the_scope_policy_and_forced_security() -> TestResult {
    let (up, down) = texts(&rls_migration(Some("order_lines"), None, "org"))?;
    assert!(up.contains("ALTER TABLE order_lines ENABLE ROW LEVEL SECURITY;"));
    assert!(up.contains("ALTER TABLE order_lines FORCE ROW LEVEL SECURITY;"));
    assert!(up.contains("CREATE POLICY order_lines_org_isolation ON order_lines FOR ALL"));
    let fence = "org_unit_id = ANY(string_to_array(current_setting('app.scope_unit_ids', true), ',')::uuid[])";
    assert_eq!(up.matches(fence).count(), 2, "USING and WITH CHECK");
    assert!(up.contains("org_unit_id UUID NOT NULL"));
    assert!(down.contains("DROP POLICY IF EXISTS order_lines_org_isolation ON order_lines;"));
    assert!(down.contains("DROP TABLE IF EXISTS order_lines;"));
    Ok(())
}

#[test]
fn the_company_and_actor_fences_read_their_own_settings() -> TestResult {
    let (company, _) = texts(&rls_migration(Some("ledger"), None, "company"))?;
    assert!(
        company.contains("company_id = NULLIF(current_setting('app.company_id', true), '')::uuid")
    );
    let (actor, _) = texts(&rls_migration(Some("notes"), None, "actor"))?;
    assert!(actor.contains("user_id = NULLIF(current_setting('app.actor', true), '')::uuid"));
    Ok(())
}

#[test]
fn a_schema_qualified_table_keeps_its_schema_and_names_policies_by_the_bare_table() -> TestResult {
    let (up, down) = texts(&rls_migration(None, Some("sales.order_lines"), "org"))?;
    assert!(up.contains("ALTER TABLE sales.order_lines ENABLE ROW LEVEL SECURITY;"));
    assert!(up.contains("CREATE POLICY order_lines_org_isolation ON sales.order_lines"));
    assert!(
        !up.contains("ADD COLUMN"),
        "an existing table keeps its own columns"
    );
    assert!(down.contains("ALTER TABLE sales.order_lines DISABLE ROW LEVEL SECURITY;"));
    assert!(down.contains("DROP INDEX IF EXISTS sales.idx_order_lines_org_unit_id;"));
    Ok(())
}

#[test]
fn rls_needs_a_table_and_a_known_fence() -> TestResult {
    let dir = tempfile::tempdir()?;
    let layout = Layout::new(dir.path());
    assert!(plan(&rls_migration(None, None, "org"), &layout, now()).is_err());
    assert!(plan(&rls_migration(Some("t"), None, "tenant"), &layout, now()).is_err());
    assert!(plan(&rls_migration(Some("a.b.c"), None, "org"), &layout, now()).is_err());
    Ok(())
}

#[test]
fn a_migration_points_to_the_manifest_script_and_the_role_script_without_running_them() -> TestResult
{
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    write_generated(dir.path(), "migrations.manifest", "# manifest\n")?;
    write_generated(
        dir.path(),
        "scripts/gen-migration-manifest.sh",
        "#!/bin/sh\n",
    )?;
    write_generated(dir.path(), "scripts/rls_app_role.sql", "-- roles\n")?;
    let layout = Layout::new(dir.path());
    let steps = metaphor_codegen::commands::make::follow_up(
        &rls_migration(Some("order_lines"), None, "org"),
        &layout,
    );
    assert_eq!(steps.len(), 2, "{steps:?}");
    assert!(steps[0].contains("scripts/gen-migration-manifest.sh"));
    assert!(steps[1].contains("scripts/rls_app_role.sql"));
    let plain = MakeAction::Migration {
        name: "plain".to_string(),
        module: None,
        create: None,
        table: None,
        rls: None,
    };
    assert_eq!(
        metaphor_codegen::commands::make::follow_up(&plain, &layout).len(),
        1
    );
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// make flow, make consumer
// ---------------------------------------------------------------------------------------------

fn flow(name: &str, entity: &str, verb: &str) -> MakeAction {
    MakeAction::Flow {
        name: name.to_string(),
        module: None,
        entity: entity.to_string(),
        verb: verb.to_string(),
    }
}

fn paths(files: &[metaphor_codegen::commands::make::PlannedFile]) -> Vec<String> {
    let mut all: Vec<String> = files.iter().map(|f| f.path.display().to_string()).collect();
    all.sort();
    all
}

#[test]
fn a_flow_writes_every_layer_with_the_documented_folders() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    let files = plan(
        &flow("cart", "Cart", "set_line"),
        &Layout::new(dir.path()),
        now(),
    )?;
    assert_eq!(
        paths(&files),
        [
            "src/application/services/cart_service.rs",
            "src/application/services/cart_service_tests.rs",
            "src/domain/entities/cart.rs",
            "src/domain/entities/cart_refusal.rs",
            "src/domain/entities/cart_refusal_tests.rs",
            "src/domain/entities/cart_tests.rs",
            "src/domain/repositories/cart_repository.rs",
            "src/domain/repositories/cart_repository_tests.rs",
            "src/domain/repositories/repository_error.rs",
            "src/domain/repositories/repository_error_tests.rs",
            "src/infrastructure/persistence/cart_repository.rs",
            "src/infrastructure/persistence/repository_error_edge.rs",
            "src/presentation/http/cart_handler.rs",
            "src/presentation/http/cart_handler_tests.rs",
        ]
    );
    let service = files
        .iter()
        .find(|f| f.path.ends_with("cart_service.rs"))
        .map(|f| f.content.clone())
        .unwrap_or_default();
    assert!(
        service.contains("pub async fn set_line("),
        "the verb names the method"
    );
    assert!(service.contains("Arc<dyn CartRepository>"));
    Ok(())
}

#[test]
fn a_flow_refuses_a_verb_that_clashes_with_its_own_methods() -> TestResult {
    let dir = tempfile::tempdir()?;
    let layout = Layout::new(dir.path());
    for verb in ["find", "get", "new"] {
        assert!(
            plan(&flow("cart", "Cart", verb), &layout, now()).is_err(),
            "{verb}"
        );
    }
    Ok(())
}

#[test]
fn a_flow_prints_the_route_line_instead_of_editing_a_router() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    let steps = metaphor_codegen::commands::make::follow_up(
        &flow("cart", "Cart", "set_line"),
        &Layout::new(dir.path()),
    );
    let mount = steps.first().cloned().unwrap_or_default();
    assert!(
        mount.contains("crate::presentation::http::cart_handler::routes("),
        "{mount}"
    );
    assert!(mount.contains("crate::application::services::cart_service::CartService::new("));
    assert!(mount
        .contains("crate::infrastructure::persistence::cart_repository::CartRepositoryImpl::new("));
    Ok(())
}

#[tokio::test]
async fn a_flow_in_a_generated_crate_declares_every_file_it_needs_declared() -> TestResult {
    let dir = tempfile::tempdir()?;
    generated_shaped_crate(dir.path())?;
    metaphor_codegen::commands::make::run(dir.path(), &flow("cart", "Cart", "set_line")).await?;
    let ext = fs::read_to_string(dir.path().join("src/domain/mod.ext.rs"))?;
    assert!(
        ext.contains("pub mod repositories;"),
        "the new repositories folder: {ext}"
    );
    let manifest = fs::read_to_string(dir.path().join("metaphor.codegen.yaml"))?;
    assert!(manifest.contains("\"src/application/services/cart_service.rs\""));
    assert!(manifest.contains("\"src/domain/repositories/repository_error.rs\""));
    assert!(
        !manifest.contains("cart_service_tests.rs"),
        "the tests glob already covers them"
    );
    Ok(())
}

#[test]
fn a_consumer_writes_the_service_and_the_adapter_and_names_the_event_module() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    let action = MakeAction::Consumer {
        name: "commission".to_string(),
        module: None,
        event: "OrderPlaced".to_string(),
        once_by: None,
        delivery_error: None,
    };
    let files = plan(&action, &Layout::new(dir.path()), now())?;
    assert_eq!(
        paths(&files),
        [
            "src/application/services/commission_consumer.rs",
            "src/application/services/commission_consumer_tests.rs",
            "src/infrastructure/persistence/commission_consumer_store.rs",
        ]
    );
    let service = &files
        .iter()
        .find(|f| f.path.ends_with("commission_consumer.rs"))
        .ok_or("the consumer")?
        .content;
    assert!(service.contains("use crate::domain::events::order_placed::OrderPlaced;"));
    let adapter = &files
        .iter()
        .find(|f| f.path.ends_with("commission_consumer_store.rs"))
        .ok_or("the adapter")?
        .content;
    assert!(adapter.contains("inbox::once(&mut *self.tx, INBOX_SCHEMA, CONSUMER, event_id)"));
    assert!(
        adapter.contains("self.tx.commit()"),
        "the commit comes after the effect"
    );
    Ok(())
}

fn keyed_consumer(name: &str, key: &str, delivery_error: Option<&str>) -> MakeAction {
    MakeAction::Consumer {
        name: name.to_string(),
        module: None,
        event: "OrderPlaced".to_string(),
        once_by: Some(key.to_string()),
        delivery_error: delivery_error.map(str::to_string),
    }
}

#[test]
fn a_natural_key_consumer_writes_no_claim_and_shares_one_delivery_error() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    let layout = Layout::new(dir.path());
    let files = plan(
        &keyed_consumer("commission", "uq_commissions_order_payee", None),
        &layout,
        now(),
    )?;
    assert_eq!(
        paths(&files),
        [
            "src/application/services/commission_consumer.rs",
            "src/application/services/commission_consumer_tests.rs",
            "src/application/services/delivery_error.rs",
            "src/application/services/delivery_error_tests.rs",
            "src/infrastructure/persistence/commission_consumer_store.rs",
            "src/infrastructure/persistence/commission_consumer_store_tests.rs",
            "src/infrastructure/persistence/delivery_error_edge.rs",
        ]
    );
    let adapter = &files
        .iter()
        .find(|f| f.path.ends_with("commission_consumer_store.rs"))
        .ok_or("the adapter")?
        .content;
    assert!(adapter.contains("pub const ONCE_BY: &str = \"uq_commissions_order_payee\";"));
    assert!(!adapter.contains("inbox::"), "no inbox claim");
    assert!(
        !adapter.contains("backbone_outbox"),
        "the adapter needs no outbox crate"
    );
    let shared: Vec<bool> = files
        .iter()
        .filter(|f| f.path.to_string_lossy().contains("delivery_error"))
        .map(|f| f.keep_existing)
        .collect();
    assert_eq!(
        shared,
        [true, true, true],
        "written once, never overwritten"
    );

    // A second consumer of the kind shares the first one's DeliveryError instead of clashing.
    write_all(dir.path(), &files)?;
    let second = plan(
        &keyed_consumer("payout", "uq_payouts_order_payee", None),
        &layout,
        now(),
    )?;
    let report = write_all(dir.path(), &second)?;
    assert_eq!(
        report.kept.len(),
        3,
        "the shared files were left alone: {:?}",
        report.kept
    );
    Ok(())
}

#[test]
fn a_natural_key_consumer_can_answer_with_a_delivery_error_the_crate_already_has() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    let layout = Layout::new(dir.path());
    let named = keyed_consumer(
        "commission",
        "uq_x_order",
        Some("crate::presentation::messaging"),
    );
    let missing = plan(&named, &layout, now())
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(
        missing.contains("is not a module of this crate"),
        "{missing}"
    );

    fs::create_dir_all(dir.path().join("src/presentation/messaging"))?;
    fs::write(dir.path().join("src/presentation/messaging/mod.rs"), "")?;
    let files = plan(&named, &layout, now())?;
    assert_eq!(
        files.len(),
        4,
        "no second DeliveryError: {:?}",
        paths(&files)
    );
    assert!(files
        .iter()
        .all(|f| !f.path.to_string_lossy().contains("delivery_error")));
    let consumer = &files
        .iter()
        .find(|f| f.path.ends_with("commission_consumer.rs"))
        .ok_or("the consumer")?
        .content;
    assert!(consumer.contains("use crate::presentation::messaging::DeliveryError;"));
    Ok(())
}

#[test]
fn a_natural_key_consumer_needs_a_key_that_states_something() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    let layout = Layout::new(dir.path());
    for key in ["", "natural-key", "todo", "two\nlines"] {
        assert!(
            plan(&keyed_consumer("commission", key, None), &layout, now()).is_err(),
            "{key:?}"
        );
    }
    // The delivery error belongs to the variant: the inbox consumer has its own error type.
    let stray = MakeAction::Consumer {
        name: "commission".to_string(),
        module: None,
        event: "OrderPlaced".to_string(),
        once_by: None,
        delivery_error: Some("crate::presentation::messaging".to_string()),
    };
    assert!(plan(&stray, &layout, now()).is_err());
    Ok(())
}

#[test]
fn the_steps_after_a_natural_key_consumer_name_the_key_and_leave_out_the_inbox() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    let layout = Layout::new(dir.path());
    let steps = metaphor_codegen::commands::make::follow_up(
        &keyed_consumer("commission", "uq_commissions_order_payee", None),
        &layout,
    )
    .join("\n");
    assert!(steps.contains("uq_commissions_order_payee"), "{steps}");
    assert!(steps.contains("settle"), "{steps}");
    assert!(
        steps.contains("delivery_error.rs is the crate's one DeliveryError"),
        "{steps}"
    );
    assert!(
        !steps.contains("inbox_consumed"),
        "no inbox table is needed: {steps}"
    );
    let inbox = metaphor_codegen::commands::make::follow_up(
        &MakeAction::Consumer {
            name: "commission".to_string(),
            module: None,
            event: "OrderPlaced".to_string(),
            once_by: None,
            delivery_error: None,
        },
        &layout,
    )
    .join("\n");
    assert!(
        inbox.contains("inbox_consumed"),
        "the default still needs the inbox: {inbox}"
    );
    Ok(())
}

#[test]
fn a_generated_folder_with_no_extension_hook_gives_way_to_the_hand_written_plural() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    write_generated(dir.path(), "src/domain/event/mod.rs", GENERATED)?;
    let action = MakeAction::Event {
        name: "OrderShipped".to_string(),
        module: None,
        entity: None,
    };
    let files = plan(&action, &Layout::new(dir.path()), now())?;
    assert!(
        files
            .iter()
            .all(|f| f.path.starts_with("src/domain/events/")),
        "the generated src/domain/event cannot take hand code: {:?}",
        paths(&files)
    );
    // With a hook the generated folder is fine to use.
    write_generated(dir.path(), "src/domain/event/mod.ext.rs", "")?;
    let files = plan(&action, &Layout::new(dir.path()), now())?;
    assert!(files
        .iter()
        .all(|f| f.path.starts_with("src/domain/event/")));
    Ok(())
}

#[test]
fn a_flow_and_a_handler_say_which_permissions_to_grant() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    let layout = Layout::new(dir.path());
    let flow_steps = metaphor_codegen::commands::make::follow_up(
        &flow("delivery_note", "DeliveryNote", "confirm"),
        &layout,
    );
    let last = flow_steps.last().cloned().unwrap_or_default();
    assert!(
        last.contains("`delivery_note:read`, `delivery_note:confirm`"),
        "{last}"
    );
    let crud = MakeAction::Handler {
        name: "payment".to_string(),
        module: None,
        crud: true,
        error_helper: None,
    };
    let steps = metaphor_codegen::commands::make::follow_up(&crud, &layout);
    assert!(
        steps[0].contains("`payment:read`, `payment:create`, `payment:update`, `payment:delete`")
    );
    Ok(())
}

#[tokio::test]
async fn a_flow_declares_its_permissions_in_the_model_index_so_doctor_knows_them() -> TestResult {
    let dir = tempfile::tempdir()?;
    crate_root(dir.path())?;
    write_generated(
        dir.path(),
        "schema/models/index.model.yaml",
        "module: m\nversion: 2\n\nimports:\n  - a.model.yaml\n",
    )?;
    metaphor_codegen::commands::make::run(
        dir.path(),
        &flow("delivery_note", "DeliveryNote", "confirm"),
    )
    .await?;
    let index = fs::read_to_string(dir.path().join("schema/models/index.model.yaml"))?;
    assert_eq!(
        index,
        "module: m\nversion: 2\n\nimports:\n  - a.model.yaml\n\nauthorization:\n  permissions:\n    delivery_note: [read, confirm]\n"
    );
    let handler = fs::read_to_string(
        dir.path()
            .join("src/presentation/http/delivery_note_handler.rs"),
    )?;
    assert!(handler.contains("guarded(get(read), \"delivery_note:read\")"));
    assert!(handler.contains("guarded(put(apply), \"delivery_note:confirm\")"));
    assert!(!handler
        .lines()
        .any(|l| !l.trim_start().starts_with("//!") && l.contains("// unguarded")));
    Ok(())
}

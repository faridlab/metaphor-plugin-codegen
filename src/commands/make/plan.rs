//! What each `make` command writes, worked out without touching the disk.
//!
//! [`plan`] turns a command into the list of files it would create. The writer in `writer.rs` puts
//! them on disk, and the conformance test renders every command through the same function, so
//! what the test checks is exactly what a user gets.

use anyhow::{bail, Result};
use chrono::{DateTime, Utc};
use std::path::{Path, PathBuf};

use super::layout::Layout;
use super::names::{to_snake_case, Names};
use super::templates::{self, render, Template};
use super::{extension, hook_rule, shapes, MakeAction};

/// One file a `make` command creates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedFile {
    /// The template it was rendered from (`Template::id`).
    pub template: &'static str,
    /// Where it goes, relative to the crate root.
    pub path: PathBuf,
    /// The rendered text.
    pub content: String,
    /// Lines to add to the folder's module file (`mod.rs`, or `mod.ext.rs` when the folder has
    /// one) so the new file is part of the crate.
    pub registers: Vec<String>,
    /// A support file shared by several scaffolds: left alone when it already exists, instead of
    /// being reported as a conflict.
    pub keep_existing: bool,
    /// The file is an existing one with a change applied (a rule appended to a hook file): the
    /// content is the whole new text, and it is written over the old one.
    pub replaces_existing: bool,
}

pub(super) fn file_of(template: &Template, dir: &Path, file_name: &str, values: &[(&str, &str)]) -> PlannedFile {
    PlannedFile {
        template: template.id,
        path: dir.join(file_name),
        content: render(template, values),
        registers: Vec::new(),
        keep_existing: false,
        replaces_existing: false,
    }
}

/// A source file that its folder's module file must declare.
pub(super) fn module_file(
    template: &Template,
    dir: &Path,
    stem: &str,
    values: &[(&str, &str)],
) -> PlannedFile {
    PlannedFile {
        registers: vec![format!("pub mod {stem};")],
        ..file_of(template, dir, &format!("{stem}.rs"), values)
    }
}

/// A unit-test file beside its source file; the source declares it, so it is not registered.
fn tests_file(template: &Template, dir: &Path, stem: &str, values: &[(&str, &str)]) -> PlannedFile {
    file_of(template, dir, &format!("{stem}_tests.rs"), values)
}

/// A source file with its sibling test file, both in `dir`.
pub(super) fn with_tests(
    (source, tests): (&Template, &Template),
    dir: &Path,
    stem: &str,
    values: &[(&str, &str)],
) -> Vec<PlannedFile> {
    vec![
        module_file(source, dir, stem, values),
        tests_file(tests, dir, stem, values),
    ]
}

/// The files `action` creates in the crate described by `layout`; `now` stamps a migration's name.
/// Commands that only print guidance (`module`, `entity`, `test`) create nothing.
///
/// # Errors
///
/// Fails when a name is not usable, or the database is not supported.
pub fn plan(action: &MakeAction, layout: &Layout, now: DateTime<Utc>) -> Result<Vec<PlannedFile>> {
    match action {
        MakeAction::Module { .. } | MakeAction::Entity { .. } | MakeAction::Test { .. } => {
            Ok(Vec::new())
        }
        MakeAction::Command { name, entity, .. } => plan_command(name, entity, layout),
        MakeAction::Query { name, entity, .. } => plan_query(name, entity, layout),
        MakeAction::Repository { name, database, .. } => plan_repository(name, database, layout),
        MakeAction::Handler { name, crud, .. } => plan_handler(name, *crud, layout),
        MakeAction::Aggregate { name, .. } => plan_aggregate(name, layout),
        MakeAction::Refusal { name, .. } => shapes::plan_refusal(name, layout),
        MakeAction::Ext {
            path, declarations, ..
        } => extension::plan_ext(layout.root(), path, *declarations),
        MakeAction::HookRule {
            file_stem,
            id,
            name,
            error_code,
            entity,
            when,
            ..
        } => hook_rule::plan_hook_rule(
            layout,
            &hook_rule::Request {
                stem: file_stem,
                id,
                name,
                error_code,
                entity: entity.as_deref(),
                when,
            },
        ),
        MakeAction::Flow { .. } | MakeAction::Consumer { .. } => Ok(Vec::new()),
        MakeAction::Service { name, .. } => plan_service(name, layout),
        MakeAction::Event { name, entity, .. } => plan_event(name, entity.as_deref(), layout),
        MakeAction::Migration {
            name,
            create,
            table,
            ..
        } => Ok(plan_migration(
            name,
            create.as_deref(),
            table.as_deref(),
            layout,
            now,
        )),
        MakeAction::ValueObject { name, .. } => plan_value_object(name, layout),
        MakeAction::Specification { name, .. } => plan_specification(name, layout),
    }
}

fn plan_command(name: &str, entity: &str, layout: &Layout) -> Result<Vec<PlannedFile>> {
    let n = Names::parse(name)?;
    let entity = Names::parse(entity)?;
    let values = [
        ("COMMAND_NAME", n.pascal.as_str()),
        ("COMMAND_NAME_SNAKE", n.snake.as_str()),
        ("COMMAND_DESCRIPTION", n.words.as_str()),
        ("ENTITY_NAME", entity.pascal.as_str()),
        ("ENTITY_NAME_WORDS", entity.words.as_str()),
    ];
    Ok(with_tests(
        (&templates::COMMAND, &templates::COMMAND_TESTS),
        &layout.commands(),
        &n.snake,
        &values,
    ))
}

fn plan_query(name: &str, entity: &str, layout: &Layout) -> Result<Vec<PlannedFile>> {
    let n = Names::parse(name)?;
    let entity = Names::parse(entity)?;
    let values = [
        ("QUERY_NAME", n.pascal.as_str()),
        ("QUERY_NAME_SNAKE", n.snake.as_str()),
        ("ENTITY_NAME", entity.pascal.as_str()),
    ];
    Ok(with_tests(
        (&templates::QUERY, &templates::QUERY_TESTS),
        &layout.queries(),
        &n.snake,
        &values,
    ))
}

fn plan_handler(name: &str, crud: bool, layout: &Layout) -> Result<Vec<PlannedFile>> {
    let n = Names::parse(name)?;
    let templates = if crud {
        (&templates::HANDLER_CRUD, &templates::HANDLER_CRUD_TESTS)
    } else {
        (&templates::HANDLER, &templates::HANDLER_TESTS)
    };
    let values = [
        ("HANDLER_NAME", n.pascal.as_str()),
        ("HANDLER_NAME_SNAKE", n.snake.as_str()),
        ("HANDLER_NAME_WORDS", n.words.as_str()),
        ("COLLECTION", n.plural.as_str()),
    ];
    Ok(with_tests(
        templates,
        &layout.handlers(),
        &format!("{}_handler", n.snake),
        &values,
    ))
}

fn plan_aggregate(name: &str, layout: &Layout) -> Result<Vec<PlannedFile>> {
    let n = Names::parse(name)?;
    let values = [
        ("AGGREGATE_NAME", n.pascal.as_str()),
        ("AGGREGATE_NAME_SNAKE", n.snake.as_str()),
        ("AGGREGATE_NAME_WORDS", n.words.as_str()),
    ];
    Ok(with_tests(
        (&templates::AGGREGATE, &templates::AGGREGATE_TESTS),
        &layout.aggregates(),
        &n.snake,
        &values,
    ))
}

fn plan_service(name: &str, layout: &Layout) -> Result<Vec<PlannedFile>> {
    let n = Names::parse(name)?;
    let values = [
        ("SERVICE_NAME", n.pascal.as_str()),
        ("SERVICE_NAME_SNAKE", n.snake.as_str()),
        ("SERVICE_DESCRIPTION", n.words.as_str()),
    ];
    Ok(with_tests(
        (&templates::SERVICE, &templates::SERVICE_TESTS),
        &layout.services(),
        &n.snake,
        &values,
    ))
}

fn plan_event(name: &str, entity: Option<&str>, layout: &Layout) -> Result<Vec<PlannedFile>> {
    let n = Names::parse(name)?;
    let entity_snake = entity.map_or_else(
        || Ok("entity".to_string()),
        |e| Names::parse(e).map(|e| e.snake),
    )?;
    let values = [
        ("EVENT_NAME", n.pascal.as_str()),
        ("EVENT_NAME_SNAKE", n.snake.as_str()),
        ("ENTITY_NAME_SNAKE", entity_snake.as_str()),
    ];
    Ok(with_tests(
        (&templates::EVENT, &templates::EVENT_TESTS),
        &layout.events(),
        &n.snake,
        &values,
    ))
}

fn plan_value_object(name: &str, layout: &Layout) -> Result<Vec<PlannedFile>> {
    let n = Names::parse(name)?;
    let values = [
        ("VALUE_OBJECT_NAME", n.pascal.as_str()),
        ("VALUE_OBJECT_NAME_SNAKE", n.snake.as_str()),
    ];
    Ok(with_tests(
        (&templates::VALUE_OBJECT, &templates::VALUE_OBJECT_TESTS),
        &layout.value_objects(),
        &n.snake,
        &values,
    ))
}

fn plan_specification(name: &str, layout: &Layout) -> Result<Vec<PlannedFile>> {
    let n = Names::parse(name)?;
    let values = [
        ("SPEC_NAME", n.pascal.as_str()),
        ("SPEC_NAME_SNAKE", n.snake.as_str()),
    ];
    Ok(with_tests(
        (&templates::SPECIFICATION, &templates::SPECIFICATION_TESTS),
        &layout.specifications(),
        &n.snake,
        &values,
    ))
}

fn plan_repository(name: &str, database: &str, layout: &Layout) -> Result<Vec<PlannedFile>> {
    if database != "postgres" {
        bail!("database '{database}' is not supported: make repository writes a Postgres implementation");
    }
    let n = Names::parse(name)?;
    let ports = layout.repositories();
    let ports_module = ports.file_name().map_or_else(
        || "repositories".to_string(),
        |f| f.to_string_lossy().into_owned(),
    );
    let values = [
        ("ENTITY_NAME", n.pascal.as_str()),
        ("ENTITY_NAME_SNAKE", n.snake.as_str()),
        ("COLLECTION", n.plural.as_str()),
        ("REPOSITORIES_MOD", ports_module.as_str()),
    ];
    let persistence = layout.persistence();
    let stem = format!("{}_repository", n.snake);
    // The error type every port returns, and the conversion from the database's error, are shared
    // by all repositories: written once, then left alone.
    let shared =
        |template: &Template, dir: &Path, name: &str, registers: Vec<String>| PlannedFile {
            registers,
            keep_existing: true,
            ..file_of(template, dir, name, &values)
        };
    Ok(vec![
        module_file(&templates::REPOSITORY_TRAIT, &ports, &stem, &values),
        module_file(
            &templates::REPOSITORY_POSTGRES,
            &persistence,
            &stem,
            &values,
        ),
        shared(
            &templates::REPOSITORY_ERROR,
            &ports,
            "repository_error.rs",
            vec![
                "pub mod repository_error;".to_string(),
                "pub use repository_error::{RepoResult, RepositoryError};".to_string(),
            ],
        ),
        shared(
            &templates::REPOSITORY_ERROR_TESTS,
            &ports,
            "repository_error_tests.rs",
            Vec::new(),
        ),
        shared(
            &templates::REPOSITORY_ERROR_EDGE,
            &persistence,
            "repository_error_edge.rs",
            vec!["mod repository_error_edge;".to_string()],
        ),
    ])
}

fn plan_migration(
    name: &str,
    create: Option<&str>,
    table: Option<&str>,
    layout: &Layout,
    now: DateTime<Utc>,
) -> Vec<PlannedFile> {
    let migration = format!("{}_{name}", now.format("%Y%m%d%H%M%S"));
    let dir = layout.migrations();
    let (up, down, table_name) = match (create, table) {
        (Some(t), _) => (
            &templates::MIGRATION_CREATE_UP,
            &templates::MIGRATION_CREATE_DOWN,
            Some(to_snake_case(t)),
        ),
        (None, Some(t)) => (
            &templates::MIGRATION_ALTER_UP,
            &templates::MIGRATION_ALTER_DOWN,
            Some(to_snake_case(t)),
        ),
        (None, None) => (
            &templates::MIGRATION_PLAIN_UP,
            &templates::MIGRATION_PLAIN_DOWN,
            None,
        ),
    };
    let table_name = table_name.unwrap_or_default();
    let values = [
        ("MIGRATION_NAME", migration.as_str()),
        ("MIGRATION_DESCRIPTION", name),
        ("TABLE_NAME", table_name.as_str()),
    ];
    vec![
        file_of(up, &dir, &format!("{migration}.up.sql"), &values),
        file_of(down, &dir, &format!("{migration}.down.sql"), &values),
    ]
}

/// Steps `make` does not take for you, to print after the files are written: wiring that differs
/// per repository, or a script that regenerates a manifest.
#[must_use]
pub fn follow_up(action: &MakeAction, layout: &Layout) -> Vec<String> {
    match action {
        MakeAction::Ext { path, .. } => vec![format!(
            "run `metaphor schema generate` so {path} declares its extension: the generator adds \
             that line only once the extension file exists, and a generated file is never edited by hand"
        )],
        _ => {
            let _ = layout;
            Vec::new()
        }
    }
}

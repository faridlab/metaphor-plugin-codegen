//! What each `make` command writes, worked out without touching the disk.
//!
//! [`plan`] turns a command into the list of files it would create. The writer in `writer.rs` puts
//! them on disk, and the conformance test renders every command through the same function, so
//! what the test checks is exactly what a user gets.

use anyhow::Result;
use chrono::{DateTime, Utc};
use std::path::{Path, PathBuf};

use super::layout::Layout;
use super::names::{to_snake_case, Names};
use super::templates::{self, render, Template};
use super::MakeAction;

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
}

fn file(template: &Template, dir: &Path, file_name: &str, values: &[(&str, &str)]) -> PlannedFile {
    PlannedFile {
        template: template.id,
        path: dir.join(file_name),
        content: render(template, values),
        registers: Vec::new(),
        keep_existing: false,
    }
}

/// A source file that its folder's module file must declare.
fn module_file(
    template: &Template,
    dir: &Path,
    stem: &str,
    values: &[(&str, &str)],
) -> PlannedFile {
    PlannedFile {
        registers: vec![format!("pub mod {stem};")],
        ..file(template, dir, &format!("{stem}.rs"), values)
    }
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
        MakeAction::Command { name, entity, .. } => {
            let n = Names::parse(name)?;
            let entity = Names::parse(entity)?;
            Ok(vec![module_file(
                &templates::COMMAND,
                &layout.commands(),
                &n.snake,
                &[
                    ("COMMAND_NAME", &n.pascal),
                    ("COMMAND_NAME_SNAKE", &n.snake),
                    ("COMMAND_DESCRIPTION", &n.words),
                    ("ENTITY_NAME", &entity.pascal),
                ],
            )])
        }
        MakeAction::Query { name, entity, .. } => {
            let n = Names::parse(name)?;
            let entity = Names::parse(entity)?;
            Ok(vec![module_file(
                &templates::QUERY,
                &layout.queries(),
                &n.snake,
                &[
                    ("QUERY_NAME", &n.pascal),
                    ("QUERY_NAME_SNAKE", &n.snake),
                    ("ENTITY_NAME", &entity.pascal),
                ],
            )])
        }
        MakeAction::Repository { name, database, .. } => plan_repository(name, database, layout),
        MakeAction::Handler { name, crud, .. } => {
            let n = Names::parse(name)?;
            let template = if *crud {
                &templates::HANDLER_CRUD
            } else {
                &templates::HANDLER
            };
            Ok(vec![module_file(
                template,
                &layout.handlers(),
                &format!("{}_handler", n.snake),
                &[
                    ("HANDLER_NAME", &n.pascal),
                    ("HANDLER_NAME_SNAKE", &n.snake),
                    ("COLLECTION", &n.plural),
                ],
            )])
        }
        MakeAction::Service { name, .. } => {
            let n = Names::parse(name)?;
            Ok(vec![module_file(
                &templates::SERVICE,
                &layout.services(),
                &n.snake,
                &[
                    ("SERVICE_NAME", &n.pascal),
                    ("SERVICE_NAME_SNAKE", &n.snake),
                    ("SERVICE_DESCRIPTION", &n.words),
                ],
            )])
        }
        MakeAction::Event {
            name,
            module,
            entity,
        } => {
            let n = Names::parse(name)?;
            let entity_snake = entity.as_deref().map_or_else(
                || Ok("entity".to_string()),
                |e| Names::parse(e).map(|e| e.snake),
            )?;
            let module_label = module.as_deref().unwrap_or_default();
            let values = [
                ("EVENT_NAME", n.pascal.as_str()),
                ("EVENT_NAME_SNAKE", n.snake.as_str()),
                ("ENTITY_NAME_SNAKE", entity_snake.as_str()),
                ("MODULE_NAME", module_label),
            ];
            Ok(vec![
                file(
                    &templates::EVENT_PROTO,
                    Path::new("proto/domain/event"),
                    &format!("{}.proto", n.snake),
                    &values,
                ),
                module_file(&templates::EVENT, &layout.events(), &n.snake, &values),
            ])
        }
        MakeAction::Migration {
            name,
            create,
            table,
            ..
        } => plan_migration(name, create.as_deref(), table.as_deref(), layout, now),
        MakeAction::ValueObject { name, module } => {
            let n = Names::parse(name)?;
            let module_label = module.as_deref().unwrap_or_default();
            let values = [
                ("VALUE_OBJECT_NAME", n.pascal.as_str()),
                ("VALUE_OBJECT_NAME_SNAKE", n.snake.as_str()),
                ("MODULE_NAME", module_label),
            ];
            Ok(vec![
                file(
                    &templates::VALUE_OBJECT_PROTO,
                    Path::new("proto/domain/value_object"),
                    &format!("{}.proto", n.snake),
                    &values,
                ),
                module_file(
                    &templates::VALUE_OBJECT,
                    &layout.value_objects(),
                    &n.snake,
                    &values,
                ),
            ])
        }
        MakeAction::Specification { name, .. } => {
            let n = Names::parse(name)?;
            Ok(vec![module_file(
                &templates::SPECIFICATION,
                &layout.specifications(),
                &n.snake,
                &[("SPEC_NAME", &n.pascal), ("SPEC_NAME_SNAKE", &n.snake)],
            )])
        }
    }
}

fn plan_repository(name: &str, database: &str, layout: &Layout) -> Result<Vec<PlannedFile>> {
    let n = Names::parse(name)?;
    let values = [
        ("ENTITY_NAME", n.pascal.as_str()),
        ("ENTITY_NAME_SNAKE", n.snake.as_str()),
        ("COLLECTION", n.plural.as_str()),
    ];
    let (implementation, prefix) = if database == "postgres" {
        (&templates::REPOSITORY_POSTGRES, "postgres")
    } else {
        (&templates::REPOSITORY_MONGO, "mongo")
    };
    Ok(vec![
        module_file(
            &templates::REPOSITORY_TRAIT,
            &layout.repositories(),
            &format!("{}_repository", n.snake),
            &values,
        ),
        module_file(
            implementation,
            &layout.persistence(),
            &format!("{prefix}_{}_repository", n.snake),
            &values,
        ),
    ])
}

fn plan_migration(
    name: &str,
    create: Option<&str>,
    table: Option<&str>,
    layout: &Layout,
    now: DateTime<Utc>,
) -> Result<Vec<PlannedFile>> {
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
    Ok(vec![
        file(up, &dir, &format!("{migration}.up.sql"), &values),
        file(down, &dir, &format!("{migration}.down.sql"), &values),
    ])
}

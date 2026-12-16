//! What each `make` command writes, worked out without touching the disk.
//!
//! [`plan`] turns a command into the list of files it would create. The writer in `writer.rs` puts
//! them on disk, and the conformance test renders every command through the same function, so
//! what the test checks is exactly what a user gets.

use anyhow::{bail, Result};
use chrono::{DateTime, Utc};
use std::path::{Path, PathBuf};

use super::layout::Layout;
use super::names::Names;
use super::templates::{self, render, Template};
use super::{error_helper, extension, hook_rule, once_by, permissions, shapes, MakeAction};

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

pub(super) fn file_of(
    template: &Template,
    dir: &Path,
    file_name: &str,
    values: &[(&str, &str)],
) -> PlannedFile {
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
        MakeAction::Module { .. }
        | MakeAction::Entity { .. }
        | MakeAction::Test { .. }
        | MakeAction::Patterns { .. }
        | MakeAction::Snippets { .. }
        | MakeAction::Check { .. } => Ok(Vec::new()),
        MakeAction::Command { name, entity, .. } => plan_command(name, entity, layout),
        MakeAction::Query { name, entity, .. } => plan_query(name, entity, layout),
        MakeAction::Repository { name, database, .. } => plan_repository(name, database, layout),
        MakeAction::Handler {
            name,
            crud,
            error_helper,
            ..
        } => plan_handler(name, *crud, error_helper.as_deref(), layout),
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
        MakeAction::Consumer {
            name,
            event,
            once_by,
            delivery_error,
            ..
        } => shapes::plan_consumer(
            name,
            event,
            once_by.as_deref(),
            delivery_error.as_deref(),
            layout,
        ),
        MakeAction::Flow {
            name, entity, verb, ..
        } => shapes::plan_flow(name, entity, verb, layout),
        MakeAction::Service { name, .. } => plan_service(name, layout),
        MakeAction::Event { name, entity, .. } => plan_event(name, entity.as_deref(), layout),
        MakeAction::Migration {
            name,
            create,
            table,
            rls,
            ..
        } => plan_migration(
            name,
            create.as_deref(),
            table.as_deref(),
            rls.as_deref(),
            layout,
            now,
        ),
        MakeAction::ValueObject { name, .. } => plan_value_object(name, layout),
        MakeAction::Specification { name, .. } => plan_specification(name, layout),
        MakeAction::StateSpecSupport { .. } => Ok(plan_state_spec(layout)),
    }
}

/// `make state-spec-support`: the machine loader and its tests, declared for tests only.
fn plan_state_spec(layout: &Layout) -> Vec<PlannedFile> {
    let stem = "state_spec_test_support";
    let mut files = with_tests(
        (&templates::STATE_SPEC, &templates::STATE_SPEC_TESTS),
        &layout.shared(),
        stem,
        &[],
    );
    if let Some(source) = files.first_mut() {
        source.registers = vec![format!(
            "/// Test support: the state machines declared in `schema/hooks`, loaded as data.\n#[cfg(test)]\npub(crate) mod {stem};"
        )];
    }
    files
}

/// Whether the crate's manifest names `serde_yaml` as a dependency of any kind.
fn has_serde_yaml(layout: &Layout) -> bool {
    std::fs::read_to_string(layout.root().join("Cargo.toml")).is_ok_and(|text| {
        text.lines()
            .any(|l| l.trim_start().starts_with("serde_yaml"))
    })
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

fn plan_handler(
    name: &str,
    crud: bool,
    helper: Option<&str>,
    layout: &Layout,
) -> Result<Vec<PlannedFile>> {
    let n = Names::parse(name)?;
    let helper = error_helper::resolve(layout.root(), helper)?;
    let answers = error_helper::values(helper.as_deref());
    let templates = if crud {
        (&templates::HANDLER_CRUD, &templates::HANDLER_CRUD_TESTS)
    } else {
        (&templates::HANDLER, &templates::HANDLER_TESTS)
    };
    let mut values = vec![
        ("HANDLER_NAME", n.pascal.as_str()),
        ("HANDLER_NAME_SNAKE", n.snake.as_str()),
        ("HANDLER_NAME_WORDS", n.words.as_str()),
        ("COLLECTION", n.plural.as_str()),
    ];
    values.extend(answers.iter().map(|(key, text)| (*key, text.as_str())));
    let mut files = with_tests(
        templates,
        &layout.handlers(),
        &format!("{}_handler", n.snake),
        &values,
    );
    let actions: &[&str] = if crud {
        &["read", "create", "update", "delete"]
    } else {
        &["read"]
    };
    files.extend(permissions::declare_permissions(layout, &n.snake, actions));
    Ok(files)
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
    let mut files = vec![
        module_file(&templates::REPOSITORY_TRAIT, &ports, &stem, &values),
        module_file(
            &templates::REPOSITORY_POSTGRES,
            &persistence,
            &stem,
            &values,
        ),
    ];
    files.extend(shared_repository_files(&ports, &persistence, &values));
    Ok(files)
}

/// The error type every port returns, and the conversion from the database's error, are shared
/// by all repositories: written once, then left alone.
pub(super) fn shared_repository_files(
    ports: &Path,
    persistence: &Path,
    values: &[(&str, &str)],
) -> Vec<PlannedFile> {
    let shared =
        |template: &Template, dir: &Path, name: &str, registers: Vec<String>| PlannedFile {
            registers,
            keep_existing: true,
            ..file_of(template, dir, name, values)
        };
    vec![
        shared(
            &templates::REPOSITORY_ERROR,
            ports,
            "repository_error.rs",
            vec![
                "pub mod repository_error;".to_string(),
                "pub use repository_error::{RepoResult, RepositoryError};".to_string(),
            ],
        ),
        shared(
            &templates::REPOSITORY_ERROR_TESTS,
            ports,
            "repository_error_tests.rs",
            Vec::new(),
        ),
        shared(
            &templates::REPOSITORY_ERROR_EDGE,
            persistence,
            "repository_error_edge.rs",
            vec!["mod repository_error_edge;".to_string()],
        ),
    ]
}

/// A fence for `--rls`: the column it reads, the setting the request connection carries, and the
/// policy expression over them.
struct Fence {
    name: &'static str,
    column: &'static str,
    variable: &'static str,
    expression: &'static str,
}

fn fence_named(name: &str) -> Result<Fence> {
    match name {
        "org" => Ok(Fence {
            name: "org",
            column: "org_unit_id",
            variable: "app.scope_unit_ids",
            expression: "org_unit_id = ANY(string_to_array(current_setting('app.scope_unit_ids', true), ',')::uuid[])",
        }),
        "company" => Ok(Fence {
            name: "company",
            column: "company_id",
            variable: "app.company_id",
            expression: "company_id = NULLIF(current_setting('app.company_id', true), '')::uuid",
        }),
        "actor" => Ok(Fence {
            name: "actor",
            column: "user_id",
            variable: "app.actor",
            expression: "user_id = NULLIF(current_setting('app.actor', true), '')::uuid",
        }),
        other => bail!("fence '{other}' is not known: use org, company or actor"),
    }
}

/// A table as `table` or `schema.table`, each part in snake case.
fn table_parts(table: &str) -> Result<(Option<String>, String)> {
    let mut parts = table.split('.');
    let (first, second, rest) = (parts.next(), parts.next(), parts.next());
    let usable = |p: &str| Names::parse(p).map(|n| n.snake);
    match (first, second, rest) {
        (Some(t), None, None) => Ok((None, usable(t)?)),
        (Some(s), Some(t), None) => Ok((Some(usable(s)?), usable(t)?)),
        _ => bail!("'{table}' is not a table name: write `table` or `schema.table`"),
    }
}

fn plan_migration(
    name: &str,
    create: Option<&str>,
    table: Option<&str>,
    rls: Option<&str>,
    layout: &Layout,
    now: DateTime<Utc>,
) -> Result<Vec<PlannedFile>> {
    let migration = format!("{}_{name}", now.format("%Y%m%d%H%M%S"));
    let dir = layout.migrations();
    let target = create.or(table);
    let (schema, bare) = match target {
        Some(t) => {
            let (schema, bare) = table_parts(t)?;
            (schema, bare)
        }
        None => (None, String::new()),
    };
    let reference = schema
        .as_ref()
        .map_or_else(|| bare.clone(), |s| format!("{s}.{bare}"));
    let schema_dot = schema.map_or_else(String::new, |s| format!("{s}."));
    let fence = match rls {
        Some(f) => Some(fence_named(f)?),
        None => None,
    };
    if fence.is_some() && target.is_none() {
        bail!("--rls needs the table: add --create <table> for a new one or --table <table> for one that exists");
    }
    let (up, down) = match (create.is_some(), target.is_some(), fence.is_some()) {
        (true, _, true) => (
            &templates::MIGRATION_RLS_CREATE_UP,
            &templates::MIGRATION_RLS_CREATE_DOWN,
        ),
        (false, true, true) => (
            &templates::MIGRATION_RLS_ALTER_UP,
            &templates::MIGRATION_RLS_ALTER_DOWN,
        ),
        (true, _, false) => (
            &templates::MIGRATION_CREATE_UP,
            &templates::MIGRATION_CREATE_DOWN,
        ),
        (false, true, false) => (
            &templates::MIGRATION_ALTER_UP,
            &templates::MIGRATION_ALTER_DOWN,
        ),
        (false, false, _) => (
            &templates::MIGRATION_PLAIN_UP,
            &templates::MIGRATION_PLAIN_DOWN,
        ),
    };
    let fence_values = fence.as_ref();
    let values = [
        ("MIGRATION_NAME", migration.as_str()),
        ("MIGRATION_DESCRIPTION", name),
        ("TABLE_NAME", bare.as_str()),
        ("TABLE_REF", reference.as_str()),
        ("SCHEMA_DOT", schema_dot.as_str()),
        ("FENCE_NAME", fence_values.map_or("", |f| f.name)),
        ("FENCE_COLUMN", fence_values.map_or("", |f| f.column)),
        ("FENCE_VARIABLE", fence_values.map_or("", |f| f.variable)),
        (
            "FENCE_EXPRESSION",
            fence_values.map_or("", |f| f.expression),
        ),
    ];
    Ok(vec![
        file_of(up, &dir, &format!("{migration}.up.sql"), &values),
        file_of(down, &dir, &format!("{migration}.down.sql"), &values),
    ])
}

/// Steps `make` does not take for you, to print after the files are written: wiring that differs
/// per repository, or a script that regenerates a manifest.
#[must_use]
pub fn follow_up(action: &MakeAction, layout: &Layout) -> Vec<String> {
    match action {
        MakeAction::StateSpecSupport { .. } => {
            let mut steps = Vec::new();
            if !has_serde_yaml(layout) {
                steps.push(
                    "add `serde_yaml = \"0.9\"` under [dev-dependencies] in Cargo.toml: the loader reads the hook files with it".to_string(),
                );
            }
            steps.push(
                "load a machine in a test with `Machine::load(\"<file>.hook.yaml\", \"<Entity>\", \"<field>\")` and compare it with the code's states and moves; `metaphor schema spec-guard skeleton --hook <file> --missing` writes the stubs".to_string(),
            );
            steps
        }
        MakeAction::Ext { path, .. } => vec![format!(
            "run `metaphor schema generate` so {path} declares its extension: the generator adds \
             that line only once the extension file exists, and a generated file is never edited by hand"
        )],
        MakeAction::Flow {
            name, entity, verb, ..
        } => {
            let mut steps = flow_follow_up(name, verb, layout);
            if let (Ok(e), Ok(v)) = (Names::parse(entity), Names::parse(verb)) {
                steps.push(grant_step(layout, &e.snake, &["read", v.snake.as_str()]));
            }
            steps
        }
        MakeAction::Handler { name, crud, .. } => Names::parse(name).map_or_else(
            |_| Vec::new(),
            |n| {
                let actions: &[&str] = if *crud {
                    &["read", "create", "update", "delete"]
                } else {
                    &["read"]
                };
                vec![grant_step(layout, &n.snake, actions)]
            },
        ),
        MakeAction::Consumer {
            name,
            event,
            once_by,
            delivery_error,
            ..
        } => consumer_follow_up(name, event, once_by.as_deref(), delivery_error.as_deref(), layout),
        MakeAction::Migration { rls, .. } => migration_follow_up(layout.root(), rls.is_some()),
        _ => Vec::new(),
    }
}

/// After a consumer: the effect to write, the relay to wire, and what the delivery's table needs.
fn consumer_follow_up(
    name: &str,
    event: &str,
    once_by: Option<&str>,
    delivery_error: Option<&str>,
    layout: &Layout,
) -> Vec<String> {
    let (Ok(n), Ok(e)) = (Names::parse(name), Names::parse(event)) else {
        return Vec::new();
    };
    let Some(key) = once_by else {
        return vec![
            format!(
                "write the effect in {snake}_consumer_store.rs (until then every delivery is rejected and marked dead, never dropped)",
                snake = n.snake
            ),
            format!(
                "call `{snake}_consumer(pool).handle(&event)` from the relay's publish closure, with the {event} rebuilt from the delivered record, and return its error as `OutboxError::from(error)`: Retry keeps the row pending, Rejected marks it dead",
                snake = n.snake,
                event = e.pascal
            ),
            "run `backbone_outbox::outbox::migrate` for the schema INBOX_SCHEMA names, so inbox_consumed exists".to_string(),
        ];
    };
    let mut steps = vec![
        format!(
            "write the effect in {snake}_consumer_store.rs as ONE statement that inserts all or none of it under the key {key} and does nothing when the key is there (until then every delivery is rejected and marked dead, never dropped); make sure the table carries that unique key, in a migration if it does not",
            snake = n.snake
        ),
        format!(
            "call `{snake}_consumer(pool).handle(&event)` from the relay's publish closure, with the {event} rebuilt from the delivered record, and return its error as `OutboxError::from(error)`: Retry keeps the row pending, Rejected marks it dead; with several consumers on one row, answer through `settle` so any retry keeps the row pending",
            snake = n.snake,
            event = e.pascal
        ),
        "bind the org scope on the session the statement runs on (or call a security-definer function that holds the fence), for a table behind row-level security".to_string(),
    ];
    let written = once_by::outcome(layout.root(), delivery_error)
        .is_ok_and(|outcome| outcome == once_by::Outcome::Generated);
    if written {
        steps.push(
            "delivery_error.rs is the crate's one DeliveryError: a second consumer of this kind uses it as it is, and a crate that already has one names its module with `--delivery-error` (or `delivery_error:` in metaphor.codegen.yaml) instead".to_string(),
        );
    }
    steps
}

/// After a migration: regenerate the manifest the repository keeps of its up files, and, for a
/// fenced table, grant the application role. `make` prints the steps and runs no repository script.
fn migration_follow_up(root: &Path, fenced: bool) -> Vec<String> {
    let mut steps = Vec::new();
    if root.join("migrations.manifest").is_file() {
        let script = if root.join("scripts/gen-migration-manifest.sh").is_file() {
            "scripts/gen-migration-manifest.sh"
        } else {
            "the script that regenerates it"
        };
        steps.push(format!(
            "migrations.manifest lists every up file this service expects applied: run {script} so it names the new one"
        ));
    }
    if fenced && root.join("scripts/rls_app_role.sql").is_file() {
        steps.push(
            "after applying the migration, run scripts/rls_app_role.sql again as the database owner so the application role is granted the new table"
                .to_string(),
        );
    }
    steps
}

/// How a flow joins the router: the line to add differs per repository, so `make` prints it.
fn flow_follow_up(name: &str, verb: &str, layout: &Layout) -> Vec<String> {
    let Ok(n) = Names::parse(name) else {
        return Vec::new();
    };
    let handlers = layout.handlers();
    let services = layout.application_services();
    let persistence = layout.persistence();
    let module = |dir: &Path| {
        dir.strip_prefix("src")
            .unwrap_or(dir)
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("::")
    };
    vec![
        format!(
            "mount the routes where the other /v1 routes are merged (the router differs per repository, so make does not edit it): `.merge(crate::{h}::{s}_handler::routes(std::sync::Arc::new(crate::{a}::{s}_service::{p}Service::new(std::sync::Arc::new(crate::{i}::{s}_repository::{p}RepositoryImpl::new(pool.clone()))))))`",
            h = module(&handlers),
            a = module(&services),
            i = module(&persistence),
            s = n.snake,
            p = n.pascal,
        ),
        format!(
            "adjust the SQL in {s}_repository.rs to the real table and columns, and replace the {verb} rule in the domain file ({s}.rs) with the domain's own",
            s = n.snake,
        ),
    ]
}

/// Every generated route is wrapped in `guarded(route, "<resource>:<action>")`, so it is closed
/// (401 without a session, 403 without the permission) until the permission is granted. Opening
/// a route stays a deliberate hand act, `// unguarded: <why>`, which `make` never writes.
fn grant_step(layout: &Layout, resource: &str, actions: &[&str]) -> String {
    let permissions: Vec<String> = actions.iter().map(|a| format!("{resource}:{a}")).collect();
    let declared = if layout
        .root()
        .join("schema/models/index.model.yaml")
        .is_file()
    {
        "declared under authorization: permissions: in schema/models/index.model.yaml"
    } else {
        "declare them under authorization: permissions: in the module's model index"
    };
    format!(
        "every route is closed until its permission is granted: the permissions are {declared}; grant {} to the roles that may call them (the identity module's grants; nothing is allowed by default)",
        permissions
            .iter()
            .map(|p| format!("`{p}`"))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

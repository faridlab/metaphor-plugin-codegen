//! Laravel-style `make` commands: scaffold one DDD building block from an embedded template.
//!
//! Each command writes into the crate it is run from (or `libs/modules/<module>` in the monorepo
//! layout), never overwrites an existing file, and adds the new file to its folder's module file.
//!
//! - `make module` creates a module (delegates to `module create`)
//! - `make entity` prints the schema-first steps for an entity
//! - `make command`, `make query` create a CQRS command or query
//! - `make repository` creates a repository trait and its Postgres implementation
//! - `make handler` creates an HTTP handler
//! - `make aggregate`, `make service`, `make event`, `make value-object`, `make spec` create
//!   domain building blocks
//! - `make migration` creates a migration with its up and down files
//! - `make patterns` renders the pattern pages; `make snippets` renders the editor snippets
//! - `make test` points to the test generator in the dev plugin
//! - `make check` judges the files a branch adds against the marks of their scaffold

pub mod check;
mod error_helper;
mod examples;
mod extension;
mod hook_rule;
mod layout;
mod names;
mod once_by;
mod patterns;
mod permissions;
mod plan;
mod shapes;
mod snippets;
mod templates;
mod user_owned;
mod writer;

use anyhow::Result;
use chrono::Utc;
use clap::Subcommand;
use colored::Colorize;
use std::path::Path;

pub use examples::{examples_for, page_path, WorkedExample, DEFAULT_PAGE};
pub use layout::{resolve_crate, Layout};
pub use names::Names;
pub use patterns::{all as all_patterns, render_pages, run as run_patterns, Example, Pattern};
pub use plan::{follow_up, plan, PlannedFile};
pub use snippets::{
    all as all_snippets, expansion as snippet_expansion, render as render_snippets,
    run as run_snippets, Snippet, FILE_NAME as SNIPPETS_FILE,
};
pub use templates::{all as all_templates, render, Template};
pub use user_owned::{declare, Declared};
pub use writer::{write_all, ManualStep, WriteReport};

/// Make command actions (Laravel-style scaffolding)
#[derive(Subcommand, Clone, Debug)]
pub enum MakeAction {
    /// Create a new module with bounded context structure
    #[command(name = "module")]
    Module {
        /// Module name (lowercase, e.g., "payments", "analytics")
        name: String,

        /// Module description
        #[arg(long)]
        description: Option<String>,
    },

    /// Create a new entity with proto definition
    #[command(name = "entity")]
    Entity {
        /// Entity name (e.g., `user`, `payment`)
        name: String,

        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,

        /// Include soft delete support
        #[arg(long)]
        soft_delete: bool,

        /// Include versioning for optimistic locking
        #[arg(long)]
        versioned: bool,
    },

    /// Create a CQRS command
    #[command(name = "command")]
    Command {
        /// Command name (e.g., `create_user`)
        name: String,

        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,

        /// Entity this command operates on
        #[arg(short, long)]
        entity: String,
    },

    /// Create a CQRS query
    #[command(name = "query")]
    Query {
        /// Query name (e.g., `list_payments`)
        name: String,

        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,

        /// Entity this query returns
        #[arg(short, long)]
        entity: String,
    },

    /// Create a repository interface and implementation
    #[command(name = "repository")]
    Repository {
        /// Entity name
        name: String,

        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,

        /// Database type (only `postgres` is supported)
        #[arg(long, default_value = "postgres", value_parser = ["postgres"])]
        database: String,
    },

    /// Create an HTTP handler
    #[command(name = "handler")]
    Handler {
        /// Handler name (e.g., `user`, `payment`)
        name: String,

        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,

        /// Generate all CRUD handlers
        #[arg(long)]
        crud: bool,

        /// Answer refusals through this module's `error_response` and `error_response_with`
        /// (e.g., `crate::shared::error_response`) instead of a private `error_body`; defaults
        /// to the `error_helper:` key of `metaphor.codegen.yaml`
        #[arg(long, value_name = "MODULE_PATH")]
        error_helper: Option<String>,
    },

    /// Create a hand-written flow in four layers: port, adapter, service and handler
    #[command(name = "flow")]
    Flow {
        /// Flow name (e.g., `cart`, `delivery_note`)
        name: String,

        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,

        /// Entity the flow changes (e.g., `Cart`)
        #[arg(short, long)]
        entity: String,

        /// The verb the flow performs, in snake case
        #[arg(long, default_value = "apply")]
        verb: String,
    },

    /// Create a refusal enum: why a call is turned down, with stable codes
    #[command(name = "refusal")]
    Refusal {
        /// Refusal name (e.g., `cart`; the type is `CartRefusal`)
        name: String,

        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,
    },

    /// Append a write-path rule to `schema/hooks/<file-stem>.hook.yaml`
    #[command(name = "hook-rule")]
    HookRule {
        /// The hook file's stem (e.g., `cart` for the file `schema/hooks/cart.hook.yaml`)
        file_stem: String,

        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,

        /// The rule's stable id (e.g., `R1647`); it must be new across `schema/hooks/*.yaml`
        #[arg(long)]
        id: String,

        /// The rule's name: a sentence in snake case (e.g., `a_cart_line_needs_a_price`)
        #[arg(long)]
        name: String,

        /// The stable error code a client sees when the rule refuses
        #[arg(long)]
        error_code: String,

        /// The entity the rule governs; defaults to the file stem in Pascal case
        #[arg(long)]
        entity: Option<String>,

        /// When it applies: create, update, delete or read
        #[arg(long, default_value = "update", value_parser = ["create", "update", "delete", "read"])]
        when: String,
    },

    /// Create the hand-code extension file beside a generated file (ADR-0031)
    #[command(name = "ext")]
    Ext {
        /// The generated file (e.g., `src/application/services/order_service.rs`)
        path: String,

        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,

        /// For `src/lib.rs`: write the crate's `src/mod.ext.rs` (declarations) instead of
        /// `src/lib.ext.rs` (the module's extension state)
        #[arg(long)]
        declarations: bool,
    },

    /// Create an idempotent event consumer: the inbox claim and the effect in one transaction, or with
    /// `--once-by` the effect alone, once-only by its natural key
    #[command(name = "consumer")]
    Consumer {
        /// Consumer name (e.g., `commission`)
        name: String,

        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,

        /// The event it consumes (e.g., `order_placed`), made by `make event`
        #[arg(short, long)]
        event: String,

        /// Write no inbox claim: the effect is once-only by this natural key (the unique
        /// constraint or columns that make a repeat write nothing, e.g.
        /// `uq_commissions_order_payee`). For a service that binds its tenancy scope per database
        /// session, where a claim and the effect cannot share a transaction
        #[arg(long, value_name = "KEY")]
        once_by: Option<String>,

        /// With `--once-by`: answer the relay with the `DeliveryError` that this module already
        /// holds (e.g., `crate::presentation::messaging`) instead of writing one; defaults to the
        /// `delivery_error:` key of `metaphor.codegen.yaml`
        #[arg(long, value_name = "MODULE_PATH", requires = "once_by")]
        delivery_error: Option<String>,
    },

    /// Judge the files a branch adds against the marks of the scaffold that writes their kind
    ///
    /// Run `metaphor make check --help` for the options and the table of kinds and marks.
    #[command(name = "check", disable_help_flag = true)]
    Check {
        /// The options of the check, read by its own parser
        #[arg(trailing_var_arg = true, allow_hyphen_values = true, num_args = 0..)]
        args: Vec<String>,
    },

    /// Render one Markdown page per make command (the pattern library), or check the pages
    #[command(name = "patterns")]
    Patterns {
        /// The folder the pages are written to (or compared with, under `--check`)
        #[arg(long)]
        out: std::path::PathBuf,

        /// Render in memory and fail, naming each page that differs from the files in `--out`
        #[arg(long)]
        check: bool,
    },

    /// Write VS Code snippets for the fragments inside a file (a refusal variant, a hook rule, a
    /// guarded route), rendered from the same templates, or check the file
    ///
    /// Writes `metaphor.code-snippets`. Nothing is written into a crate unless `--vscode` is
    /// given, and a file of snippets that this command did not write is never replaced without
    /// `--force`.
    #[command(name = "snippets")]
    Snippets {
        /// The folder the snippets file is written to (or compared with, under `--check`)
        #[arg(long, conflicts_with = "vscode", required_unless_present = "vscode")]
        out: Option<std::path::PathBuf>,

        /// Use the `.vscode` folder of the crate in the current directory, which VS Code reads
        /// for this workspace
        #[arg(long)]
        vscode: bool,

        /// Render in memory and fail when the file is missing or differs from a fresh render
        #[arg(long)]
        check: bool,

        /// Replace a snippets file that holds snippets this command did not write
        #[arg(long, conflicts_with = "check")]
        force: bool,
    },

    /// Create an aggregate root that is handed the time instead of reading the clock
    #[command(name = "aggregate")]
    Aggregate {
        /// Aggregate name (e.g., `order`, `subscription`)
        name: String,

        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,
    },

    /// Create a domain service
    #[command(name = "service")]
    Service {
        /// Service name (e.g., `payment_processor`)
        name: String,

        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,
    },

    /// Create a domain event
    #[command(name = "event")]
    Event {
        /// Event name (e.g., `user_created`)
        name: String,

        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,

        /// Entity this event relates to
        #[arg(short, long)]
        entity: Option<String>,
    },

    /// Create a test file
    #[command(name = "test")]
    Test {
        /// Test name or entity name
        name: String,

        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,

        /// Test type (unit, integration, e2e)
        #[arg(long, default_value = "unit")]
        r#type: String,
    },

    /// Create a database migration
    #[command(name = "migration")]
    Migration {
        /// Migration name (e.g., `create_users_table`, `add_email_to_users`)
        name: String,

        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,

        /// Create table migration
        #[arg(long)]
        create: Option<String>,

        /// Alter table migration
        #[arg(long)]
        table: Option<String>,

        /// Fence the table with row-level security: `org` (the request's org scope), `company`
        /// (the request's company) or `actor` (the acting user). Needs `--create` or `--table`.
        #[arg(long, value_parser = ["org", "company", "actor"])]
        rls: Option<String>,
    },

    /// Create a value object
    #[command(name = "value-object")]
    ValueObject {
        /// Value object name (e.g., `email`, `money`)
        name: String,

        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,
    },

    /// Create the test helper that loads a state machine from `schema/hooks` as data
    ///
    /// Writes `src/shared/state_spec_test_support.rs` and its tests: `Machine::load(file,
    /// entity, field)`, the call `metaphor schema spec-guard` counts as a machine's test, plus
    /// readers for the transition trigger and the functions a migration defines.
    #[command(name = "state-spec-support")]
    StateSpecSupport {
        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,
    },

    /// Create a specification (business rule)
    #[command(name = "spec")]
    Specification {
        /// Specification name (e.g., `user_is_active`)
        name: String,

        /// Target `libs/modules/<name>` crate; omit it to use the crate in the current directory
        #[arg(short, long)]
        module: Option<String>,
    },
}

impl MakeAction {
    /// The command as a person types it after `metaphor make` (`value-object`, `hook-rule`).
    #[must_use]
    pub fn command_name(&self) -> &'static str {
        match self {
            MakeAction::Module { .. } => "module",
            MakeAction::Entity { .. } => "entity",
            MakeAction::Command { .. } => "command",
            MakeAction::Query { .. } => "query",
            MakeAction::Repository { .. } => "repository",
            MakeAction::Handler { .. } => "handler",
            MakeAction::Flow { .. } => "flow",
            MakeAction::Refusal { .. } => "refusal",
            MakeAction::HookRule { .. } => "hook-rule",
            MakeAction::Ext { .. } => "ext",
            MakeAction::Consumer { .. } => "consumer",
            MakeAction::Patterns { .. } => "patterns",
            MakeAction::Snippets { .. } => "snippets",
            MakeAction::Check { .. } => "check",
            MakeAction::Aggregate { .. } => "aggregate",
            MakeAction::Service { .. } => "service",
            MakeAction::Event { .. } => "event",
            MakeAction::Test { .. } => "test",
            MakeAction::Migration { .. } => "migration",
            MakeAction::ValueObject { .. } => "value-object",
            MakeAction::StateSpecSupport { .. } => "state-spec-support",
            MakeAction::Specification { .. } => "spec",
        }
    }

    /// The `--module` the command was given, if it has one.
    fn module(&self) -> Option<&str> {
        match self {
            MakeAction::Module { .. }
            | MakeAction::Patterns { .. }
            | MakeAction::Snippets { .. }
            | MakeAction::Check { .. } => None,
            MakeAction::Entity { module, .. }
            | MakeAction::Command { module, .. }
            | MakeAction::Query { module, .. }
            | MakeAction::Repository { module, .. }
            | MakeAction::Handler { module, .. }
            | MakeAction::Aggregate { module, .. }
            | MakeAction::Flow { module, .. }
            | MakeAction::Refusal { module, .. }
            | MakeAction::HookRule { module, .. }
            | MakeAction::Ext { module, .. }
            | MakeAction::Consumer { module, .. }
            | MakeAction::Service { module, .. }
            | MakeAction::Event { module, .. }
            | MakeAction::Test { module, .. }
            | MakeAction::Migration { module, .. }
            | MakeAction::ValueObject { module, .. }
            | MakeAction::Specification { module, .. }
            | MakeAction::StateSpecSupport { module } => module.as_deref(),
        }
    }
}

/// Handle a make command, from the current directory.
///
/// # Errors
///
/// Fails when no crate is found, a name is not usable, a target file exists, or a file cannot be
/// written.
pub async fn handle_command(action: &MakeAction) -> Result<()> {
    let cwd = std::env::current_dir()?;
    run(&cwd, action).await
}

/// Handle a make command as if run from `cwd`.
///
/// # Errors
///
/// As [`handle_command`].
pub async fn run(cwd: &Path, action: &MakeAction) -> Result<()> {
    match action {
        MakeAction::Module { name, description } => make_module(name, description.as_deref()).await,
        MakeAction::Patterns { out, check } => patterns::run(out, *check),
        MakeAction::Snippets {
            out,
            vscode,
            check,
            force,
        } => snippets::run(cwd, out.as_deref(), *vscode, *check, *force),
        MakeAction::Check { args } => match check::run(cwd, args, &mut check::Console) {
            0 => Ok(()),
            status => Err(check::CheckFailed(status).into()),
        },
        MakeAction::Entity { name, module, .. } => {
            print_entity_guidance(name, module.as_deref());
            Ok(())
        }
        MakeAction::Test {
            name,
            module,
            r#type,
        } => {
            print_test_guidance(name, module.as_deref(), r#type);
            Ok(())
        }
        _ => {
            let root = resolve_crate(cwd, action.module())?;
            let files = plan(action, &Layout::new(&root), Utc::now())?;
            let report = write_all(&root, &files)?;
            // Only what the generator could overwrite or delete needs declaring: not the schema
            // sources it reads.
            let to_declare: Vec<_> = report
                .created
                .iter()
                .filter(|p| !p.starts_with("schema"))
                .cloned()
                .collect();
            let declared = declare(&root, &to_declare)?;
            print_report(&report, &declared);
            for line in follow_up(action, &Layout::new(&root)) {
                println!("  {} {line}", "next".yellow());
            }
            for example in examples::find(&root, action.command_name()) {
                let why = if example.why.is_empty() {
                    String::new()
                } else {
                    format!(": {}", example.why)
                };
                println!(
                    "  {} {} ({}){why}",
                    "example".cyan(),
                    example.path,
                    example.kind
                );
            }
            Ok(())
        }
    }
}

fn print_report(report: &WriteReport, declared: &Declared) {
    for path in &report.created {
        println!("  {} Created: {}", "ok".green(), path.display());
    }
    for path in &report.kept {
        println!("  {} Kept existing: {}", "ok".green(), path.display());
    }
    for path in &report.registered {
        println!("  {} Updated: {}", "ok".green(), path.display());
    }
    match declared {
        Declared::Added(entries) => println!(
            "  {} Added {} entr{} to user_owned in metaphor.codegen.yaml",
            "ok".green(),
            entries.len(),
            if entries.len() == 1 { "y" } else { "ies" },
        ),
        Declared::ByHand(entries) => println!(
            "  {} user_owned in metaphor.codegen.yaml is an inline list: add {} by hand",
            "note".yellow(),
            entries.join(", "),
        ),
        Declared::NotUsed | Declared::AlreadyCovered => {}
    }
    for step in &report.manual {
        println!(
            "  {} add to {} by hand ({}): {}",
            "note".yellow(),
            step.file.display(),
            step.reason,
            step.lines.join(" "),
        );
    }
}

/// Create a new module (delegates to `module create`).
async fn make_module(name: &str, description: Option<&str>) -> Result<()> {
    println!(
        "{}",
        format!("Creating module: {name}").bright_cyan().bold()
    );
    let module_action = crate::commands::module::ModuleAction::Create {
        name: name.to_string(),
        author: "Metaphor Developer".to_string(),
        description: description.map(String::from),
    };
    crate::commands::module::handle_command(&module_action).await
}

/// An entity comes from a schema file, not from a template.
fn print_entity_guidance(name: &str, module: Option<&str>) {
    let schema_dir = module.map_or_else(
        || "schema/models".to_string(),
        |m| format!("libs/modules/{m}/schema/models"),
    );
    let lower = name.to_lowercase();
    println!(
        "{}",
        format!("Entities are defined by schema, not scaffolded: {name}")
            .bright_cyan()
            .bold()
    );
    println!();
    println!("  1. Create {schema_dir}/{lower}.model.yaml:");
    println!("     models:");
    println!("       - name: {name}");
    println!("         collection: {lower}s");
    println!("         fields:");
    println!("           id:");
    println!("             type: uuid");
    println!("             attributes: [\"@id\", \"@default(uuid)\"]");
    println!();
    println!("  2. Generate the code from the schema:");
    println!(
        "     metaphor schema generate {} --target proto,rust,sql",
        module.unwrap_or("<module>")
    );
}

/// Tests are generated by the dev plugin.
fn print_test_guidance(name: &str, module: Option<&str>, test_type: &str) {
    println!("Test generation is handled by the metaphor-dev plugin. Run:");
    println!(
        "  metaphor-dev test generate{} --entity {name} --{test_type}",
        module.map_or_else(String::new, |m| format!(" --module {m}")),
    );
}

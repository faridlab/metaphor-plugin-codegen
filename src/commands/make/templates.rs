//! The `make` templates, embedded in the binary so `make` works from any directory and needs no
//! template files next to the project.
//!
//! A template is plain text with `{{PLACEHOLDER}}` markers; [`render`] replaces them. Files live
//! under `src/templates/make/` and the list below must name every one of them: the conformance
//! test fails when a file is missing from [`all`] or a listed one is not exercised.

/// One embedded template.
#[derive(Debug, Clone, Copy)]
pub struct Template {
    /// The path under `src/templates/make/`, placeholders in the file name included.
    pub id: &'static str,
    /// The template text.
    pub content: &'static str,
}

macro_rules! template {
    ($id:literal) => {
        Template {
            id: $id,
            content: include_str!(concat!("../../templates/make/", $id)),
        }
    };
}

pub const COMMAND: Template = template!("command/{{COMMAND_NAME_SNAKE}}.rs");
pub const COMMAND_TESTS: Template = template!("command/{{COMMAND_NAME_SNAKE}}_tests.rs");
pub const QUERY: Template = template!("query/{{QUERY_NAME_SNAKE}}.rs");
pub const QUERY_TESTS: Template = template!("query/{{QUERY_NAME_SNAKE}}_tests.rs");
pub const AGGREGATE: Template = template!("aggregate/{{AGGREGATE_NAME_SNAKE}}.rs");
pub const AGGREGATE_TESTS: Template = template!("aggregate/{{AGGREGATE_NAME_SNAKE}}_tests.rs");
pub const SERVICE: Template = template!("service/{{SERVICE_NAME_SNAKE}}.rs");
pub const SERVICE_TESTS: Template = template!("service/{{SERVICE_NAME_SNAKE}}_tests.rs");
pub const EVENT: Template = template!("event/{{EVENT_NAME_SNAKE}}.rs");
pub const EVENT_TESTS: Template = template!("event/{{EVENT_NAME_SNAKE}}_tests.rs");
pub const SPECIFICATION: Template = template!("specification/{{SPEC_NAME_SNAKE}}.rs");
pub const SPECIFICATION_TESTS: Template = template!("specification/{{SPEC_NAME_SNAKE}}_tests.rs");
pub const VALUE_OBJECT: Template = template!("value_object/{{VALUE_OBJECT_NAME_SNAKE}}.rs");
pub const VALUE_OBJECT_TESTS: Template =
    template!("value_object/{{VALUE_OBJECT_NAME_SNAKE}}_tests.rs");
pub const REPOSITORY_TRAIT: Template = template!("repository/{{ENTITY_NAME_SNAKE}}_repository.rs");
pub const REPOSITORY_POSTGRES: Template =
    template!("repository/postgres_{{ENTITY_NAME_SNAKE}}_repository.rs");
pub const REPOSITORY_ERROR: Template = template!("repository/repository_error.rs");
pub const REPOSITORY_ERROR_TESTS: Template = template!("repository/repository_error_tests.rs");
pub const REPOSITORY_ERROR_EDGE: Template = template!("repository/repository_error_edge.rs");
pub const HANDLER: Template = template!("handler/{{HANDLER_NAME_SNAKE}}_handler.rs");
pub const HANDLER_CRUD: Template = template!("handler/{{HANDLER_NAME_SNAKE}}_crud_handler.rs");
pub const HANDLER_TESTS: Template = template!("handler/{{HANDLER_NAME_SNAKE}}_handler_tests.rs");
pub const HANDLER_CRUD_TESTS: Template =
    template!("handler/{{HANDLER_NAME_SNAKE}}_crud_handler_tests.rs");
pub const MIGRATION_PLAIN_UP: Template = template!("migration/{{MIGRATION_NAME}}.up.sql");
pub const MIGRATION_PLAIN_DOWN: Template = template!("migration/{{MIGRATION_NAME}}.down.sql");
pub const MIGRATION_CREATE_UP: Template = template!("migration/create_{{TABLE_NAME}}.up.sql");
pub const MIGRATION_CREATE_DOWN: Template = template!("migration/create_{{TABLE_NAME}}.down.sql");
pub const MIGRATION_ALTER_UP: Template = template!("migration/alter_{{TABLE_NAME}}.up.sql");
pub const MIGRATION_ALTER_DOWN: Template = template!("migration/alter_{{TABLE_NAME}}.down.sql");

/// Every embedded template.
#[must_use]
pub fn all() -> &'static [Template] {
    &[
        COMMAND,
        COMMAND_TESTS,
        QUERY,
        QUERY_TESTS,
        AGGREGATE,
        AGGREGATE_TESTS,
        SERVICE,
        SERVICE_TESTS,
        EVENT,
        EVENT_TESTS,
        SPECIFICATION,
        SPECIFICATION_TESTS,
        VALUE_OBJECT,
        VALUE_OBJECT_TESTS,
        REPOSITORY_TRAIT,
        REPOSITORY_POSTGRES,
        REPOSITORY_ERROR,
        REPOSITORY_ERROR_TESTS,
        REPOSITORY_ERROR_EDGE,
        HANDLER,
        HANDLER_CRUD,
        HANDLER_TESTS,
        HANDLER_CRUD_TESTS,
        MIGRATION_PLAIN_UP,
        MIGRATION_PLAIN_DOWN,
        MIGRATION_CREATE_UP,
        MIGRATION_CREATE_DOWN,
        MIGRATION_ALTER_UP,
        MIGRATION_ALTER_DOWN,
    ]
}

/// The template text with every `{{KEY}}` replaced by its value.
#[must_use]
pub fn render(template: &Template, values: &[(&str, &str)]) -> String {
    values
        .iter()
        .fold(template.content.to_string(), |text, (key, value)| {
            text.replace(&format!("{{{{{key}}}}}"), value)
        })
}

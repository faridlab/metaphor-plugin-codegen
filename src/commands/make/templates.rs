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

pub(crate) const COMMAND: Template = template!("command/{{COMMAND_NAME_SNAKE}}.rs");
pub(crate) const COMMAND_TESTS: Template = template!("command/{{COMMAND_NAME_SNAKE}}_tests.rs");
pub(crate) const QUERY: Template = template!("query/{{QUERY_NAME_SNAKE}}.rs");
pub(crate) const QUERY_TESTS: Template = template!("query/{{QUERY_NAME_SNAKE}}_tests.rs");
pub(crate) const AGGREGATE: Template = template!("aggregate/{{AGGREGATE_NAME_SNAKE}}.rs");
pub(crate) const AGGREGATE_TESTS: Template =
    template!("aggregate/{{AGGREGATE_NAME_SNAKE}}_tests.rs");
pub(crate) const REFUSAL: Template = template!("refusal/{{REFUSAL_NAME_SNAKE}}_refusal.rs");
pub(crate) const REFUSAL_TESTS: Template =
    template!("refusal/{{REFUSAL_NAME_SNAKE}}_refusal_tests.rs");
pub(crate) const EXT_MOD: Template = template!("ext/mod.ext.rs");
pub(crate) const EXT_ITEM: Template = template!("ext/{{EXT_STEM}}.ext.rs");
pub(crate) const EXT_LIB: Template = template!("ext/lib.ext.rs");
pub(crate) const HOOK_RULE: Template = template!("hook_rule/rule.yaml");
pub(crate) const HOOK_FILE: Template = template!("hook_rule/hook_file.yaml");
pub(crate) const CONSUMER: Template = template!("consumer/{{CONSUMER_NAME_SNAKE}}_consumer.rs");
pub(crate) const CONSUMER_TESTS: Template =
    template!("consumer/{{CONSUMER_NAME_SNAKE}}_consumer_tests.rs");
pub(crate) const CONSUMER_STORE: Template =
    template!("consumer/{{CONSUMER_NAME_SNAKE}}_consumer_store.rs");
pub(crate) const CONSUMER_NK: Template =
    template!("consumer/natural_key/{{CONSUMER_NAME_SNAKE}}_consumer.rs");
pub(crate) const CONSUMER_NK_TESTS: Template =
    template!("consumer/natural_key/{{CONSUMER_NAME_SNAKE}}_consumer_tests.rs");
pub(crate) const CONSUMER_NK_STORE: Template =
    template!("consumer/natural_key/{{CONSUMER_NAME_SNAKE}}_consumer_store.rs");
pub(crate) const CONSUMER_NK_STORE_TESTS: Template =
    template!("consumer/natural_key/{{CONSUMER_NAME_SNAKE}}_consumer_store_tests.rs");
pub(crate) const DELIVERY_ERROR: Template = template!("consumer/natural_key/delivery_error.rs");
pub(crate) const DELIVERY_ERROR_TESTS: Template =
    template!("consumer/natural_key/delivery_error_tests.rs");
pub(crate) const DELIVERY_ERROR_EDGE: Template =
    template!("consumer/natural_key/delivery_error_edge.rs");
pub(crate) const FLOW_DOMAIN: Template = template!("flow/{{FLOW_NAME_SNAKE}}.rs");
pub(crate) const FLOW_DOMAIN_TESTS: Template = template!("flow/{{FLOW_NAME_SNAKE}}_tests.rs");
pub(crate) const FLOW_PORT: Template = template!("flow/{{FLOW_NAME_SNAKE}}_repository.rs");
pub(crate) const FLOW_PORT_TESTS: Template =
    template!("flow/{{FLOW_NAME_SNAKE}}_repository_tests.rs");
pub(crate) const FLOW_ADAPTER: Template =
    template!("flow/postgres_{{FLOW_NAME_SNAKE}}_repository.rs");
pub(crate) const FLOW_SERVICE: Template = template!("flow/{{FLOW_NAME_SNAKE}}_service.rs");
pub(crate) const FLOW_SERVICE_TESTS: Template =
    template!("flow/{{FLOW_NAME_SNAKE}}_service_tests.rs");
pub(crate) const FLOW_HANDLER: Template = template!("flow/{{FLOW_NAME_SNAKE}}_handler.rs");
pub(crate) const FLOW_HANDLER_TESTS: Template =
    template!("flow/{{FLOW_NAME_SNAKE}}_handler_tests.rs");
pub(crate) const PERMISSIONS_ENTRY: Template = template!("permissions/entry.yaml");
pub(crate) const SERVICE: Template = template!("service/{{SERVICE_NAME_SNAKE}}.rs");
pub(crate) const SERVICE_TESTS: Template = template!("service/{{SERVICE_NAME_SNAKE}}_tests.rs");
pub(crate) const EVENT: Template = template!("event/{{EVENT_NAME_SNAKE}}.rs");
pub(crate) const EVENT_TESTS: Template = template!("event/{{EVENT_NAME_SNAKE}}_tests.rs");
pub(crate) const SPECIFICATION: Template = template!("specification/{{SPEC_NAME_SNAKE}}.rs");
pub(crate) const SPECIFICATION_TESTS: Template =
    template!("specification/{{SPEC_NAME_SNAKE}}_tests.rs");
pub(crate) const STATE_SPEC: Template = template!("state_spec/state_spec_test_support.rs");
pub(crate) const STATE_SPEC_TESTS: Template =
    template!("state_spec/state_spec_test_support_tests.rs");
pub(crate) const VALUE_OBJECT: Template = template!("value_object/{{VALUE_OBJECT_NAME_SNAKE}}.rs");
pub(crate) const VALUE_OBJECT_TESTS: Template =
    template!("value_object/{{VALUE_OBJECT_NAME_SNAKE}}_tests.rs");
pub(crate) const REPOSITORY_TRAIT: Template =
    template!("repository/{{ENTITY_NAME_SNAKE}}_repository.rs");
pub(crate) const REPOSITORY_POSTGRES: Template =
    template!("repository/postgres_{{ENTITY_NAME_SNAKE}}_repository.rs");
pub(crate) const REPOSITORY_ERROR: Template = template!("repository/repository_error.rs");
pub(crate) const REPOSITORY_ERROR_TESTS: Template =
    template!("repository/repository_error_tests.rs");
pub(crate) const REPOSITORY_ERROR_EDGE: Template = template!("repository/repository_error_edge.rs");
pub(crate) const HANDLER: Template = template!("handler/{{HANDLER_NAME_SNAKE}}_handler.rs");
pub(crate) const HANDLER_CRUD: Template =
    template!("handler/{{HANDLER_NAME_SNAKE}}_crud_handler.rs");
pub(crate) const HANDLER_TESTS: Template =
    template!("handler/{{HANDLER_NAME_SNAKE}}_handler_tests.rs");
pub(crate) const HANDLER_CRUD_TESTS: Template =
    template!("handler/{{HANDLER_NAME_SNAKE}}_crud_handler_tests.rs");
pub(crate) const MIGRATION_PLAIN_UP: Template = template!("migration/{{MIGRATION_NAME}}.up.sql");
pub(crate) const MIGRATION_PLAIN_DOWN: Template =
    template!("migration/{{MIGRATION_NAME}}.down.sql");
pub(crate) const MIGRATION_CREATE_UP: Template =
    template!("migration/create_{{TABLE_NAME}}.up.sql");
pub(crate) const MIGRATION_CREATE_DOWN: Template =
    template!("migration/create_{{TABLE_NAME}}.down.sql");
pub(crate) const MIGRATION_ALTER_UP: Template = template!("migration/alter_{{TABLE_NAME}}.up.sql");
pub(crate) const MIGRATION_RLS_CREATE_UP: Template = template!("migration/rls_create.up.sql");
pub(crate) const MIGRATION_RLS_CREATE_DOWN: Template = template!("migration/rls_create.down.sql");
pub(crate) const MIGRATION_RLS_ALTER_UP: Template = template!("migration/rls_alter.up.sql");
pub(crate) const MIGRATION_RLS_ALTER_DOWN: Template = template!("migration/rls_alter.down.sql");
pub(crate) const MIGRATION_ALTER_DOWN: Template =
    template!("migration/alter_{{TABLE_NAME}}.down.sql");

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
        REFUSAL,
        REFUSAL_TESTS,
        STATE_SPEC,
        STATE_SPEC_TESTS,
        EXT_MOD,
        EXT_ITEM,
        EXT_LIB,
        HOOK_RULE,
        HOOK_FILE,
        CONSUMER,
        CONSUMER_TESTS,
        CONSUMER_STORE,
        CONSUMER_NK,
        CONSUMER_NK_TESTS,
        CONSUMER_NK_STORE,
        CONSUMER_NK_STORE_TESTS,
        DELIVERY_ERROR,
        DELIVERY_ERROR_TESTS,
        DELIVERY_ERROR_EDGE,
        FLOW_DOMAIN,
        FLOW_DOMAIN_TESTS,
        FLOW_PORT,
        FLOW_PORT_TESTS,
        FLOW_ADAPTER,
        FLOW_SERVICE,
        FLOW_SERVICE_TESTS,
        FLOW_HANDLER,
        FLOW_HANDLER_TESTS,
        PERMISSIONS_ENTRY,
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
        MIGRATION_RLS_CREATE_UP,
        MIGRATION_RLS_CREATE_DOWN,
        MIGRATION_RLS_ALTER_UP,
        MIGRATION_RLS_ALTER_DOWN,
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

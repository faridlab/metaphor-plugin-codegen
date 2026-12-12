//! The house shapes beyond a single building block: a refusal enum, a flow in four layers, an
//! idempotent consumer. Each is planned from templates cut from reviewed hand-written code.

use anyhow::{bail, Result};
use std::path::Path;

use super::layout::Layout;
use super::names::Names;
use super::plan::{module_file, shared_repository_files, with_tests, PlannedFile};
use super::templates;

/// `make refusal`: the refusal enum and its tests.
///
/// # Errors
///
/// Fails when the name is not usable.
pub(super) fn plan_refusal(name: &str, layout: &Layout) -> Result<Vec<PlannedFile>> {
    let n = Names::parse(name)?;
    let values = [
        ("REFUSAL_NAME", n.pascal.as_str()),
        ("REFUSAL_NAME_SNAKE", n.snake.as_str()),
        ("REFUSAL_NAME_WORDS", n.words.as_str()),
    ];
    Ok(with_tests(
        (&templates::REFUSAL, &templates::REFUSAL_TESTS),
        &layout.refusals(),
        &format!("{}_refusal", n.snake),
        &values,
    ))
}

/// The last component of a folder, as the name a `use crate::...` path spells it.
pub(super) fn module_name(dir: &Path, fallback: &str) -> String {
    dir.file_name().map_or_else(
        || fallback.to_string(),
        |f| f.to_string_lossy().into_owned(),
    )
}

/// `make consumer`: the consumer over its ports, and the Postgres adapter.
///
/// # Errors
///
/// Fails when a name is not usable.
pub(super) fn plan_consumer(name: &str, event: &str, layout: &Layout) -> Result<Vec<PlannedFile>> {
    let n = Names::parse(name)?;
    let e = Names::parse(event)?;
    let events = module_name(&layout.events(), "events");
    let values = [
        ("CONSUMER_NAME", n.pascal.as_str()),
        ("CONSUMER_NAME_SNAKE", n.snake.as_str()),
        ("EVENT_NAME", e.pascal.as_str()),
        ("EVENT_NAME_SNAKE", e.snake.as_str()),
        ("EVENTS_MOD", events.as_str()),
    ];
    let mut files = with_tests(
        (&templates::CONSUMER, &templates::CONSUMER_TESTS),
        &layout.application_services(),
        &format!("{}_consumer", n.snake),
        &values,
    );
    files.push(module_file(
        &templates::CONSUMER_STORE,
        &layout.persistence(),
        &format!("{}_consumer_store", n.snake),
        &values,
    ));
    Ok(files)
}

/// `make flow`: the hand-written flow in four layers, each with its tests where it has logic.
///
/// # Errors
///
/// Fails when a name or the verb is not usable.
pub(super) fn plan_flow(
    name: &str,
    entity: &str,
    verb: &str,
    layout: &Layout,
) -> Result<Vec<PlannedFile>> {
    let n = Names::parse(name)?;
    let e = Names::parse(entity)?;
    let v = Names::parse(verb)?;
    if matches!(v.snake.as_str(), "find" | "get" | "new") {
        bail!("'{verb}' is already a method of the flow; pick another verb, such as set_line or approve");
    }
    let ports = layout.repositories();
    let repositories = module_name(&ports, "repositories");
    let values = [
        ("FLOW_NAME", n.pascal.as_str()),
        ("FLOW_NAME_SNAKE", n.snake.as_str()),
        ("FLOW_NAME_WORDS", n.words.as_str()),
        ("ENTITY_NAME", e.pascal.as_str()),
        ("ENTITY_NAME_WORDS", e.words.as_str()),
        ("ENTITY_NAME_SNAKE", e.snake.as_str()),
        ("COLLECTION", e.plural.as_str()),
        ("VERB", v.snake.as_str()),
        ("VERB_PASCAL", v.pascal.as_str()),
        ("VERB_WORDS", v.words.as_str()),
        ("REPOSITORIES_MOD", repositories.as_str()),
        // The refusal template's own placeholders: the flow reuses it for its refusal enum.
        ("REFUSAL_NAME", n.pascal.as_str()),
        ("REFUSAL_NAME_SNAKE", n.snake.as_str()),
        ("REFUSAL_NAME_WORDS", n.words.as_str()),
    ];
    let rules = layout.refusals();
    let persistence = layout.persistence();
    let services = layout.application_services();
    let handlers = layout.handlers();
    let stem = n.snake.as_str();
    let mut files = with_tests(
        (&templates::REFUSAL, &templates::REFUSAL_TESTS),
        &rules,
        &format!("{stem}_refusal"),
        &values,
    );
    files.extend(with_tests(
        (&templates::FLOW_DOMAIN, &templates::FLOW_DOMAIN_TESTS),
        &rules,
        stem,
        &values,
    ));
    files.extend(with_tests(
        (&templates::FLOW_PORT, &templates::FLOW_PORT_TESTS),
        &ports,
        &format!("{stem}_repository"),
        &values,
    ));
    files.push(module_file(
        &templates::FLOW_ADAPTER,
        &persistence,
        &format!("{stem}_repository"),
        &values,
    ));
    files.extend(shared_repository_files(&ports, &persistence, &values));
    files.extend(with_tests(
        (&templates::FLOW_SERVICE, &templates::FLOW_SERVICE_TESTS),
        &services,
        &format!("{stem}_service"),
        &values,
    ));
    files.extend(with_tests(
        (&templates::FLOW_HANDLER, &templates::FLOW_HANDLER_TESTS),
        &handlers,
        &format!("{stem}_handler"),
        &values,
    ));
    files.extend(super::permissions::declare_permissions(
        layout,
        &e.snake,
        &["read", v.snake.as_str()],
    ));
    Ok(files)
}

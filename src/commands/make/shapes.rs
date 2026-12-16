//! The house shapes beyond a single building block: a refusal enum, a flow in four layers, an
//! idempotent consumer. Each is planned from templates cut from reviewed hand-written code.

use anyhow::{bail, Result};
use std::path::Path;

use super::layout::Layout;
use super::names::Names;
use super::once_by;
use super::plan::{file_of, module_file, shared_repository_files, with_tests, PlannedFile};
use super::templates::{self, Template};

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

/// `make consumer`: the consumer over its ports, and the Postgres adapter. With `once_by` it is
/// the natural-key variant: no inbox claim, the effect once-only by the stated key.
///
/// # Errors
///
/// Fails when a name is not usable, `delivery_error` comes without `once_by`, the key states
/// nothing, or the module for the delivery error is not one the crate has.
pub(super) fn plan_consumer(
    name: &str,
    event: &str,
    once_by: Option<&str>,
    delivery_error: Option<&str>,
    layout: &Layout,
) -> Result<Vec<PlannedFile>> {
    let n = Names::parse(name)?;
    let e = Names::parse(event)?;
    let events = module_name(&layout.events(), "events");
    let mut values = vec![
        ("CONSUMER_NAME", n.pascal.as_str()),
        ("CONSUMER_NAME_SNAKE", n.snake.as_str()),
        ("EVENT_NAME", e.pascal.as_str()),
        ("EVENT_NAME_SNAKE", e.snake.as_str()),
        ("EVENTS_MOD", events.as_str()),
    ];
    let Some(stated) = once_by else {
        if delivery_error.is_some() {
            bail!(
                "--delivery-error goes with --once-by: the inbox consumer has its own error type"
            );
        }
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
        return Ok(files);
    };
    let key = once_by::key(stated)?;
    let outcome = once_by::outcome(layout.root(), delivery_error)?;
    let delivery_use = once_by::delivery_error_use(&outcome, layout);
    values.push(("ONCE_BY", key.as_str()));
    values.push(("DELIVERY_ERROR_USE", delivery_use.as_str()));
    let services = layout.application_services();
    let persistence = layout.persistence();
    let mut files = with_tests(
        (&templates::CONSUMER_NK, &templates::CONSUMER_NK_TESTS),
        &services,
        &format!("{}_consumer", n.snake),
        &values,
    );
    files.extend(with_tests(
        (
            &templates::CONSUMER_NK_STORE,
            &templates::CONSUMER_NK_STORE_TESTS,
        ),
        &persistence,
        &format!("{}_consumer_store", n.snake),
        &values,
    ));
    if outcome == once_by::Outcome::Generated {
        files.extend(shared_delivery_error_files(
            &services,
            &persistence,
            &values,
        ));
    }
    Ok(files)
}

/// The outcome every consumer of the crate answers the relay with, and its conversion into the
/// relay's own error: written once, then left alone.
fn shared_delivery_error_files(
    services: &Path,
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
            &templates::DELIVERY_ERROR,
            services,
            "delivery_error.rs",
            vec!["pub mod delivery_error;".to_string()],
        ),
        shared(
            &templates::DELIVERY_ERROR_TESTS,
            services,
            "delivery_error_tests.rs",
            Vec::new(),
        ),
        shared(
            &templates::DELIVERY_ERROR_EDGE,
            persistence,
            "delivery_error_edge.rs",
            vec!["mod delivery_error_edge;".to_string()],
        ),
    ]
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

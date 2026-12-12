//! The house shapes beyond a single building block: a refusal enum, a flow in four layers, an
//! idempotent consumer. Each is planned from templates cut from reviewed hand-written code.

use anyhow::Result;
use std::path::Path;

use super::layout::Layout;
use super::names::Names;
use super::plan::{module_file, with_tests, PlannedFile};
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

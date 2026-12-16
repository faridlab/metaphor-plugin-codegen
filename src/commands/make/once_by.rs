//! The natural-key variant of `make consumer`: no inbox claim, once-only by the effect's own key.
//!
//! The house consumer claims the event in the inbox and applies the effect in one transaction. A
//! service that binds its tenancy scope on the database session, not inside one transaction, cannot
//! do that: the claim and the effect would commit apart, and a claim kept without its effect loses
//! the event. Its consumers are made once-only by the effect instead: one all-or-none statement
//! under a unique key (an insert with `ON CONFLICT DO NOTHING`, or a security-definer function that
//! does the same).
//!
//! `--once-by <key>` picks the variant and must state that key, so a consumer cannot skip the
//! claim without saying what stands in for it. The consumer answers the crate's shared
//! `DeliveryError` (`Retry` or `Rejected`): `--delivery-error <module>`, or a top-level
//! `delivery_error:` key in `metaphor.codegen.yaml`, names a module that already holds it; without
//! either, `make` writes one for the crate, once.

use anyhow::{bail, Result};
use std::path::Path;

use super::error_helper::{resolve_setting, Setting};
use super::layout::Layout;

/// The longest key statement: it is written into doc comments and a constant.
const MAX_KEY: usize = 120;

/// Words that name the idea but state no key. `--once-by natural-key` would otherwise pass.
const PLACEHOLDERS: [&str; 9] = [
    "natural key",
    "key",
    "unique key",
    "natural",
    "todo",
    "tbd",
    "none",
    "n/a",
    "inbox",
];

/// The module that holds the crate's `DeliveryError`.
const OUTCOME: Setting = Setting {
    flag: "--delivery-error",
    key: "delivery_error",
    example: "crate::presentation::messaging",
    holds: "DeliveryError, an enum with the variants Retry(String) and Rejected(String)",
};

/// Where the consumer's `DeliveryError` comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Outcome {
    /// `make` writes it for the crate (and leaves an existing one alone).
    Generated,
    /// A module the crate already has holds it.
    Module(String),
}

/// The statement of the natural key, checked: what makes a repeat write nothing, such as a unique
/// constraint (`uq_commissions_order_payee`) or the columns it covers.
///
/// # Errors
///
/// Fails when the statement is empty, names the idea without a key (`natural-key`), spans lines, is
/// longer than a doc line should carry, or holds a character that would break the file it is
/// written into.
pub(super) fn key(raw: &str) -> Result<String> {
    let stated = raw.trim();
    let hint = "state the unique constraint or the columns that make a repeat write nothing, \
                such as uq_commissions_order_payee or \"order id and payee id\"";
    if stated.is_empty() {
        bail!("--once-by needs the natural key: {hint}");
    }
    if stated.chars().count() > MAX_KEY {
        bail!("--once-by: the key is longer than {MAX_KEY} characters; name the constraint, not its story");
    }
    if let Some(bad) = stated
        .chars()
        .find(|c| c.is_control() || matches!(c, '"' | '\\' | '`' | '{' | '}'))
    {
        bail!("--once-by: the key may not hold {bad:?}; {hint}");
    }
    let plain = stated.to_lowercase().replace(['-', '_'], " ");
    if PLACEHOLDERS.contains(&plain.as_str()) || !stated.chars().any(char::is_alphanumeric) {
        bail!("--once-by: '{stated}' names the idea but states no key; {hint}");
    }
    Ok(stated.to_string())
}

/// Where the shared `DeliveryError` comes from: the module `flag` names, else the crate's
/// `delivery_error:` setting, else a file `make` writes.
///
/// # Errors
///
/// Fails when the value is not a module path, or a `crate::` path names a module the crate lacks.
pub(super) fn outcome(root: &Path, flag: Option<&str>) -> Result<Outcome> {
    Ok(resolve_setting(root, flag, &OUTCOME)?.map_or(Outcome::Generated, Outcome::Module))
}

/// A folder as the module path a `use crate::...` names it (`src/application/services` as
/// `crate::application::services`).
pub(super) fn module_path(dir: &Path) -> String {
    let parts: Vec<String> = dir
        .strip_prefix("src")
        .unwrap_or(dir)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    std::iter::once("crate".to_string())
        .chain(parts)
        .collect::<Vec<_>>()
        .join("::")
}

/// The `use` line that brings `DeliveryError` into a file.
pub(super) fn delivery_error_use(outcome: &Outcome, layout: &Layout) -> String {
    match outcome {
        Outcome::Generated => format!(
            "use {}::delivery_error::DeliveryError;",
            module_path(&layout.application_services())
        ),
        Outcome::Module(path) => format!("use {path}::DeliveryError;"),
    }
}

#[cfg(test)]
#[path = "once_by_tests.rs"]
mod tests;

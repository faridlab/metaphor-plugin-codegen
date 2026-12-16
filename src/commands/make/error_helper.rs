//! The shared error helper a handler can answer through.
//!
//! A service that keeps one place for its error body (a module with `error_response(status, code,
//! message)` and `error_response_with(status, code, message, details)`) counts a private error
//! function, or a hand-built `{ "error": ... }` body, in any other file as debt. A handler that
//! `make handler` writes would add to it on day one, so the handler can answer through the helper
//! instead of defining its own.
//!
//! The helper is named by `--error-helper <module path>`, or once for the whole crate by a top-level
//! `error_helper:` key in `metaphor.codegen.yaml` (the flag wins). With neither, the handler keeps
//! a private `error_body` function, so a crate without such a module still gets a working handler.

use anyhow::{bail, Result};
use std::path::Path;

/// A module path a command takes from a flag, or once for the crate from a top-level key of
/// `metaphor.codegen.yaml`: the helper a handler answers through, the outcome type a consumer
/// answers the relay with.
pub(super) struct Setting {
    /// The flag's spelling, for messages (`--error-helper`).
    pub flag: &'static str,
    /// The manifest key, without its colon (`error_helper`).
    pub key: &'static str,
    /// A module path of the right kind, to show when a value is not one.
    pub example: &'static str,
    /// What the named module must hold, for the message about a module the crate lacks.
    pub holds: &'static str,
}

/// The shared error helper a handler answers through.
pub(super) const HELPER: Setting = Setting {
    flag: "--error-helper",
    key: "error_helper",
    example: "crate::shared::error_response",
    holds: "error_response and error_response_with",
};

/// The module path a top-level `<key>:` line of the manifest names, if it names one.
#[must_use]
pub(super) fn configured_key(manifest: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}:");
    manifest
        .lines()
        .find_map(|line| line.strip_prefix(prefix.as_str()))
        .map(|value| value.split(" #").next().unwrap_or_default().trim())
        .map(|value| value.trim_matches(|c| c == '"' || c == '\''))
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// Whether `path` is a Rust module path of at least two plain segments (`crate::shared::errors`).
fn is_module_path(path: &str) -> bool {
    let plain = |segment: &str| {
        let mut chars = segment.chars();
        chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
    };
    let mut count = 0;
    let all_plain = path.split("::").all(|segment| {
        count += 1;
        plain(segment)
    });
    all_plain && count >= 2
}

/// The helper module the handler answers through: `flag` if given, otherwise the crate's
/// `error_helper:` setting, otherwise none (the handler keeps its own `error_body`).
///
/// # Errors
///
/// Fails when the value is not a module path, or a `crate::` path names a module the crate does
/// not have (a stale setting would otherwise write a handler that does not compile).
pub fn resolve(root: &Path, flag: Option<&str>) -> Result<Option<String>> {
    resolve_setting(root, flag, &HELPER)
}

/// The module `flag` names, else the one the crate's manifest names for `setting`, else none.
///
/// # Errors
///
/// Fails when the value is not a module path, or a `crate::` path names a module the crate does
/// not have.
pub(super) fn resolve_setting(
    root: &Path,
    flag: Option<&str>,
    setting: &Setting,
) -> Result<Option<String>> {
    let (value, source) = match flag {
        Some(flag) => (Some(flag.trim().to_string()), setting.flag.to_string()),
        None => (
            std::fs::read_to_string(root.join("metaphor.codegen.yaml"))
                .ok()
                .and_then(|manifest| configured_key(&manifest, setting.key)),
            format!("{} in metaphor.codegen.yaml", setting.key),
        ),
    };
    let Some(path) = value else {
        return Ok(None);
    };
    if !is_module_path(&path) {
        bail!(
            "{source}: '{path}' is not a module path such as {}",
            setting.example
        );
    }
    if let Some(inside) = path.strip_prefix("crate::") {
        let base = root.join("src").join(inside.replace("::", "/"));
        if !base.with_extension("rs").is_file() && !base.join("mod.rs").is_file() {
            bail!(
                "{source}: {path} is not a module of this crate (no src/{rel}.rs or src/{rel}/mod.rs); \
                 name the module that holds {holds}",
                rel = inside.replace("::", "/"),
                holds = setting.holds
            );
        }
    }
    Ok(Some(path))
}

/// The template values that pick how a handler answers a refusal.
#[must_use]
pub fn values(helper: Option<&str>) -> Vec<(&'static str, String)> {
    match helper {
        Some(path) => vec![
            (
                "ERROR_IMPORT",
                format!("\nuse {path}::{{error_response, error_response_with}};\n"),
            ),
            ("ERROR_BODY_FN", String::new()),
            (
                "ERROR_ANSWER",
                "match field {\n        Some(field) => error_response_with(\n            status,\n            code,\n            message,\n            serde_json::json!({ \"field\": field }),\n        ),\n        None => error_response(status, code, message),\n    }"
                    .to_string(),
            ),
        ],
        None => vec![
            ("ERROR_IMPORT", String::new()),
            (
                "ERROR_BODY_FN",
                "fn error_body(status: StatusCode, code: &str, message: &str, field: Option<&str>) -> Response {\n    let mut error = serde_json::json!({ \"code\": code, \"message\": message });\n    if let (Some(object), Some(field)) = (error.as_object_mut(), field) {\n        object.insert(\"field\".to_string(), serde_json::Value::from(field));\n    }\n    (status, Json(serde_json::json!({ \"error\": error }))).into_response()\n}\n\n"
                    .to_string(),
            ),
            (
                "ERROR_ANSWER",
                "error_body(status, code, message, field)".to_string(),
            ),
        ],
    }
}

#[cfg(test)]
#[path = "error_helper_tests.rs"]
mod tests;

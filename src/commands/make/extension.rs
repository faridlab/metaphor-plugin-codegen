//! `make ext`: the hand-code extension file beside a generated file (ADR-0031).
//!
//! A generated file is overwritten whole on every regeneration, so hand code never goes in it.
//! It goes in `<name>.ext.rs` beside it; the generator declares that file at the end of the
//! generated one, but only when it exists, so after `make ext` the schema tool's `generate`
//! wires it in. `mod.rs` takes `mod.ext.rs` (pulled in with `include!`), and `lib.rs` takes
//! `lib.ext.rs` (the module's extension state) or, for a crate whose `src` declares hand-written
//! modules, `mod.ext.rs`.

use anyhow::{bail, Context, Result};
use std::fs;
use std::path::{Component, Path, PathBuf};

use super::plan::{file_of, PlannedFile};
use super::templates;
use super::writer::has_banner;

/// The extension file for the generated file at `path`.
///
/// # Errors
///
/// Fails when the path is not a Rust file inside the crate, does not exist, is an extension
/// itself, or does not carry the generator's banner (hand-written code needs no extension).
pub(super) fn plan_ext(root: &Path, path: &str, declarations: bool) -> Result<Vec<PlannedFile>> {
    let relative = PathBuf::from(path);
    let escapes = relative.is_absolute()
        || relative
            .components()
            .any(|c| matches!(c, Component::ParentDir));
    if escapes {
        bail!("'{path}' must be a path inside the crate, relative to its root");
    }
    let Some(name) = relative
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
    else {
        bail!("'{path}' does not name a file");
    };
    if relative.extension().is_none_or(|e| e != "rs") {
        bail!("'{path}' is not a Rust file");
    }
    if name.ends_with(".ext.rs") {
        bail!("'{path}' is already an extension file; extend the generated file beside it");
    }
    let target = root.join(&relative);
    let text =
        fs::read_to_string(&target).with_context(|| format!("reading {}", target.display()))?;
    if !has_banner(&text) {
        bail!(
            "{path} does not carry the generator's banner, so it is hand-written (or its path is \
             claimed by the generator without a banner, like an entity struct). Only a generated \
             file takes an extension; edit a hand-written file directly"
        );
    }
    let dir = relative.parent().map(Path::to_path_buf).unwrap_or_default();
    let stem = name.trim_end_matches(".rs");
    let (template, ext_name) = match name.as_str() {
        "mod.rs" => (&templates::EXT_MOD, "mod.ext.rs".to_string()),
        "lib.rs" if declarations => (&templates::EXT_MOD, "mod.ext.rs".to_string()),
        "lib.rs" => (&templates::EXT_LIB, "lib.ext.rs".to_string()),
        _ => (&templates::EXT_ITEM, format!("{stem}.ext.rs")),
    };
    let values = [("EXT_STEM", stem), ("GENERATED_FILE", name.as_str())];
    Ok(vec![file_of(template, &dir, &ext_name, &values)])
}

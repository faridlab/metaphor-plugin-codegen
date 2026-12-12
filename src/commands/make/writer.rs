//! Putting a plan on disk: the files, and the lines that make them part of the crate.

use anyhow::{bail, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

use super::plan::PlannedFile;

/// What [`write_all`] did, for the report the command prints.
#[derive(Debug, Default)]
pub struct WriteReport {
    /// Files created, relative to the crate root.
    pub created: Vec<PathBuf>,
    /// Shared support files that were already there and were left alone.
    pub kept: Vec<PathBuf>,
    /// Module files that gained a line, relative to the crate root.
    pub registered: Vec<PathBuf>,
    /// Module files that did not exist and were created: their folder still has to be declared
    /// by the parent module.
    pub new_module_files: Vec<PathBuf>,
}

/// Write `files` under `root`.
///
/// Nothing is written when any target file already exists: `make` creates, it never overwrites.
///
/// # Errors
///
/// Fails when a target exists, or a file or folder cannot be written.
pub fn write_all(root: &Path, files: &[PlannedFile]) -> Result<WriteReport> {
    let clashes: Vec<String> = files
        .iter()
        .filter(|f| !f.keep_existing && root.join(&f.path).exists())
        .map(|f| f.path.display().to_string())
        .collect();
    if !clashes.is_empty() {
        bail!(
            "refusing to overwrite: {} already exist{}. Remove {} first, or pick another name",
            clashes.join(", "),
            if clashes.len() == 1 { "s" } else { "" },
            if clashes.len() == 1 { "it" } else { "them" },
        );
    }
    let mut report = WriteReport::default();
    for planned in files {
        let target = root.join(&planned.path);
        if planned.keep_existing && target.exists() {
            report.kept.push(planned.path.clone());
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
        }
        fs::write(&target, &planned.content)
            .with_context(|| format!("writing {}", target.display()))?;
        report.created.push(planned.path.clone());
        if !planned.registers.is_empty() {
            let dir = planned.path.parent().unwrap_or_else(|| Path::new(""));
            register(root, dir, &planned.registers, &mut report)?;
        }
    }
    Ok(report)
}

/// Add `lines` to the folder's module file: `mod.ext.rs` when the folder has one (generated
/// crates keep `mod.rs` for the generator), otherwise `mod.rs`.
fn register(root: &Path, dir: &Path, lines: &[String], report: &mut WriteReport) -> Result<()> {
    let ext = dir.join("mod.ext.rs");
    let module_file = if root.join(&ext).is_file() {
        ext
    } else {
        dir.join("mod.rs")
    };
    let path = root.join(&module_file);
    let existed = path.is_file();
    let mut text = if existed {
        fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?
    } else {
        String::new()
    };
    let before = text.len();
    for line in lines {
        if !text.lines().any(|l| l.trim() == line) {
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str(line);
            text.push('\n');
        }
    }
    if text.len() != before {
        fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
        if !report.registered.contains(&module_file) {
            report.registered.push(module_file.clone());
        }
        if !existed {
            report.new_module_files.push(module_file);
        }
    }
    Ok(())
}

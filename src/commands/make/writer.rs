//! Putting a plan on disk: the files, and the lines that make them part of the crate.
//!
//! A new file is declared in its folder's module file, and a new folder in its parent's. Hand
//! code never goes into a generated file: a folder whose `mod.rs` carries a generator banner
//! takes its lines in `mod.ext.rs`, which that `mod.rs` pulls in with `include!`.

use anyhow::{bail, Context, Result};
use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use super::plan::PlannedFile;

/// How many opening lines may hold a generator banner, as the schema generator's own audit reads.
const HEADER_WINDOW_LINES: usize = 15;

static BANNER: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:auto-)?generated\s+by\s+(?:metaphor|backbone)-(?:schema|webgen|cli)").ok()
});

/// A declaration `make` could not add, and what to do by hand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualStep {
    /// The module file the lines belong in, relative to the crate root.
    pub file: PathBuf,
    /// The lines to add.
    pub lines: Vec<String>,
    /// Why `make` did not add them.
    pub reason: String,
}

/// What [`write_all`] did, for the report the command prints.
#[derive(Debug, Default)]
pub struct WriteReport {
    /// Files created, relative to the crate root. Includes module files made for a new folder.
    pub created: Vec<PathBuf>,
    /// Shared support files that were already there and were left alone.
    pub kept: Vec<PathBuf>,
    /// Module files that gained a line, relative to the crate root.
    pub registered: Vec<PathBuf>,
    /// Declarations that have to be added by hand.
    pub manual: Vec<ManualStep>,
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
        .filter(|f| !f.keep_existing && !f.replaces_existing && root.join(&f.path).exists())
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
        let existed = target.exists();
        if planned.keep_existing && existed {
            report.kept.push(planned.path.clone());
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
        }
        fs::write(&target, &planned.content)
            .with_context(|| format!("writing {}", target.display()))?;
        if planned.replaces_existing && existed {
            report.registered.push(planned.path.clone());
        } else {
            report.created.push(planned.path.clone());
        }
        if !planned.registers.is_empty() {
            let dir = planned.path.parent().unwrap_or_else(|| Path::new(""));
            let made_module_file = register(root, dir, &planned.registers, &mut report)?;
            if made_module_file {
                declare_folder(root, dir, &mut report)?;
            }
        }
    }
    Ok(report)
}

/// Where a folder's declarations go.
enum Target {
    /// An existing hand-written module file: append to it.
    Append(PathBuf),
    /// No module file at all: create it.
    Create(PathBuf),
    /// A generated module file that pulls in `mod.ext.rs`: append to or create `mod.ext.rs`.
    Extension(PathBuf),
    /// A generated module file with no `mod.ext.rs` hook: only a person can wire it.
    Generated(PathBuf),
}

pub(super) fn has_banner(text: &str) -> bool {
    BANNER.as_ref().is_some_and(|banner| {
        text.lines()
            .take(HEADER_WINDOW_LINES)
            .any(|line| banner.is_match(line))
    })
}

/// The module file of `dir`: `mod.rs`, or `lib.rs` (`main.rs`) for the crate's `src`.
fn module_file_of(root: &Path, dir: &Path) -> PathBuf {
    if dir == Path::new("src") {
        for name in ["lib.rs", "main.rs"] {
            if root.join(dir).join(name).is_file() {
                return dir.join(name);
            }
        }
    }
    dir.join("mod.rs")
}

fn target_for(root: &Path, dir: &Path) -> Result<Target> {
    let extension = dir.join("mod.ext.rs");
    if root.join(&extension).is_file() {
        return Ok(Target::Append(extension));
    }
    let module_file = module_file_of(root, dir);
    let path = root.join(&module_file);
    if !path.is_file() {
        return Ok(Target::Create(module_file));
    }
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    if !has_banner(&text) {
        return Ok(Target::Append(module_file));
    }
    if text.contains("include!(\"mod.ext.rs\")") {
        Ok(Target::Extension(extension))
    } else {
        Ok(Target::Generated(module_file))
    }
}

/// Add `lines` to `dir`'s module file. Returns whether a brand-new module file was made for a
/// folder that had none (the folder is then new to its parent too).
fn register(root: &Path, dir: &Path, lines: &[String], report: &mut WriteReport) -> Result<bool> {
    match target_for(root, dir)? {
        Target::Append(file) => {
            append(root, &file, lines, report)?;
            Ok(false)
        }
        Target::Create(file) => {
            append(root, &file, lines, report)?;
            Ok(true)
        }
        Target::Extension(file) => {
            let header = "// This directory's extension (hand-written). The generated module file pulls\n// it in with include!, so these lines resolve against this directory.\n\n";
            append_with_header(root, &file, lines, header, report)?;
            Ok(false)
        }
        Target::Generated(file) => {
            report.manual.push(ManualStep {
                file,
                lines: lines.to_vec(),
                reason: "it is generated and has no `include!(\"mod.ext.rs\")` to hold hand code"
                    .to_string(),
            });
            Ok(false)
        }
    }
}

/// A folder that just got its first module file must be declared by its parent.
fn declare_folder(root: &Path, dir: &Path, report: &mut WriteReport) -> Result<()> {
    let (Some(parent), Some(name)) = (dir.parent(), dir.file_name()) else {
        return Ok(());
    };
    let line = format!("pub mod {};", name.to_string_lossy());
    let parent_module = module_file_of(root, parent);
    let parent_has_hook = root.join(parent).join("mod.ext.rs").is_file();
    if !parent_has_hook && !root.join(&parent_module).is_file() {
        report.manual.push(ManualStep {
            file: parent_module,
            lines: vec![line],
            reason: "the parent folder has no module file yet".to_string(),
        });
        return Ok(());
    }
    register(root, parent, &[line], report)?;
    Ok(())
}

fn append(root: &Path, file: &Path, lines: &[String], report: &mut WriteReport) -> Result<()> {
    append_with_header(root, file, lines, "", report)
}

fn append_with_header(
    root: &Path,
    file: &Path,
    lines: &[String],
    header: &str,
    report: &mut WriteReport,
) -> Result<()> {
    let path = root.join(file);
    let existed = path.is_file();
    let mut text = if existed {
        fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?
    } else {
        header.to_string()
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
    if text.len() != before || !existed {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
        if existed {
            if !report.registered.iter().any(|p| p == file) {
                report.registered.push(file.to_path_buf());
            }
        } else {
            report.created.push(file.to_path_buf());
        }
    }
    Ok(())
}

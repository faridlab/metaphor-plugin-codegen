//! Where `make` writes: which crate to scaffold into, and which folder each kind of file belongs in.
//!
//! Two project layouts are in use. A workspace that keeps its modules under `libs/modules/<name>`
//! (the layout `make` was first written for) and a single-crate repository, such as a service or a
//! `backbone-*` module, where the crate root is the repository root. Folder names also differ a
//! little between crates (`repositories` or `repository`), so a folder that already exists wins
//! over the default. The defaults are the plural, hand-written folder names the house layout
//! documents (`value_objects`, `repositories`, `services`, `events`, ...); the bare singular names
//! belong to generated code in the crates that generate any.

use anyhow::{bail, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

use super::writer::has_banner;

/// The crate to scaffold into, for the module the user named (if any).
///
/// A named module that exists under `libs/modules/` wins. Otherwise the current directory is used
/// when it is a crate root, so `make value-object Foo` works from the root of a single-crate
/// repository and `--module` is only needed in the monorepo layout.
///
/// # Errors
///
/// Fails when no crate can be found, naming the places that were looked at.
pub fn resolve_crate(cwd: &Path, module: Option<&str>) -> Result<PathBuf> {
    if let Some(name) = module {
        let monorepo = cwd.join("libs").join("modules").join(name);
        if monorepo.is_dir() {
            return Ok(monorepo);
        }
    }
    let manifest = cwd.join("Cargo.toml");
    if manifest.is_file() {
        let text = fs::read_to_string(&manifest)
            .with_context(|| format!("reading {}", manifest.display()))?;
        if text.contains("[package]") {
            return Ok(cwd.to_path_buf());
        }
        bail!(
            "{} is a workspace manifest, not a crate. Run `make` from the root of the crate to scaffold into{}",
            manifest.display(),
            module.map_or(String::new(), |m| format!(", or create libs/modules/{m}")),
        );
    }
    match module {
        Some(name) => bail!(
            "no crate found for module '{name}': libs/modules/{name} does not exist and {} holds no Cargo.toml. \
             Run `make` from a crate root, or create the module first",
            cwd.display()
        ),
        None => bail!(
            "no crate found: {} holds no Cargo.toml. Run `make` from a crate root, or pass --module <name> for a libs/modules/<name> crate",
            cwd.display()
        ),
    }
}

/// The folders of one crate, with a preference for the names the crate already uses.
#[derive(Debug, Clone)]
pub struct Layout {
    root: PathBuf,
}

impl Layout {
    /// A layout for the crate at `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The crate root.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The first usable folder among `default` and `alternatives`, or `default` when none is. A
    /// folder is usable when it exists and takes hand code: one whose `mod.rs` is generated and
    /// has no `mod.ext.rs` hook would need a regeneration before a new file is part of the crate,
    /// so the next candidate (the plural, hand-written name) is preferred. The path is relative to
    /// the crate root.
    #[must_use]
    pub fn dir(&self, default: &str, alternatives: &[&str]) -> PathBuf {
        std::iter::once(default)
            .chain(alternatives.iter().copied())
            .find(|candidate| {
                self.root.join(candidate).is_dir() && !self.generated_without_hook(candidate)
            })
            .map_or_else(|| PathBuf::from(default), PathBuf::from)
    }

    /// Whether the folder's `mod.rs` carries the generator's banner and nothing pulls in a
    /// `mod.ext.rs` for hand code.
    fn generated_without_hook(&self, folder: &str) -> bool {
        let dir = self.root.join(folder);
        if dir.join("mod.ext.rs").is_file() {
            return false;
        }
        fs::read_to_string(dir.join("mod.rs"))
            .is_ok_and(|text| has_banner(&text) && !text.contains("include!(\"mod.ext.rs\")"))
    }

    /// Application-layer commands.
    #[must_use]
    pub fn commands(&self) -> PathBuf {
        self.dir("src/application/commands", &[])
    }

    /// Application-layer queries.
    #[must_use]
    pub fn queries(&self) -> PathBuf {
        self.dir("src/application/queries", &[])
    }

    /// Repository traits (the domain's ports).
    #[must_use]
    pub fn repositories(&self) -> PathBuf {
        self.dir("src/domain/repositories", &["src/domain/repository"])
    }

    /// Repository implementations.
    #[must_use]
    pub fn persistence(&self) -> PathBuf {
        self.dir("src/infrastructure/persistence", &[])
    }

    /// HTTP handlers.
    #[must_use]
    pub fn handlers(&self) -> PathBuf {
        self.dir("src/presentation/http", &[])
    }

    /// Domain services.
    #[must_use]
    pub fn services(&self) -> PathBuf {
        self.dir("src/domain/services", &["src/domain/service"])
    }

    /// Domain events.
    #[must_use]
    pub fn events(&self) -> PathBuf {
        self.dir("src/domain/events", &["src/domain/event"])
    }

    /// Value objects.
    #[must_use]
    pub fn value_objects(&self) -> PathBuf {
        self.dir("src/domain/value_objects", &["src/domain/value_object"])
    }

    /// Specifications.
    #[must_use]
    pub fn specifications(&self) -> PathBuf {
        self.dir("src/domain/specifications", &["src/domain/specification"])
    }

    /// Code shared across the crate's layers, test support included.
    #[must_use]
    pub fn shared(&self) -> PathBuf {
        self.dir("src/shared", &[])
    }

    /// Aggregate roots.
    #[must_use]
    pub fn aggregates(&self) -> PathBuf {
        self.dir("src/domain/aggregates", &["src/domain/aggregate"])
    }

    /// Refusal enums and the pure rules of a flow: the hand-written entities folder.
    #[must_use]
    pub fn refusals(&self) -> PathBuf {
        self.dir("src/domain/entities", &["src/domain/refusals"])
    }

    /// Hand-written application services.
    #[must_use]
    pub fn application_services(&self) -> PathBuf {
        self.dir("src/application/services", &[])
    }

    /// Hand-written bus adapters and event consumers.
    #[must_use]
    pub fn messaging(&self) -> PathBuf {
        self.dir("src/presentation/messaging", &[])
    }

    /// Hook (behaviour spec) files.
    #[must_use]
    pub fn hooks(&self) -> PathBuf {
        self.dir("schema/hooks", &[])
    }

    /// SQL migrations.
    #[must_use]
    pub fn migrations(&self) -> PathBuf {
        self.dir("migrations", &[])
    }
}

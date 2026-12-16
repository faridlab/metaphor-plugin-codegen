//! Where the check reads files from (a checkout, one commit, or memory), and which files a branch
//! added.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::rules::Rules;

/// Why the check could not run: git or a file it needed failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunError(pub String);

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for RunError {}

/// A set of files, read by their path relative to the crate root.
pub trait Tree {
    /// The text of `path`, or `None` when there is no such file.
    fn read(&self, path: &str) -> Option<String>;

    /// Whether `path` is a file of the tree.
    fn exists(&self, path: &str) -> bool {
        self.read(path).is_some()
    }
}

/// The files of a checkout.
#[derive(Debug, Clone)]
pub struct FsTree {
    root: PathBuf,
}

impl FsTree {
    /// The checkout at `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> FsTree {
        FsTree { root: root.into() }
    }
}

/// `\r\n` and a lone `\r` read as `\n`, as a text-mode read does.
fn universal_newlines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

impl Tree for FsTree {
    fn read(&self, path: &str) -> Option<String> {
        let bytes = std::fs::read(self.root.join(path)).ok()?;
        Some(universal_newlines(&String::from_utf8_lossy(&bytes)))
    }
}

/// The files of one commit, read with `git show` and kept once read.
#[derive(Debug)]
pub struct RevTree {
    root: PathBuf,
    rev: String,
    cache: RefCell<HashMap<String, Option<String>>>,
}

impl RevTree {
    /// The commit `rev` of the repository at `root`.
    #[must_use]
    pub fn new(root: &Path, rev: &str) -> RevTree {
        RevTree {
            root: root.to_path_buf(),
            rev: rev.to_string(),
            cache: RefCell::new(HashMap::new()),
        }
    }
}

impl Tree for RevTree {
    fn read(&self, path: &str) -> Option<String> {
        if let Some(hit) = self.cache.borrow().get(path) {
            return hit.clone();
        }
        let text = git_command(&self.root)
            .args(["show", &format!("{}:{path}", self.rev)])
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| String::from_utf8_lossy(&out.stdout).into_owned());
        self.cache
            .borrow_mut()
            .insert(path.to_string(), text.clone());
        text
    }
}

/// Files held in memory.
#[derive(Debug, Clone, Default)]
pub struct MemTree(pub BTreeMap<String, String>);

impl Tree for MemTree {
    fn read(&self, path: &str) -> Option<String> {
        self.0.get(path).cloned()
    }
}

/// Another tree with some files replaced (`Some`) or removed (`None`).
pub struct Overlay<'a> {
    base: &'a dyn Tree,
    changes: HashMap<String, Option<String>>,
}

impl<'a> Overlay<'a> {
    /// `base` with `changes` applied.
    #[must_use]
    pub fn new(base: &'a dyn Tree, changes: HashMap<String, Option<String>>) -> Overlay<'a> {
        Overlay { base, changes }
    }
}

impl Tree for Overlay<'_> {
    fn read(&self, path: &str) -> Option<String> {
        match self.changes.get(path) {
            Some(change) => change.clone(),
            None => self.base.read(path),
        }
    }
}

/// `git -C <root>`, with the `GIT_*` variables of a calling hook cleared, so git finds the
/// repository from `root` and nowhere else.
#[must_use]
pub fn git_command(root: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(root);
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            cmd.env_remove(key);
        }
    }
    cmd
}

/// Run git and return its output.
///
/// # Errors
///
/// Fails when git cannot start or exits non-zero; the message names the command and git's error.
pub fn git(root: &Path, args: &[&str]) -> Result<String, RunError> {
    let out = git_command(root)
        .args(args)
        .output()
        .map_err(|e| RunError(format!("git {}: {e}", args.join(" "))))?;
    if !out.status.success() {
        return Err(RunError(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Files added between `base` and `head`, or, without `head`, between the merge base of `base`
/// and HEAD and the working tree. A move is not an add.
///
/// # Errors
///
/// Fails when git does.
pub fn added_since(root: &Path, base: &str, head: Option<&str>) -> Result<Vec<String>, RunError> {
    let spec = match head {
        Some(head) => vec![base.to_string(), head.to_string()],
        None => vec![git(root, &["merge-base", base, "HEAD"])?.trim().to_string()],
    };
    let mut args = vec!["diff", "--name-only", "--diff-filter=A", "-M"];
    args.extend(spec.iter().map(String::as_str));
    args.push("--");
    Ok(git(root, &args)?
        .lines()
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect())
}

/// The paths a file list (`<path>\t<hand|generated>` rows) marks hand-written.
///
/// # Errors
///
/// Fails when the list cannot be read.
pub fn hand_list(path: &Path) -> Result<HashSet<String>, RunError> {
    let bytes =
        std::fs::read(path).map_err(|e| RunError(format!("reading {}: {e}", path.display())))?;
    let text = universal_newlines(&String::from_utf8_lossy(&bytes));
    Ok(text
        .lines()
        .filter_map(|row| {
            let mut fields = row.split('\t');
            let path = fields.next()?;
            (fields.next()?.trim() == "hand").then(|| path.to_string())
        })
        .collect())
}

/// How many lines at the top of a file a banner or a departure is looked for in.
pub const TOP_LINES: usize = 15;

/// The `user_owned:` entries of a metaphor.codegen.yaml text as patterns, read the way the shared
/// Rust gate reads them: `*` and `**` both cross `/`, `**/` may match nothing, `?` is one
/// character.
#[must_use]
pub fn user_owned_globs(rules: &Rules, manifest: &str) -> Vec<regex::Regex> {
    let mut globs = Vec::new();
    let mut inside = false;
    for line in manifest.lines() {
        if rules.yaml_key.is_match(line) {
            inside = line.starts_with("user_owned:");
            continue;
        }
        let item = rules.yaml_item.captures(line).and_then(|c| c.get(1));
        if let (true, Some(pattern)) = (inside, item) {
            if let Ok(re) = regex::Regex::new(&format!("^{}$", glob_regex(pattern.as_str()))) {
                globs.push(re);
            }
        }
    }
    globs
}

fn glob_regex(pattern: &str) -> String {
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(c) = rest.chars().next() {
        if let Some(after) = rest.strip_prefix("**/") {
            out.push_str("(?:.*/)?");
            rest = after;
        } else if let Some(after) = rest.strip_prefix("**") {
            out.push_str(".*");
            rest = after;
        } else {
            match c {
                '*' => out.push_str(".*"),
                '?' => out.push('.'),
                _ => out.push_str(&regex::escape(&c.to_string())),
            }
            rest = rest.get(c.len_utf8()..).unwrap_or_default();
        }
    }
    out
}

/// Whether a Rust file is generated: it carries the generator's banner, or the crate has a
/// metaphor.codegen.yaml (`manifest`) and the file lives under src/ without a `user_owned` entry.
#[must_use]
pub fn generated(rules: &Rules, path: &str, text: &str, manifest: Option<&str>) -> bool {
    if Path::new(path).extension().is_none_or(|e| e != "rs") {
        return false;
    }
    let owned = manifest.map(|m| user_owned_globs(rules, m));
    if owned
        .as_ref()
        .is_some_and(|globs| globs.iter().any(|g| g.is_match(path)))
    {
        return false;
    }
    if text
        .lines()
        .take(TOP_LINES)
        .any(|l| l.contains("Generated by metaphor-schema"))
    {
        return true;
    }
    owned.is_some() && path.starts_with("src/")
}

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;

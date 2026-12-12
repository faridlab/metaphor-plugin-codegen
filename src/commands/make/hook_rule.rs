//! `make hook-rule`: a write-path rule in `schema/hooks/<stem>.hook.yaml`.
//!
//! A hook file is the declarative spec of behaviour that lives in hand-written code: each rule
//! has a stable id, a name that reads as a sentence, the entity and moment it governs, the
//! invariant in words, the error code a client sees, and a pointer to the code that enforces it.
//! The edit is line-based, so the file's comments and order stay as they were.

use anyhow::{bail, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

use super::layout::Layout;
use super::names::to_pascal_case;
use super::plan::{file_of, PlannedFile};
use super::templates::{self, render};
use super::user_owned::{add_entries, Edit};

/// What `make hook-rule` was asked for.
pub(super) struct Request<'a> {
    pub stem: &'a str,
    pub id: &'a str,
    pub name: &'a str,
    pub error_code: &'a str,
    pub entity: Option<&'a str>,
    pub when: &'a str,
}

fn is_snake(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !text.contains("__")
        && !text.ends_with('_')
}

fn validate(request: &Request<'_>) -> Result<()> {
    let stem_ok = !request.stem.is_empty()
        && request.stem.starts_with(|c: char| c.is_ascii_lowercase())
        && request
            .stem
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    if !stem_ok {
        bail!("'{}' is not a usable hook file stem: use lowercase letters, digits, '-' and '_' (for example `cart`)", request.stem);
    }
    let id_ok = request.id.starts_with(|c: char| c.is_ascii_uppercase())
        && request
            .id
            .trim_start_matches(|c: char| c.is_ascii_uppercase())
            .len()
            > 0
        && request
            .id
            .trim_start_matches(|c: char| c.is_ascii_uppercase())
            .chars()
            .all(|c| c.is_ascii_digit());
    if !id_ok {
        bail!(
            "'{}' is not a rule id: capital letters then digits, such as R1647",
            request.id
        );
    }
    if !is_snake(request.name) || request.name.split('_').count() < 3 {
        bail!(
            "'{}' is not a rule name: write a snake_case sentence of at least three words, such as a_cart_line_needs_a_price",
            request.name
        );
    }
    if !is_snake(request.error_code) {
        bail!(
            "'{}' is not an error code: use snake_case, such as item_not_priced",
            request.error_code
        );
    }
    if let Some(entity) = request.entity {
        let ok = entity.starts_with(|c: char| c.is_ascii_uppercase())
            && entity.chars().all(|c| c.is_ascii_alphanumeric());
        if !ok {
            bail!("'{entity}' is not an entity name: use PascalCase, such as Cart");
        }
    }
    Ok(())
}

/// Every `.yaml` file under `dir`, recursively.
fn yaml_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            yaml_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "yaml") {
            out.push(path);
        }
    }
}

/// The id a line declares (`- id: R1` or `id: "R1"`), if it declares one.
fn declared_id(line: &str) -> Option<String> {
    let rest = line
        .trim_start()
        .strip_prefix("- ")
        .unwrap_or(line.trim_start());
    let value = rest.strip_prefix("id:")?.trim();
    let value = value.split(" #").next().unwrap_or(value).trim();
    Some(value.trim_matches(['"', '\'']).to_string())
}

/// The file that already declares `id`, if any, across every hook file.
fn existing_id(hooks: &Path, id: &str) -> Option<PathBuf> {
    let mut files = Vec::new();
    yaml_files(hooks, &mut files);
    files.sort();
    files.into_iter().find(|file| {
        fs::read_to_string(file).is_ok_and(|text| {
            text.lines()
                .any(|l| declared_id(l).is_some_and(|v| v == id))
        })
    })
}

/// The crate's name, for the `module:` of a new hook file: the hook index's own, else Cargo's.
fn module_name(root: &Path, hooks: &Path) -> String {
    let from_index = fs::read_to_string(hooks.join("index.hook.yaml"))
        .ok()
        .and_then(|t| {
            t.lines()
                .find_map(|l| l.strip_prefix("module:").map(|v| v.trim().to_string()))
        });
    let from_cargo = || {
        let text = fs::read_to_string(root.join("Cargo.toml")).ok()?;
        let after_package = text.split("[package]").nth(1)?;
        after_package.lines().find_map(|l| {
            let value = l
                .trim()
                .strip_prefix("name")?
                .trim_start()
                .strip_prefix('=')?;
            Some(value.trim().trim_matches('"').to_string())
        })
    };
    from_index
        .filter(|m| !m.is_empty())
        .or_else(from_cargo)
        .unwrap_or_else(|| "module".to_string())
}

/// Append `block` to the `rules:` list of `text`, after its last item and before the next
/// top-level key. `None` when `rules:` is a map, which this edit does not handle.
fn append_rule(text: &str, block: &str) -> Option<String> {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let lines: Vec<&str> = text.lines().collect();
    let Some(key) = lines.iter().position(|l| l.starts_with("rules:")) else {
        let mut out = text.trim_end().to_string();
        out.push_str(&format!("{eol}{eol}rules:{eol}{block}"));
        return Some(out);
    };
    let first = lines
        .iter()
        .skip(key + 1)
        .find(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'));
    if first.is_some_and(|l| !l.trim_start().starts_with('-'))
        && first.is_some_and(|l| l.starts_with(' '))
    {
        return None;
    }
    let mut last = key;
    for (i, line) in lines.iter().enumerate().skip(key + 1) {
        let top_level = !line.is_empty()
            && !line.starts_with(' ')
            && !line.starts_with('-')
            && !line.starts_with('#');
        if top_level {
            break;
        }
        if !line.trim().is_empty() && (line.starts_with(' ') || line.starts_with('-')) {
            last = i;
        }
    }
    let mut out: Vec<String> = lines.iter().map(|l| (*l).to_string()).collect();
    let inserted: Vec<String> = std::iter::once(String::new())
        .chain(block.trim_end().lines().map(str::to_string))
        .collect();
    out.splice(last + 1..last + 1, inserted);
    let mut joined = out.join(eol);
    if text.ends_with('\n') {
        joined.push_str(eol);
    }
    Some(joined)
}

/// The hook file with the rule added, and the index import for a new file.
///
/// # Errors
///
/// Fails when an input is not usable, the id is already declared in another rule, or the file
/// declares its rules as a map.
pub(super) fn plan_hook_rule(layout: &Layout, request: &Request<'_>) -> Result<Vec<PlannedFile>> {
    validate(request)?;
    let root = layout.root();
    let hooks = layout.hooks();
    let hooks_dir = root.join(&hooks);
    if let Some(file) = existing_id(&hooks_dir, request.id) {
        bail!(
            "the rule id {} is already declared in {}; pick a new id",
            request.id,
            file.strip_prefix(root).unwrap_or(&file).display()
        );
    }
    let entity = request
        .entity
        .map_or_else(|| to_pascal_case(request.stem), str::to_string);
    let block = render(
        &templates::HOOK_RULE,
        &[
            ("RULE_ID", request.id),
            ("RULE_NAME", request.name),
            ("RULE_ENTITY", &entity),
            ("RULE_WHEN", request.when),
            ("RULE_ERROR_CODE", request.error_code),
        ],
    );
    let file_name = format!("{}.hook.yaml", request.stem);
    let target = hooks_dir.join(&file_name);
    let mut files = Vec::new();
    if target.is_file() {
        let text =
            fs::read_to_string(&target).with_context(|| format!("reading {}", target.display()))?;
        if text.lines().any(|l| declared_id(l).is_some())
            && text.contains(&format!("name: {}", request.name))
        {
            bail!("{} already holds a rule named {}", file_name, request.name);
        }
        let Some(updated) = append_rule(&text, &block) else {
            bail!("{file_name} declares `rules:` as a map; make hook-rule writes the list form, so add this rule by hand");
        };
        files.push(PlannedFile {
            replaces_existing: true,
            content: updated,
            ..file_of(&templates::HOOK_RULE, &hooks, &file_name, &[])
        });
    } else {
        let title = request.stem.replace(['-', '_'], " ");
        let module = module_name(root, &hooks_dir);
        files.push(file_of(
            &templates::HOOK_FILE,
            &hooks,
            &file_name,
            &[
                ("HOOK_MODULE", &module),
                ("HOOK_TITLE", &title),
                ("RULE_BLOCK", block.trim_end()),
            ],
        ));
        // A new hook file joins the index's imports, where every hook file of the module is listed.
        let index = hooks_dir.join("index.hook.yaml");
        if let Ok(text) = fs::read_to_string(&index) {
            if let Edit::Changed { text, .. } =
                add_entries(&text, "imports:", &[file_name], |p, w| p == w)
            {
                files.push(PlannedFile {
                    replaces_existing: true,
                    content: text,
                    ..file_of(&templates::HOOK_FILE, &hooks, "index.hook.yaml", &[])
                });
            }
        }
    }
    Ok(files)
}

//! Sorting a file into the kind of scaffold that writes it, and reading that kind's marks off it.

use std::collections::HashSet;
use std::path::Path;

use super::blank::{blank_comments, blank_literals, statement_start};
use super::kinds::{Kind, Mark};
use super::rules::Rules;
use super::tree::{Tree, TOP_LINES};

/// How long a stated reason (a departure, an open route) must be, in characters.
pub const MIN_REASON: usize = 15;

const TEST_FILES: [&str; 3] = ["_tests.rs", "/tests.rs", "test_support.rs"];
const SKIP_NAMES: [&str; 3] = ["mod.rs", "lib.rs", "main.rs"];

/// What the check found in one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    /// The file, relative to the crate root.
    pub path: String,
    /// The kind it was sorted into.
    pub kind: Kind,
    /// The marks of the kind it lacks, in the kind's order (empty when it departs).
    pub missing: Vec<Mark>,
    /// The stated reason, when the file departs from its scaffold.
    pub departure: Option<String>,
}

/// `snake_name` as `SnakeName`, each part capitalised and the rest lowered.
fn pascal(snake: &str) -> String {
    snake
        .split('_')
        .map(|part| {
            let mut chars = part.chars();
            chars.next().map_or_else(String::new, |first| {
                first
                    .to_uppercase()
                    .chain(chars.flat_map(char::to_lowercase))
                    .collect()
            })
        })
        .collect()
}

/// The kind of scaffold a file is, by its path and shape; `None` when no scaffold writes it.
#[must_use]
pub fn kind_of(rules: &Rules, path: &str, text: &str) -> Option<Kind> {
    if path.starts_with("migrations/") && path.ends_with(".up.sql") {
        return Some(Kind::Migration);
    }
    let name = path.rsplit('/').next().unwrap_or(path);
    if Path::new(path).extension().is_none_or(|e| e != "rs")
        || !path.starts_with("src/")
        || TEST_FILES.iter().any(|t| path.ends_with(t))
        || SKIP_NAMES.contains(&name)
        || name.ends_with(".ext.rs")
    {
        return None;
    }
    let under = |folder: &str| path.starts_with(&format!("{folder}/"));
    if under("src/presentation") && name.ends_with("_handler.rs") {
        return Some(Kind::Handler);
    }
    if under("src/application") && name.ends_with("_consumer.rs") {
        return Some(Kind::Consumer);
    }
    if under("src/application") && name.ends_with("_service.rs") {
        return Some(Kind::FlowService);
    }
    if under("src/infrastructure") && name.ends_with("_consumer_store.rs") {
        return Some(Kind::ConsumerStore);
    }
    if under("src/infrastructure") && name.ends_with("_repository.rs") {
        return Some(Kind::RepositoryAdapter);
    }
    if under("src/domain") && name.ends_with("_refusal.rs") {
        return Some(Kind::Refusal);
    }
    if under("src/domain/aggregates") {
        return Some(Kind::Aggregate);
    }
    if under("src/domain/services") {
        // A file that declares a trait there is a port (a seam), which `make service` never writes.
        return (!rules.trait_decl.is_match(&blank_literals(text))).then_some(Kind::DomainService);
    }
    if under("src/domain/value_objects") {
        return Some(Kind::ValueObject);
    }
    if under("src/domain") && !under("src/domain/repositories") {
        // A newtype named after its file with a `parse(..) -> Result<Self, _>`: the value object
        // shape, wherever it lives.
        let own = pascal(name.strip_suffix(".rs").unwrap_or(name));
        let code = blank_literals(text);
        let newtype = regex::Regex::new(&format!(r"\bpub\s+struct\s+{}\s*\(", regex::escape(&own)))
            .is_ok_and(|re| re.is_match(&code));
        if newtype && rules.parse_self.is_match(&code) {
            return Some(Kind::ValueObject);
        }
    }
    None
}

/// The stated reason of a `scaffold-departure:` line in the first lines, when long enough.
#[must_use]
pub fn departure(rules: &Rules, text: &str) -> Option<String> {
    text.lines().take(TOP_LINES).find_map(|line| {
        let reason = rules.departure.captures(line)?.get(1)?.as_str().trim();
        (reason.chars().count() >= MIN_REASON).then(|| reason.to_string())
    })
}

/// The file's directory and stem (`src/a/b.rs` gives `src/a` and `b`).
fn dir_and_stem(path: &str) -> (&str, &str) {
    let (dir, name) = path.rsplit_once('/').unwrap_or((path, path));
    (dir, name.strip_suffix(".rs").unwrap_or(name))
}

fn has_tests(path: &str, text: &str, tree: &dyn Tree) -> bool {
    let (dir, stem) = dir_and_stem(path);
    let cfg = r"#\s*\[\s*cfg\s*\(\s*test\s*\)\s*\]";
    let at = format!(
        r#"#\s*\[\s*path\s*=\s*"{}_tests\.rs"\s*\]"#,
        regex::escape(stem)
    );
    let decl =
        format!(r"(?:{cfg}\s*{at}|{at}\s*{cfg})\s*(?:pub(?:\s*\([^)]*\))?\s+)?mod\s+\w+\s*;");
    let declared = regex::Regex::new(&decl).is_ok_and(|re| re.is_match(&blank_comments(text)));
    declared && tree.exists(&format!("{dir}/{stem}_tests.rs"))
}

fn guarded_routes(rules: &Rules, text: &str, code: &str) -> bool {
    let raw: Vec<&str> = text.lines().collect();
    let bytes = code.as_bytes();
    for m in rules.route.find_iter(code) {
        let (mut depth, mut j) = (0_i32, m.end() - 1);
        while j < bytes.len() {
            match bytes.get(j) {
                Some(b'(') => depth += 1,
                Some(b')') => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
            j += 1;
        }
        let inner = code.get(..j).unwrap_or(code);
        if rules.guarded_call.find_at(inner, m.end()).is_some() {
            continue;
        }
        let first = code
            .get(..m.start())
            .unwrap_or_default()
            .matches('\n')
            .count();
        let last = inner.matches('\n').count();
        let reasoned = raw
            .iter()
            .take((last + 1).min(raw.len()))
            .skip(first.saturating_sub(1))
            .filter_map(|line| rules.unguarded.captures(line)?.get(1))
            .any(|why| why.as_str().trim().chars().count() >= MIN_REASON);
        if !reasoned {
            return false;
        }
    }
    true
}

/// The SQL only calls schema-qualified functions (not a table after `INSERT INTO`) and reads no
/// schema-qualified table itself.
fn definer_only(rules: &Rules, sql: &str) -> bool {
    let calls = rules.qualified_calls(sql).into_iter().any(|c| {
        c.get(1)
            .is_none_or(|word| word.as_str().trim().to_uppercase() != "INTO")
    });
    calls && !rules.reads_table(sql)
}

/// Whether some query runs on the bare pool. A query that only calls a schema-qualified SQL
/// function is not counted: such a function is a SECURITY DEFINER that holds the fence itself,
/// the repository's way of answering a caller with no request scope.
fn queries_bare_pool(rules: &Rules, text: &str, code: &str) -> bool {
    rules.bare_pool.find_iter(code).any(|m| {
        let start = statement_start(code, m.start());
        let statement = text.get(start..m.start()).unwrap_or_default();
        let mut sql = vec![statement.to_string()];
        let names: HashSet<&str> = rules
            .const_name
            .find_iter(code.get(start..m.start()).unwrap_or_default())
            .map(|c| c.as_str())
            .collect();
        for name in names {
            let pattern = format!(r"(?s)\bconst\s+{name}\s*:\s*&(?:'static\s+)?str\s*=\s*(.*?);");
            if let Ok(re) = regex::Regex::new(&pattern) {
                sql.extend(
                    re.captures_iter(text)
                        .filter_map(|c| c.get(1).map(|v| v.as_str().to_string())),
                );
            }
        }
        !sql.iter().any(|part| definer_only(rules, part))
    })
}

/// The marks of `kind` a Rust file lacks.
#[must_use]
pub fn rust_marks(rules: &Rules, kind: Kind, path: &str, text: &str, tree: &dyn Tree) -> Vec<Mark> {
    let code = blank_literals(text);
    let carries = |mark: Mark| match mark {
        Mark::Tests => has_tests(path, text, tree),
        Mark::TypedError => {
            !rules.uses_anyhow(&code)
                && (rules.named_error.is_match(&code) || !rules.fallible.is_match(&code))
        }
        Mark::RefusalCodes => {
            !rules.uses_anyhow(&code)
                && rules.own_error.is_match(&code)
                && rules.code_fn.is_match(&code)
                && rules.error_impl.is_match(&code)
        }
        Mark::RetryRejected => {
            (rules.own_error.is_match(&code)
                && rules.retry.is_match(&code)
                && rules.rejected.is_match(&code))
                || rules.delivery_error.is_match(&code)
        }
        Mark::EdgeInputs => !rules.edge.is_match(&code),
        Mark::GuardedRoutes => guarded_routes(rules, text, &code),
        Mark::InboxClaim => {
            rules.inbox.is_match(&code) || rules.once_by.is_match(&blank_comments(text))
        }
        Mark::Fenced => !queries_bare_pool(rules, text, &code),
        Mark::DownFile | Mark::RlsSet | Mark::RlsApplies => true,
    };
    kind.marks()
        .iter()
        .copied()
        .filter(|m| !carries(*m))
        .collect()
}

/// A table's name as the marks compare it: unquoted, without its schema, lower case.
fn table_key(name: &str) -> String {
    let bare = name.replace('"', "");
    bare.rsplit('.').next().unwrap_or(&bare).to_lowercase()
}

fn tables(re: &regex::Regex, sql: &str) -> HashSet<String> {
    re.captures_iter(sql)
        .filter_map(|c| c.get(1).map(|t| table_key(t.as_str())))
        .collect()
}

/// The marks a migration's up file lacks.
#[must_use]
pub fn migration_marks(rules: &Rules, path: &str, text: &str, tree: &dyn Tree) -> Vec<Mark> {
    let stem = path.strip_suffix(".up.sql").unwrap_or(path);
    let down = tree.read(&format!("{stem}.down.sql"));
    let up = rules.sql_comment.replace_all(text, "");
    let down_sql = rules
        .sql_comment
        .replace_all(down.as_deref().unwrap_or_default(), "")
        .into_owned();
    let mut missing = Vec::new();
    if down.is_none() {
        missing.push(Mark::DownFile);
    }
    let enabled = tables(&rules.enable_rls, &up);
    let forced = tables(&rules.force_rls, &up);
    let mut undone = tables(&rules.drop_policy, &down_sql);
    undone.extend(tables(&rules.disable_rls, &down_sql));
    for c in rules.drop_table.captures_iter(&down_sql) {
        if let Some(list) = c.get(1) {
            undone.extend(list.as_str().split(',').map(table_key));
        }
    }
    // A table with RLS on and no policy is closed to the application role (only SECURITY DEFINER
    // functions reach it), which is stricter than the template's policy, so a policy is not
    // required; a policy with USING only also guards writes (Postgres reuses it as the check).
    if enabled
        .iter()
        .any(|t| !forced.contains(t) || !undone.contains(t))
    {
        missing.push(Mark::RlsSet);
    }
    let dynamic = rules.dynamic_enable.is_match(&up) && rules.dynamic_force.is_match(&up);
    let closed: HashSet<String> = rules
        .revoked_tables(&up)
        .into_iter()
        .map(table_key)
        .collect();
    let unfenced = rules.create_table.captures_iter(&up).any(|c| {
        let (Some(table), Some(body)) = (c.get(1), c.get(2)) else {
            return false;
        };
        let key = table_key(table.as_str());
        rules.fence_column.is_match(body.as_str())
            && !enabled.contains(&key)
            && !closed.contains(&key)
    });
    if !dynamic && unfenced {
        missing.push(Mark::RlsApplies);
    }
    missing
}

/// The marks of `kind` the file at `path` lacks, whatever its path says.
#[must_use]
pub fn marks_of(rules: &Rules, kind: Kind, path: &str, text: &str, tree: &dyn Tree) -> Vec<Mark> {
    if kind == Kind::Migration {
        migration_marks(rules, path, text, tree)
    } else {
        rust_marks(rules, kind, path, text, tree)
    }
}

/// The verdict on one file; `None` when the tree has no such file or no scaffold writes it.
#[must_use]
pub fn judge(rules: &Rules, path: &str, tree: &dyn Tree) -> Option<Verdict> {
    let text = tree.read(path)?;
    let kind = kind_of(rules, path, &text)?;
    let departure = departure(rules, &text);
    let missing = if departure.is_some() {
        Vec::new()
    } else {
        marks_of(rules, kind, path, &text, tree)
    };
    Some(Verdict {
        path: path.to_string(),
        kind,
        missing,
        departure,
    })
}

#[cfg(test)]
#[path = "judge_tests.rs"]
mod tests;

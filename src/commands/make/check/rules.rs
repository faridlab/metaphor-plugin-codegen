//! The patterns the marks are read with, compiled once per run.
//!
//! The `regex` crate has no look-around, so the few patterns that need one are matched without it
//! and filtered by a predicate on the text around the match ([`find_where`]): the predicate is
//! tried at the leftmost match, and the search resumes one character later when it fails, which
//! finds the same matches a look-behind or look-ahead would.

use regex::{Captures, Regex};

/// Every pattern the check uses.
#[derive(Debug)]
pub struct Rules {
    pub departure: Regex,
    pub unguarded: Regex,
    /// `anyhow::` / `anyhow!`, not after a word character or `:` (checked by the caller).
    pub anyhow_path: Regex,
    pub anyhow_use: Regex,
    pub own_error: Regex,
    pub named_error: Regex,
    pub fallible: Regex,
    pub code_fn: Regex,
    pub error_impl: Regex,
    pub retry: Regex,
    pub rejected: Regex,
    pub edge: Regex,
    pub route: Regex,
    pub guarded_call: Regex,
    pub inbox: Regex,
    /// `const ONCE_BY: &str = "<key>"`: the natural key that stands in for the inbox claim.
    pub once_by: Regex,
    /// A `use` of the crate's shared `DeliveryError`, the answer a natural-key consumer gives.
    pub delivery_error: Regex,
    pub bare_pool: Regex,
    pub parse_self: Regex,
    pub trait_decl: Regex,
    /// A schema-qualified call, not after a word character or `.` (checked by the caller).
    pub qualified_call: Regex,
    /// A schema-qualified table read, not followed by `(` (checked by the caller).
    pub table_read: Regex,
    pub const_name: Regex,
    pub sql_comment: Regex,
    pub create_table: Regex,
    pub enable_rls: Regex,
    pub force_rls: Regex,
    pub drop_policy: Regex,
    pub drop_table: Regex,
    pub disable_rls: Regex,
    pub dynamic_enable: Regex,
    pub dynamic_force: Regex,
    /// `REVOKE ALL ON <t> FROM <role>`; a `PUBLIC` role is refused by the caller.
    pub revoke_all: Regex,
    pub fence_column: Regex,
    pub example_row: Regex,
    pub backticked: Regex,
    pub yaml_key: Regex,
    pub yaml_item: Regex,
}

impl Rules {
    /// Compile every pattern.
    ///
    /// # Errors
    ///
    /// Fails only when a pattern in this file does not compile.
    pub fn new() -> Result<Rules, regex::Error> {
        Ok(Rules {
            departure: Regex::new(r"^\s*(?://[/!]?|--)\s*scaffold-departure:\s*(.*)$")?,
            unguarded: Regex::new(r"//+\s*unguarded:\s*(.*)$")?,
            anyhow_path: Regex::new(r"(?:::)?anyhow\s*(?:::|!)")?,
            anyhow_use: Regex::new(r"\buse\s+anyhow\s*;")?,
            own_error: Regex::new(r"\benum\s+\w*(?:Error|Refusal)\b")?,
            named_error: Regex::new(r"\b[A-Z]\w*(?:Error|Refusal|Result)\b")?,
            fallible: Regex::new(r"\bResult\s*<")?,
            code_fn: Regex::new(r"\bfn\s+code\s*\(\s*&?\s*self\s*\)\s*->\s*&\s*'static\s+str")?,
            error_impl: Regex::new(
                r"\bimpl\s+(?:std\s*::\s*error\s*::\s*)?Error\s+for\b|\bthiserror\b|derive\([^)]*\bError\b",
            )?,
            retry: Regex::new(r"\bRetry\b")?,
            rejected: Regex::new(r"\bRejected\b")?,
            edge: Regex::new(
                r"\b(?:Utc|Local|SystemTime)\s*::\s*now\s*\(|\bUuid\s*::\s*(?:new_v4|now_v7|new_v7)\s*\(",
            )?,
            route: Regex::new(r"\.\s*route\s*\(")?,
            guarded_call: Regex::new(r"\bguarded\s*\(|\b\w*routes_guarded\s*\(")?,
            inbox: Regex::new(r"\binbox\s*::\s*once\s*\(")?,
            once_by: Regex::new(
                r#"(?m)^\s*(?:pub(?:\s*\([^)]*\))?\s+)?const\s+ONCE_BY\s*:\s*&\s*(?:'static\s+)?str\s*=\s*"\s*[^"\s][^"]{2,}""#,
            )?,
            delivery_error: Regex::new(r"\buse\s+[^;]*\bDeliveryError\b")?,
            bare_pool: Regex::new(
                r"\.\s*(?:fetch_one|fetch_all|fetch_optional|fetch|execute)\s*\(\s*&\s*\*?\s*(?:self\s*\.\s*)?pool\b",
            )?,
            parse_self: Regex::new(
                r"\bpub\s+(?:const\s+)?fn\s+parse\s*\([^)]*\)\s*->\s*Result\s*<\s*Self\b",
            )?,
            trait_decl: Regex::new(r"\btrait\s+\w+")?,
            qualified_call: Regex::new(r"(\w+\s+)?[A-Za-z_]+\.[A-Za-z_]+\s*\(")?,
            table_read: Regex::new(r"(?i)\b(?:FROM|JOIN|INTO|UPDATE)\s+[A-Za-z_]+\.[A-Za-z_]+\b")?,
            const_name: Regex::new(r"\b[A-Z][A-Z0-9_]+\b")?,
            sql_comment: Regex::new(r"--[^\n]*")?,
            create_table: Regex::new(
                r#"(?is)\bCREATE\s+TABLE\s+(?:IF\s+NOT\s+EXISTS\s+)?([\w."]+)\s*\((.*?)\n\s*\)\s*;"#,
            )?,
            enable_rls: Regex::new(
                r#"(?i)\bALTER\s+TABLE\s+(?:ONLY\s+)?([\w."]+)\s+ENABLE\s+ROW\s+LEVEL\s+SECURITY"#,
            )?,
            force_rls: Regex::new(
                r#"(?i)\bALTER\s+TABLE\s+(?:ONLY\s+)?([\w."]+)\s+FORCE\s+ROW\s+LEVEL\s+SECURITY"#,
            )?,
            drop_policy: Regex::new(
                r#"(?i)\bDROP\s+POLICY\s+(?:IF\s+EXISTS\s+)?[\w"]+\s+ON\s+([\w."]+)"#,
            )?,
            drop_table: Regex::new(
                r#"(?i)\bDROP\s+TABLE\s+(?:IF\s+EXISTS\s+)?([\w.", ]+?)(?:\s+CASCADE)?\s*;"#,
            )?,
            disable_rls: Regex::new(
                r#"(?i)\bALTER\s+TABLE\s+(?:ONLY\s+)?([\w."]+)\s+DISABLE\s+ROW\s+LEVEL\s+SECURITY"#,
            )?,
            dynamic_enable: Regex::new(r"(?is)\bEXECUTE\b[^;]*ENABLE\s+ROW\s+LEVEL\s+SECURITY")?,
            dynamic_force: Regex::new(r"(?is)\bEXECUTE\b[^;]*FORCE\s+ROW\s+LEVEL\s+SECURITY")?,
            revoke_all: Regex::new(
                r#"(?i)\bREVOKE\s+ALL\s+(?:PRIVILEGES\s+)?ON\s+(?:TABLE\s+)?([\w."]+)\s+FROM\s+(\w+)"#,
            )?,
            fence_column: Regex::new(r"(?im)^\s*(org_unit_id|company_id)\s+UUID\b")?,
            example_row: Regex::new(r"(?m)^\|\s*(\w+)\s*\|[^|\n]*\|\s*([^|\n]*?)\s*\|")?,
            backticked: Regex::new(r"`([^`]+)`")?,
            yaml_key: Regex::new(r"^[A-Za-z_]+:")?,
            yaml_item: Regex::new(r#"^\s*-\s*["']?([^"'#]+?)["']?\s*(#.*)?$"#)?,
        })
    }

    /// Whether the text uses anyhow: an `anyhow::` / `anyhow!` path not inside a longer path or
    /// name, or `use anyhow;`.
    #[must_use]
    pub fn uses_anyhow(&self, code: &str) -> bool {
        let first = |at: usize| prev_char(code, at).is_none_or(|c| !is_word(c) && c != ':');
        find_where(&self.anyhow_path, code, 0, |m| first(m.start())).is_some()
            || self.anyhow_use.is_match(code)
    }

    /// The schema-qualified calls in `sql` (`app.f(` or `FROM app.f(`), with the word before
    /// the name when there is one.
    #[must_use]
    pub fn qualified_calls<'t>(&self, sql: &'t str) -> Vec<Captures<'t>> {
        let mut out = Vec::new();
        let mut from = 0;
        while let Some(m) = find_where(&self.qualified_call, sql, from, |m| {
            prev_char(sql, m.start()).is_none_or(|c| !is_word(c) && c != '.')
        }) {
            from = m.end().max(m.start() + 1);
            if let Some(caps) = self.qualified_call.captures_at(sql, m.start()) {
                out.push(caps);
            }
        }
        out
    }

    /// Whether `sql` reads a schema-qualified table (not a function call) directly.
    #[must_use]
    pub fn reads_table(&self, sql: &str) -> bool {
        find_where(&self.table_read, sql, 0, |m| {
            !sql.get(m.end()..)
                .unwrap_or_default()
                .trim_start()
                .starts_with('(')
        })
        .is_some()
    }

    /// The tables a `REVOKE ALL ON <t> FROM <role>` closes, the `PUBLIC` role aside.
    #[must_use]
    pub fn revoked_tables<'t>(&self, sql: &'t str) -> Vec<&'t str> {
        self.revoke_all
            .captures_iter(sql)
            .filter(|c| {
                !c.get(2)
                    .is_some_and(|r| r.as_str().eq_ignore_ascii_case("public"))
            })
            .filter_map(|c| c.get(1).map(|t| t.as_str()))
            .collect()
    }
}

/// A word character, as `\w` reads one.
#[must_use]
pub fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The character before byte offset `at`.
#[must_use]
pub fn prev_char(text: &str, at: usize) -> Option<char> {
    text.get(..at).and_then(|head| head.chars().next_back())
}

/// The first match of `re` at or after `from` that `accept` takes: after a refused match the
/// search resumes one character after that match's start.
pub fn find_where<'t>(
    re: &Regex,
    text: &'t str,
    mut from: usize,
    accept: impl Fn(&regex::Match<'t>) -> bool,
) -> Option<regex::Match<'t>> {
    while from <= text.len() {
        let m = re.find_at(text, from)?;
        if accept(&m) {
            return Some(m);
        }
        let step = text
            .get(m.start()..)
            .and_then(|rest| rest.chars().next())
            .map_or(1, char::len_utf8);
        from = m.start() + step;
    }
    None
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;

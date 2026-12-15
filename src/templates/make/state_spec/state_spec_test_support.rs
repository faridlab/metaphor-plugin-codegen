//! Test support: the state machines `schema/hooks/*.hook.yaml` declare, read as data, so a test
//! compares the code with the spec itself and never with a hand-copied table.
//!
//! `metaphor schema spec-guard` counts a machine as tested when a test loads it with
//! `Machine::load("<file>.hook.yaml", "<Entity>", "<field>")`. The loader reads every shape the
//! schema grammar accepts: a `state_machines:` list or a file's own `states:` block, states as a
//! list or a map (`initial: true` on a state names the start), transitions as a list or a map keyed
//! by verb, and `from:` as one state, a list, `null` or absent (any state, spelled `*`).
//!
//! It also reads, as text, the transition trigger a migration generates from a machine
//! (`state_transition_check_<table>`) and any function a migration defines: where the database is
//! the real enforcer, that text is the closest thing a unit test can compare. Nothing here opens a
//! database.
//!
//! The module is declared under `#[cfg(test)]`: it is test code, and a panic is how it fails the
//! test that called it, with the file and the reason in the message.
#![allow(
    dead_code,
    reason = "test support: each crate's tests use the parts they need, a new crate none yet"
)]

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use serde_yaml::{Mapping, Value};

/// How the spec names "no state": a move from a row with no state yet (`from: null`), or to none.
pub(crate) const NULL_STATE: &str = "null";

/// How the spec names "any state": a move with no `from:` (or `from: "*"`).
pub(crate) const ANY_STATE: &str = "*";

/// One declared move of a machine, from one state.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Edge {
    /// The state it leaves, [`ANY_STATE`] or [`NULL_STATE`].
    pub from: String,
    /// The state it reaches, or [`NULL_STATE`].
    pub to: String,
    /// The verb that makes it (its `on:`, `name:`, `event:` or map key); empty when none is given.
    pub on: String,
    /// Who may make the move; empty when the spec names no roles.
    pub roles: Vec<String>,
}

/// A state machine as a hook file declares it.
#[derive(Debug)]
pub(crate) struct Machine {
    /// The model it belongs to.
    pub entity: String,
    /// The field that holds the state.
    pub field: String,
    /// The state a new row starts in.
    pub initial: String,
    /// The declared states, in declaration order.
    pub states: Vec<String>,
    /// Every move, one per `from` state.
    pub edges: Vec<Edge>,
}

fn crate_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn get<'a>(map: &'a Mapping, key: &str) -> Option<&'a Value> {
    map.get(Value::String(key.to_string()))
}

fn text(map: &Mapping, key: &str) -> Option<String> {
    get(map, key).and_then(Value::as_str).map(str::to_string)
}

/// A state, or a list of them, as names; `null` is [`NULL_STATE`].
fn names(value: &Value) -> Vec<String> {
    match value {
        Value::String(s) => vec![s.clone()],
        Value::Null => vec![NULL_STATE.to_string()],
        Value::Sequence(seq) => seq.iter().flat_map(names).collect(),
        _ => Vec::new(),
    }
}

/// The file's name for its model: the first of `entity`, `name`, `model`, `module`.
fn file_entity(root: &Mapping) -> Option<String> {
    ["entity", "name", "model", "module"]
        .iter()
        .find_map(|k| text(root, k))
}

/// The machines a hook file declares, each with the model it belongs to.
fn machines(root: &Mapping) -> Vec<(String, &Mapping)> {
    let own = file_entity(root);
    let mut out = Vec::new();
    if let (Some(Value::Mapping(block)), Some(entity)) = (get(root, "states"), &own) {
        out.push((entity.clone(), block));
    }
    if let Some(Value::Sequence(list)) = get(root, "state_machines") {
        for m in list.iter().filter_map(Value::as_mapping) {
            if let Some(entity) = text(m, "entity").or_else(|| own.clone()) {
                out.push((entity, m));
            }
        }
    }
    out
}

/// The states of a machine and the one marked `initial: true`, if any.
fn states_of(m: &Mapping) -> (Vec<String>, Option<String>) {
    let mut states = Vec::new();
    let mut marked = None;
    let mut take = |name: String, detail: Option<&Mapping>| {
        if marked.is_none() && detail.is_some_and(|d| get(d, "initial") == Some(&Value::Bool(true)))
        {
            marked = Some(name.clone());
        }
        states.push(name);
    };
    match get(m, "values").or_else(|| get(m, "states")) {
        Some(Value::Sequence(seq)) => {
            for s in seq {
                match s {
                    Value::String(name) => take(name.clone(), None),
                    Value::Mapping(d) => {
                        if let Some(name) = text(d, "name") {
                            take(name, Some(d));
                        }
                    }
                    _ => {}
                }
            }
        }
        Some(Value::Mapping(map)) => {
            for (k, v) in map {
                if let Some(name) = k.as_str() {
                    take(name.to_string(), v.as_mapping());
                }
            }
        }
        _ => {}
    }
    (states, marked)
}

/// The moves of a machine, one per `from` state.
fn edges_of(m: &Mapping, entity: &str) -> Vec<Edge> {
    let entries: Vec<(Option<String>, &Mapping)> = match get(m, "transitions") {
        Some(Value::Sequence(seq)) => seq
            .iter()
            .filter_map(Value::as_mapping)
            .map(|t| (None, t))
            .collect(),
        Some(Value::Mapping(map)) => map
            .iter()
            .filter_map(|(k, v)| Some((k.as_str().map(str::to_string), v.as_mapping()?)))
            .collect(),
        _ => Vec::new(),
    };
    let mut edges = Vec::new();
    for (key, t) in entries {
        let on = key
            .or_else(|| text(t, "on"))
            .or_else(|| text(t, "name"))
            .or_else(|| text(t, "event"))
            .unwrap_or_default();
        let to = match get(t, "to") {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Null) => NULL_STATE.to_string(),
            _ => panic!("{entity}: transition `{on}` has no `to:` state"),
        };
        let from = get(t, "from").map_or_else(|| vec![ANY_STATE.to_string()], names);
        let roles = get(t, "roles").map(names).unwrap_or_default();
        for f in from {
            edges.push(Edge {
                from: f,
                to: to.clone(),
                on: on.clone(),
                roles: roles.clone(),
            });
        }
    }
    edges
}

impl Machine {
    /// The machine of `entity`'s `field` in `schema/hooks/<file>`.
    ///
    /// Panics when the file, the machine or its own bookkeeping is wrong (a move naming an
    /// undeclared state, a state declared twice, no initial state): the spec is checked before it
    /// is trusted.
    pub(crate) fn load(file: &str, entity: &str, field: &str) -> Self {
        let path = crate_path(&format!("schema/hooks/{file}"));
        let source =
            fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Self::parse(file, &source, entity, field)
    }

    /// The machine of `entity`'s `field` in `source`, the text of the hook file `file`; checked
    /// as [`Machine::load`] checks it.
    pub(crate) fn parse(file: &str, source: &str, entity: &str, field: &str) -> Self {
        let parsed: Value = serde_yaml::from_str(source).unwrap_or_else(|e| panic!("{file}: {e}"));
        let root = parsed
            .as_mapping()
            .unwrap_or_else(|| panic!("{file}: the file is not a mapping"));
        let (_, m) = machines(root)
            .into_iter()
            .find(|(e, m)| e == entity && text(m, "field").as_deref() == Some(field))
            .unwrap_or_else(|| panic!("{file} declares no machine for {entity}.{field}"));
        let (states, marked) = states_of(m);
        let initial = text(m, "initial")
            .or(marked)
            .unwrap_or_else(|| panic!("{file}: {entity}.{field} names no initial state"));
        let machine = Self {
            entity: entity.to_string(),
            field: field.to_string(),
            initial,
            states,
            edges: edges_of(m, entity),
        };
        machine.check_bookkeeping();
        machine
    }

    fn check_bookkeeping(&self) {
        let unique: BTreeSet<&str> = self.state_names().collect();
        let label = format!("{}.{}", self.entity, self.field);
        assert_eq!(
            unique.len(),
            self.states.len(),
            "{label}: a state is declared twice"
        );
        assert!(
            unique.contains(self.initial.as_str()),
            "{label}: initial state {} is not declared",
            self.initial
        );
        let known = |s: &str| unique.contains(s) || s == ANY_STATE || s == NULL_STATE;
        for edge in &self.edges {
            assert!(
                known(&edge.from) && known(&edge.to),
                "{label}: move {} -> {} names an undeclared state",
                edge.from,
                edge.to
            );
        }
    }

    /// The declared state names, in declaration order.
    pub(crate) fn state_names(&self) -> impl Iterator<Item = &str> {
        self.states.iter().map(String::as_str)
    }

    /// Every distinct `(from, to)` pair, whatever verb makes it.
    pub(crate) fn pairs(&self) -> BTreeSet<(String, String)> {
        self.edges
            .iter()
            .map(|e| (e.from.clone(), e.to.clone()))
            .collect()
    }

    /// Whether any declared verb moves `from` to `to`; a move from any state counts.
    pub(crate) fn allows(&self, from: &str, to: &str) -> bool {
        self.edges
            .iter()
            .any(|e| (e.from == from || e.from == ANY_STATE) && e.to == to)
    }

    /// The moves leaving `from`, a move from any state included.
    pub(crate) fn leaving<'a>(&'a self, from: &'a str) -> impl Iterator<Item = &'a Edge> {
        self.edges
            .iter()
            .filter(move |e| e.from == from || e.from == ANY_STATE)
    }

    /// The states nothing leaves: the machine's final states.
    pub(crate) fn terminal_states(&self) -> BTreeSet<&str> {
        self.state_names()
            .filter(|s| self.leaving(s).next().is_none())
            .collect()
    }

    /// The states a walk along declared moves can reach from the initial one.
    pub(crate) fn reachable(&self) -> BTreeSet<&str> {
        let mut seen = BTreeSet::from([self.initial.as_str()]);
        let mut frontier = vec![self.initial.as_str()];
        while let Some(at) = frontier.pop() {
            for edge in self.leaving(at) {
                if seen.insert(edge.to.as_str()) {
                    frontier.push(edge.to.as_str());
                }
            }
        }
        seen
    }

    /// Whether the move `from -> to` is declared for the verb `on`.
    pub(crate) fn has_edge(&self, from: &str, to: &str, on: &str) -> bool {
        self.edges
            .iter()
            .any(|e| e.from == from && e.to == to && e.on == on)
    }
}

/// The text of the function `qualified` (`schema.name`, or `name` where the migration does not
/// qualify it) as `migrations/<migration>` defines it: from after `FUNCTION <qualified>(` to the
/// dollar quote that closes its body. Where a database function is the only enforcer of a rule, a
/// test reads what it does from this text.
pub(crate) fn migration_function(migration: &str, qualified: &str) -> String {
    let path = crate_path(&format!("migrations/{migration}"));
    let sql = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    function_in(migration, &sql, qualified)
}

/// The text of the function `qualified` in `sql`, the text of the migration `migration`; cut as
/// [`migration_function`] cuts it.
pub(crate) fn function_in(migration: &str, sql: &str, qualified: &str) -> String {
    let marker = format!("FUNCTION {qualified}(");
    let after = sql
        .split_once(&marker)
        .unwrap_or_else(|| panic!("{migration} defines no function {qualified}"))
        .1;
    let open = after
        .find('$')
        .unwrap_or_else(|| panic!("{migration}: {qualified} has no dollar-quoted body"));
    let tag_end = after[open + 1..].find('$').map_or_else(
        || panic!("{migration}: {qualified}: the body's dollar quote never closes"),
        |i| open + 1 + i,
    );
    let tag = &after[open..=tag_end];
    let close = after[tag_end + 1..].find(tag).map_or_else(
        || panic!("{migration}: {qualified} never closes its body"),
        |i| tag_end + 1 + i,
    );
    after[..close].to_owned()
}

/// The quoted strings of `list` (`('a', 'b'), ('c', '')`), a doubled quote read as one.
fn quoted(list: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = list.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\'' {
            continue;
        }
        let mut word = String::new();
        while let Some(c) = chars.next() {
            if c == '\'' {
                if chars.peek() == Some(&'\'') {
                    chars.next();
                    word.push('\'');
                } else {
                    break;
                }
            } else {
                word.push(c);
            }
        }
        out.push(word);
    }
    out
}

/// The text inside the parentheses that open at the start of `text`, quotes respected.
fn parenthesised(text: &str) -> Option<&str> {
    let mut depth = 0usize;
    let mut in_quote = false;
    for (i, c) in text.char_indices() {
        match c {
            '\'' => in_quote = !in_quote,
            '(' if !in_quote => depth += 1,
            ')' if !in_quote => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return text.get(1..i);
                }
            }
            _ => {}
        }
    }
    None
}

/// A state as the trigger stores it: `''` is [`NULL_STATE`].
fn state(stored: String) -> String {
    if stored.is_empty() {
        NULL_STATE.to_string()
    } else {
        stored
    }
}

/// The `(from, to)` pairs the transition trigger of `table`'s `field` allows, read from the newest
/// `*_state_transition_check_<table>_*.up.sql` migration; a move from any state comes back as
/// `(ANY_STATE, to)`. States are as the trigger stores them (snake case).
pub(crate) fn trigger_pairs(table: &str, field: &str) -> BTreeSet<(String, String)> {
    let dir = crate_path("migrations");
    let marker = format!("state_transition_check_{table}_");
    let mut files: Vec<String> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.contains(&marker) && name.ends_with(".up.sql"))
        .collect();
    files.sort();
    let newest = files
        .pop()
        .unwrap_or_else(|| panic!("no state_transition_check migration for {table}"));
    let sql = fs::read_to_string(dir.join(&newest)).unwrap_or_else(|e| panic!("{newest}: {e}"));
    pairs_in(&newest, &sql, field)
}

/// The `(from, to)` pairs the transition check for `field` in `sql`, the text of the migration
/// `name`, allows; read as [`trigger_pairs`] reads them.
pub(crate) fn pairs_in(name: &str, sql: &str, field: &str) -> BTreeSet<(String, String)> {
    let new = format!("COALESCE(NEW.\"{field}\"::text, '')");
    let pair_marker = format!("{new}) IN ");
    let any_marker = format!("OR {new} IN ");
    let lone_marker = format!("(\n           {new} IN ");
    assert!(
        sql.contains(&new),
        "{name}: no transition check for {field}"
    );
    let mut pairs = BTreeSet::new();
    if let Some((_, rest)) = sql.split_once(&pair_marker) {
        let list =
            parenthesised(rest).unwrap_or_else(|| panic!("{name}: the pair list never closes"));
        let words = quoted(list);
        assert_eq!(words.len() % 2, 0, "{name}: an odd number of states");
        for pair in words.chunks(2) {
            if let [from, to] = pair {
                pairs.insert((state(from.clone()), state(to.clone())));
            }
        }
    }
    for marker in [any_marker, lone_marker] {
        if let Some((_, rest)) = sql.split_once(&marker) {
            let list = parenthesised(rest)
                .unwrap_or_else(|| panic!("{name}: the state list never closes"));
            for to in quoted(list) {
                pairs.insert((ANY_STATE.to_string(), state(to)));
            }
        }
    }
    pairs
}

#[cfg(test)]
#[path = "state_spec_test_support_tests.rs"]
mod tests;

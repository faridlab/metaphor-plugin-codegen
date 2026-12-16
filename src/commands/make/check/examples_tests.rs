use super::*;
use crate::commands::make::check::report::Captured;
use crate::commands::make::check::tree::MemTree;

fn rules() -> Rules {
    Rules::new().unwrap_or_else(|e| panic!("the patterns compile: {e}"))
}

const PAGE: &str = "docs/patterns/examples.md";

fn ctx(extra: &[&str]) -> Context {
    Context {
        see: "CLAUDE.md#gate".into(),
        examples_page: PAGE.into(),
        examples_see: format!("{PAGE}#worked-examples"),
        extra_kinds: extra.iter().map(|k| (*k).to_string()).collect(),
    }
}

/// A page with a row per kind, all `none yet` but the hook rule and the aggregate.
fn tree() -> MemTree {
    let mut rows = String::from(
        "# Worked examples\n\n| Kind | Start from | Example | Why |\n|---|---|---|---|\n",
    );
    let none_yet = Kind::ALL
        .iter()
        .map(|k| k.name())
        .chain(["repository_port", "ext", "db_suite"])
        .filter(|kind| *kind != "aggregate")
        .map(|kind| format!("| {kind} | `metaphor make x` | none yet: later | |\n"))
        .collect::<Vec<_>>()
        .concat();
    rows.push_str(&none_yet);
    rows.push_str("| aggregate | `metaphor make aggregate <Name>` | `src/domain/aggregates/order.rs` | why |\n");
    rows.push_str(
        "| hook_rule | `metaphor make hook-rule` | `schema/hooks/order.hook.yaml#R0001` | why |\n",
    );
    let mut tree = MemTree::default();
    tree.0.insert(PAGE.into(), rows);
    tree.0.insert(
        "src/domain/aggregates/order.rs".into(),
        "#[cfg(test)]\n#[path = \"order_tests.rs\"]\nmod tests;\n".into(),
    );
    tree.0
        .insert("src/domain/aggregates/order_tests.rs".into(), String::new());
    tree.0.insert(
        "schema/hooks/order.hook.yaml".into(),
        "rules:\n  - id: R0001\n".into(),
    );
    tree
}

fn run(tree: &MemTree, extra: &[&str]) -> (u8, Captured) {
    let mut out = Captured::default();
    let status = check_examples(&rules(), tree, &ctx(extra), &mut out);
    (status, out)
}

#[test]
fn rows_skip_the_header_and_the_rule_and_keep_the_last_cell() {
    let page = "| Kind | a | Example |\n|---|---|---|\n| x | a | `one` |\n| x | a | `two` |\n| y | a |  |\n";
    let rows = example_rows(&rules(), page);
    assert_eq!(rows, vec![("x".to_string(), "`two`".to_string())]);
}

#[test]
fn a_complete_page_passes_and_lists_the_kinds_with_none_yet() {
    let (status, out) = run(&tree(), &["db_suite"]);
    assert_eq!(status, 0, "{out:?}");
    assert!(out.out.starts_with("ok   scaffold examples: 2 worked examples carry their marks; none yet for flow_service"), "{}", out.out);
    assert_eq!(out.err, "");
}

#[test]
fn an_extra_kind_without_a_row_fails_and_an_unknown_row_fails() {
    let (status, out) = run(&tree(), &["db_suite", "widget"]);
    assert_eq!(status, 1);
    assert!(
        out.err.contains("has no row for the kind widget"),
        "{}",
        out.err
    );
    let (status, out) = run(&tree(), &[]);
    assert_eq!(status, 1);
    assert!(
        out.err
            .contains("the row db_suite names no kind the check knows"),
        "{}",
        out.err
    );
    assert!(out.err.contains(&format!("  see: {PAGE}#worked-examples")));
}

#[test]
fn a_missing_page_says_what_to_do() {
    let (status, out) = run(&MemTree::default(), &[]);
    assert_eq!(status, 1);
    assert!(out
        .err
        .contains(&format!("FAIL scaffold examples: {PAGE} is missing")));
    assert_eq!(out.err.matches("  fix: ").count(), 1);
}

#[test]
fn an_example_that_loses_a_mark_or_departs_fails() {
    let mut broken = tree();
    broken.0.remove("src/domain/aggregates/order_tests.rs");
    let (status, out) = run(&broken, &["db_suite"]);
    assert_eq!(status, 1);
    assert!(
        out.err.contains(
            "aggregate: the example src/domain/aggregates/order.rs no longer carries: tests"
        ),
        "{}",
        out.err
    );
    let mut departs = tree();
    departs.0.insert(
        "src/domain/aggregates/order.rs".into(),
        "// scaffold-departure: kept as it was before the template existed\n".into(),
    );
    let (status, out) = run(&departs, &["db_suite"]);
    assert_eq!(status, 1);
    assert!(
        out.err
            .contains("no longer carries: departs (kept as it was"),
        "{}",
        out.err
    );
}

#[test]
fn a_deleted_example_and_an_undeclared_rule_fail_with_one_fix_each() {
    let mut gone = tree();
    gone.0.remove("src/domain/aggregates/order.rs");
    gone.0.insert(
        "schema/hooks/order.hook.yaml".into(),
        "rules:\n  - id: R0002\n".into(),
    );
    let (status, out) = run(&gone, &["db_suite"]);
    assert_eq!(status, 1);
    assert!(out
        .err
        .contains("aggregate: the example src/domain/aggregates/order.rs does not exist"));
    assert!(out
        .err
        .contains("hook_rule: schema/hooks/order.hook.yaml declares no rule R0001"));
    assert_eq!(out.err.matches("  fix: ").count(), 2);
}

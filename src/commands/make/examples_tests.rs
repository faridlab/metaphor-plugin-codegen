use super::super::MakeAction;
use super::*;

const PAGE: &str = "# Worked examples

Text before the table, with a | pipe that is not a row.

| Kind | Start from | Example | Why this one |
|---|---|---|---|
| refusal | `metaphor make refusal <name>` | `src/domain/entities/order_refusal.rs` | a stable code per variant |
| repository_port | `metaphor make repository <Entity>` | `src/domain/repositories/order_repository.rs` | the trait in domain words |
| repository_adapter | `metaphor make repository <Entity>` | `src/infrastructure/persistence/order_repository.rs` | calls through the fence helpers |
| spec | `metaphor make spec <Name>` | `src/domain/specifications/order_is_open.rs` | one named rule |
| hook_rule | `metaphor make hook-rule <stem> --id <R0000>` | `schema/hooks/orders.hook.yaml#R12` | an assertion in words |
| consumer | `metaphor make consumer <name> --event <E>` | none yet: the nearest, `src/messaging/x.rs`, reads the clock | |
| db_suite | the `tests/*_db.rs` suites | `tests/orders_db.rs` | proved against a database |

After the table.
";

fn paths(command: &str) -> Vec<String> {
    examples_for(command, PAGE)
        .into_iter()
        .map(|e| e.path)
        .collect()
}

#[test]
fn a_command_gets_every_row_that_starts_from_it_in_page_order() {
    assert_eq!(
        paths("repository"),
        [
            "src/domain/repositories/order_repository.rs",
            "src/infrastructure/persistence/order_repository.rs"
        ]
    );
    let refusal = examples_for("refusal", PAGE);
    assert_eq!(
        refusal,
        [WorkedExample {
            kind: "refusal".to_string(),
            path: "src/domain/entities/order_refusal.rs".to_string(),
            why: "a stable code per variant".to_string(),
        }]
    );
    assert_eq!(
        paths("hook-rule"),
        ["schema/hooks/orders.hook.yaml#R12"],
        "the anchor is kept"
    );
}

#[test]
fn a_command_name_matches_only_as_a_whole_word() {
    assert_eq!(
        paths("spec"),
        ["src/domain/specifications/order_is_open.rs"]
    );
    assert_eq!(paths("state-spec-support"), Vec::<String>::new());
    assert_eq!(paths("repo"), Vec::<String>::new());
}

#[test]
fn a_cell_that_opens_with_words_names_no_example() {
    assert_eq!(
        paths("consumer"),
        Vec::<String>::new(),
        "`none yet` rows point at nothing"
    );
}

#[test]
fn a_row_that_names_no_make_command_belongs_to_none() {
    assert_eq!(paths("test"), Vec::<String>::new());
}

#[test]
fn a_page_without_the_table_or_without_a_why_column_still_reads() {
    assert_eq!(
        examples_for(
            "refusal",
            "# Nothing here\n\n| a | b |\n|---|---|\n| x | y |\n"
        ),
        Vec::<WorkedExample>::new()
    );
    let bare = "| Kind | Start from | Example |\n|---|---|---|\n| refusal | `metaphor make refusal x` | `src/r.rs` |\n";
    assert_eq!(
        examples_for("refusal", bare),
        [WorkedExample {
            kind: "refusal".into(),
            path: "src/r.rs".into(),
            why: String::new()
        }]
    );
}

#[test]
fn the_page_is_the_manifests_key_or_the_default() {
    assert_eq!(page_path(None), DEFAULT_PAGE);
    assert_eq!(page_path(Some("user_owned:\n  - src/a.rs\n")), DEFAULT_PAGE);
    assert_eq!(
        page_path(Some("pattern_examples: docs/x.md\n")),
        "docs/x.md"
    );
    assert_eq!(
        page_path(Some("pattern_examples: \"docs/y.md\" # the page\n")),
        "docs/y.md"
    );
    assert_eq!(
        page_path(Some("  pattern_examples: nested.md\n")),
        DEFAULT_PAGE,
        "top level only"
    );
}

#[test]
fn find_reads_the_crates_page_and_prints_nothing_without_one() {
    let dir = tempfile::tempdir().expect("a temp dir");
    assert_eq!(find(dir.path(), "refusal"), Vec::<WorkedExample>::new());
    std::fs::create_dir_all(dir.path().join("docs/patterns")).expect("dirs");
    std::fs::write(dir.path().join(DEFAULT_PAGE), PAGE).expect("page");
    assert_eq!(find(dir.path(), "refusal").len(), 1);
    std::fs::write(
        dir.path().join("metaphor.codegen.yaml"),
        "pattern_examples: other.md\n",
    )
    .expect("manifest");
    assert_eq!(
        find(dir.path(), "refusal"),
        Vec::<WorkedExample>::new(),
        "the manifest's page wins, and it is missing"
    );
}

#[test]
fn every_command_name_is_a_make_subcommand() {
    use clap::Subcommand;
    let cli = MakeAction::augment_subcommands(clap::Command::new("make"));
    let names: Vec<String> = cli
        .get_subcommands()
        .map(|c| c.get_name().to_string())
        .collect();
    let samples = [
        MakeAction::Refusal {
            name: "x".into(),
            module: None,
        },
        MakeAction::StateSpecSupport { module: None },
        MakeAction::Specification {
            name: "x".into(),
            module: None,
        },
        MakeAction::ValueObject {
            name: "x".into(),
            module: None,
        },
    ];
    for action in &samples {
        assert!(
            names.iter().any(|n| n == action.command_name()),
            "{}",
            action.command_name()
        );
    }
    for name in [
        "hook-rule",
        "value-object",
        "state-spec-support",
        "spec",
        "repository",
        "flow",
    ] {
        assert!(names.iter().any(|n| n == name), "{name} is a subcommand");
    }
}

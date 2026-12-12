use super::*;

const MANIFEST_TEXT: &str = "\
# Header comment
openapi_vendor:
  dest: schema/openapi/vendored

user_owned:
  # Hand-written files the audit found undeclared.
  - \"src/main.rs\"
  - \"src/shared/**\"

  # Unit tests
  - \"src/**/*_tests.rs\"   # sibling test files
  - \"**/*.ext.rs\"
  # a trailing comment of the list

crud_mount: \"\"
";

fn paths(list: &[&str]) -> Vec<String> {
    list.iter().map(|p| (*p).to_string()).collect()
}

fn changed(text: &str, wanted: &[&str]) -> (String, Vec<String>) {
    match add_entries(text, "user_owned:", &paths(wanted), glob_matches) {
        Edit::Changed { text, added } => (text, added),
        _ => (String::new(), Vec::new()),
    }
}

#[test]
fn a_new_entry_goes_after_the_last_item_and_nothing_else_moves() {
    let (out, added) = changed(
        MANIFEST_TEXT,
        &["src/domain/value_objects/delivery_note.rs"],
    );
    assert_eq!(added, ["src/domain/value_objects/delivery_note.rs"]);
    let expected = MANIFEST_TEXT.replace(
        "  - \"**/*.ext.rs\"\n",
        "  - \"**/*.ext.rs\"\n  - \"src/domain/value_objects/delivery_note.rs\"\n",
    );
    assert_eq!(out, expected);
}

#[test]
fn a_path_the_list_already_covers_is_not_added() {
    let wanted = [
        "src/domain/value_objects/delivery_note_tests.rs",
        "src/domain/mod.ext.rs",
        "src/shared/anything/deep.rs",
        "src/main.rs",
    ];
    assert!(matches!(
        add_entries(MANIFEST_TEXT, "user_owned:", &paths(&wanted), glob_matches),
        Edit::Unchanged
    ));
}

#[test]
fn only_the_uncovered_paths_are_added() {
    let (_, added) = changed(
        MANIFEST_TEXT,
        &[
            "src/domain/value_objects/delivery_note_tests.rs",
            "src/domain/value_objects/delivery_note.rs",
            "src/domain/value_objects/mod.rs",
        ],
    );
    assert_eq!(
        added,
        [
            "src/domain/value_objects/delivery_note.rs",
            "src/domain/value_objects/mod.rs"
        ]
    );
}

#[test]
fn the_quote_style_and_indent_of_the_list_are_kept() {
    let single = "user_owned:\n    - 'a.rs'\nnext: 1\n";
    let (out, _) = changed(single, &["b.rs"]);
    assert_eq!(out, "user_owned:\n    - 'a.rs'\n    - 'b.rs'\nnext: 1\n");
    let bare = "user_owned:\n- a.rs\n";
    let (out, _) = changed(bare, &["b.rs"]);
    assert_eq!(out, "user_owned:\n- a.rs\n- b.rs\n");
}

#[test]
fn an_empty_list_gets_its_first_entry() {
    let (out, _) = changed("user_owned:\nnext: 1\n", &["b.rs"]);
    assert_eq!(out, "user_owned:\n  - \"b.rs\"\nnext: 1\n");
}

#[test]
fn a_manifest_without_the_list_is_left_alone() {
    assert!(matches!(
        add_entries(
            "openapi_vendor:\n  dest: x\n",
            "user_owned:",
            &paths(&["a.rs"]),
            glob_matches
        ),
        Edit::NotUsed
    ));
}

#[test]
fn an_inline_list_is_reported_not_edited() {
    match add_entries(
        "user_owned: [\"a.rs\"]\n",
        "user_owned:",
        &paths(&["b.rs"]),
        glob_matches,
    ) {
        Edit::ByHand(entries) => assert_eq!(entries, ["b.rs"]),
        _ => panic!("an inline list is for a person to edit"),
    }
}

#[test]
fn the_file_ending_is_kept() {
    let (out, _) = changed("user_owned:\n  - a\n", &["b"]);
    assert!(out.ends_with('\n'));
    let (out, _) = changed("user_owned:\n  - a", &["b"]);
    assert!(!out.ends_with('\n'));
}

#[test]
fn globs_follow_the_manifests_syntax() {
    assert!(glob_matches("src/**/*_tests.rs", "src/a/b/c_tests.rs"));
    assert!(glob_matches("src/**/*_tests.rs", "src/c_tests.rs"));
    assert!(glob_matches("**/*.ext.rs", "mod.ext.rs"));
    assert!(glob_matches("src/*.rs", "src/a.rs"));
    assert!(!glob_matches("src/*.rs", "src/a/b.rs"));
    assert!(glob_matches("src/shared/**", "src/shared/a/b.rs"));
    assert!(glob_matches("a?c.rs", "abc.rs"));
    assert!(!glob_matches("src/[ab].rs", "src/a.rs"));
    assert!(!glob_matches("src/a.rs", "src/b.rs"));
}

use super::*;

const WITH_BLOCK: &str = "\
module: m
version: 2

# Permissions beyond the routes.
authorization:
  permissions:
    employee: [read_confidential]
    # a comment
  roles:
    - name: admin

imports:
  - a.model.yaml
";

#[test]
fn a_new_resource_goes_after_the_last_entry_of_permissions() {
    let out = add_permissions(WITH_BLOCK, "delivery_note", &["read", "confirm"]);
    let expected = WITH_BLOCK.replace(
        "    employee: [read_confidential]\n",
        "    employee: [read_confidential]\n    delivery_note: [read, confirm]\n",
    );
    assert_eq!(out.as_deref(), Some(expected.as_str()));
}

#[test]
fn an_existing_resource_gains_only_the_missing_actions() {
    let out = add_permissions(WITH_BLOCK, "employee", &["read_confidential", "export"]);
    assert!(out
        .as_deref()
        .is_some_and(|t| t.contains("    employee: [read_confidential, export]\n")));
    assert_eq!(
        add_permissions(WITH_BLOCK, "employee", &["read_confidential"]),
        None
    );
}

#[test]
fn a_missing_permissions_key_or_block_is_added() {
    let no_perms = "authorization:\n  roles: []\nnext: 1\n";
    assert_eq!(
        add_permissions(no_perms, "note", &["read"]).as_deref(),
        Some("authorization:\n  permissions:\n    note: [read]\n  roles: []\nnext: 1\n")
    );
    assert_eq!(
        add_permissions("module: m\n", "note", &["read"]).as_deref(),
        Some("module: m\n\nauthorization:\n  permissions:\n    note: [read]\n")
    );
}

#[test]
fn a_multi_line_entry_is_left_for_a_person() {
    let text = "authorization:\n  permissions:\n    note:\n      - read\n";
    assert_eq!(add_permissions(text, "note", &["confirm"]), None);
}

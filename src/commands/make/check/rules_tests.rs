use super::*;

fn rules() -> Rules {
    Rules::new().unwrap_or_else(|e| panic!("the patterns compile: {e}"))
}

#[test]
fn anyhow_is_found_only_as_its_own_path() {
    let r = rules();
    assert!(r.uses_anyhow("fn f() -> anyhow::Result<()>"));
    assert!(r.uses_anyhow("bail(::anyhow!(\"x\"))"));
    assert!(r.uses_anyhow("use anyhow;"));
    assert!(!r.uses_anyhow("my_anyhow::Result"));
    assert!(!r.uses_anyhow("crate::anyhow::x"));
    assert!(!r.uses_anyhow("let anyhow = 1;"));
}

#[test]
fn qualified_calls_skip_names_inside_a_longer_path() {
    let r = rules();
    let calls = r.qualified_calls("SELECT * FROM app.store_public($1)");
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].get(1).map(|m| m.as_str()), Some("FROM "));
    assert!(r.qualified_calls("z.ab.cd(").is_empty());
    let into = r.qualified_calls("INSERT INTO app.t (a) VALUES (1)");
    assert_eq!(into[0].get(1).map(|m| m.as_str()), Some("INTO "));
}

#[test]
fn a_table_read_is_not_a_function_call() {
    let r = rules();
    assert!(r.reads_table("SELECT 1 FROM app.gift_cards WHERE id = $1"));
    assert!(!r.reads_table("SELECT * FROM app.gift_card_public ($1)"));
    assert!(r.reads_table("select 1 from app.f($1) join app.t on true"));
}

#[test]
fn revoking_from_public_closes_nothing() {
    let r = rules();
    assert_eq!(
        r.revoked_tables("REVOKE ALL ON notes FROM app_role;"),
        vec!["notes"]
    );
    assert_eq!(
        r.revoked_tables("revoke all on notes from public;"),
        Vec::<&str>::new()
    );
    assert_eq!(
        r.revoked_tables("REVOKE ALL ON notes FROM publicity;"),
        vec!["notes"]
    );
}

#[test]
fn find_where_resumes_after_a_refused_match() {
    let re = Regex::new("ab").unwrap_or_else(|e| panic!("{e}"));
    let m = find_where(&re, "xab ab", 0, |m| {
        m.start() > 1 && prev_char("xab ab", m.start()) == Some(' ')
    });
    assert_eq!(m.map(|m| m.start()), Some(4));
}

#[test]
fn a_stated_natural_key_is_a_constant_with_a_key_in_it() {
    let r = rules();
    assert!(r
        .once_by
        .is_match("pub const ONCE_BY: &str = \"uq_commissions_order_payee\";"));
    assert!(r
        .once_by
        .is_match("const ONCE_BY: &'static str = \"order id and payee id\";"));
    for none in [
        "pub const ONCE_BY: &str = \"\";",
        "pub const ONCE_BY: &str = \"  \";",
        "pub const ONCE_BY: &str = \"ab\";",
        "pub const OTHER: &str = \"uq_commissions_order_payee\";",
        "let ONCE_BY = \"uq_commissions_order_payee\";",
    ] {
        assert!(!r.once_by.is_match(none), "{none}");
    }
}

#[test]
fn the_shared_delivery_error_is_a_use_of_that_exact_name() {
    let r = rules();
    assert!(r
        .delivery_error
        .is_match("use crate::presentation::messaging::DeliveryError;"));
    assert!(r
        .delivery_error
        .is_match("use crate::a::{DeliveryError, Other};"));
    assert!(!r.delivery_error.is_match("use crate::a::MyDeliveryError;"));
    assert!(!r.delivery_error.is_match("fn f() -> DeliveryError {}"));
}

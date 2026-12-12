use super::*;

#[test]
fn spellings_of_a_pascal_case_name() -> Result<()> {
    let n = Names::parse("PaymentProcessor")?;
    assert_eq!(n.pascal, "PaymentProcessor");
    assert_eq!(n.snake, "payment_processor");
    assert_eq!(n.plural, "payment_processors");
    assert_eq!(n.words, "payment processor");
    Ok(())
}

#[test]
fn snake_and_kebab_input_give_the_same_spellings() -> Result<()> {
    assert_eq!(Names::parse("order_line")?, Names::parse("OrderLine")?);
    assert_eq!(Names::parse("order-line")?, Names::parse("OrderLine")?);
    Ok(())
}

#[test]
fn an_acronym_stays_one_word() {
    assert_eq!(to_snake_case("HTTPServer"), "http_server");
    assert_eq!(to_snake_case("QRCode"), "qr_code");
    assert_eq!(to_snake_case("Order2Line"), "order2_line");
}

#[test]
fn plurals_follow_the_common_endings() {
    assert_eq!(pluralize("category"), "categories");
    assert_eq!(pluralize("key"), "keys");
    assert_eq!(pluralize("address"), "addresses");
    assert_eq!(pluralize("box"), "boxes");
    assert_eq!(pluralize("order"), "orders");
}

#[test]
fn a_name_that_is_not_an_identifier_is_refused() {
    for bad in ["", "1st", "a b", "a/b", "../x", "_x", "-x"] {
        assert!(Names::parse(bad).is_err(), "{bad:?} should be refused");
    }
}

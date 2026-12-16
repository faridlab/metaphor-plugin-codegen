use super::*;

#[test]
fn comments_and_literals_are_blanked_and_offsets_kept() {
    let src = "let a = \"Utc::now()\"; // Uuid::new_v4()\n/* anyhow::Result */ x";
    let out = blank_literals(src);
    assert_eq!(out.len(), src.len());
    assert!(!out.contains("Utc") && !out.contains("Uuid") && !out.contains("anyhow"));
    assert!(out.contains("let a =") && out.ends_with(" x"));
    assert_eq!(out.matches('\n').count(), 1);
}

#[test]
fn blank_comments_keeps_strings() {
    let src = "#[path = \"x_tests.rs\"] // note\nmod tests;";
    let out = blank_comments(src);
    assert!(out.contains("\"x_tests.rs\""));
    assert!(!out.contains("note"));
}

#[test]
fn raw_strings_byte_strings_and_nested_comments() {
    let src = "r#\"a \" b\"# br\"c\" /* d /* e */ f */ g";
    let out = blank_literals(src);
    assert_eq!(out.trim(), "g");
}

#[test]
fn char_literals_are_blanked_but_lifetimes_are_not() {
    let out = blank_literals("f('\"', '\\u{41}', b'x'); fn g<'a>(s: &'a str) -> &'static str");
    assert!(!out.contains('"'));
    assert!(out.contains("<'a>") && out.contains("&'static str"));
}

#[test]
fn a_quote_after_a_word_character_opens_nothing() {
    // `r"` and `"` right after an identifier character are not literals.
    assert_eq!(blank_literals("bar\"x\""), "bar\"x\"");
}

#[test]
fn multibyte_text_keeps_its_byte_offsets() {
    let src = "let s = \"héllo — ok\"; Utc::now()";
    let out = blank_literals(src);
    assert_eq!(out.len(), src.len());
    assert_eq!(out.find("Utc"), src.find("Utc"));
    let unterminated = "x = \"é\\é";
    assert_eq!(blank_literals(unterminated).len(), unterminated.len());
}

#[test]
fn statement_start_skips_to_after_the_last_delimiter() {
    let code = "fn f() {\n    let x = 1;\n    sqlx::query(Q).fetch_one(&self.pool)";
    let at = code.find(".fetch_one").unwrap_or_default();
    assert_eq!(&code[statement_start(code, at)..at], "sqlx::query(Q)");
    assert_eq!(statement_start("  abc", 4), 2);
}

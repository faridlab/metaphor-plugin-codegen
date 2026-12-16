use super::*;

const TEMPLATE: Template = Template {
    id: "sample/thing.rs",
    content:
        "//! Header\n\nfn keep() {}\n\n    /// Says {{WHAT}} and `a$b`.\n    Variant,\n    Other,\n",
};

/// A snippet over `template`; the stops are leaked, which a test may do for a `'static` table.
fn sample(template: Template, stops: &[Stop]) -> Snippet {
    let stops: &'static [Stop] = Box::leak(stops.to_vec().into_boxed_slice());
    Snippet {
        name: "sample",
        prefix: "mk_sample",
        scope: "rust",
        description: "a sample",
        source: Source::Template {
            template,
            from: "/// Says",
            to: "Variant,",
            comment: false,
        },
        stops,
    }
}

fn body(snippet: &Snippet) -> Result<String> {
    let text = fragment(snippet)?;
    expand(&text, snippet.stops, Mode::Snippet, snippet.name)
}

#[test]
fn a_fragment_is_the_lines_between_the_two_anchors_without_their_indent() -> Result<()> {
    let snippet = sample(TEMPLATE, &[Stop::new("{{WHAT}}", "it")]);
    assert_eq!(
        fragment(&snippet)?,
        "/// Says {{WHAT}} and `a$b`.\nVariant,"
    );
    Ok(())
}

#[test]
fn a_placeholder_becomes_a_tab_stop_and_the_dollar_in_plain_text_is_escaped() -> Result<()> {
    let snippet = sample(TEMPLATE, &[Stop::new("{{WHAT}}", "it")]);
    assert_eq!(body(&snippet)?, "/// Says ${1:it} and `a\\$b`.\nVariant,");
    assert_eq!(
        expansion(&snippet)?,
        "/// Says it and `a$b`.\nVariant,",
        "the defaults, filled in, read as the template"
    );
    Ok(())
}

#[test]
fn a_word_that_repeats_mirrors_its_first_tab_stop_and_the_order_follows_the_text() -> Result<()> {
    let template = Template {
        content: "    /// Says {{WHAT}} then Variant and Variant.\n    Variant,\n",
        ..TEMPLATE
    };
    // The stops are listed in another order than they appear: the text decides the numbers.
    let snippet = sample(
        template,
        &[Stop::new("Variant", "Name"), Stop::new("{{WHAT}}", "it")],
    );
    assert_eq!(
        body(&snippet)?,
        "/// Says ${1:it} then ${2:Name} and ${2}.\n${2},"
    );
    Ok(())
}

#[test]
fn choices_are_offered_with_the_first_as_the_default() -> Result<()> {
    const CHOICES: &[&str] = &["a,b", "c|d", "e"];
    let snippet = sample(
        TEMPLATE,
        &[Stop::new("{{WHAT}}", "ignored").choosing(CHOICES)],
    );
    assert_eq!(
        body(&snippet)?,
        "/// Says ${1|a\\,b,c\\|d,e|} and `a\\$b`.\nVariant,"
    );
    assert!(expansion(&snippet)?.contains("Says a,b and"));
    Ok(())
}

#[test]
fn a_default_escapes_what_would_end_the_tab_stop() -> Result<()> {
    let snippet = sample(TEMPLATE, &[Stop::new("{{WHAT}}", "a}b\\c$d")]);
    assert!(body(&snippet)?.contains("${1:a\\}b\\\\c\\$d}"));
    Ok(())
}

#[test]
fn text_kept_around_a_stop_stays_in_place() -> Result<()> {
    let snippet = sample(
        TEMPLATE,
        &[
            Stop::new("{{WHAT}}", "it"),
            Stop::new("Variant,", "V").around("<", ">,"),
        ],
    );
    assert_eq!(body(&snippet)?, "/// Says ${1:it} and `a\\$b`.\n<${2:V}>,");
    Ok(())
}

#[test]
fn a_template_that_lost_the_fragment_fails_the_render_and_names_it() {
    let moved = Template {
        content: "fn keep() {}\n",
        ..TEMPLATE
    };
    let message = fragment(&sample(moved, &[]))
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(message.contains("sample/thing.rs"), "{message}");
    assert!(message.contains("/// Says"), "{message}");
}

#[test]
fn a_template_that_lost_the_last_anchor_fails_the_render() {
    let cut_short = Template {
        content: "    /// Says {{WHAT}}.\n    Other,\n",
        ..TEMPLATE
    };
    assert!(fragment(&sample(cut_short, &[])).is_err());
}

#[test]
fn a_word_the_template_no_longer_holds_fails_the_render() {
    let snippet = sample(
        TEMPLATE,
        &[Stop::new("{{WHAT}}", "it"), Stop::new("{{GONE}}", "x")],
    );
    let message = body(&snippet)
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(message.contains("{{GONE}}"), "{message}");
}

#[test]
fn a_placeholder_without_a_tab_stop_fails_the_render() {
    let message = body(&sample(TEMPLATE, &[]))
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(message.contains("placeholder"), "{message}");
}

#[test]
fn the_snippet_follows_its_template() -> Result<()> {
    let stops = [Stop::new("{{WHAT}}", "it")];
    let edited = Template {
        content: "    /// Now says {{WHAT}} and more.\n    Variant,\n",
        ..TEMPLATE
    };
    let before = Snippet {
        source: Source::Template {
            template: TEMPLATE,
            from: "/// ",
            to: "Variant,",
            comment: false,
        },
        ..sample(TEMPLATE, &stops)
    };
    let after = Snippet {
        source: Source::Template {
            template: edited,
            from: "/// ",
            to: "Variant,",
            comment: false,
        },
        ..before
    };
    assert_ne!(body(&before)?, body(&after)?);
    assert!(body(&after)?.contains("Now says ${1:it} and more."));
    Ok(())
}

#[test]
fn commented_code_is_shown_as_code() -> Result<()> {
    let template = Template {
        content: "//\n//     pub mod a_file;\n//     pub use a_file::A;\n",
        ..TEMPLATE
    };
    let snippet = Snippet {
        source: Source::Template {
            template,
            from: "//     pub mod",
            to: "//     pub use",
            comment: true,
        },
        ..sample(TEMPLATE, &[])
    };
    assert_eq!(fragment(&snippet)?, "pub mod a_file;\npub use a_file::A;");
    Ok(())
}

#[test]
fn a_generated_file_is_told_from_one_with_a_snippet_of_the_users() {
    assert!(is_generated(&render().unwrap_or_default()));
    assert!(is_generated("{}"));
    assert!(!is_generated(
        r#"{ "mine": { "prefix": "log", "body": ["x"] } }"#
    ));
    assert!(!is_generated("// a comment\n{}"));
    assert!(!is_generated("not json"));
}

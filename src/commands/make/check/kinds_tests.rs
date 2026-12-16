use super::*;

fn every_failure() -> Vec<Failure> {
    Mark::ALL
        .iter()
        .map(|m| Failure::Mark(*m))
        .chain([
            Failure::CouldNotRun,
            Failure::Usage,
            Failure::ExamplesPageMissing,
            Failure::ExampleRowMissing,
            Failure::ExampleKindUnknown,
            Failure::ExampleMissing,
            Failure::ExampleMarks,
            Failure::ExampleRuleMissing,
        ])
        .collect()
}

#[test]
fn every_kind_is_found_by_its_name() {
    for kind in Kind::ALL {
        assert_eq!(Kind::from_name(kind.name()), Some(kind));
    }
    assert_eq!(Kind::from_name("repository_port"), None);
}

#[test]
fn every_mark_belongs_to_a_kind() {
    for mark in Mark::ALL {
        assert!(
            Kind::ALL.iter().any(|k| k.marks().contains(&mark)),
            "{} belongs to no kind",
            mark.name()
        );
    }
}

#[test]
fn the_help_table_names_every_kind_and_mark() {
    for kind in Kind::ALL {
        assert!(HELP_TABLE.contains(kind.name()), "{}", kind.name());
    }
    for mark in Mark::ALL {
        assert!(HELP_TABLE.contains(mark.name()), "{}", mark.name());
    }
}

#[test]
fn every_failure_has_a_real_one_line_fix() {
    for failure in every_failure() {
        let fix = failure.fix("docs/patterns/examples.md");
        assert!(fix.trim().len() >= 25, "{failure:?}: the fix is too short");
        assert!(!fix.contains('\n'), "{failure:?}: the fix is one line");
        assert!(
            !fix.starts_with("fix:") && !fix.starts_with("see:"),
            "{failure:?}"
        );
        assert!(
            !fix.contains("  "),
            "{failure:?}: a line break left a double space: {fix}"
        );
    }
}

#[test]
fn the_examples_fixes_name_the_page_the_crate_uses() {
    let fix = Failure::ExamplesPageMissing.fix("docs/own/page.md");
    assert!(fix.contains("docs/own/page.md"), "{fix}");
    assert!(Failure::ExampleRowMissing
        .fix("docs/own/page.md")
        .contains("docs/own/page.md"));
}

#[test]
fn only_the_examples_failures_point_at_the_examples_page() {
    for failure in every_failure() {
        let example = matches!(
            failure,
            Failure::ExamplesPageMissing
                | Failure::ExampleRowMissing
                | Failure::ExampleKindUnknown
                | Failure::ExampleMissing
                | Failure::ExampleMarks
                | Failure::ExampleRuleMissing
        );
        assert_eq!(failure.is_example(), example, "{failure:?}");
    }
}

#[test]
fn the_default_see_names_this_repositorys_docs() {
    assert!(DEFAULT_SEE.starts_with("https://github.com/faridlab/metaphor-plugin-codegen/"));
    assert!(DEFAULT_SEE.contains("#make-check"));
}

use super::*;

struct Candidate {
    meets_the_rule: bool,
}

impl {{SPEC_NAME}}Candidate for Candidate {
    fn satisfies_{{SPEC_NAME_SNAKE}}(&self) -> bool {
        self.meets_the_rule
    }
}

#[test]
fn a_candidate_that_meets_the_rule_satisfies_it() {
    assert!({{SPEC_NAME}}::new().is_satisfied_by(&Candidate { meets_the_rule: true }));
}

#[test]
fn a_candidate_that_misses_the_rule_does_not() {
    assert!(!{{SPEC_NAME}}::new().is_satisfied_by(&Candidate { meets_the_rule: false }));
}

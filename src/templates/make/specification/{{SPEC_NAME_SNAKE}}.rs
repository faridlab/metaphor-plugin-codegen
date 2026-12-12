//! The `{{SPEC_NAME}}` specification: one business rule, named and testable on its own.
//!
//! The rule asks a candidate for the facts it needs through a small trait, so the specification
//! does not depend on any entity and one rule can serve several of them. Combine specifications
//! with plain boolean logic: `a.is_satisfied_by(&x) && !b.is_satisfied_by(&x)`.

/// The facts `{{SPEC_NAME}}` needs from whatever it is asked about.
pub trait {{SPEC_NAME}}Candidate {
    /// Whether the candidate meets the rule. Replace this with the facts the rule needs
    /// (a status, an amount) and decide in [`{{SPEC_NAME}}::is_satisfied_by`].
    fn satisfies_{{SPEC_NAME_SNAKE}}(&self) -> bool;
}

/// The `{{SPEC_NAME}}` rule. Add the parameters of the rule as fields.
#[derive(Debug, Clone, Copy, Default)]
pub struct {{SPEC_NAME}};

impl {{SPEC_NAME}} {
    /// A new specification.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Whether the candidate satisfies the rule.
    #[must_use]
    pub fn is_satisfied_by(&self, candidate: &impl {{SPEC_NAME}}Candidate) -> bool {
        candidate.satisfies_{{SPEC_NAME_SNAKE}}()
    }
}

#[cfg(test)]
#[path = "{{SPEC_NAME_SNAKE}}_tests.rs"]
mod tests;

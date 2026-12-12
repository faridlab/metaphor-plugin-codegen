//! Hand code that extends the generated `{{GENERATED_FILE}}` (ADR-0031). This file is hand-written
//! and never regenerated. The generator declares it at the end of `{{GENERATED_FILE}}` as the module
//! `{{EXT_STEM}}_ext` and re-exports its items, so what is defined here reads as part of
//! `{{EXT_STEM}}`.
//!
//! What goes here depends on what the generated file holds:
//!
//! - extra methods on a local generated type: an `impl Type { ... }` block;
//! - extra methods on a generated service (an alias of a generic service): an extension trait
//!   named `<Entity>ServiceExt`, declared and implemented here;
//! - changed generated behaviour: implement the generated hook trait (`<Type>Hooks`), whose
//!   methods default to doing nothing.

#[allow(
    unused_imports,
    reason = "the generated items this file extends are brought into scope for the code added below"
)]
use super::*;

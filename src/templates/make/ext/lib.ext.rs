//! The module's extension (hand-written; ADR-0031): what the module adds beside its generated
//! services. The generated module and builder carry `ModuleExt` and `ModuleBuilderExt` and
//! dereference to them, so a field added here reads as `module.field`.

#[allow(
    unused_imports,
    reason = "the generated items this file extends are brought into scope for the code added below"
)]
use super::*;

/// State the module adds; read through the generated module's `Deref`.
pub struct ModuleExt {}

/// State the builder adds.
#[derive(Default)]
pub struct ModuleBuilderExt {}

impl ModuleBuilderExt {
    /// Build the extension's state from what the generated build made. The generated code calls
    /// this with the pool and every generated service and repository in `parts`.
    ///
    /// # Errors
    ///
    /// Whatever the extension's own wiring reports.
    #[allow(
        unused_variables,
        reason = "`parts` is where the extension reads the generated services it builds on"
    )]
    pub(crate) fn build(self, parts: &ModuleParts<'_>) -> anyhow::Result<ModuleExt> {
        Ok(ModuleExt {})
    }
}

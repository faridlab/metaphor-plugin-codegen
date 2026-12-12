//! The `{{FLOW_NAME_WORDS}}` flow's service: read a `{{ENTITY_NAME_WORDS}}`, and `{{VERB_WORDS}}` it. It reads the
//! facts from the repository port, asks the pure rules, and writes through the port. No SQL and
//! no HTTP here.

use std::error::Error;
use std::fmt;
use std::sync::Arc;

use uuid::Uuid;

use crate::domain::entities::{{FLOW_NAME_SNAKE}}::{check_available, {{FLOW_NAME}}Value};
use crate::domain::entities::{{FLOW_NAME_SNAKE}}_refusal::{{FLOW_NAME}}Refusal;
use crate::domain::{{REPOSITORIES_MOD}}::RepositoryError;
use crate::domain::{{REPOSITORIES_MOD}}::{{FLOW_NAME_SNAKE}}_repository::{
    {{FLOW_NAME}}Repository, {{FLOW_NAME}}Row, {{FLOW_NAME}}StoreUnavailable, {{VERB_PASCAL}}Outcome,
};

/// The flow's typed failure; the handler maps it to the wire.
#[derive(Debug)]
pub enum {{FLOW_NAME}}Error {
    /// A rule refused the call.
    Refused({{FLOW_NAME}}Refusal),
    /// There is no such `{{ENTITY_NAME_WORDS}}` in the caller's scope.
    NotFound,
    /// The store cannot answer; the caller may retry.
    Unavailable,
    /// Anything else. The text is for the log, never for the caller.
    Internal(String),
}

impl fmt::Display for {{FLOW_NAME}}Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(refusal) => write!(f, "refused: {}", refusal.code()),
            Self::NotFound => f.write_str("not found"),
            Self::Unavailable => f.write_str("the store is unavailable"),
            Self::Internal(detail) => write!(f, "internal failure: {detail}"),
        }
    }
}

impl Error for {{FLOW_NAME}}Error {}

impl From<{{FLOW_NAME}}Refusal> for {{FLOW_NAME}}Error {
    fn from(refusal: {{FLOW_NAME}}Refusal) -> Self {
        Self::Refused(refusal)
    }
}

/// A port failure, told apart by what the adapter marked it as.
impl From<RepositoryError> for {{FLOW_NAME}}Error {
    fn from(error: RepositoryError) -> Self {
        if error.downcast_ref::<{{FLOW_NAME}}StoreUnavailable>().is_some() {
            Self::Unavailable
        } else {
            Self::Internal(error.to_string())
        }
    }
}

/// The `{{FLOW_NAME_WORDS}}` flow.
pub struct {{FLOW_NAME}}Service {
    repository: Arc<dyn {{FLOW_NAME}}Repository>,
}

impl {{FLOW_NAME}}Service {
    /// A service over `repository`.
    #[must_use]
    pub fn new(repository: Arc<dyn {{FLOW_NAME}}Repository>) -> Self {
        Self { repository }
    }

    /// The `{{ENTITY_NAME_WORDS}}` with this id.
    ///
    /// # Errors
    ///
    /// [`{{FLOW_NAME}}Error::NotFound`] for one outside the caller's scope, or the store's failure.
    pub async fn get(&self, id: Uuid) -> Result<{{FLOW_NAME}}Row, {{FLOW_NAME}}Error> {
        self.repository
            .find(id)
            .await?
            .ok_or({{FLOW_NAME}}Error::NotFound)
    }

    /// Set the `{{ENTITY_NAME_WORDS}}`'s value; answers the `{{ENTITY_NAME_WORDS}}` as it now stands.
    ///
    /// # Errors
    ///
    /// [`{{FLOW_NAME}}Error::NotFound`] outside the caller's scope, [`{{FLOW_NAME}}Error::Refused`]
    /// when the `{{ENTITY_NAME_WORDS}}` does not take the call now, or the store's failure.
    pub async fn {{VERB}}(
        &self,
        id: Uuid,
        value: {{FLOW_NAME}}Value,
    ) -> Result<{{FLOW_NAME}}Row, {{FLOW_NAME}}Error> {
        let current = self.get(id).await?;
        check_available(current.available)?;
        match self.repository.{{VERB}}(id, value.get()).await? {
            {{VERB_PASCAL}}Outcome::Applied => self.get(id).await,
            {{VERB_PASCAL}}Outcome::NotFound => Err({{FLOW_NAME}}Error::NotFound),
        }
    }
}

#[cfg(test)]
#[path = "{{FLOW_NAME_SNAKE}}_service_tests.rs"]
mod tests;

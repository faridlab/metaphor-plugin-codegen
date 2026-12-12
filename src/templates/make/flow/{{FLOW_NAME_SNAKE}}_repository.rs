//! The `{{FLOW_NAME_WORDS}}` flow's repository port: what the application may ask of the store. Every
//! call runs under the request's own scope, so a row outside the caller's fence answers as if it
//! did not exist, and the implementation owns all the SQL.

use std::error::Error;
use std::fmt;

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::{{REPOSITORIES_MOD}}::RepoResult;

/// One `{{ENTITY_NAME_WORDS}}` as the flow reads it. Add the columns the flow needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct {{FLOW_NAME}}Row {
    /// The `{{ENTITY_NAME_WORDS}}`'s id.
    pub id: Uuid,
    /// Its name.
    pub name: String,
    /// The value the flow sets.
    pub value: i64,
    /// Whether it takes the call now.
    pub available: bool,
}

/// What the `{{VERB_WORDS}}` came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum {{VERB_PASCAL}}Outcome {
    /// The row holds the value now.
    Applied,
    /// There is no such row in the caller's scope.
    NotFound,
}

/// The store could not answer: the pool timed out or closed, or the connection failed. The
/// adapter wraps it in the repository error, and the service reads it back to answer a retryable
/// failure; it is a marker, so the application layer needs no database type to tell an outage from
/// a bug.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct {{FLOW_NAME}}StoreUnavailable;

impl fmt::Display for {{FLOW_NAME}}StoreUnavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the store cannot answer right now")
    }
}

impl Error for {{FLOW_NAME}}StoreUnavailable {}

/// The `{{FLOW_NAME_WORDS}}` flow's store.
#[async_trait]
pub trait {{FLOW_NAME}}Repository: Send + Sync {
    /// The row with this id; `None` when there is none in the caller's scope.
    ///
    /// # Errors
    ///
    /// The store's failure, as a repository error.
    async fn find(&self, id: Uuid) -> RepoResult<Option<{{FLOW_NAME}}Row>>;

    /// Set the row's value in one statement.
    ///
    /// # Errors
    ///
    /// The store's failure, as a repository error.
    async fn {{VERB}}(&self, id: Uuid, value: u32) -> RepoResult<{{VERB_PASCAL}}Outcome>;
}

#[cfg(test)]
#[path = "{{FLOW_NAME_SNAKE}}_repository_tests.rs"]
mod tests;

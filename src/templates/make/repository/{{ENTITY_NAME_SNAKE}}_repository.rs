//! The `{{ENTITY_NAME}}` repository port: what the domain and the application may ask of the store.
//!
//! The port names no database and no error library. Every call runs under the request's own
//! scope, so a row outside the caller's fence answers as if it did not exist, and the
//! implementation owns all the SQL. Keep the port narrow: add a method per question the
//! application really asks, not a method per table operation.

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::{{REPOSITORIES_MOD}}::RepoResult;

/// One `{{ENTITY_NAME}}` as the store keeps it. Add the columns the domain needs, typed as value
/// objects and ids where the domain has them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct {{ENTITY_NAME}}Row {
    /// The `{{ENTITY_NAME}}`'s id.
    pub id: Uuid,
    /// The `{{ENTITY_NAME}}`'s name.
    pub name: String,
}

/// The `{{ENTITY_NAME}}` store.
#[async_trait]
pub trait {{ENTITY_NAME}}Repository: Send + Sync {
    /// The `{{ENTITY_NAME}}` with this id; `None` when there is none, or it is outside the
    /// caller's scope.
    ///
    /// # Errors
    ///
    /// The store's failure, as a repository error.
    async fn find_by_id(&self, id: Uuid) -> RepoResult<Option<{{ENTITY_NAME}}Row>>;

    /// One page of `{{ENTITY_NAME}}` rows, oldest first: at most `limit` rows after the first
    /// `offset`.
    ///
    /// # Errors
    ///
    /// The store's failure, as a repository error.
    async fn list(&self, limit: u32, offset: u64) -> RepoResult<Vec<{{ENTITY_NAME}}Row>>;

    /// How many `{{ENTITY_NAME}}` rows the caller can see.
    ///
    /// # Errors
    ///
    /// The store's failure, as a repository error.
    async fn count(&self) -> RepoResult<u64>;

    /// Create the row, or update it when the id exists.
    ///
    /// # Errors
    ///
    /// The store's failure, as a repository error.
    async fn save(&self, row: &{{ENTITY_NAME}}Row) -> RepoResult<()>;

    /// Delete the row (it stays in the table, marked deleted); whether there was one to delete.
    ///
    /// # Errors
    ///
    /// The store's failure, as a repository error.
    async fn delete(&self, id: Uuid) -> RepoResult<bool>;
}

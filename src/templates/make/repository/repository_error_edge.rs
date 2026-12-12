//! Conversions from the edge's error types into the domain's `RepositoryError`.
//!
//! The domain ports name no error library, so a repository implementation here turns its own
//! failures into a `RepositoryError` with `?`. Each conversion keeps the original error
//! downcastable through `RepositoryError::downcast_ref`.

use crate::domain::{{REPOSITORIES_MOD}}::RepositoryError;

/// A database failure.
impl From<sqlx::Error> for RepositoryError {
    fn from(error: sqlx::Error) -> Self {
        Self::new(error)
    }
}

/// A row value that does not fit the domain's integer type.
impl From<std::num::TryFromIntError> for RepositoryError {
    fn from(error: std::num::TryFromIntError) -> Self {
        Self::new(error)
    }
}

//! The error a repository port returns when its store cannot answer.
//!
//! Domain ports stay free of any one error library. A repository implementation turns its own
//! failure (a database error, an HTTP error) into a `RepositoryError` at the edge, and the domain
//! and the application only see this type.
//!
//! The original error is kept, not flattened to text: this error's message is the original's
//! message, and the original is its `source()`. Code that tells one failure from another by
//! walking the source chain (a database that cannot answer is a 503, a named refusal is a 4xx)
//! still finds the driver's error. [`RepositoryError::downcast_ref`] does that walk directly.

use std::error::Error as StdError;
use std::fmt;

/// A boxed failure from a repository implementation, with its message and source kept.
#[derive(Debug)]
pub struct RepositoryError(Box<dyn StdError + Send + Sync + 'static>);

/// The result a repository port returns.
pub type RepoResult<T> = Result<T, RepositoryError>;

impl RepositoryError {
    /// Wrap an implementation's failure.
    #[must_use]
    pub fn new(error: impl Into<Box<dyn StdError + Send + Sync + 'static>>) -> Self {
        Self(error.into())
    }

    /// A failure described only by a message, with no underlying error to keep.
    #[must_use]
    pub fn msg(message: impl fmt::Display) -> Self {
        Self(message.to_string().into())
    }

    /// The first error of type `T` in this failure: the wrapped error itself, or any error in
    /// its source chain.
    #[must_use]
    pub fn downcast_ref<T: StdError + 'static>(&self) -> Option<&T> {
        let mut cause: Option<&(dyn StdError + 'static)> = Some(self.0.as_ref());
        while let Some(current) = cause {
            if let Some(found) = current.downcast_ref::<T>() {
                return Some(found);
            }
            cause = current.source();
        }
        None
    }

    /// The wrapped error, for an edge that hands it on unchanged.
    #[must_use]
    pub fn into_inner(self) -> Box<dyn StdError + Send + Sync + 'static> {
        self.0
    }
}

impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl StdError for RepositoryError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(self.0.as_ref())
    }
}

#[cfg(test)]
#[path = "repository_error_tests.rs"]
mod tests;

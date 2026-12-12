//! The `{{QUERY_NAME}}` query: a read of `{{ENTITY_NAME}}` data that changes nothing.
//!
//! The query validates its own paging once, so a source never sees a page of zero or an
//! unbounded page size. The source is a port (a trait) the infrastructure layer implements.

use std::error::Error;
use std::fmt;

use async_trait::async_trait;
use uuid::Uuid;

/// Why the query could not be built or answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum {{QUERY_NAME}}Error {
    /// The page number is 0; pages start at 1.
    BadPage,
    /// The page size is 0 or above [`{{QUERY_NAME}}Query::MAX_PER_PAGE`].
    BadPageSize,
    /// The source failed; the caller may retry. The text is for logs, never for the caller.
    Internal(String),
}

impl {{QUERY_NAME}}Error {
    /// The stable code for the wire; `None` for a failure the caller cannot act on.
    #[must_use]
    pub fn code(&self) -> Option<&'static str> {
        match self {
            Self::BadPage => Some("page_invalid"),
            Self::BadPageSize => Some("per_page_invalid"),
            Self::Internal(_) => None,
        }
    }
}

impl fmt::Display for {{QUERY_NAME}}Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadPage => write!(f, "the page must be 1 or more"),
            Self::BadPageSize => write!(
                f,
                "the page size must be from 1 to {}",
                {{QUERY_NAME}}Query::MAX_PER_PAGE
            ),
            Self::Internal(detail) => write!(f, "the source failed: {detail}"),
        }
    }
}

impl Error for {{QUERY_NAME}}Error {}

/// The question: which page of `{{ENTITY_NAME}}` data to read. Add the filters the query needs
/// here, typed as value objects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct {{QUERY_NAME}}Query {
    page: u32,
    per_page: u32,
}

impl {{QUERY_NAME}}Query {
    /// The largest page a caller may ask for.
    pub const MAX_PER_PAGE: u32 = 100;

    /// A query for `page` (from 1) of `per_page` items.
    ///
    /// # Errors
    ///
    /// [`{{QUERY_NAME}}Error::BadPage`] for page 0, [`{{QUERY_NAME}}Error::BadPageSize`] for a
    /// size of 0 or above [`Self::MAX_PER_PAGE`].
    pub fn new(page: u32, per_page: u32) -> Result<Self, {{QUERY_NAME}}Error> {
        if page == 0 {
            return Err({{QUERY_NAME}}Error::BadPage);
        }
        if per_page == 0 || per_page > Self::MAX_PER_PAGE {
            return Err({{QUERY_NAME}}Error::BadPageSize);
        }
        Ok(Self { page, per_page })
    }

    /// The page number, from 1.
    #[must_use]
    pub fn page(&self) -> u32 {
        self.page
    }

    /// How many items a page holds at most.
    #[must_use]
    pub fn per_page(&self) -> u32 {
        self.per_page
    }

    /// How many items come before this page.
    #[must_use]
    pub fn offset(&self) -> u64 {
        u64::from(self.page.saturating_sub(1)).saturating_mul(u64::from(self.per_page))
    }
}

/// One `{{ENTITY_NAME}}` as the query returns it. Add the fields the reader needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct {{QUERY_NAME}}Item {
    /// The `{{ENTITY_NAME}}`'s id.
    pub id: Uuid,
}

/// The answer: one page of items and how many exist in all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct {{QUERY_NAME}}Result {
    /// The items of the requested page.
    pub items: Vec<{{QUERY_NAME}}Item>,
    /// How many items match, across all pages.
    pub total: u64,
}

/// Where the answer comes from; the infrastructure layer implements it.
#[async_trait]
pub trait {{QUERY_NAME}}Source: Send + Sync {
    /// Read the page the query asks for.
    ///
    /// # Errors
    ///
    /// [`{{QUERY_NAME}}Error::Internal`] when the source fails.
    async fn fetch(&self, query: &{{QUERY_NAME}}Query) -> Result<{{QUERY_NAME}}Result, {{QUERY_NAME}}Error>;
}

#[cfg(test)]
#[path = "{{QUERY_NAME_SNAKE}}_tests.rs"]
mod tests;

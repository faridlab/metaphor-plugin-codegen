//! The `{{ENTITY_NAME}}` repository over Postgres.
//!
//! Every query rides the request connection through the org-fenced helpers of
//! `backbone_orm::org_scope`, so the table's row-level security applies to it. Never run a query
//! on the pool directly: a bare pool read lands on a connection with no fence variables and sees
//! nothing. Add the caller's own predicate (an owner column) to a query when the fence alone
//! admits more rows than the caller may see.

use async_trait::async_trait;
use backbone_orm::org_scope::{execute_scoped, fetch_all_rows_scoped, fetch_optional_row_scoped};
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::domain::{{REPOSITORIES_MOD}}::{{ENTITY_NAME_SNAKE}}_repository::{
    {{ENTITY_NAME}}Repository, {{ENTITY_NAME}}Row,
};
use crate::domain::{{REPOSITORIES_MOD}}::{RepoResult, RepositoryError};

// Qualify the table with its schema when it lives in one.
const FIND_BY_ID: &str =
    "SELECT id, name FROM {{COLLECTION}} WHERE id = $1 AND deleted_at IS NULL";
const LIST: &str = "SELECT id, name FROM {{COLLECTION}} WHERE deleted_at IS NULL \
     ORDER BY created_at, id LIMIT $1 OFFSET $2";
const COUNT: &str = "SELECT COUNT(*) AS total FROM {{COLLECTION}} WHERE deleted_at IS NULL";
const SAVE: &str = "INSERT INTO {{COLLECTION}} (id, name) VALUES ($1, $2) \
     ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name, updated_at = now()";
const DELETE: &str = "UPDATE {{COLLECTION}} SET deleted_at = now(), updated_at = now() \
     WHERE id = $1 AND deleted_at IS NULL";

/// The `{{ENTITY_NAME}}` repository over a Postgres pool.
pub struct {{ENTITY_NAME}}RepositoryImpl {
    pool: PgPool,
}

impl {{ENTITY_NAME}}RepositoryImpl {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn decode(row: &PgRow) -> Result<{{ENTITY_NAME}}Row, sqlx::Error> {
    Ok({{ENTITY_NAME}}Row {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
    })
}

#[async_trait]
impl {{ENTITY_NAME}}Repository for {{ENTITY_NAME}}RepositoryImpl {
    async fn find_by_id(&self, id: Uuid) -> RepoResult<Option<{{ENTITY_NAME}}Row>> {
        let row = fetch_optional_row_scoped(&self.pool, sqlx::query(FIND_BY_ID).bind(id)).await?;
        Ok(row.as_ref().map(decode).transpose()?)
    }

    async fn list(&self, limit: u32, offset: u64) -> RepoResult<Vec<{{ENTITY_NAME}}Row>> {
        let rows = fetch_all_rows_scoped(
            &self.pool,
            sqlx::query(LIST)
                .bind(i64::from(limit))
                .bind(i64::try_from(offset)?),
        )
        .await?;
        Ok(rows.iter().map(decode).collect::<Result<Vec<_>, _>>()?)
    }

    async fn count(&self) -> RepoResult<u64> {
        let row = fetch_optional_row_scoped(&self.pool, sqlx::query(COUNT))
            .await?
            .ok_or_else(|| RepositoryError::msg("the count query answered no row"))?;
        let total: i64 = row.try_get("total")?;
        Ok(u64::try_from(total)?)
    }

    async fn save(&self, row: &{{ENTITY_NAME}}Row) -> RepoResult<()> {
        execute_scoped(&self.pool, sqlx::query(SAVE).bind(row.id).bind(&row.name)).await?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> RepoResult<bool> {
        let done = execute_scoped(&self.pool, sqlx::query(DELETE).bind(id)).await?;
        Ok(done.rows_affected() > 0)
    }
}

# Repository: a narrow port and a fenced Postgres adapter

## Use it when

The application needs rows from the store. A port names the questions it asks; an adapter answers them in SQL under the caller's row-level-security fence.

## Not when

The table has no tenant fence and no scoped helper applies, or the schema already generates the repository for the entity.

## The rules it embodies

- [NS06: Pure core, effects at the edge](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns06-pure-core-effects-at-the-edge): the port returns the house `RepoResult` and names no database or error library.
- [NS03: Errors are typed, never swallowed](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns03-errors-are-typed-never-swallowed): a database failure becomes a repository error with its source kept, so an outage is told from a bug.
- [ADR-0008: The read fence is Postgres row-level security](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0008-company-read-fence-via-rls.md): every query rides the request connection through the org-fenced helpers, so the policy applies.
- [ADR-0028: One org-tree scoping key](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0028-one-org-tree-scoping-key.md): the fence reads one scoping key from the request, never from the query.

## The wrong version

```rust
let row = sqlx::query("SELECT * FROM things WHERE id = $1")
    .bind(id)
    .fetch_one(&self.pool)   // a bare pool: no fence variables on this connection
    .await?;
```

- ✕ Breaks [ADR-0008](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0008-company-read-fence-via-rls.md): a bare pool read lands on a connection with no fence, and sees nothing or everything.
- ✕ Breaks [NS03](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns03-errors-are-typed-never-swallowed): `fetch_one` turns a missing row into an error that callers must guess at.

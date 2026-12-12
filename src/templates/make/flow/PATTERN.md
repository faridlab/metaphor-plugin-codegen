# Flow: a hand-written feature in four layers

## Use it when

A feature the schema cannot generate: a cart, a checkout step. The rules are pure, a port names the store, an adapter runs fenced SQL, a service orchestrates, and a handler maps the wire.

## Not when

The feature is plain CRUD on one entity (the schema generates it), or it is a read-only report (use a query).

## The rules it embodies

- [NS06: Pure core, effects at the edge](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns06-pure-core-effects-at-the-edge): pure rules in the domain, effects in the adapter and the handler, dependencies pointing inward.
- [NS07: Structure](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns07-structure): one concept per file, with the tests beside each.
- [ADR-0033: Permissions declared in the schema, grants held as data](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0033-hybrid-rbac-permissions-declared-in-the-schema-grants-held-as-data.md): both routes are guarded and closed until the permission is granted.
- [ADR-0008: The read fence is Postgres row-level security](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0008-company-read-fence-via-rls.md): the adapter runs on the org-fenced helpers.

## The wrong version

```rust
async fn set_line(State(pool): State<PgPool>, Json(b): Json<Body>) -> Json<Cart> {
    if b.qty > 999 { /* rule in the handler */ }
    sqlx::query("UPDATE carts SET qty = $1").bind(b.qty).execute(&pool).await.unwrap();
    // ...
}
```

- ✕ Breaks [NS06](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns06-pure-core-effects-at-the-edge): SQL and a business rule in the handler.
- ✕ Breaks [NS02](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns02-never-panic-on-input): `unwrap` on a database call.

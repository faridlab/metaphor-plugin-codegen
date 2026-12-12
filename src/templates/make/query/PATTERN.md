# Query: a read that changes nothing

## Use it when

A caller asks for a page of data. The query validates its own paging once, so a source never sees page zero or an unbounded page size.

## Not when

The read is one generated list or get (the schema already makes it), or it writes anything (use a command).

## The rules it embodies

- [NS02: Never panic on input](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns02-never-panic-on-input): page and size are checked when the query is built; the offset is saturating arithmetic, so no input can panic.
- [NS03: Errors are typed, never swallowed](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns03-errors-are-typed-never-swallowed): a typed error carries a stable code for a bad page, and a failure is told apart.
- [NS06: Pure core, effects at the edge](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns06-pure-core-effects-at-the-edge): the answer comes from a port the infrastructure layer implements.

## The wrong version

```rust
let offset = (page - 1) * per_page;   // page 0 panics, a huge size overflows
let rows = sqlx::query("SELECT * FROM things LIMIT $1 OFFSET $2")
    .bind(per_page).bind(offset).fetch_all(&pool).await?;
```

- ✕ Breaks [NS02](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns02-never-panic-on-input): arithmetic on request data can panic or wrap.
- ✕ Breaks [NS06](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns06-pure-core-effects-at-the-edge): SQL sits in the application layer.

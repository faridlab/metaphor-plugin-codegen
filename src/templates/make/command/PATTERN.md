# Command: the intent to change state

## Use it when

An operation changes state and needs rules, a store and a stable failure: create an order, cancel a booking. The command holds data already parsed at the edge, a handler decides, and a port persists.

## Not when

The operation only reads (use a query), or it is one plain create, read, update or delete that the schema already generates.

## The rules it embodies

- [NS03: Errors are typed, never swallowed](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns03-errors-are-typed-never-swallowed): one error enum says not found, refused (with a stable code) or failed; no `anyhow`.
- [NS06: Pure core, effects at the edge](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns06-pure-core-effects-at-the-edge): the handler reaches the store through a port, so it runs in a test with no database.
- [NS01: Types carry the meaning](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns01-types-carry-the-meaning): the id is a `Uuid`, not a string.
- [NS08: Comments and naming](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns08-comments-and-naming): every public item is documented and the tests sit in a sibling file.

## The wrong version

```rust
pub async fn handle(&self, command: CreateOrder) -> anyhow::Result<Outcome> {
    // says yes without asking anyone
    Ok(Outcome { success: true, message: Some("done".into()) })
}
```

- ✕ Breaks [NS03](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns03-errors-are-typed-never-swallowed): a library error is `anyhow`, and a success that nothing checked hides every failure.
- ✕ Breaks [NS06](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns06-pure-core-effects-at-the-edge): there is no port, so nothing can be proven without the real store.

# Domain service: a pure decision over the facts passed in

## Use it when

A rule spans several entities and belongs to none of them: price a basket, allocate stock. The application loads the facts; the service decides.

## Not when

The rule belongs to one entity (put it on that type), or the service must read the store (that is an application service).

## The rules it embodies

- [NS06: Pure core, effects at the edge](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns06-pure-core-effects-at-the-edge): no database, clock or environment: the facts come in as arguments.
- [NS03: Errors are typed, never swallowed](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns03-errors-are-typed-never-swallowed): a refusal is a typed error with a stable code.
- [NS04: Ownership is designed, not appeased](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns04-ownership-is-designed-not-appeased): a stateless struct, so nothing is shared and nothing is cloned to compile.

## The wrong version

```rust
#[async_trait]
pub trait Pricing {
    async fn price(&self, basket_id: &str) -> anyhow::Result<i64>;   // loads, decides and fails in one place
}
```

- ✕ Breaks [NS06](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns06-pure-core-effects-at-the-edge): a domain rule that loads its own data cannot be tested without the store.
- ✕ Breaks [NS03](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns03-errors-are-typed-never-swallowed): `anyhow` in a domain type.

# Value object: a validated value, parsed once

## Use it when

A value has rules: an email, a quantity, a code. Parse it at the edge into a type whose field is private, and the rest of the code never sees an invalid one.

## Not when

The value has no rule (a plain `String` is honest), or the rule depends on other data (that is a service or a specification).

## The rules it embodies

- [NS01: Types carry the meaning](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns01-types-carry-the-meaning): the type carries the meaning, and its field is private.
- [NS03: Errors are typed, never swallowed](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns03-errors-are-typed-never-swallowed): a hand-written error enum with `Display`, `std::error::Error` and a stable `code()`; it compiles without an error library.
- [NS02: Never panic on input](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns02-never-panic-on-input): `parse` returns an error for every bad input and never panics.

## The wrong version

```rust
pub struct Quantity(pub u32);   // anyone can build Quantity(5_000_000)

pub fn new(v: &str) -> anyhow::Result<Self> {
    Ok(Self(v.parse().unwrap()))   // panics on "abc"
}
```

- ✕ Breaks [NS01](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns01-types-carry-the-meaning): a public field lets an invalid value exist.
- ✕ Breaks [NS02](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns02-never-panic-on-input): `unwrap` on user input panics.
- ✕ Breaks [NS03](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns03-errors-are-typed-never-swallowed): `anyhow` in a domain type.

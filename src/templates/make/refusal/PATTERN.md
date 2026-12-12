# Refusal: why a call is turned down, with a stable code

## Use it when

A flow can say no for a reason a client must tell apart. Each reason is one variant with a stable code, a message, and whether it is the caller's input (400) or the state of things (409).

## Not when

The failure is a bug or an outage: those are internal errors, logged and never shown.

## The rules it embodies

- [NS01: Types carry the meaning](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns01-types-carry-the-meaning): reasons are variants of one enum, not strings.
- [NS03: Errors are typed, never swallowed](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns03-errors-are-typed-never-swallowed): the code is stable on the wire; no status code lives in the domain.
- [NS11: Proof, tests, speed](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns11-proof-tests-speed): a test checks that codes are distinct and in snake case.

## The wrong version

```rust
return Err("quantity must be 0 to 999".to_string());   // the handler matches on the text
// ...
if err.contains("quantity") { StatusCode::BAD_REQUEST } else { StatusCode::CONFLICT }
```

- ✕ Breaks [NS03](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns03-errors-are-typed-never-swallowed): an error that is text cannot be matched safely.
- ✕ Breaks [NS01](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns01-types-carry-the-meaning): the status is guessed from words.

# State spec support: test a state machine against its spec

## Use it when

A hook file declares a state machine (`state_machines:` or a `states:` block) and code moves the state: a service, a handler, a database trigger. A test loads the machine from the spec and compares it with the moves the code makes, so neither side can change alone. `metaphor schema spec-guard` counts a machine as tested only when a test loads it this way.

## Not when

The crate declares no state machine, or it already has the helper: `make` writes it once per crate.

## The rules it embodies

- [NS11: Proof, tests, speed](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns11-proof-tests-speed): the test reads the spec, so a move added to the code but not to the spec (or the reverse) fails a test.
- [NS09: Reuse before writing](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns09-reuse-before-writing): one loader for every machine, instead of a table copied into each test.
- [NS07: Structure](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns07-structure): test support lives under `#[cfg(test)]`, never in the shipped build.

## The wrong version

```rust
#[test]
fn an_order_moves_only_forward() {
    // copied from orders.hook.yaml in March; the spec has gained `refunded` since
    let allowed = [("draft", "placed"), ("placed", "paid")];
    for (from, to) in allowed {
        assert!(order_service::can_move(from, to));
    }
}
```

- ✕ Breaks [NS11](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns11-proof-tests-speed): the table is a copy, so the test passes while code and spec drift apart.
- ✕ Breaks [NS09](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns09-reuse-before-writing): every machine's test carries its own copy of the spec.

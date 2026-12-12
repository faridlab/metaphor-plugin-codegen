# Aggregate root: the one entity that guards its rules

## Use it when

Several fields must change together and keep an invariant: an order and its lines, a booking and its slots. The root owns the rules and records what happened as events.

## Not when

A single record with no rule between its fields (a plain entity from the schema is enough).

## The rules it embodies

- [NS06: Pure core, effects at the edge](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns06-pure-core-effects-at-the-edge): the root reads no clock: `create` takes the id and every method that stamps a time takes `now`.
- [NS01: Types carry the meaning](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns01-types-carry-the-meaning): fields are private with getters, so every change goes through a method that keeps the rules.
- [NS03: Errors are typed, never swallowed](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns03-errors-are-typed-never-swallowed): a refused change is a typed error with a stable code and leaves the root as it was.

## The wrong version

```rust
pub fn delete(&mut self) {
    self.deleted_at = Some(Utc::now());   // reads the clock itself
    self.pending_events.push(Event::Deleted { id: Uuid::new_v4() });
}
```

- ✕ Breaks [NS06](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns06-pure-core-effects-at-the-edge): a test cannot pin the time, and the same call gives a different value each run.

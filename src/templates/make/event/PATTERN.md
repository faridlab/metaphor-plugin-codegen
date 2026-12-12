# Domain event: plain data about something that already happened

## Use it when

Other parts of the system must hear that something happened. The event is data: its id and time are passed in, and it round-trips through JSON.

## Not when

The fact is private to one aggregate and nobody else reads it.

## The rules it embodies

- [NS06: Pure core, effects at the edge](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns06-pure-core-effects-at-the-edge): `new` takes `event_id` and `occurred_at` from the edge, so building one reads no clock.
- [NS01: Types carry the meaning](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns01-types-carry-the-meaning): the entity id is a `Uuid`.
- [NS11: Proof, tests, speed](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns11-proof-tests-speed): a test pins both values and proves the JSON round trip.

## The wrong version

```rust
impl OrderPlaced {
    pub fn new(order_id: Uuid) -> Self {
        Self { id: Uuid::new_v4(), occurred_at: Utc::now(), order_id }
    }
}
```

- ✕ Breaks [NS06](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns06-pure-core-effects-at-the-edge): a clock read in a constructor makes every test time-dependent.

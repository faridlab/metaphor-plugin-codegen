# Specification: one named business rule

## Use it when

A rule is used in more than one place: who may cancel, when an order is open. Name it once, test it on its own, and ask it through a small trait.

## Not when

The rule is used once and is one comparison (write it inline).

## The rules it embodies

- [NS09: Reuse before writing](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns09-reuse-before-writing): one rule, one home: callers ask it instead of copying the condition.
- [NS07: Structure](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns07-structure): one concept per module, and the rule depends on no entity.
- [NS01: Types carry the meaning](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns01-types-carry-the-meaning): the rule reads typed facts, not strings.

## The wrong version

```rust
if order.status == "open" && !order.deleted && order.owner == user {   // copied in three handlers
    cancel(order);
}
```

- ✕ Breaks [NS09](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns09-reuse-before-writing): the same condition is copied, and the copies drift.
- ✕ Breaks [NS01](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns01-types-carry-the-meaning): a status compared as a string.

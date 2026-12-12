# Consumer: an idempotent reaction to an event

## Use it when

Another part of the system emits an event and you must react once, even if the relay delivers it twice. Claim the event in the inbox and apply the effect in one transaction.

## Not when

The reaction is naturally idempotent and has no side effect worth a claim, or it must run in the producer's own transaction (that is an outbox stage).

## The rules it embodies

- [ADR-0017: One messaging substrate: outbox and inbox](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0017-bus-maps-onto-outbox-inbox.md): one substrate: `inbox::once` turns at-least-once delivery into an exactly-once effect.
- [ADR-0011: Outbox and inbox tenancy](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0011-outbox-inbox-tenancy.md): the claim and the effect commit together or not at all.
- [NS03: Errors are typed, never swallowed](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns03-errors-are-typed-never-swallowed): `Retry` keeps the event pending and `Rejected` marks it dead; neither is answered as success.

## The wrong version

```rust
let _ = inbox::once(&pool, "s", "c", id).await;   // claim outside the effect's transaction
apply(&pool, &event).await.ok();                     // a failure is swallowed
// answers Ok: the relay stamps the event delivered
```

- ✕ Breaks [NS03](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns03-errors-are-typed-never-swallowed): `let _` and `.ok()` swallow failures, and `Ok` for a dropped effect reads as delivered.
- ✕ Breaks [ADR-0011](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0011-outbox-inbox-tenancy.md): the claim and the effect are not atomic, so a crash loses the effect or repeats it.

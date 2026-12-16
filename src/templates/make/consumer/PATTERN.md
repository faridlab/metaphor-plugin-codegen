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

## Session-scoped tenancy: `--once-by <natural key>`

### Use it when

The service binds its tenancy scope on the database session, not inside one transaction. The inbox claim and the effect then cannot share a transaction, and a claim kept without its effect would lose the event for good. Make the effect once-only by its own natural key instead: one statement that writes all of the effect or none of it under a unique key and does nothing when the key is there (an insert with `ON CONFLICT DO NOTHING`, or a security-definer function that does the same). `--once-by` must state that key, so the claim is never skipped without saying what stands in for it.

### Not when

The scope is bound per transaction (use the default, with the inbox claim), or the effect cannot be one all-or-none statement under a unique key (it has side effects outside the database, or no natural key): then neither shape is safe, and the effect needs a claim that commits with it.

### What it writes

- No inbox claim and no claim port: the consumer holds one `Effect` port whose `apply` writes once by the key and answers `Applied` or `Duplicate`.
- The consumer answers the crate's shared `DeliveryError` (`Retry` keeps the row pending, `Rejected` marks it dead, with `settle` to merge the answers of several consumers on one row). `--delivery-error <module>` names a module that already holds it; without it, `make` writes one for the crate, once.
- Its tests run on a fake that holds the same key: a redelivery and a different event for the same key both write nothing.

### The wrong version

```rust
inbox::once(&pool, "s", "c", id).await?;   // the claim commits on its own
write_effect(&pool, &event).await?;          // the effect fails after it: the event is lost for good
```

```rust
insert_header(&pool, &event).await?;         // no unique key, several statements:
insert_lines(&pool, &event).await?;          // a crash between them, and a redelivery repeats the first
```

- ✕ Breaks [ADR-0011](https://github.com/faridlab/metaphora/blob/main/docs/handbook/adr/0011-outbox-inbox-tenancy.md): a claim that is not atomic with its effect loses the event or repeats it.
- ✕ Breaks [NS03](https://github.com/faridlab/metaphora/blob/main/docs/handbook/rust-rules.md#ns03-errors-are-typed-never-swallowed): a half-written effect has no honest answer, neither a retry nor a success.

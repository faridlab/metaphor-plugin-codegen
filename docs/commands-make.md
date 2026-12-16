# Make Commands

Laravel-inspired scaffolding commands for quickly generating DDD building blocks. Each command
writes a source file that follows the house Rust rules, and, where it has logic to prove, the unit
tests beside it.

## Where `make` writes

`make` writes into **the crate it is run from**. Run it at the root of a single-crate repository
(a service, or a `backbone-*` module) and `--module` is not needed:

```bash
cd my-service                      # a directory with a Cargo.toml that holds a [package]
metaphor-codegen make value-object CartQuantity
```

In the older monorepo layout, a crate lives under `libs/modules/<name>`; pass `--module <name>`
and `make` writes there. When `libs/modules/<name>` does not exist, `make` falls back to the crate
in the current directory.

```bash
metaphor-codegen make command CreatePayment --module payments --entity Payment   # libs/modules/payments
```

When no crate is found (no `Cargo.toml` with a `[package]` here, no `libs/modules/<name>`) the
command stops with an error that names what it looked at. A `Cargo.toml` that only holds a
`[workspace]` is not a crate: run `make` from the crate you mean.

Names can be written `PaymentProcessor`, `payment_processor` or `payment-processor`; all give the
same files.

### Folders

A folder that already exists in the crate wins over the default, so `make` follows the crate's own
naming, except one whose `mod.rs` is generated and has no `mod.ext.rs` hook: it cannot take hand code
until a regeneration, so the hand-written plural is used instead. The defaults are the plural, hand-written folder names the house layout documents
(`docs/architecture/layers.md` in the services); the bare singular names belong to generated code in
the crates that generate any.

| Kind | Default folder | Also accepted if it already exists |
|------|----------------|------------------------------------|
| command | `src/application/commands` | |
| query | `src/application/queries` | |
| repository trait | `src/domain/repositories` | `src/domain/repository` |
| repository implementation | `src/infrastructure/persistence` | |
| handler | `src/presentation/http` | |
| aggregate | `src/domain/aggregates` | `src/domain/aggregate` |
| domain service | `src/domain/services` | `src/domain/service` |
| event | `src/domain/events` | `src/domain/event` |
| value object | `src/domain/value_objects` | `src/domain/value_object` |
| specification | `src/domain/specifications` | `src/domain/specification` |
| refusal, flow rules | `src/domain/entities` | `src/domain/refusals` |
| flow and consumer service | `src/application/services` | |
| state machine test support | `src/shared` | |
| hook file | `schema/hooks` | |
| migration | `migrations` | |

### What happens to existing files

- `make` **never overwrites**. If any target file exists, nothing is written and the error lists
  the files that are in the way.
- Each new source file is declared in its folder's module file, and **never in a generated one**:
  - `mod.ext.rs` when the folder has one (crates whose `mod.rs` is generated keep hand code
    there, and the generated `mod.rs` pulls it in with `include!`);
  - otherwise `mod.rs`, when it is hand-written;
  - when the folder's `mod.rs` carries a generator banner and has `include!("mod.ext.rs")`, a
    `mod.ext.rs` is created;
  - when it carries a banner and has no such hook, nothing is edited and `make` prints the line to
    add by hand;
  - when the folder has no module file, a `mod.rs` is created.
- A folder that gets its first module file is declared the same way in its parent
  (`pub mod value_objects;` in `src/domain/mod.ext.rs`, say). When the parent has no module file,
  `make` prints the line to add by hand.
- A unit-test file is **not** declared in a module file: its source file declares it with
  `#[cfg(test)] #[path = "<name>_tests.rs"] mod tests;`.

### `metaphor.codegen.yaml`

In a crate whose code is partly generated, `metaphor.codegen.yaml` lists the hand-written files
the generator must not overwrite under `user_owned:`, and the schema tool's `undeclared` audit
fails on a hand-written file that list does not cover. When the crate root has that manifest with a
`user_owned:` list, `make` appends every new file it wrote (the source file, and any module file it
created) as an exact path, in the list's own indent and quote style, and changes nothing else in the
file. Paths the list already covers by a glob (a `src/**/*_tests.rs` entry covers the test file) are
not added again. A crate without the manifest or without the list is left alone. An inline list
(`user_owned: [...]`) is not edited: `make` prints the entries to add.

### Worked examples

A scaffold shows the shape; a real file of the crate shows it filled in. After its steps, `make`
prints `example <path> (<kind>): <why>` for each worked example the crate files for the command, so
the next thing to read is a file that already passes review. The examples come from a Markdown page:
`docs/patterns/examples.md`, or the path a top-level `pattern_examples:` key in
`metaphor.codegen.yaml` names, relative to the crate root. A crate with no page prints nothing.

The page holds a table whose header names `Kind`, `Start from` and `Example` columns, and optionally
one starting with `Why`:

```markdown
| Kind | Start from | Example | Why this one |
|---|---|---|---|
| refusal | `metaphor make refusal <name>` | `src/domain/entities/order_refusal.rs` | a stable code per variant |
| repository_port | `metaphor make repository <Entity>` | `src/domain/repositories/order_repository.rs` | the trait in domain words |
| consumer | `metaphor make consumer <name> --event <E>` | none yet: no consumer is idempotent yet | |
```

A row belongs to a command when its `Start from` cell names `` `metaphor make <command>`` (a whole
word: `spec` is not `state-spec-support`), and one command may own several rows (`repository` names
the port and the adapter). Its example is the backticked path that opens the `Example` cell, a `#`
anchor kept; a cell that opens with words (`none yet: ...`) names none. `make` only reads the page:
keeping each listed file real and passing is the crate's own check.

### What the templates guarantee

Every template is checked by `tests/template_conformance.rs`, so what `make` writes cannot teach a
rule violation: no `anyhow` and no clock, database or HTTP type in domain and application code (the
edge passes them in), no `unwrap`, `expect`, `panic!`, `todo!` or `dbg!` outside test files, typed
errors with a stable code, no `as` numeric casts, doc comments on every public item (with
`# Errors` where it returns a `Result`), every `#[allow]` carrying a reason, and tests in a sibling
`_tests.rs` file, never an inline `mod tests { }`. Generated error types are written by hand
(`Display` and `std::error::Error`), so they compile in a crate with no error library.

The weekly run also builds the generated code against the released Backbone crates (see
[Maintainer guide](maintainer-guide.md)).

---

## make module

Create a new module. Delegates to [`module create`](commands-module.md#module-create).

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `name` | Yes | -- | Module name (lowercase, e.g., `payments`) |
| `--description` | No | -- | Module description |

```bash
metaphor-codegen make module payments --description "Payment processing domain"
```

---

## make entity

> **Not a scaffold.** Entities are defined by schema. The command prints the steps: write
> `schema/models/<entity>.model.yaml`, then run `metaphor schema generate`.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `name` | Yes | -- | Entity name (e.g., `payment`) |
| `-m`, `--module` | No | -- | Target `libs/modules/<name>` crate |
| `--soft-delete` | No | `false` | Accepted for compatibility; ignored |
| `--versioned` | No | `false` | Accepted for compatibility; ignored |

---

## make command

A CQRS command: the intent to change state, with the handler that carries it out through a store
port. Nothing here reaches a database.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `name` | Yes | -- | Command name (e.g., `CreatePayment`) |
| `-m`, `--module` | No | current crate | Target `libs/modules/<name>` crate |
| `-e`, `--entity` | Yes | -- | Entity this command operates on |

```bash
metaphor-codegen make command CreatePayment --entity Payment
```

**Writes:**
```
src/application/commands/
  create_payment.rs          # CreatePaymentCommand, CreatePaymentOutcome, CreatePaymentError,
                             # the CreatePaymentStore port, and CreatePaymentHandler
  create_payment_tests.rs    # handler tests over a fake store (found, missing, refused, failed)
```

The error enum separates `NotFound`, `Refused { code }` (a business rule, with its stable error
code) and `Internal(String)` (for the log, never for the caller).

---

## make query

A read that changes nothing, with its paging checked once when the query is built.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `name` | Yes | -- | Query name (e.g., `ListPayments`) |
| `-m`, `--module` | No | current crate | Target `libs/modules/<name>` crate |
| `-e`, `--entity` | Yes | -- | Entity this query returns |

```bash
metaphor-codegen make query ListPayments --entity Payment
```

**Writes:** `src/application/queries/list_payments.rs` (`ListPaymentsQuery` with a validated page
and page size, `ListPaymentsItem`, `ListPaymentsResult`, `ListPaymentsError` and the
`ListPaymentsSource` port) and `list_payments_tests.rs`.

---

## make repository

A repository port and its Postgres implementation, on the house shape.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `name` | Yes | -- | Entity name (e.g., `Payment`) |
| `-m`, `--module` | No | current crate | Target `libs/modules/<name>` crate |
| `--database` | No | `postgres` | Only `postgres` is supported |

```bash
metaphor-codegen make repository Payment
```

**Writes:**
```
src/domain/repositories/
  payment_repository.rs          # the PaymentRepository port and PaymentRow
  repository_error.rs            # RepositoryError and RepoResult (shared; written once)
  repository_error_tests.rs      # its tests (shared; written once)
src/infrastructure/persistence/
  payment_repository.rs          # PaymentRepositoryImpl over a PgPool
  repository_error_edge.rs       # From<sqlx::Error> and From<TryFromIntError> (shared; written once)
```

- The port returns `RepoResult<T>`, so the domain names no database and no error library. The
  shared files are written only when missing, and left alone when the crate already has them.
- The implementation runs **every** query through `fetch_optional_row_scoped`,
  `fetch_all_rows_scoped` and `execute_scoped` from `backbone_orm::org_scope`, so the table's
  org fence applies. It never queries the pool directly. Its SQL targets the table `payments` with
  columns `id`, `name`, `created_at`, `updated_at` and `deleted_at`, which is what
  `make migration --create payments` creates; edit both to the real table. Qualify the table with
  its schema when it has one.
- The implementation needs `backbone-orm`, `sqlx` (with `postgres`, `uuid`), `async-trait` and
  `uuid` in the crate.
- The old `--database mongodb` option and its template were removed: no project uses MongoDB.

---

## make handler

An HTTP handler that only maps the wire onto an application port. No business rules, no SQL.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `name` | Yes | -- | Resource name (e.g., `payment`) |
| `-m`, `--module` | No | current crate | Target `libs/modules/<name>` crate |
| `--crud` | No | `false` | Generate list, create, read, update and delete |
| `--error-helper` | No | `error_helper:` in `metaphor.codegen.yaml`, else none | Module path of the crate's shared error helper (e.g. `crate::shared::error_response`) |

```bash
metaphor-codegen make handler payment            # GET /payments/:id
metaphor-codegen make handler payment --crud     # the five operations
metaphor-codegen make handler payment --error-helper crate::shared::error_response
```

**Writes:** `src/presentation/http/payment_handler.rs` and `payment_handler_tests.rs` (both
variants write the same file name; running one after the other is refused as an overwrite).

Both variants answer refusals in one error shape, `{ "error": { "code", "message", "field"? } }`:
`400` for a request that is itself wrong (with the field), `404 not_found` for something outside
the caller's scope, `409` when the state of things refuses, `503` when the database cannot answer,
and `500` for anything else, with the detail logged and never shown. The handler defines its port
(`PaymentPort`) and error (`PaymentError`) beside it, to be moved to the application layer once the
service that implements the port exists. Routes use axum 0.7 path syntax (`/:id`). Every route is
guarded and fails closed: each `.route(` wraps its handler in
`backbone_core::http::guarded(route, "<handler>:<action>")` (`read` for a GET, `create`, `update`,
`delete`), so a request with no session is refused 401 and one without the permission 403, and
nothing is reachable until the permission is granted to a role. `make` prints which permissions to
grant, and declares them under `authorization: permissions:` in `schema/models/index.model.yaml` when
the crate has one (`schema doctor` reports a guard that names a permission the vocabulary lacks).
Opening a route is a deliberate hand act, `// unguarded: <why>`, which `make` never writes.

**The error body.** By default the handler holds a private `error_body` function that builds the
envelope. A service that keeps its error body in one module (and counts a private error function or
a hand-built `{ "error": ... }` anywhere else as debt) names that module, and the handler then
imports `error_response` and `error_response_with` from it and writes no error body of its own. The
module must offer `error_response(status: StatusCode, code: &str, message: impl Into<String>) ->
Response` and `error_response_with(status, code, message, details: serde_json::Value) -> Response`,
which merges the fields of an object `details` beside `code` and `message`; the handler passes the
field at fault as `{ "field": ... }`. The path comes from `--error-helper`, or, for every handler of
the crate, from a top-level key of `metaphor.codegen.yaml`, with the flag winning:

```yaml
error_helper: crate::shared::error_response
```

A value that is not a module path is refused, and so is a `crate::` path that names no module of the
crate (a stale setting would otherwise write a handler that does not compile). A path into another
crate is taken as written. The answers are identical either way; only where the body is built
differs. `make flow` still writes its own `error_body` in its handler.

Needs `axum` 0.7, `backbone-core`, `async-trait`, `serde`, `serde_json`, `tracing` and `uuid`; the
tests need `tower` with its `util` feature.

---

## make flow

A hand-written flow in four layers, the shape of a feature the schema cannot generate: a port, an
adapter, a service and a handler, with the pure rules and the refusal that carry them.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `name` | Yes | -- | Flow name (e.g., `cart`) |
| `-m`, `--module` | No | current crate | Target `libs/modules/<name>` crate |
| `-e`, `--entity` | Yes | -- | The entity the flow changes (its plural names the table and the route) |
| `--verb` | No | `apply` | The verb, in snake case (e.g., `set_line`); not `find`, `get` or `new` |

```bash
metaphor-codegen make flow cart --entity Cart --verb set_line
```

**Writes:**
```
src/domain/entities/
  cart_refusal.rs            # CartRefusal (the refusal template)
  cart.rs                    # CartValue (a whole number from 0 to 999, parsed once) and check_available
src/domain/repositories/
  cart_repository.rs         # the CartRepository port, CartRow, SetLineOutcome, CartStoreUnavailable
  repository_error.rs        # RepositoryError and RepoResult (shared; written once)
src/infrastructure/persistence/
  cart_repository.rs         # CartRepositoryImpl on the org-fenced helpers (find, set_line)
  repository_error_edge.rs   # From<sqlx::Error> and From<TryFromIntError> (shared; written once)
src/application/services/
  cart_service.rs            # CartService over Arc<dyn CartRepository>; CartError
src/presentation/http/
  cart_handler.rs            # GET and PUT /carts/:id; the refusal-to-status mapping
```

Both routes are guarded with `<entity>:read` and `<entity>:<verb>` (for the example, `cart:read` and
`cart:set_line`); `make` prints them as the permissions to grant, and the handler tests prove each
route answers 401 without a session. Every file with logic has its `<name>_tests.rs` beside it (the adapter needs a database, so it has
none). The service tests run on a fake repository; the handler tests call the handlers with a
service over a fake. The error mapping is the house one: `400` for a refusal that is bad input (with
the field), `404 not_found` outside the caller's scope, `409` for a refusal by state, `503` when the
adapter marked the failure as an outage (`CartStoreUnavailable`, so the application names no
database type), and `500` with the detail logged only.

`make` does not edit a router: where the routes are mounted differs per repository, so it prints
the line to add for example:

```text
.merge(crate::presentation::http::cart_handler::routes(std::sync::Arc::new(
    crate::application::services::cart_service::CartService::new(std::sync::Arc::new(
        crate::infrastructure::persistence::cart_repository::CartRepositoryImpl::new(pool.clone()))))))
```

The SQL reads the table `carts` with columns `id`, `name`, `value`, `available`, `deleted_at` and
`updated_at`; adjust it, the rule in `cart.rs` and the example fields to the real feature.

---

## make refusal

The refusal enum of a flow: why a call is turned down, each reason with the stable code a client
branches on.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `name` | Yes | -- | Name (e.g., `cart`; the type is `CartRefusal`) |
| `-m`, `--module` | No | current crate | Target `libs/modules/<name>` crate |

```bash
metaphor-codegen make refusal cart
```

**Writes:** `src/domain/entities/cart_refusal.rs` and `cart_refusal_tests.rs`. `CartRefusal` has two
example variants, `InputInvalid` (`cart_input_invalid`) and `StateRefuses` (`cart_state_refuses`),
with `code()`, `message()`, `is_bad_input()` (a 400 versus a 409), `ALL`, `Display` and
`std::error::Error`. Add a variant per rule; the tests check that codes are distinct and in snake
case.

---

## make hook-rule

A write-path rule in a hook file: the declarative ledger that says what the hand-written code
enforces, with a stable id and error code.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `file-stem` | Yes | -- | The hook file's stem (`cart` for `schema/hooks/cart.hook.yaml`) |
| `--id` | Yes | -- | The rule id, capital letters then digits (`R1647`); new across every hook file |
| `--name` | Yes | -- | A snake case sentence of at least three words (`a_cart_line_needs_a_price`) |
| `--error-code` | Yes | -- | The stable code a client sees (`item_not_priced`) |
| `--entity` | No | the stem in Pascal case | The entity the rule governs; name a schema model, or the rule register warns |
| `--when` | No | `update` | `create`, `update`, `delete` or `read` |

```bash
metaphor-codegen make hook-rule cart --id R1647 --name a_cart_line_needs_a_price \
    --error-code item_not_priced --entity Cart
```

The rule is appended to the file's `rules:` list, after its last item and before the next
top-level key, with the file's comments and order untouched (a line-based edit, no YAML library).
A missing file is created with the house header (`module:`, `version: 2`, `rules:`) and added to
the `imports:` list of `schema/hooks/index.hook.yaml`. `make` refuses a rule id that any file under
`schema/hooks` already declares, a name that is not a snake case sentence, and a file that keeps
its rules in a map.

The rule is written with `id`, `name`, `entity`, `when`, `assert`, `error_code`, `enforced_by` and
`justification`, and **three placeholders to replace**: the `assert` sentence, the `enforced_by`
pointer (`file.rs::function`) and the `justification`. A comment above the rule says so. Until
`enforced_by` names a function that exists, the rule counts as not enforced, and until a test
mentions the id it counts as untested: `metaphor-schema schema rules . --check-baseline` fails on
both, which is the point of a ledger.

---

## make ext

The hand-code extension file beside a generated file (ADR-0031). A generated file is overwritten
whole on every regeneration, so hand code never goes in it.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `path` | Yes | -- | The generated file, relative to the crate root |
| `-m`, `--module` | No | current crate | Target `libs/modules/<name>` crate |
| `--declarations` | No | `false` | For `src/lib.rs`: write `src/mod.ext.rs` instead of `src/lib.ext.rs` |

```bash
metaphor-codegen make ext src/application/service/order_service.rs   # order_service.ext.rs
metaphor-codegen make ext src/domain/mod.rs                          # mod.ext.rs
metaphor-codegen make ext src/lib.rs                                 # lib.ext.rs
metaphor-codegen make ext src/lib.rs --declarations                  # src/mod.ext.rs
```

- `<name>.ext.rs` for an item file: the generator declares it at the end of `<name>.rs` as
  `#[path = "<name>.ext.rs"] mod <name>_ext; pub use <name>_ext::*;`, so `impl` blocks, an
  extension trait or a hook-trait impl written there read as part of the generated module.
- `mod.ext.rs` for a directory's `mod.rs`: pulled in with `include!("mod.ext.rs")`, so the
  `pub mod` lines for the directory's hand-written files resolve against that directory. It opens
  with a plain comment, not `//!`, because it is included in the middle of a module.
- `lib.ext.rs` for `lib.rs`: the module's extension state, `ModuleExt` and `ModuleBuilderExt`
  with the `build(self, &ModuleParts) -> anyhow::Result<ModuleExt>` the generated build calls
  (the one place `anyhow` is right, since ADR-0031 fixes the signature). A crate whose `src`
  declares hand-written modules uses `--declarations`.

`make` refuses a path whose file does not carry the generator's banner (it is hand-written, or the
generator claims its path without a banner, as for an entity struct), a missing file, an extension
file, and a path outside the crate. It never edits the generated file: the generator adds the
declaration only when the extension exists, so `make` prints the step to run
`metaphor schema generate`. The new file is added to `user_owned` unless a glob already covers it.

---

## make consumer

An idempotent event consumer. By default the inbox claim and the effect run in one transaction,
committed after. With `--once-by`, for a service whose tenancy scope is bound per database session,
the consumer claims nothing and is made once-only by the effect's own natural key.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `name` | Yes | -- | Consumer name (e.g., `commission`) |
| `-m`, `--module` | No | current crate | Target `libs/modules/<name>` crate |
| `-e`, `--event` | Yes | -- | The event it consumes (e.g., `OrderPlaced`), made by `make event` |
| `--once-by` | No | none (the inbox claim) | The natural key that makes the effect once-only: the unique constraint, or the columns it covers (e.g., `uq_commissions_order_payee`) |
| `--delivery-error` | No | `delivery_error:` in `metaphor.codegen.yaml`, else `make` writes one | With `--once-by`: module path that already holds the crate's `DeliveryError` (e.g., `crate::presentation::messaging`) |

```bash
metaphor-codegen make event OrderPlaced --entity Order
metaphor-codegen make consumer commission --event OrderPlaced
metaphor-codegen make consumer commission --event OrderPlaced --once-by uq_commissions_order_payee
```

**Writes:**
```
src/application/services/
  commission_consumer.rs        # CommissionConsumer, the CommissionStore and CommissionDelivery ports,
                                # CommissionError (Retry or Rejected), Handled (Applied or Duplicate)
  commission_consumer_tests.rs  # on a fake ledger: first delivery, redelivery, a failed effect that
                                # rolls the claim back, a rejected event
src/infrastructure/persistence/
  commission_consumer_store.rs  # the Postgres adapter: backbone_outbox::inbox::once and the effect on
                                # one transaction, committed after
```

Delivery is at least once, so a redelivery finds the claim and skips the effect, and a failed
effect rolls the claim back with it. The error follows the relay's rules: `Retry` becomes
`OutboxError::Publish` (the row stays pending), `Rejected` becomes `OutboxError::Exhausted` (the row
is marked dead, visible and re-emittable), and nothing is ever answered as `Ok` for a dropped
effect. The effect in the adapter is a function that rejects every delivery until you write it,
so an event is never claimed and dropped. `make` prints the remaining steps: write the effect, call
the consumer from the relay's publish closure, and run `backbone_outbox::outbox::migrate` for the
schema the adapter names. Needs `backbone-outbox`, `sqlx`, `async-trait`, `uuid` and `chrono`.

### Session-scoped tenancy: `--once-by <natural key>`

The inbox shape needs the claim and the effect in one transaction. A service that binds its org (or
tenant) scope on the database **session**, not inside one transaction, cannot give it: the claim
would commit apart from the effect, and a claim kept without its effect loses the event for good.
Such a consumer is made once-only by the effect instead: ONE statement that writes all of the
effect or none of it under a unique key, doing nothing when the key is there (an insert with
`ON CONFLICT DO NOTHING`, or a security-definer function that does the same). A redelivery then
writes nothing twice, and a half-written effect cannot exist.

`--once-by` picks that shape and must state the key, so the claim is never skipped without saying
what stands in for it. A value that states nothing (empty, `natural-key`, `todo`, `inbox`), spans
lines, or holds a quote, backslash, backtick or brace is refused. It goes into the docs of both
files and into `pub const ONCE_BY: &str` in the adapter, which `make check` reads as the mark that
replaces the inbox claim.

**Writes** (the first four are per consumer; the last three are shared by every consumer of the
crate, written once and left alone when they exist):
```
src/application/services/
  commission_consumer.rs        # CommissionConsumer and the CommissionEffect port: apply(&event) writes
                                # once by the key and answers Handled (Applied or Duplicate)
  commission_consumer_tests.rs  # on a fake table that holds the key: first delivery, redelivery, another
                                # event for the same key, different keys, a retry, a rejection
  delivery_error.rs             # DeliveryError (Retry or Rejected) and settle(): one answer for a row
  delivery_error_tests.rs       #   handed to several consumers; any retry keeps the row pending
src/infrastructure/persistence/
  commission_consumer_store.rs  # the Postgres adapter: ONCE_BY, fault() sorting a database failure into
                                # Retry or Rejected, and the effect (rejects every delivery until written)
  commission_consumer_store_tests.rs
  delivery_error_edge.rs        # From<DeliveryError> for OutboxError: Retry is Publish, Rejected is Exhausted
```

The consumer answers one outcome type for the whole crate. A crate that already has one names its
module with `--delivery-error` (or, once for the crate, a top-level `delivery_error:` key of
`metaphor.codegen.yaml`; the flag wins), and `make` then imports `DeliveryError` from it and writes
no `delivery_error.rs` or `delivery_error_edge.rs`. The module must hold `DeliveryError`, an enum with
`Retry(String)` and `Rejected(String)`, with the conversion to `OutboxError` the relay needs. A value
that is not a module path, or a `crate::` path naming no module of the crate, is refused. The
`--delivery-error` flag is only valid together with `--once-by`.

`make` prints the remaining steps: write the effect as one statement under the key (and add the
unique key to the table when it lacks one), call the consumer from the relay's publish closure and
return its error as `OutboxError::from(error)`, answer through `settle` when several consumers share
a row, and bind the org scope for a table behind row-level security. No inbox table is needed.
Use the shape only when the effect can be one all-or-none statement under a unique key; an effect
with side effects outside the database needs a claim that commits with it, and so the default shape
in a service that can give it one.

`make check` accepts the variant as it accepts the default: the consumer carries `retry_rejected`
through the shared `DeliveryError` (a `use` of that name), and its adapter carries `inbox_claim`
through a stated `const ONCE_BY: &str = "<key>"`. Neither passes by a name in prose or a comment.

---

## make aggregate

An aggregate root that is **handed** the id and the time: it reads no clock and no random source.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `name` | Yes | -- | Aggregate name (e.g., `Order`) |
| `-m`, `--module` | No | current crate | Target `libs/modules/<name>` crate |

```bash
metaphor-codegen make aggregate Order
```

**Writes:** `src/domain/aggregates/order.rs` (`Order` with private fields and getters,
`OrderError`, `OrderEvent`, `create(id, now)`, `delete(now)`, `restore(now)`, `take_events()`) and
`order_tests.rs`. Methods that stamp a time take `now: DateTime<Utc>`; the edge reads the clock.
It replaces the unused `aggregate/` template set, which read `Utc::now()` inside the aggregate and
mixed in `sqlx` and `anyhow`.

---

## make service

A pure domain service: it takes the facts it needs as arguments and returns a decision.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `name` | Yes | -- | Service name (e.g., `PaymentProcessor`) |
| `-m`, `--module` | No | current crate | Target `libs/modules/<name>` crate |

```bash
metaphor-codegen make service PricingCalculator
```

**Writes:** `src/domain/services/pricing_calculator.rs` (`PricingCalculator`,
`PricingCalculatorError`, a `check` method to replace with the rule) and
`pricing_calculator_tests.rs`. Use a domain service when logic spans several entities and belongs
to none of them. Loading the facts is the application layer's job.

---

## make event

A domain event: plain data about something that already happened.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `name` | Yes | -- | Event name, past tense (e.g., `PaymentCompleted`) |
| `-m`, `--module` | No | current crate | Target `libs/modules/<name>` crate |
| `-e`, `--entity` | No | `entity` | Entity the event is about |

```bash
metaphor-codegen make event PaymentCompleted --entity Payment
```

**Writes:** `src/domain/events/payment_completed.rs` (`PaymentCompleted` with `event_id`,
`occurred_at` and `payment_id`, `EVENT_TYPE`, and a constructor that takes the id and the time
from the caller) and `payment_completed_tests.rs`. No Protocol Buffer file is written any more.

---

## make test

Points to the test generator of the `metaphor-dev` plugin; it writes nothing.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `name` | Yes | -- | Test name or entity name |
| `-m`, `--module` | No | -- | Target `libs/modules/<name>` crate |
| `--type` | No | `unit` | `unit`, `integration` or `e2e` |

---

## make migration

A timestamped migration with an up and a down file.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `name` | Yes | -- | Migration name (e.g., `create_payments_table`) |
| `-m`, `--module` | No | current crate | Target `libs/modules/<name>` crate |
| `--create` | No | -- | Table name for a `CREATE TABLE` migration (`table` or `schema.table`) |
| `--table` | No | -- | Table name for an `ALTER TABLE` migration |
| `--rls` | No | -- | Fence the table with row-level security: `org`, `company` or `actor`. Needs `--create` or `--table` |

```bash
metaphor-codegen make migration create_payments_table --create payments
metaphor-codegen make migration add_email_to_users --table users
metaphor-codegen make migration backfill_status
metaphor-codegen make migration create_order_lines --create sales.order_lines --rls org
metaphor-codegen make migration fence_notes --table notes --rls actor
```

**Writes:** `migrations/<YYYYMMDDHHMMSS>_<name>.up.sql` and `.down.sql`. The `--create` variant
makes a table with `id`, `name`, `created_at`, `updated_at`, `deleted_at` and a partial index for
the live rows, and its down file drops them.

**With `--rls <fence>`** the table is fenced, with `ENABLE` **and** `FORCE ROW LEVEL SECURITY` and
one `FOR ALL` policy named `<table>_<fence>_isolation` whose `USING` and `WITH CHECK` are the same
expression, read from a request setting with `current_setting(..., true)` so a connection without
the setting sees and writes nothing:

| Fence | Column | Policy expression |
|-------|--------|-------------------|
| `org` | `org_unit_id` | `org_unit_id = ANY(string_to_array(current_setting('app.scope_unit_ids', true), ',')::uuid[])` |
| `company` | `company_id` | `company_id = NULLIF(current_setting('app.company_id', true), '')::uuid` |
| `actor` | `user_id` | `user_id = NULLIF(current_setting('app.actor', true), '')::uuid` |

With `--create` the new table gets the fence column (`NOT NULL`) and an index on it; the down file
drops the policy and the table. With `--table` the column must already exist (the migration does not
add it); the up file adds the index, `ENABLE`, `FORCE` and the policy, and the down file drops the
policy, runs `NO FORCE` and `DISABLE`, and drops the index. The down file turns security off, so
use `--table --rls` for a table that had none.

`make` runs no repository script. After writing a migration it prints the steps that apply: when
the crate keeps a `migrations.manifest` it names the script that regenerates it (for example
`scripts/gen-migration-manifest.sh`), and for a fenced table, when `scripts/rls_app_role.sql`
exists, it says to run it again as the database owner so the application role is granted the new
table.

> For entity-aware migrations with fields mapped to SQL types, use
> [`migration generate`](commands-migration.md#migration-generate).

---

## make value-object

A value object: a validated value, parsed once at the edge, with a typed error.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `name` | Yes | -- | Value object name (e.g., `Email`, `CartQuantity`) |
| `-m`, `--module` | No | current crate | Target `libs/modules/<name>` crate |

```bash
metaphor-codegen make value-object CartQuantity
```

**Writes:** `src/domain/value_objects/cart_quantity.rs` and `cart_quantity_tests.rs`. The type has a
**private** field and a `parse(&str) -> Result<Self, CartQuantityError>` constructor (also
`FromStr`). `CartQuantityError` is a hand-written enum with `Display`, `std::error::Error` and a
stable `code()` per variant. The template validates "trimmed, not empty, at most 255 characters";
replace those rules with the domain's, and add a variant and a code for each.

---

## make spec

A specification: one named business rule, testable on its own.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `name` | Yes | -- | Specification name (e.g., `PaymentIsValid`) |
| `-m`, `--module` | No | current crate | Target `libs/modules/<name>` crate |

```bash
metaphor-codegen make spec PaymentIsValid
```

**Writes:** `src/domain/specifications/payment_is_valid.rs` and `payment_is_valid_tests.rs`. The
rule asks a candidate for its facts through a small trait, so the specification depends on no
entity. Combine specifications with plain `&&`, `||` and `!`: the old `And`, `Or` and `Not` wrapper
types were removed because nothing used them.

---

## make state-spec-support

The test helper that loads a state machine from `schema/hooks` as data, so a test compares the
code's states and moves with the spec itself and never with a hand-copied table.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `-m`, `--module` | No | current crate | Target `libs/modules/<name>` crate |

```bash
metaphor-codegen make state-spec-support
```

**Writes:** `src/shared/state_spec_test_support.rs` and its tests, declared in `src/shared/mod.rs`
under `#[cfg(test)]`. `Machine::load("<file>.hook.yaml", "<Entity>", "<field>")` is the call
`metaphor schema spec-guard` counts as a machine's test, and its skeleton stubs call it. The loader
reads every machine shape the schema grammar accepts (a `state_machines:` list or a file's own
`states:` block; states as a list or a map; transitions as a list or a map keyed by verb; `from:` as
a state, a list, `null` or absent, spelled `*`), and checks the machine's bookkeeping before a test
trusts it. Beside it: `trigger_pairs(table, field)` reads the pairs the generated transition trigger
allows, and `migration_function(migration, "schema.name")` cuts a function's text from a migration,
for the rules only the database holds. **Next:** add `serde_yaml = "0.9"` under `[dev-dependencies]`
when the crate lacks it; `make` says so.

---

## make patterns

The pattern library: one Markdown page per `make` command, rendered from the command's own
templates, so a page cannot drift from what the command writes.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `--out` | Yes | -- | The folder the pages are written to (or compared with, under `--check`) |
| `--check` | No | `false` | Render in memory and exit non-zero, naming each page that is missing, differs, or has no pattern behind it |

```bash
metaphor-codegen make patterns --out docs/handbook/patterns          # write the pages
metaphor-codegen make patterns --out docs/handbook/patterns --check  # fail when a page is out of date
```

Each page holds, in order: the hand-written intro (`src/templates/make/<command>/PATTERN.md`,
embedded in the binary), the exact command line, every file the command writes rendered with the
sample names and shown as fenced code with its path as the caption, and the steps `make` prints
for you to take. A command with variants (a plain and a `--crud` handler, a migration with and
without `--rls`) shows each. `README.md` is the index: every pattern with its command and the
first sentence of its "Use it when".

An intro has a one-line title, "Use it when" and "Not when" (one short paragraph each), "The rules
it embodies" (cited by code, `NS01` to `NS12` or an ADR number, each linked to its text in the
handbook), and "The wrong version": a short snippet of the mistake the template prevents, with
the rule it breaks. Intros are product-neutral. Adding a command means adding its `PATTERN.md`
and a `Pattern` entry in `src/commands/make/patterns.rs`; a test fails when a command folder has
no intro.

The output is deterministic (fixed sample names, a fixed time for migrations, a fixed sample
crate for the commands that read the disk), so `--check` is exact. Wire it where the repository
runs its per-change checks.

## make snippets

Editor snippets for the small fragments `make` does not write: a piece of a file that exists already.
`make` writes whole files; a new refusal variant, one more rule in a hook file or one more guarded
route is a few lines inside one. `make snippets` renders those fragments as a VS Code
`metaphor.code-snippets` file. Each fragment is cut from the same template file `make` renders, so a
snippet cannot teach something the scaffold no longer writes; when a template changes, the snippet
changes with it, and a snippet whose lines have moved out of its template fails the command instead
of going stale.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `--out` | One of `--out` or `--vscode` | -- | The folder `metaphor.code-snippets` is written to (or compared with, under `--check`) |
| `--vscode` | One of `--out` or `--vscode` | `false` | Use the `.vscode` folder of the crate in the current directory, which VS Code reads for the workspace. Nothing is written into a crate unless this flag is given |
| `--check` | No | `false` | Render in memory and exit non-zero when the file is missing or differs from a fresh render |
| `--force` | No | `false` | Replace a snippets file that holds snippets this command did not write |

```bash
metaphor-codegen make snippets --vscode                              # the crate's .vscode/metaphor.code-snippets
metaphor-codegen make snippets --out <VS Code user snippets folder>  # for every project
metaphor-codegen make snippets --vscode --check                      # fail when the file is out of date
```

A file that is there already is replaced only when this command wrote it (every snippet's prefix
starts with `mk_`, and the file is plain JSON). A file with a snippet of your own in it, or one with
comments, is left as it is and the command says so; move your snippets to another file, or pass
`--force` to replace it. Re-running with nothing changed writes nothing.

### The snippets

Type the prefix in a Rust or YAML file and accept it; Tab moves through the tab stops, and a word that
repeats (a variant name, a file name) is filled in everywhere at once. The list is short on purpose:
each is a fragment the scaffolds write in every file of their kind, so people who write by hand type
it over and over, and none covers a whole file (that is `make`'s job).

| Prefix | Language | Writes | Where it goes |
|--------|----------|--------|---------------|
| `mk_refusal_variant` | Rust | A variant of a refusal enum with its doc line | The enum of a `*_refusal.rs` file; then its arms and its `ALL` entry |
| `mk_refusal_arm` | Rust | `Self::Variant => "text",` | `code()` (the stable code) and `message()` of the same file |
| `mk_hook_rule` | YAML | One rule: id, name, entity, `when` (a choice), assert, error code, `enforced_by`, justification | The `rules:` list of a `schema/hooks/*.hook.yaml` file |
| `mk_sibling_tests` | Rust | `#[cfg(test)] #[path = "<name>_tests.rs"] mod tests;` | The end of a source file whose tests live beside it |
| `mk_test_code` | Rust | A test that pins one refusal's stable code | A `*_tests.rs` file |
| `mk_ext_declaration` | Rust | `pub mod <file>;` and `pub use <file>::<Type>;` | A folder's `mod.ext.rs`, so the hand-written file is compiled |
| `mk_guarded_route` | Rust | One `.route(` wrapped in `guarded(...)`, the method as a choice | `routes()` of a handler; grant the permission it names to a role |
| `mk_once_by` | Rust | The documented `pub const ONCE_BY` of a natural-key consumer | The adapter file of a consumer made with `--once-by`; `make check` reads it |
| `mk_error_answer` | Rust | The block that answers through `error_response` and `error_response_with` | The refusal mapping of a handler, in a crate with a shared error helper |

The placeholder prose in `mk_hook_rule` (the assert sentence, the `enforced_by` pointer and the
justification) is the template's own, and has to be replaced: a rule whose `enforced_by` names no
function counts as not enforced. Likewise `mk_guarded_route` names a permission, and `schema doctor`
fails a route that guards with one the schema does not declare.

The placeholders of the templates (`{{NAME}}`) are tab stops (`${1:Name}`), the first value of a
choice is the default, and the snippets name no product. Run `make patterns` for whole-file pages.

---

---

## `make check`: new files carry their scaffold's marks

A scaffold only helps if new code starts from it. `make check` judges the files a branch ADDS (git's
`--diff-filter=A` against the merge base with `--base`, a move is not an add), so code that predates
the check is never touched. Each added hand-written file is sorted by its path and shape into a kind
a `make` command writes, and must carry the marks that command's template carries: a sibling test
file, a typed error with stable codes, the clock and new ids passed in, guarded routes, queries
through the fence helpers, a down migration and forced row-level security. `--help` prints the full
table of kinds, paths and marks. A consumer made with `make consumer --once-by` carries the marks of
its own shape: the shared `DeliveryError` for `retry_rejected`, and a stated natural key in
`const ONCE_BY` for `inbox_claim`.

| Argument | Required | Default | Description |
|----------|:--------:|---------|-------------|
| `--root` | No | the current directory | The crate root to judge |
| `--files` | No | -- | The gate's file list, `<path>\t<hand\|generated>` rows: a `.rs` file is judged only when its row says `hand`. Without it, a `.rs` file with a `Generated by metaphor-schema` banner, or under `src/` without a `user_owned` entry in `metaphor.codegen.yaml`, is skipped |
| `--base` | No | `origin/main` | The ref whose merge base with HEAD the branch is compared with; for `--history`, the ref whose merges are replayed |
| `--paths <file>...` | No | -- | Judge these files as if the branch added them, without git |
| `--history <days>` | No | -- | Replay the check over each first-parent commit of `--base` in the last days, each judged as a branch of its own; prints every finding and exits 0 (for tuning the check) |
| `--examples` | No | `false` | Judge the worked examples page instead (below) |
| `--see <page>` | No | this section | The page every `see:` line names, except for the examples page's own failures |
| `--extra-kind <kind>` | No | -- | A kind the examples page must also have a row for (repeatable) |

```bash
metaphor make check                                   # the files added since origin/main's merge base
metaphor make check --files files.tsv --see CLAUDE.md#the-rust-gate
metaphor make check --paths src/domain/services/price_quote.rs
metaphor make check --history 30                      # what the check would have said on each merge
metaphor make check --examples --extra-kind db_suite
```

A file departs from its scaffold only with a stated reason in its first 15 lines,
`// scaffold-departure: <why>` (`-- scaffold-departure: <why>` in SQL), 15 characters of reason at
least. A departing file is not judged, and every run lists it (`note scaffold-departure ...`) so a
reviewer sees it. An open route says why on or above its `.route(` with `// unguarded: <why>`.
Comments, strings and char literals are blanked before a Rust mark is read, so prose never counts.

Each failure names the file, its kind and the mark, then the command to start from; after the
failures of a mark come its `fix:` and `see:` lines, once per mark per run. Exit status: 0 every
added file carries its marks (or departs with a reason), 1 a mark is missing, 2 the check could not
run (no base ref, an unreadable file list, an unknown option). Through `metaphor make`, any non-zero
status of the plugin is reported as 1, and `metaphor` prints its own banner first; the plugin itself
prints no banner before the check's lines.

`--examples` reads the worked examples page (see "Worked examples" above): every kind the check
knows, and `repository_port`, `hook_rule`, `ext` and each `--extra-kind`, has a row; each named file
exists and carries every mark of its row's kind whatever its path (an example never departs), and a
`hook_rule` example `schema/hooks/<file>.hook.yaml#R0000` names a rule its file declares. A row may
say `none yet: <why>`; those rows are listed on every run. Its failures' `see:` line is the page's
first heading.

The check and the templates cannot drift: `tests/make_check.rs` plans every scaffold in-process,
proves each rendered file is sorted into its kind and carries every mark, and proves a hand-written
twin of each rendered file with one mark taken out fails that mark.

---

## Removed

- `make repository --database mongodb` and its template.
- The Protocol Buffer files `make value-object` and `make event` used to write
  (`proto/domain/...`). Domain shapes start from schema YAML, not from `.proto` files. The
  unused domain `.proto` templates for aggregates, entities and the legacy module scaffold are gone
  too. `module create` and `apps generate` clone their skeleton repositories and never read a local
  `.proto` template, so no `.proto` file is kept.

---

## Template placeholders

Templates are plain text with `{{PLACEHOLDER}}` markers, embedded in the binary. The placeholders
are filled from the name given:

| Placeholder | Example value |
|-------------|---------------|
| `{{COMMAND_NAME}}`, `{{QUERY_NAME}}`, `{{HANDLER_NAME}}`, `{{AGGREGATE_NAME}}`, `{{SERVICE_NAME}}`, `{{EVENT_NAME}}`, `{{VALUE_OBJECT_NAME}}`, `{{SPEC_NAME}}`, `{{ENTITY_NAME}}` | `CreatePayment` |
| the same with `_SNAKE` | `create_payment` |
| `{{COMMAND_DESCRIPTION}}`, `{{SERVICE_DESCRIPTION}}`, and the `_WORDS` forms | `create payment` |
| `{{COLLECTION}}` | `payments` (the table and route name) |
| `{{REPOSITORIES_MOD}}` | `repositories` or `repository`, as the crate names it |
| `{{TABLE_NAME}}`, `{{MIGRATION_NAME}}`, `{{MIGRATION_DESCRIPTION}}` | `payments`, `20260414120000_create_payments` |

## Best practices

1. **Run `make` from the crate root.** `--module` is only for the `libs/modules/<name>` layout.
2. **Use schema-first for entities.** Define them in YAML and generate; `make entity` only prints
   the steps.
3. **Name commands as actions and events in the past tense.** `CreatePayment`, `PaymentCompleted`.
4. **One command per action.** Prefer `CreatePayment` and `UpdatePaymentStatus` over `ManagePayment`.
5. **Replace the example rules.** Every template ships a placeholder rule (non-empty text, a
   `check` method); the tests beside it show how to prove the real one.

## See Also

- [Architecture & Concepts](architecture.md) -- DDD and Clean Architecture patterns
- [Module Commands](commands-module.md) -- Creating and managing modules
- [Migration Commands](commands-migration.md) -- Entity-aware migration generation
- [Template System](templates.md) -- Template internals and the conformance test

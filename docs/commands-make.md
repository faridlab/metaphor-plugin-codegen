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
naming. The defaults are the plural, hand-written folder names the house layout documents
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

```bash
metaphor-codegen make handler payment            # GET /payments/:id
metaphor-codegen make handler payment --crud     # the five operations
```

**Writes:** `src/presentation/http/payment_handler.rs` and `payment_handler_tests.rs` (both
variants write the same file name; running one after the other is refused as an overwrite).

Both variants answer refusals in one error shape, `{ "error": { "code", "message", "field"? } }`:
`400` for a request that is itself wrong (with the field), `404 not_found` for something outside
the caller's scope, `409` when the state of things refuses, `503` when the database cannot answer,
and `500` for anything else, with the detail logged and never shown. The handler defines its port
(`PaymentPort`) and error (`PaymentError`) beside it, to be moved to the application layer once the
service that implements the port exists. Routes use axum 0.7 path syntax (`/:id`). Every route
needs an authentication decision: layer the session middleware where the routes are mounted.

Needs `axum` 0.7, `async-trait`, `serde`, `serde_json`, `tracing` and `uuid`.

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
| `--create` | No | -- | Table name for a `CREATE TABLE` migration |
| `--table` | No | -- | Table name for an `ALTER TABLE` migration |

```bash
metaphor-codegen make migration create_payments_table --create payments
metaphor-codegen make migration add_email_to_users --table users
metaphor-codegen make migration backfill_status
```

**Writes:** `migrations/<YYYYMMDDHHMMSS>_<name>.up.sql` and `.down.sql`. The `--create` variant
makes a table with `id`, `name`, `created_at`, `updated_at`, `deleted_at` and a partial index for
the live rows, and its down file drops them. A table that holds one tenant's rows also needs its
owner column and a row-level-security policy; the template says so.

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

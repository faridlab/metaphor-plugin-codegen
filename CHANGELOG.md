# Changelog

All notable changes to `metaphor-codegen` are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.11.0] - 2026-12-17

### Added

- `make snippets (--out <dir> | --vscode) [--check] [--force]`: VS Code editor snippets for the small
  fragments inside a file that `make` does not write, rendered from the same template files `make`
  renders. It writes `metaphor.code-snippets` (`mk_`-prefixed snippets for a refusal variant and its
  arm, a hook rule, the sibling-tests declaration, a test that pins an error code, an extension
  declaration, a guarded route, a consumer's `ONCE_BY` natural key, and answering through the shared
  error helper). A fragment is a run of lines of a template, and its `{{PLACEHOLDER}}`s and sample
  words become tab stops and choices; a template that loses a fragment or one of its words fails the
  command instead of leaving a stale snippet. `--check` fails when the file is missing or differs
  from a fresh render.
- Safe to install: nothing is written into a crate unless `--vscode` is given (the crate's
  `.vscode` folder), and a snippets file with snippets this command did not write, or with comments,
  is never replaced unless `--force` is given.
- The patterns index that `make patterns` renders points to `make snippets`.

## [0.10.0] - 2026-12-17

### Added

- `make consumer --once-by <natural key>`: a consumer for a service that binds its tenancy scope on
  the database session, not inside one transaction. The inbox claim and the effect cannot share a
  transaction there, and a claim kept without its effect loses the event, so the consumer writes no
  inbox claim. The effect is once-only by its own natural key instead: one statement that writes all
  of it or none of it under a unique key and does nothing when the key is there. `--once-by` must
  state the key (the unique constraint, or the columns it covers), and a value that states nothing,
  such as `natural-key`, is refused. It writes a consumer over one `Effect` port (`apply` answers
  `Applied` or `Duplicate`) whose tests run on a fake table that holds the key, and an adapter whose
  `pub const ONCE_BY` carries the key. A database failure is sorted into `Retry` (the row stays
  pending) or `Rejected` (the row is marked dead), and nothing is answered as success for a dropped
  effect. The default `make consumer` is unchanged.
- The variant answers one `DeliveryError` (`Retry` or `Rejected`) shared by every consumer of the
  crate, with `settle` to merge the answers of several consumers handed one outbox row and a
  conversion into the relay's `OutboxError`. `make` writes it once and leaves an existing one alone.
  `--delivery-error <module path>`, or a top-level `delivery_error:` key in `metaphor.codegen.yaml`
  (the flag wins), names a module that already holds it, and `make` then imports it and writes none.
  The module path is checked the way `--error-helper` is.
- `make check` accepts a natural-key consumer: its error mark is carried by a `use` of the shared
  `DeliveryError`, and its adapter's inbox-claim mark by a stated `const ONCE_BY: &str = "<key>"`
  (not a commented one, not an empty one).
- The consumer pattern page shows both shapes, and the conformance test renders the variant with
  and without a named outcome module, holds it to no inbox claim, no transaction of its own, no
  error enum of its own and the stated key in the adapter, and proves a hand-written twin of each
  way of skipping the key fails.

## [0.9.0] - 2026-12-17

### Added

- `make handler --error-helper <module path>`: the handler answers refusals through the crate's
  shared error helper (`error_response` and `error_response_with` from that module) and writes no
  error body of its own. The same path can be set once for the crate with a top-level
  `error_helper:` key in `metaphor.codegen.yaml`; the flag wins over it. Without either, the
  handler keeps a private `error_body` as before, so a crate with no such module still gets a
  working handler. A value that is not a module path, or a `crate::` path naming no module of the
  crate, is refused. A service that counts private error functions and hand-built error bodies
  outside its helper no longer fails on a freshly scaffolded handler. The conformance test renders
  both handler variants with and without the option and holds the helper variant to no private
  error function and no hand-built error body.

### Changed

- The handler templates map an error to `(status, code, message, field)` first and answer in one
  place, instead of calling `error_body` from every arm. The answers are unchanged.

## [0.8.0] - 2026-12-16

### Added

- `make check`: the files a branch adds (against the merge base with `--base`, default
  `origin/main`) must carry the marks of the scaffold that writes their kind: flow services,
  consumers and their stores, handlers, repository adapters, refusals, value objects, domain
  services, aggregates and migrations (sibling tests, typed errors with codes, the clock and ids
  passed in, guarded routes, fenced queries, a down file and forced row-level security). A file
  departs only with `// scaffold-departure: <why>` at its top, listed on every run. `--files` takes
  a gate's hand/generated list, `--paths` names the files, `--history <days>` replays past merges,
  `--examples` judges the crate's worked examples page (`--extra-kind` adds a kind it must list),
  and `--see` sets the page every `fix:` / `see:` pair names. Exit status 0, 1 (a mark missing) or
  2 (could not run). `tests/make_check.rs` renders every template in-process and proves each
  rendered file passes and a twin without each mark fails, so the check and the templates cannot
  drift. See "`make check`" in `docs/commands-make.md`.

## [0.7.0] - 2026-12-16

### Added

- After its steps, `make` prints `example <path> (<kind>): <why>` for each worked example the crate files
  for the command: the rows of `docs/patterns/examples.md` (or the page a top-level `pattern_examples:` key
  in `metaphor.codegen.yaml` names) whose `Start from` cell names `` `metaphor make <command>` `` and whose
  `Example` cell opens with a backticked path. A crate with no page prints nothing. See "Worked examples"
  in `docs/commands-make.md`.

## [0.6.0] - 2026-12-16

### Added

- `make state-spec-support`: the test helper that loads a state machine from `schema/hooks` as data,
  written to `src/shared/state_spec_test_support.rs` with its tests and declared under `#[cfg(test)]`.
  `Machine::load("<file>.hook.yaml", "<Entity>", "<field>")` is the call `metaphor schema spec-guard`
  counts as a machine's test. The loader reads every machine shape the schema grammar accepts (a
  `state_machines:` list or a file's own `states:` block, states as a list or a map with an
  `initial: true` mark, transitions as a list or a map keyed by verb, `from:` as a state, a list,
  `null` or absent) and checks the machine's bookkeeping first. `trigger_pairs(table, field)` reads
  the pairs a generated transition trigger allows, one field at a time, moves from any state
  included; `migration_function(migration, "schema.name")` cuts a function from a migration by its
  own dollar quote. `make` asks for `serde_yaml` under `[dev-dependencies]` when the crate lacks it.

### Changed

- The template conformance test counts a `*_test_support.rs` file that `make` declares under
  `#[cfg(test)]` as test code: a panic is how test support fails the test that called it.

## [0.5.0] - 2026-12-12

### Added

- `make patterns --out <dir> [--check]`: one Markdown page per make command, rendered from the command's
  own templates (the intro, the command line, every file it writes with sample names, and the steps
  `make` prints), and a `README.md` index. `--check` renders in memory and fails, naming each page
  that is missing, differs or has no pattern behind it, so a page cannot drift from its template.
  Output is deterministic.
- Each command's templates have a `PATTERN.md` intro: when to use it and when not, the house rules it
  embodies (cited by code with a link to the handbook), and the wrong version it prevents. A test
  fails when a command has no intro, or an intro lacks a part or names a product.

## [0.4.0] - 2026-12-12

### Changed

- Generated routes are guarded and fail closed. `make handler` (plain and `--crud`) and `make flow`
  wrap every `.route(` in `backbone_core::http::guarded(route, "<resource>:<action>")`: a request
  with no session is refused 401 and one without the permission 403, before the handler runs, so a
  route is unreachable until its permission is granted. The permissions follow the house convention
  `<entity>:<action>` (`read` for a GET, `create`, `update`, `delete`, or the flow's verb), and
  `make` prints which to grant. `metaphor schema doctor` recognises the guard, so a fresh flow needs
  no hand-written marker; `make` never emits `// unguarded:`, which stays a deliberate hand act. The
  handler tests prove each route answers 401 without a session. The handlers now need
  `backbone-core`, and their tests need `tower` with its `util` feature.
- The permissions a handler or flow guards with are declared for you under `authorization:
  permissions:` in `schema/models/index.model.yaml` (a line-based edit; an existing resource gains
  only the missing actions), because `schema doctor` reports a guard that names a permission the
  vocabulary does not hold. Without that index, `make` says to declare them.

### Added

- `make flow <name> --entity <Entity> [--verb <verb>]`: a hand-written flow in four layers, cut
  from a reviewed production flow: the refusal and the pure rules (`src/domain/entities`), a
  repository port, a Postgres adapter on the org-fenced helpers, a service over `Arc<dyn Port>`,
  and a handler that maps a refusal to 400, 404, 409 or 503 with stable codes, each with its
  sibling tests. It prints the line that mounts the routes instead of editing a router.
- `make refusal <Name>`: a refusal enum with `code()`, `message()` and `is_bad_input()`, and tests.
- `make hook-rule <file-stem> --id <R..> --name <snake_sentence> --error-code <code>
  [--entity] [--when]`: appends a rule to `schema/hooks/<stem>.hook.yaml` (creating it, and adding
  it to the index imports, when missing) with a line-based edit that keeps the file as it was.
  It refuses a duplicate id across all hook files and a name that is not a snake case sentence.
  The `assert`, `enforced_by` and `justification` are placeholders to replace; the rule ratchet
  fails until they are.
- `make ext <path>`: the hand-code extension file beside a generated file (ADR-0031): `mod.ext.rs`,
  `lib.ext.rs` (or `src/mod.ext.rs` with `--declarations`) or `<name>.ext.rs`. It refuses a file
  without the generator banner and never edits the generated file.
- `make migration --rls <org|company|actor>` with `--create <table>` or `--table <table>`: an up and
  down pair with `ENABLE` and `FORCE ROW LEVEL SECURITY` and the house `FOR ALL` policy for the
  chosen fence, `schema.table` accepted. It prints the steps to regenerate `migrations.manifest`
  and to re-run the role grants, and runs no script.
- `make consumer <name> --event <Event>`: an idempotent consumer that claims the event with
  `backbone_outbox::inbox::once` and applies the effect in one transaction, with a typed error that
  separates a retry from a rejection, a Postgres adapter and tests on a fake ledger.
- A file `make` writes under `schema/` (a hook file) is not added to `user_owned`: the schema
  tool reads those and never overwrites them.
- A folder whose `mod.rs` is generated and has no `mod.ext.rs` hook (a crate's bare `event/` folder, say)
  is no longer chosen for new hand code: `make` prefers the hand-written plural (`events/`), which it
  declares in the parent's `mod.ext.rs`, so the new file is part of the crate without a regeneration.
- `tests/template_conformance.rs` also checks the YAML and SQL output (required keys, snake case
  rule names, matching up and down objects, `ENABLE` and `FORCE` for a fenced table), and
  `tests/template_compile.rs` builds the flow, refusal and consumer output too.

## [0.3.1] - 2026-12-12

### Fixed

- `make` output no longer fails the schema tool's `undeclared` audit in a crate with generated code.
  When the crate root has a `metaphor.codegen.yaml` with a `user_owned:` list, every new hand-written
  file `make` writes (and any module file it creates) is appended to the list as an exact path, in
  the list's own indent and quote style, leaving the rest of the file untouched. Paths the list
  already covers by a glob (such as `src/**/*_tests.rs`) are not added again; an inline list is not
  edited and the entries are printed instead.
- The default folders are the plural names the house layout documents: `value_objects`,
  `events`, `specifications` and `aggregates` (it was `value_object`, `event`, `specification`,
  `aggregate`). A folder the crate already has still wins.
- A new folder is declared in its parent's module file without a manual step: in `mod.ext.rs` when the
  parent has one, otherwise in `mod.rs`. A module file that carries a generator banner is never
  edited: when it has `include!("mod.ext.rs")` a `mod.ext.rs` is created, otherwise the line to add is
  printed.

## [0.3.0] - 2026-12-12

### Fixed

- `metaphor make` works in a single-crate repository. It used to look for `libs/modules/<module>`
  and for template files under `crates/metaphor-cli/src/templates/make`, and failed with "Module
  not found" or "Template not found" everywhere else. It now scaffolds into the crate in the
  current directory (a `Cargo.toml` with a `[package]`), or into `libs/modules/<module>` when that
  exists; `--module` is optional, and a missing crate is a clear error. The templates are embedded
  in the binary, so no template files are read at runtime.

### Changed

- `make` never overwrites a file: when any target exists it stops before writing and lists them.
  A new file is added to the folder's `mod.ext.rs` when the folder has one (so a crate whose
  `mod.rs` is generated is not edited), otherwise to `mod.rs`. A folder the crate already has
  (`repositories` or `repository`, `services` or `service`, ...) is used in place of the default.
- The templates follow the house Rust rules, and each one ships its tests in a sibling
  `<name>_tests.rs` file that `make` also writes:
  - `value-object`: a private field, `parse` returning `Result<Self, NameError>`, and a
    hand-written error enum with `Display`, `std::error::Error` and a stable `code()`, instead of
    `anyhow` and an inline test module.
  - `command`, `query`, `service`, `spec`: typed errors, ports instead of canned success answers,
    validated paging, doc comments on every public item; the service is pure; the specification
    drops the unused `And`, `Or` and `Not` wrapper types.
  - `event`: `new` takes `event_id` and `occurred_at` from the caller instead of reading the clock,
    and the `anyhow` handler trait is gone.
  - `repository`: the port returns the house `RepoResult` and the implementation
    (`<name>_repository.rs`, `<Name>RepositoryImpl`) runs every query through the org-fenced
    helpers of `backbone_orm::org_scope`. The shared `repository_error.rs` and
    `repository_error_edge.rs` are written when missing.
  - `handler`: one error shape with a stable code (400 bad input, 404 outside the caller's scope,
    409 refusing state, 503, 500 with the detail logged only) over an application port, instead of
    canned data.
  - `migration --create`: only the columns the repository template reads, with a partial index.
- Unit tests for name handling and for folder, registration and overwrite behaviour, and
  `tests/template_conformance.rs`, which renders every command and fails when a template teaches a
  rule violation (about two seconds). `tests/template_compile.rs` is an ignored test for the
  weekly run: it builds all generated code against the released Backbone crates and runs clippy
  (pedantic) and the generated tests.

### Added

- `make aggregate <Name>`: an aggregate root that is handed its id and the time (`now`) instead of
  reading the clock, with a typed error, recorded events and tests. It replaces the unused
  `src/templates/aggregate/` set, which read `Utc::now()` inside the aggregate.

### Removed

- The MongoDB repository template; `make repository --database` accepts only `postgres`.
- Every domain `.proto` template: the Protocol Buffer files `make value-object` and `make event`
  wrote, and the unused `aggregate/`, `entity/` and legacy `module/proto/domain` templates.
  `module create` and `apps generate` clone their skeleton repositories and never read these, so no
  `.proto` template is kept.

## [0.2.6]

### Changed

- `metaphor module create <name>` creates `backbone-<name>`: the crate, its directory and its
  repository carry the `backbone-` prefix every published module has, so a release never
  claims a generic crate name on crates.io. A name that already has the prefix is kept, and a
  name cargo would reject (uppercase, `_`, a leading digit, a trailing `-`) is refused.
- `metaphor apps generate` starts the new app at version `0.1.0` instead of the skeleton's
  version, and its next steps say to commit `Cargo.lock`, which the app's pin probe checks.

## [0.2.4]

### Added

- A workspace can declare SQL to run after every migration apply, under
  `migrations.post_apply` in `metaphor.yaml`. Paths resolve against the
  workspace root and run as the role that applied the migrations — the role
  that owns the new objects and can therefore grant on them. Both
  `metaphor migration run` and `metaphor migration run-all` honour it; the
  sweep runs the scripts once at the end rather than once per module.

  This closes a silent failure. A migration that creates a schema grants
  nothing on it, and the application connects as a different role, so a newly
  created schema stayed invisible to the running service until someone
  remembered to re-run the project's grant script by hand. Forgetting produced
  no signal at migrate time and surfaced later as `permission denied for
  schema ...` from the service.

  A declared script that is missing, or that fails, fails the command. A typo
  that silently did nothing would restore exactly the silence the hook removes.
  The scripts run even when some module failed to migrate, because the schemas
  that did land still need their grants.

### Fixed

- The `utils` doc examples compile. They imported from `metaphor_cli`, a crate
  name this library does not have, so all three doctests failed; the library
  target is `metaphor_codegen`.

## [0.2.3]

### Fixed

- `metaphor routes` finds the CRUD handlers again. The pattern matching
  `BackboneCrudHandler::<..>::routes(service, "/base")` did not allow the
  trailing comma rustfmt writes on every multi-line call, which is how all 511
  call sites across the module estate are formatted — so the inventory silently
  reported none of them. On one module the route count goes from 14 to 134.
- The two `sanitize_db_url` expectations describe the function as it is. They
  were written against an older implementation that parsed and reassembled the
  URL, dropping a default port; the current one redacts the password and leaves
  everything else byte for byte. Keeping the port matters here, where 5432 and
  5433 are different databases.

## [0.2.2]

### Fixed

- `migration run-all` no longer depends on alphabetical luck. Modules were applied
  in name order, which is not migration order: a module's migrations can need
  database objects another module creates, and nothing in the manifest says so —
  an accounting module's audit triggers call a function an auditlog module owns,
  and auditlog sorts after it. On any database where the dependency had not been
  applied yet, the earlier module simply failed. The sweep now runs what is
  pending and retries whatever failed for as long as the previous pass moved
  something forward, so a module blocked only by a sibling is applied once that
  sibling has run. When a pass advances nothing, the remaining failures are
  reported and the command exits non-zero. Retrying is safe because applied
  migrations are recorded and skipped. The summary names any module that needed a
  retry, which is how an undeclared dependency becomes visible.
- A project whose `migrations/` holds no SQL of its own — only a `manual/`
  directory, for instance — is now skipped instead of counted as a failure, so a
  sweep no longer reports an error that no action could clear.
- The crate's unit tests compile again. A helper moved to `crate::utils` without
  the test module's import following it, and because that broke the whole test
  binary, every test in the crate stopped running rather than one failing
  visibly.


## [0.2.0]

### Changed
- `apps generate` now clones the `backbone-application` skeleton from GitHub and stamps the app name
  in, instead of expanding local Handlebars templates. The skeleton repo is the single source of
  truth for runnable app/service structure, so generated apps stay in lockstep with it. Requires
  `git` on PATH and network access; fails offline.

### Removed
- The Handlebars template engine and its helpers (`pascal_case`, `snake_case`, …) are gone from the
  app generator, along with the `src/templates/app/` template tree and the automatic
  workspace-`Cargo.toml` member insertion. Register the generated app in `metaphor.yaml` yourself.

## [0.1.9]

### Added
- `migration run-all --target <env>` routes migrations to `metaphor deploy migrate <env>`, running
  them **remotely** on that env's stack over SSH with a production confirmation gate. Add `--yes` to
  skip the gate in CI. Without `--target`, `run-all` behaves as before and runs against the local
  database.

## [0.1.8]

### Changed
- `module` scaffolding now clones the `backbone-module` skeleton instead of expanding local
  templates, so generated modules stay in lockstep with the canonical skeleton.

## [0.1.7]

### Fixed
- Migration discovery prefers a module's top-level `migrations/` directory over the legacy
  `migrations/postgres/` subfolder.

## [0.1.6]

### Added
- `routes` command lists the application's HTTP routes, now wired into the CLI.

## [0.1.5]

### Fixed
- Seed paths are resolved via the `metaphor.yaml` workspace manifest rather than assumed layout.

## [0.1.4]

### Added
- `.env` is auto-loaded from the current working directory at startup.

### Changed
- Database configuration prefers `config/application.yml` over the `apps/metaphor` fallback.

## [0.1.1] - [0.1.3]

### Added
- Modules are discovered via the `metaphor.yaml` workspace manifest.

[Unreleased]: #unreleased
[0.5.0]: #050
[0.4.0]: #040
[0.3.1]: #031
[0.3.0]: #030
[0.2.0]: #020
[0.1.9]: #019
[0.1.8]: #018
[0.1.7]: #017
[0.1.6]: #016
[0.1.5]: #015
[0.1.4]: #014
[0.1.1]: #011---013

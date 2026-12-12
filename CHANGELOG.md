# Changelog

All notable changes to `metaphor-codegen` are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
[0.3.0]: #030
[0.2.0]: #020
[0.1.9]: #019
[0.1.8]: #018
[0.1.7]: #017
[0.1.6]: #016
[0.1.5]: #015
[0.1.4]: #014
[0.1.1]: #011---013

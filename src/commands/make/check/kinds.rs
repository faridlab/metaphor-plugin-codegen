//! The kinds of file `make` writes, the marks each kind carries, and what to print when one is
//! missing. Each table is a `match`, so a kind, mark or failure without its text does not compile.

/// A shape `make` writes, by the path and shape of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    FlowService,
    Consumer,
    ConsumerStore,
    Handler,
    RepositoryAdapter,
    Refusal,
    ValueObject,
    DomainService,
    Aggregate,
    Migration,
}

/// Something a scaffold writes into every file of its kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Mark {
    Tests,
    TypedError,
    RefusalCodes,
    RetryRejected,
    EdgeInputs,
    GuardedRoutes,
    InboxClaim,
    Fenced,
    DownFile,
    RlsSet,
    RlsApplies,
}

/// Every way the check can fail; each has one `fix:` sentence and one `see:` page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Failure {
    /// A file lacks a mark of its kind.
    Mark(Mark),
    /// git or a file could not be read, so nothing was judged.
    CouldNotRun,
    /// An option the command does not take.
    Usage,
    ExamplesPageMissing,
    ExampleRowMissing,
    ExampleKindUnknown,
    ExampleMissing,
    ExampleMarks,
    ExampleRuleMissing,
}

impl Kind {
    /// Every kind, in the order the help table lists them.
    pub const ALL: [Kind; 10] = [
        Kind::FlowService,
        Kind::Consumer,
        Kind::ConsumerStore,
        Kind::Handler,
        Kind::RepositoryAdapter,
        Kind::Refusal,
        Kind::ValueObject,
        Kind::DomainService,
        Kind::Aggregate,
        Kind::Migration,
    ];

    /// The kind's name, as output and the examples page spell it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Kind::FlowService => "flow_service",
            Kind::Consumer => "consumer",
            Kind::ConsumerStore => "consumer_store",
            Kind::Handler => "handler",
            Kind::RepositoryAdapter => "repository_adapter",
            Kind::Refusal => "refusal",
            Kind::ValueObject => "value_object",
            Kind::DomainService => "domain_service",
            Kind::Aggregate => "aggregate",
            Kind::Migration => "migration",
        }
    }

    /// The kind called `name`, if there is one.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.name() == name)
    }

    /// The marks every file of the kind carries, in the order they are reported.
    #[must_use]
    pub fn marks(self) -> &'static [Mark] {
        match self {
            Kind::FlowService | Kind::DomainService => {
                &[Mark::Tests, Mark::TypedError, Mark::EdgeInputs]
            }
            Kind::Consumer => &[Mark::Tests, Mark::RetryRejected, Mark::EdgeInputs],
            Kind::ConsumerStore => &[Mark::InboxClaim],
            Kind::Handler => &[Mark::Tests, Mark::GuardedRoutes],
            Kind::RepositoryAdapter => &[Mark::Fenced],
            Kind::Refusal => &[Mark::Tests, Mark::RefusalCodes],
            Kind::ValueObject => &[Mark::Tests, Mark::RefusalCodes, Mark::EdgeInputs],
            Kind::Aggregate => &[Mark::Tests, Mark::EdgeInputs],
            Kind::Migration => &[Mark::DownFile, Mark::RlsSet, Mark::RlsApplies],
        }
    }

    /// The command that writes the kind.
    #[must_use]
    pub fn command(self) -> &'static str {
        match self {
            Kind::FlowService => "metaphor make flow <name> --entity <E> --verb <v>",
            Kind::Consumer | Kind::ConsumerStore => {
                "metaphor make consumer <name> --event <E> [--once-by <natural key>]"
            }
            Kind::Handler => "metaphor make handler <name>",
            Kind::RepositoryAdapter => "metaphor make repository <Entity>",
            Kind::Refusal => "metaphor make refusal <name>",
            Kind::ValueObject => "metaphor make value-object <Name>",
            Kind::DomainService => "metaphor make service <Name>",
            Kind::Aggregate => "metaphor make aggregate <Name>",
            Kind::Migration => {
                "metaphor make migration <name> --create <t> [--rls org|company|actor]"
            }
        }
    }
}

impl Mark {
    /// Every mark.
    pub const ALL: [Mark; 11] = [
        Mark::Tests,
        Mark::TypedError,
        Mark::RefusalCodes,
        Mark::RetryRejected,
        Mark::EdgeInputs,
        Mark::GuardedRoutes,
        Mark::InboxClaim,
        Mark::Fenced,
        Mark::DownFile,
        Mark::RlsSet,
        Mark::RlsApplies,
    ];

    /// The mark's name, as output spells it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Mark::Tests => "tests",
            Mark::TypedError => "typed_error",
            Mark::RefusalCodes => "refusal_codes",
            Mark::RetryRejected => "retry_rejected",
            Mark::EdgeInputs => "edge_inputs",
            Mark::GuardedRoutes => "guarded_routes",
            Mark::InboxClaim => "inbox_claim",
            Mark::Fenced => "fenced",
            Mark::DownFile => "down_file",
            Mark::RlsSet => "rls_set",
            Mark::RlsApplies => "rls_applies",
        }
    }

    /// The short hint printed on the failure line itself.
    #[must_use]
    pub fn hint(self) -> &'static str {
        match self {
            Mark::Tests => "declare `#[cfg(test)] #[path = \"<stem>_tests.rs\"] mod tests;` and add that sibling file",
            Mark::TypedError => "declare the file's own error enum (`<Name>Error` / `<Name>Refusal`), never anyhow",
            Mark::RefusalCodes => "an error/refusal enum with `fn code(self) -> &'static str` and an Error impl",
            Mark::RetryRejected => "the consumer's error has `Retry` and `Rejected` (its own enum, or the shared `DeliveryError`), so the relay can tell them apart",
            Mark::EdgeInputs => "take `now` and new ids as arguments; the edge reads the clock and mints ids",
            Mark::GuardedRoutes => "wrap the handler in `guarded(.., \"<resource>:<action>\")`, or `// unguarded: <why>`",
            Mark::InboxClaim => "claim the event with `inbox::once(` on the delivery's transaction, or state the natural key with `const ONCE_BY`",
            Mark::Fenced => "query through the fence helpers (`fetch_optional_row_scoped` and kin), never the bare pool",
            Mark::DownFile => "add the `<stem>.down.sql` that undoes the migration",
            Mark::RlsSet => "ENABLE + FORCE row-level security, a policy with USING and WITH CHECK, and drop it in down",
            Mark::RlsApplies => "fence the table: `metaphor make migration <name> --create <t> --rls org|company`",
        }
    }
}

impl Failure {
    /// Whether the failure is about the worked examples page (its `see:` is that page).
    #[must_use]
    pub fn is_example(self) -> bool {
        matches!(
            self,
            Failure::ExamplesPageMissing
                | Failure::ExampleRowMissing
                | Failure::ExampleKindUnknown
                | Failure::ExampleMissing
                | Failure::ExampleMarks
                | Failure::ExampleRuleMissing
        )
    }

    /// The `fix:` sentence; `page` is the examples page the crate uses.
    #[must_use]
    pub fn fix(self, page: &str) -> String {
        match self {
            Failure::Mark(mark) => mark_fix(mark).to_string(),
            Failure::CouldNotRun => "run it in a clone that has the base ref (`git fetch origin main`, or pass \
                `--base <ref>`), or name the files with `--paths <file>...`"
                .to_string(),
            Failure::Usage => {
                "run `metaphor make check --help` and pass only the options it lists".to_string()
            }
            Failure::ExamplesPageMissing => format!(
                "restore {page} (`git checkout origin/main -- {page}`); it holds one row per kind: \
                 | kind | start from | `example path` | why |"
            ),
            Failure::ExampleRowMissing => format!(
                "add a row for the kind to {page}: a real file of that kind that carries every mark, \
                 or `none yet: <why>` while the crate has none"
            ),
            Failure::ExampleKindUnknown => "name the row with a kind the check knows (the kinds in \
                `metaphor make check --help`, repository_port, hook_rule, ext, or one given with \
                `--extra-kind`), or remove the row"
                .to_string(),
            Failure::ExampleMissing => "the example file moved or was deleted: point the row at its new path, \
                or at another real file of the same kind that carries every mark"
                .to_string(),
            Failure::ExampleMarks => "give the example back the marks it lost (the lines above name them), or \
                point the row at another file of the kind that carries every mark; an example never \
                departs from its scaffold"
                .to_string(),
            Failure::ExampleRuleMissing => "point the hook_rule row at a rule id its hook file declares \
                (`- id: R0000`), written `schema/hooks/<file>.hook.yaml#R0000`"
                .to_string(),
        }
    }
}

fn mark_fix(mark: Mark) -> &'static str {
    match mark {
        Mark::Tests => "add the sibling file <stem>_tests.rs and declare it from the source file with \
            `#[cfg(test)] #[path = \"<stem>_tests.rs\"] mod tests;` (never an inline `mod tests { .. }`)",
        Mark::TypedError => "drop anyhow and bare String errors: return a named error enum (`<Name>Error` or \
            `<Name>Refusal`, with thiserror) that the caller can match on",
        Mark::RefusalCodes => "give the error or refusal enum `fn code(self) -> &'static str` (the stable wire \
            code) and an `Error` impl, and drop anyhow",
        Mark::RetryRejected => "give the consumer's error enum a `Retry` variant (stays pending) and a \
            `Rejected` variant (dead) so the relay can tell them apart",
        Mark::EdgeInputs => "take `now` and any new id as arguments, and read the clock or mint the id at the \
            edge (src/bootstrap or the caller), not inside this file",
        Mark::GuardedRoutes => "wrap each handler in `guarded(.., \"<resource>:<action>\")`, or write \
            `// unguarded: <why, 15 characters at least>` on or above the `.route(`",
        Mark::InboxClaim => {
            "claim the event with `inbox::once(` on the delivery's transaction, before the effect runs; \
            where the tenancy scope is bound per session so a claim cannot share the effect's \
            transaction, write the consumer with `--once-by <natural key>`, which states the key in \
            `const ONCE_BY`"
        }
        Mark::Fenced => "run every query through the fence helpers (`fetch_optional_row_scoped`, \
            `bind_org_scope_on`, `with_org_request_scope*`) instead of the bare pool",
        Mark::DownFile => {
            "add the `<stem>.down.sql` beside the up file, undoing everything the up file does"
        }
        Mark::RlsSet => "ENABLE and FORCE row-level security on the table and undo it in the down file \
            (drop the policy or the table, or disable the security); `metaphor make migration` writes \
            the pair",
        Mark::RlsApplies => "fence the table: render it with `metaphor make migration <name> --create <t> \
            --rls org|company`, or close it with `REVOKE ALL ON <t> FROM <role>`",
    }
}

/// The page every failure that is not about the examples page points to, when `--see` is not
/// given.
pub const DEFAULT_SEE: &str = "https://github.com/faridlab/metaphor-plugin-codegen/blob/main/docs/commands-make.md#make-check-new-files-carry-their-scaffolds-marks";

/// The kinds and marks, printed after `--help`.
pub const HELP_TABLE: &str = "\
Only files ADDED since the merge base with --base are judged (`git diff --diff-filter=A`, renames
excluded), so code that predates the check is never touched. Each added hand-written file is sorted
by its path and shape into a kind the scaffold writes, and must carry that kind's marks:

  kind                path and shape                                   marks
  flow_service        src/application/**/*_service.rs                  tests, typed_error, edge_inputs
  consumer            src/application/**/*_consumer.rs                 tests, retry_rejected, edge_inputs
  consumer_store      src/infrastructure/**/*_consumer_store.rs        inbox_claim
  handler             src/presentation/**/*_handler.rs                 tests, guarded_routes
  repository_adapter  src/infrastructure/**/*_repository.rs            fenced
  refusal             src/domain/**/*_refusal.rs                       tests, refusal_codes
  value_object        src/domain/value_objects/*.rs, or a domain file  tests, refusal_codes, edge_inputs
                      whose newtype is named after it with a
                      `pub fn parse(..) -> Result<Self, _>`
  domain_service      src/domain/services/*.rs that declares no trait  tests, typed_error, edge_inputs
                      (a file with a trait there is a port)
  aggregate           src/domain/aggregates/*.rs                       tests, edge_inputs
  migration           migrations/*.up.sql                              down_file, rls_set, rls_applies

  tests           `#[cfg(test)] #[path = \"<stem>_tests.rs\"] mod tests;` and that sibling file exists
  typed_error     no `anyhow`, and what the file returns fails with a named type the caller can
                  match on (`<Name>Error`, `<Name>Refusal`, `RepoResult`), its own or a shared one
  refusal_codes   an `enum <Name>Refusal` / `enum <Name>Error` with `fn code(self) -> &'static str`
                  (the stable code on the wire) and an `Error` impl; no `anyhow`
  retry_rejected  the consumer's error tells the relay `Retry` (stays pending) from `Rejected` (dead):
                  its own `enum <Name>Error`, or the crate's shared `DeliveryError`
  edge_inputs     the clock and new ids come in as arguments: no `Utc::now()`, `Local::now()`,
                  `SystemTime::now()`, `Uuid::new_v4()`, `Uuid::now_v7()` or `Uuid::new_v7(` inside
  guarded_routes  every `.route(` wraps its handler in `guarded(..)` (or is a `*routes_guarded(` CRUD
                  mount), or says why it is open with `// unguarded: <why>` on or above it
  inbox_claim     the delivery claims the event with `inbox::once(` in the effect's transaction, or,
                  for a service whose tenancy scope is bound per session, states the natural key
                  that makes the effect once-only: `const ONCE_BY: &str = \"<key>\"` (make consumer
                  --once-by)
  fenced          no query on the bare pool (`.fetch_one(&self.pool)` and kin): every query rides
                  the fence helpers (`*_scoped`, `bind_org_scope_on`, `with_org_request_scope*`).
                  A bare-pool query whose SQL only calls schema-qualified functions (a SECURITY
                  DEFINER that holds the fence itself) and reads no table directly is not counted
  down_file       the `<stem>.down.sql` beside it
  rls_set         a table whose row-level security is enabled is also FORCEd (the owner obeys the
                  fence too), and the down file undoes it (drops the policy or the table, or
                  disables the security); a table with no policy is closed, which is allowed
  rls_applies     a created table with a fence column (`org_unit_id`, `company_id`) is fenced
                  (`metaphor make migration <name> --create <t> --rls org|company`), or closed to the
                  application role with `REVOKE ALL ON <t> FROM <role>`; a migration that enables
                  the security through `EXECUTE format(..)` is taken as fencing its tables

A file departs from its scaffold only with a stated reason in its first 15 lines:
`// scaffold-departure: <why>` (`-- scaffold-departure: <why>` in SQL), 15 characters of reason at
least. A departing file is not judged; every departure is listed on every run. Generated files
and test files are not judged. With --files <list.tsv> (rows `<path>\\t<hand|generated>`), a .rs
file is judged only when its row says `hand`; without it, a .rs file is generated when it carries a
`Generated by metaphor-schema` banner, or lives under src/ in a crate whose metaphor.codegen.yaml
does not declare it `user_owned`.

--examples judges the crate's worked examples page instead (docs/patterns/examples.md, or the page
metaphor.codegen.yaml's `pattern_examples:` names): every kind above, and repository_port,
hook_rule, ext and each --extra-kind, has a row; each named file exists and carries every mark of
its row's kind whatever its path (a departure does not count), and a hook_rule example
`schema/hooks/<file>.hook.yaml#R0000` names a rule the file declares. A row may say
`none yet: <why>` instead of a file; those rows are listed on every run.

Exit status: 0 every added file carries its marks (or departs with a reason), 1 a mark is missing,
2 the check could not run. After the failures of a mark the check prints that mark's `fix:` and
`see:` line, once per mark.";

#[cfg(test)]
#[path = "kinds_tests.rs"]
mod tests;

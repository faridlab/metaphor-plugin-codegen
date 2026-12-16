//! `make check` proved against the templates themselves.
//!
//! Every scaffold the check knows is planned in-process (the same code `make` runs) into a tree in
//! memory. Each rendered file must be sorted into its kind and carry every mark; then a
//! hand-written twin of each rendered file, with one mark taken out, must fail that mark. So a
//! template that stops writing a mark, or a check that stops seeing one, fails here.

use chrono::{TimeZone, Utc};
use metaphor_codegen::commands::make::check::{
    judge, report, verdicts, Captured, Context, Failure, FsTree, Kind, Mark, MemTree, Overlay,
    Rules, Tree,
};
use metaphor_codegen::commands::make::{plan, Layout, MakeAction};
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

fn s(v: &str) -> String {
    v.to_string()
}

/// Every scaffold the check judges, with the names it is rendered with.
fn scaffolds() -> Vec<MakeAction> {
    let migration = |name: &str, create: Option<&str>, table: Option<&str>, rls: Option<&str>| {
        MakeAction::Migration {
            name: s(name),
            module: None,
            create: create.map(s),
            table: table.map(s),
            rls: rls.map(s),
        }
    };
    vec![
        MakeAction::Flow {
            name: s("gift_card"),
            module: None,
            entity: s("GiftCard"),
            verb: s("redeem"),
        },
        MakeAction::Refusal {
            name: s("coupon"),
            module: None,
        },
        MakeAction::ValueObject {
            name: s("voucher_code"),
            module: None,
        },
        MakeAction::Event {
            name: s("order_placed"),
            module: None,
            entity: Some(s("Order")),
        },
        MakeAction::Consumer {
            name: s("reward"),
            module: None,
            event: s("order_placed"),
            once_by: None,
            delivery_error: None,
        },
        MakeAction::Consumer {
            name: s("payout"),
            module: None,
            event: s("order_placed"),
            once_by: Some(s("uq_payouts_order_payee")),
            delivery_error: None,
        },
        MakeAction::Handler {
            name: s("banner"),
            module: None,
            crud: false,
            error_helper: None,
        },
        MakeAction::Repository {
            name: s("Banner"),
            module: None,
            database: s("postgres"),
        },
        MakeAction::Aggregate {
            name: s("subscription"),
            module: None,
        },
        MakeAction::Service {
            name: s("price_quote"),
            module: None,
        },
        migration("create_banners", Some("banners"), None, Some("org")),
        migration("create_ledgers", Some("ledgers"), None, Some("company")),
        migration("create_notes", Some("notes"), None, Some("actor")),
        migration("fence_posts", None, Some("posts"), Some("company")),
        migration("create_plain", Some("plain"), None, None),
        migration("alter_plain", None, Some("plain"), None),
    ]
}

/// The rendered file each kind is proved on.
fn sample(kind: Kind) -> &'static str {
    match kind {
        Kind::FlowService => "src/application/services/gift_card_service.rs",
        Kind::Consumer => "src/application/services/reward_consumer.rs",
        Kind::ConsumerStore => "src/infrastructure/persistence/reward_consumer_store.rs",
        Kind::Handler => "src/presentation/http/banner_handler.rs",
        Kind::RepositoryAdapter => "src/infrastructure/persistence/gift_card_repository.rs",
        Kind::Refusal => "src/domain/entities/coupon_refusal.rs",
        Kind::ValueObject => "src/domain/value_objects/voucher_code.rs",
        Kind::DomainService => "src/domain/services/price_quote.rs",
        Kind::Aggregate => "src/domain/aggregates/subscription.rs",
        Kind::Migration => "",
    }
}

/// The natural-key consumer (`make consumer --once-by`) and its adapter, which carry the same marks
/// by other means: the shared `DeliveryError`, and a stated key where the inbox claim would be.
const KEYED_CONSUMER: &str = "src/application/services/payout_consumer.rs";
const KEYED_STORE: &str = "src/infrastructure/persistence/payout_consumer_store.rs";

/// Every scaffold rendered into memory, once for the run. Migrations are stamped a second apart so
/// each keeps its own name.
static RENDERED: LazyLock<MemTree> = LazyLock::new(|| {
    let layout = Layout::new(std::env::temp_dir().join("make-check-no-such-crate"));
    let mut tree = MemTree::default();
    for (i, action) in scaffolds().iter().enumerate() {
        let at = Utc
            .with_ymd_and_hms(2026, 1, 1, 0, 0, u32::try_from(i).unwrap_or(0))
            .single()
            .unwrap_or_else(|| panic!("a valid time"));
        for file in plan(action, &layout, at).unwrap_or_else(|e| panic!("planning {action:?}: {e}"))
        {
            tree.0
                .insert(file.path.to_string_lossy().replace('\\', "/"), file.content);
        }
    }
    tree
});

fn rules() -> Rules {
    Rules::new().unwrap_or_else(|e| panic!("the patterns compile: {e}"))
}

fn files() -> Vec<String> {
    RENDERED
        .0
        .keys()
        .filter(|p| p.starts_with("src/") || p.starts_with("migrations/"))
        .cloned()
        .collect()
}

fn read(path: &str) -> String {
    RENDERED
        .read(path)
        .unwrap_or_else(|| panic!("{path} was not rendered"))
}

fn swap(text: &str, old: &str, new: &str) -> String {
    assert!(text.contains(old), "the template no longer holds {old:?}");
    text.replace(old, new)
}

fn migration(name: &str) -> String {
    let found: Vec<String> = files()
        .into_iter()
        .filter(|p| p.ends_with(&format!("_{name}.up.sql")))
        .collect();
    assert_eq!(found.len(), 1, "{name}: {found:?}");
    found.into_iter().next().unwrap_or_default()
}

fn down_of(up: &str) -> String {
    format!("{}.down.sql", up.trim_end_matches(".up.sql"))
}

fn sibling_tests(path: &str) -> String {
    format!("{}_tests.rs", path.trim_end_matches(".rs"))
}

/// The marks the file at `path` lacks when it reads `text` and `extra` files change.
fn missing(path: &str, text: &str, extra: &[(&str, Option<&str>)]) -> Vec<Mark> {
    let mut changes: HashMap<String, Option<String>> =
        HashMap::from([(path.to_string(), Some(text.to_string()))]);
    for (p, t) in extra {
        changes.insert((*p).to_string(), t.map(str::to_string));
    }
    let tree = Overlay::new(&*RENDERED, changes);
    judge(&rules(), path, &tree)
        .unwrap_or_else(|| panic!("{path} was not sorted into a kind"))
        .missing
}

fn lines_without(text: &str, drop: impl Fn(&str) -> bool) -> String {
    text.lines()
        .filter(|l| !drop(l))
        .collect::<Vec<_>>()
        .join("\n")
}

fn ctx() -> Context {
    Context {
        see: "CLAUDE.md#the-gate".into(),
        examples_page: "docs/patterns/examples.md".into(),
        examples_see: "docs/patterns/examples.md".into(),
        extra_kinds: Vec::new(),
    }
}

// --- the templates carry their marks ------------------------------------------------------------

#[test]
fn every_kind_is_rendered_and_found() {
    let found = verdicts(&rules(), &files(), &*RENDERED, None);
    let kinds: std::collections::BTreeSet<Kind> = found.iter().map(|v| v.kind).collect();
    assert_eq!(
        kinds,
        Kind::ALL.into_iter().collect(),
        "a kind the check knows is not rendered"
    );
    for kind in Kind::ALL.into_iter().filter(|k| *k != Kind::Migration) {
        assert!(
            found
                .iter()
                .any(|v| v.path == sample(kind) && v.kind == kind),
            "{kind:?}"
        );
    }
}

#[test]
fn every_rendered_file_passes() {
    let found = verdicts(&rules(), &files(), &*RENDERED, None);
    let failing: Vec<_> = found
        .iter()
        .filter(|v| !v.missing.is_empty())
        .map(|v| (&v.path, &v.missing))
        .collect();
    assert!(failing.is_empty(), "{failing:?}");
    assert!(found.iter().all(|v| v.departure.is_none()));
}

#[test]
fn files_no_scaffold_writes_are_not_judged() {
    for path in [
        "src/domain/events/order_placed.rs",
        "src/domain/repositories/repository_error.rs",
        "src/domain/entities/coupon_refusal_tests.rs",
    ] {
        assert!(RENDERED.exists(path), "{path} was not rendered");
        assert_eq!(judge(&rules(), path, &*RENDERED), None, "{path}");
    }
}

// --- a hand-written twin fails each mark --------------------------------------------------------

#[test]
fn the_tests_mark() {
    for kind in [
        Kind::FlowService,
        Kind::Consumer,
        Kind::Handler,
        Kind::Refusal,
        Kind::ValueObject,
        Kind::DomainService,
        Kind::Aggregate,
    ] {
        let path = sample(kind);
        let stem = path
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .trim_end_matches(".rs");
        let decl = format!("#[cfg(test)]\n#[path = \"{stem}_tests.rs\"]\nmod tests;");
        assert!(
            missing(path, &swap(&read(path), &decl, ""), &[]).contains(&Mark::Tests),
            "{kind:?}"
        );
        let inline = swap(&read(path), &decl, "#[cfg(test)]\nmod tests {}");
        assert!(
            missing(path, &inline, &[]).contains(&Mark::Tests),
            "{kind:?}: inline"
        );
        let sibling = sibling_tests(path);
        assert!(
            missing(path, &read(path), &[(&sibling, None)]).contains(&Mark::Tests),
            "{kind:?}: sibling gone"
        );
    }
}

#[test]
fn the_typed_error_mark() {
    for kind in [Kind::FlowService, Kind::DomainService] {
        let path = sample(kind);
        let twin = format!(
            "{}\nfn f() -> anyhow::Result<()> {{ Ok(()) }}\n",
            read(path)
        );
        assert!(
            missing(path, &twin, &[]).contains(&Mark::TypedError),
            "{kind:?}"
        );
    }
    let path = sample(Kind::DomainService);
    let untyped = swap(
        &read(path),
        "Result<(), PriceQuoteError>",
        "Result<(), String>",
    )
    .replace("PriceQuoteError", "Why");
    assert!(missing(path, &untyped, &[]).contains(&Mark::TypedError));
}

#[test]
fn the_refusal_codes_mark() {
    for kind in [Kind::Refusal, Kind::ValueObject] {
        let path = sample(kind);
        let no_code = swap(
            &read(path),
            "pub fn code(self) -> &'static str",
            "pub fn label(self) -> &'static str",
        );
        assert!(
            missing(path, &no_code, &[]).contains(&Mark::RefusalCodes),
            "{kind:?}"
        );
        let no_error = swap(&read(path), "impl Error for", "impl Clone2 for");
        assert!(
            missing(path, &no_error, &[]).contains(&Mark::RefusalCodes),
            "{kind:?}"
        );
    }
}

#[test]
fn the_retry_rejected_mark() {
    let path = sample(Kind::Consumer);
    assert!(
        missing(path, &swap(&read(path), "Rejected", "Gone"), &[]).contains(&Mark::RetryRejected)
    );
}

#[test]
fn the_shared_delivery_error_stands_in_for_the_consumers_own_error() {
    // The natural-key consumer has no error enum of its own: it answers the crate's DeliveryError.
    let text = read(KEYED_CONSUMER);
    assert!(!text.contains("Retry("), "an error type of its own");
    assert_eq!(missing(KEYED_CONSUMER, &text, &[]), Vec::<Mark>::new());
    // Without the import the consumer answers nothing the relay can tell apart.
    let without = swap(&text, "DeliveryError", "Outcome");
    assert!(missing(KEYED_CONSUMER, &without, &[]).contains(&Mark::RetryRejected));
    // Naming the type in prose is not answering with it.
    let in_prose = format!(
        "//! Answers DeliveryError.\n{}",
        text.lines()
            .filter(|l| !l.trim_start().starts_with("use "))
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert!(missing(KEYED_CONSUMER, &in_prose, &[]).contains(&Mark::RetryRejected));
}

#[test]
fn the_edge_inputs_mark() {
    for kind in [
        Kind::FlowService,
        Kind::Consumer,
        Kind::ValueObject,
        Kind::DomainService,
        Kind::Aggregate,
    ] {
        let path = sample(kind);
        for read_it in [
            "chrono::Utc::now()",
            "Uuid::new_v4()",
            "uuid::Uuid::now_v7()",
            "SystemTime::now()",
        ] {
            let twin = format!("{}\nfn stamp() {{ let _ = {read_it}; }}\n", read(path));
            assert!(
                missing(path, &twin, &[]).contains(&Mark::EdgeInputs),
                "{kind:?}: {read_it}"
            );
        }
        let commented = format!("{}\n// never call Utc::now() here\n", read(path));
        assert!(
            !missing(path, &commented, &[]).contains(&Mark::EdgeInputs),
            "{kind:?}"
        );
    }
}

#[test]
fn the_guarded_routes_mark() {
    let path = sample(Kind::Handler);
    let open = swap(
        &read(path),
        "guarded(get(read), \"banner:read\")",
        "get(read)",
    );
    assert!(missing(path, &open, &[]).contains(&Mark::GuardedRoutes));
    let reasoned = swap(
        &open,
        "\"/banners/:id\",",
        "\"/banners/:id\", // unguarded: a public page with no session",
    );
    assert!(!missing(path, &reasoned, &[]).contains(&Mark::GuardedRoutes));
    let short = swap(
        &open,
        "\"/banners/:id\",",
        "\"/banners/:id\", // unguarded: public",
    );
    assert!(missing(path, &short, &[]).contains(&Mark::GuardedRoutes));
}

#[test]
fn the_inbox_claim_mark() {
    let path = sample(Kind::ConsumerStore);
    assert!(
        missing(path, &swap(&read(path), "inbox::once(", "claim_once("), &[])
            .contains(&Mark::InboxClaim)
    );
}

#[test]
fn a_stated_natural_key_stands_in_for_the_inbox_claim() {
    let text = read(KEYED_STORE);
    assert!(!text.contains("inbox::once("), "the variant claims nothing");
    assert_eq!(missing(KEYED_STORE, &text, &[]), Vec::<Mark>::new());
    // No claim and no key: the effect has nothing that makes it once-only.
    let no_key = lines_without(&text, |l| l.contains("const ONCE_BY"));
    assert!(missing(KEYED_STORE, &no_key, &[]).contains(&Mark::InboxClaim));
    // A key that states nothing, or one only mentioned in a comment, does not count.
    let empty = swap(&text, "uq_payouts_order_payee", "");
    assert!(missing(KEYED_STORE, &empty, &[]).contains(&Mark::InboxClaim));
    let commented = swap(&text, "pub const ONCE_BY", "// pub const ONCE_BY");
    assert!(missing(KEYED_STORE, &commented, &[]).contains(&Mark::InboxClaim));
}

#[test]
fn the_fenced_mark() {
    let path = sample(Kind::RepositoryAdapter);
    let bare = swap(
        &read(path),
        "fetch_optional_row_scoped(&self.pool, sqlx::query(FIND).bind(id))",
        "sqlx::query(FIND).bind(id).fetch_optional(&self.pool)",
    );
    assert!(missing(path, &bare, &[]).contains(&Mark::Fenced));
    let definer = swap(
        &bare,
        "\"SELECT id, name, value, available FROM gift_cards \\\n     WHERE id = $1 AND deleted_at IS NULL\"",
        "\"SELECT * FROM app.gift_card_public($1)\"",
    );
    assert!(!missing(path, &definer, &[]).contains(&Mark::Fenced));
    let table_too = definer.replace(
        "app.gift_card_public($1)",
        "app.gift_cards WHERE id = app.pick($1)",
    );
    assert!(missing(path, &table_too, &[]).contains(&Mark::Fenced));
}

#[test]
fn the_down_file_mark() {
    let up = migration("create_banners");
    assert!(missing(&up, &read(&up), &[(&down_of(&up), None)]).contains(&Mark::DownFile));
}

#[test]
fn the_rls_set_mark() {
    for name in [
        "create_banners",
        "create_ledgers",
        "create_notes",
        "fence_posts",
    ] {
        let up = migration(name);
        let unforced = lines_without(&read(&up), |l| l.contains("FORCE ROW LEVEL"));
        assert!(
            missing(&up, &unforced, &[]).contains(&Mark::RlsSet),
            "{name}"
        );
        let down = down_of(&up);
        let kept = lines_without(&read(&down), |l| {
            let u = l.to_uppercase();
            u.starts_with("DROP POLICY")
                || u.starts_with("DROP TABLE")
                || u.starts_with("ALTER TABLE")
        });
        assert!(
            missing(&up, &read(&up), &[(&down, Some(&kept))]).contains(&Mark::RlsSet),
            "{name}"
        );
    }
}

#[test]
fn the_rls_set_mark_allows_a_closed_table_and_a_read_policy() {
    let up = migration("create_banners");
    let closed = lines_without(&read(&up), |l| {
        let u = l.trim_start().to_uppercase();
        u.starts_with("CREATE POLICY") || u.starts_with("USING") || u.starts_with("WITH CHECK")
    });
    assert!(!missing(&up, &closed, &[]).contains(&Mark::RlsSet));
}

#[test]
fn the_rls_applies_mark() {
    for name in ["create_banners", "create_ledgers"] {
        let up = migration(name);
        let unfenced = lines_without(&read(&up), |l| l.contains("ROW LEVEL SECURITY"));
        assert!(
            missing(&up, &unfenced, &[]).contains(&Mark::RlsApplies),
            "{name}"
        );
        let table = name.split_once('_').map_or("", |(_, t)| t);
        let closed = format!("{unfenced}\nREVOKE ALL ON {table} FROM app_role;\n");
        assert!(
            !missing(&up, &closed, &[]).contains(&Mark::RlsApplies),
            "{name}"
        );
    }
    let plain = migration("create_plain");
    assert_eq!(missing(&plain, &read(&plain), &[]), Vec::<Mark>::new());
}

// --- departures ---------------------------------------------------------------------------------

#[test]
fn a_stated_departure_is_not_judged_and_is_listed() {
    let path = sample(Kind::FlowService);
    let twin = format!(
        "// scaffold-departure: a sweep with no caller, so no typed refusal\n{}\nfn f() -> anyhow::Result<()> {{ Ok(()) }}\n",
        read(path)
    );
    let tree = Overlay::new(&*RENDERED, HashMap::from([(path.to_string(), Some(twin))]));
    let v = judge(&rules(), path, &tree).unwrap_or_else(|| panic!("judged"));
    assert_eq!(v.missing, Vec::<Mark>::new());
    assert_eq!(
        v.departure.as_deref(),
        Some("a sweep with no caller, so no typed refusal")
    );
}

#[test]
fn a_sql_departure_counts() {
    let up = migration("create_banners");
    let twin = format!(
        "-- scaffold-departure: the table is filled once by a seed and never written\n{}",
        lines_without(&read(&up), |l| l.contains("FORCE ROW LEVEL"))
    );
    assert_eq!(missing(&up, &twin, &[]), Vec::<Mark>::new());
}

// --- every mark prints its fix and see once -----------------------------------------------------

/// A hand-written twin that fails one mark: the mark, the file, its text, and the other files
/// it replaces (`Some`) or removes (`None`).
struct Twin {
    mark: Mark,
    path: String,
    text: String,
    extra: Vec<(String, Option<String>)>,
}

/// A twin as written in [`twins`], before its texts are owned.
type TwinRow<'a> = (Mark, &'a str, String, Vec<(String, Option<&'a str>)>);

/// One twin per mark.
fn twins() -> Vec<Twin> {
    let flow = sample(Kind::FlowService);
    let up = migration("create_banners");
    let open_route = swap(
        &read(sample(Kind::Handler)),
        "guarded(get(read), \"banner:read\")",
        "get(read)",
    );
    let rows: Vec<TwinRow> = vec![
        (
            Mark::Tests,
            flow,
            read(flow),
            vec![(sibling_tests(flow), None)],
        ),
        (
            Mark::TypedError,
            flow,
            format!(
                "{}\nfn f() -> anyhow::Result<()> {{ Ok(()) }}\n",
                read(flow)
            ),
            vec![],
        ),
        (
            Mark::RefusalCodes,
            sample(Kind::Refusal),
            read(sample(Kind::Refusal)).replace("pub fn code(self)", "pub fn label(self)"),
            vec![],
        ),
        (
            Mark::RetryRejected,
            sample(Kind::Consumer),
            read(sample(Kind::Consumer)).replace("Rejected", "Gone"),
            vec![],
        ),
        (
            Mark::EdgeInputs,
            sample(Kind::Aggregate),
            format!(
                "{}\nfn stamp() {{ let _ = chrono::Utc::now(); }}\n",
                read(sample(Kind::Aggregate))
            ),
            vec![],
        ),
        (
            Mark::GuardedRoutes,
            sample(Kind::Handler),
            open_route,
            vec![],
        ),
        (
            Mark::InboxClaim,
            sample(Kind::ConsumerStore),
            read(sample(Kind::ConsumerStore)).replace("inbox::once(", "claim_once("),
            vec![],
        ),
        (
            Mark::Fenced,
            sample(Kind::RepositoryAdapter),
            read(sample(Kind::RepositoryAdapter)).replace(
                "fetch_optional_row_scoped(&self.pool, sqlx::query(FIND).bind(id))",
                "sqlx::query(FIND).bind(id).fetch_optional(&self.pool)",
            ),
            vec![],
        ),
        (Mark::DownFile, &up, read(&up), vec![(down_of(&up), None)]),
        (
            Mark::RlsSet,
            &up,
            lines_without(&read(&up), |l| l.contains("FORCE ROW LEVEL")),
            vec![],
        ),
        (
            Mark::RlsApplies,
            &up,
            lines_without(&read(&up), |l| l.contains("ROW LEVEL SECURITY")),
            vec![],
        ),
    ];
    rows.into_iter()
        .map(|(mark, path, text, extra)| Twin {
            mark,
            path: path.to_string(),
            text,
            extra: extra
                .into_iter()
                .map(|(p, t)| (p, t.map(str::to_string)))
                .collect(),
        })
        .collect()
}

#[test]
fn every_mark_prints_its_fix_and_see_once() {
    let twins = twins();
    assert_eq!(
        twins.iter().map(|t| t.mark).collect::<Vec<_>>(),
        Mark::ALL.to_vec(),
        "one twin per mark"
    );
    for twin in twins {
        let mut changes: HashMap<String, Option<String>> =
            HashMap::from([(twin.path.clone(), Some(twin.text))]);
        changes.extend(twin.extra);
        let tree = Overlay::new(&*RENDERED, changes);
        let mark = twin.mark;
        let v = judge(&rules(), &twin.path, &tree).unwrap_or_else(|| panic!("{}", twin.path));
        assert!(v.missing.contains(&mark), "{mark:?}: {:?}", v.missing);
        let mut out = Captured::default();
        report(&[v], &ctx(), &mut out);
        assert!(
            out.err.contains(&format!(": {}: ", mark.name())),
            "{mark:?}: {}",
            out.err
        );
        assert_eq!(
            out.err.matches("  see: CLAUDE.md#the-gate").count(),
            out.err.matches("  fix: ").count()
        );
        let fix = format!("  fix: {}", Failure::Mark(mark).fix(""));
        assert_eq!(out.err.matches(&fix).count(), 1, "{mark:?}: {}", out.err);
    }
}

// --- the command line ---------------------------------------------------------------------------

fn bin() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_metaphor-codegen"));
    // A git hook's variables point at the repository being pushed, not at the scratch ones.
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            cmd.env_remove(key);
        }
    }
    cmd
}

fn write_rendered(root: &Path) {
    for (path, text) in &RENDERED.0 {
        let to = root.join(path);
        std::fs::create_dir_all(to.parent().unwrap_or(root)).unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(&to, text).unwrap_or_else(|e| panic!("{e}"));
    }
}

#[test]
fn the_command_passes_the_rendered_crate_and_prints_no_fix() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    write_rendered(dir.path());
    let out = bin()
        .args(["make", "check", "--root"])
        .arg(dir.path())
        .arg("--paths")
        .args(files())
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(0), "{said}");
    assert!(
        said.starts_with("ok   scaffold guard: "),
        "no banner before the result: {said}"
    );
    assert!(!said.contains("fix:") && !said.contains("see:"));
    assert!(FsTree::new(dir.path()).exists(sample(Kind::Handler)));
}

#[test]
fn the_command_exits_two_when_it_cannot_run_or_is_misused() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let out = bin()
        .args(["make", "check", "--root"])
        .arg(dir.path())
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("could not run"));
    let out = bin()
        .args(["make", "check", "--bogus"])
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("  fix: run `metaphor make check --help`")
    );
    let out = bin()
        .args(["make", "check", "--help"])
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("rls_applies"));
}

fn git(root: &Path, args: &[&str]) {
    let mut cmd = Command::new("git");
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            cmd.env_remove(key);
        }
    }
    let ok = cmd
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .is_ok_and(|o| o.status.success());
    assert!(ok, "git {args:?}");
}

#[test]
fn only_what_the_branch_added_is_judged() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let root = dir.path();
    let services = root.join("src/application/services");
    std::fs::create_dir_all(&services).unwrap_or_else(|e| panic!("{e}"));
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "user.email", "t@example.invalid"]);
    git(root, &["config", "user.name", "t"]);
    git(root, &["config", "commit.gpgsign", "false"]);
    let bad = "pub fn f() -> anyhow::Result<()> { Ok(()) }\n";
    for name in ["old_service.rs", "moved_service.rs"] {
        std::fs::write(
            services.join(name),
            format!("{bad}// {name}{}", "\n".repeat(20)),
        )
        .unwrap_or_else(|e| panic!("{e}"));
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "base"]);
    git(root, &["checkout", "-qb", "work"]);
    std::fs::write(
        services.join("old_service.rs"),
        format!("{bad}// changed\n"),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    git(
        root,
        &[
            "mv",
            "src/application/services/moved_service.rs",
            "src/application/services/kept_service.rs",
        ],
    );
    std::fs::write(services.join("new_service.rs"), bad).unwrap_or_else(|e| panic!("{e}"));
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "work"]);
    let out = bin()
        .args(["make", "check", "--base", "main", "--root"])
        .arg(root)
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(
        err.contains("new_service.rs (flow_service): tests"),
        "{err}"
    );
    assert!(
        !err.contains("old_service.rs") && !err.contains("kept_service.rs"),
        "{err}"
    );
    let out = bin()
        .args([
            "make",
            "check",
            "--base",
            "work",
            "--history",
            "30",
            "--root",
        ])
        .arg(root)
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    let said = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{said}");
    assert!(
        said.contains(
            "make check --history 30: 2 commits, 1 new scaffolded files, 1 missing a mark"
        ),
        "{said}"
    );
}

use super::*;
use crate::commands::make::check::tree::MemTree;

fn rules() -> Rules {
    Rules::new().unwrap_or_else(|e| panic!("the patterns compile: {e}"))
}

#[test]
fn kinds_by_path() {
    let r = rules();
    let cases = [
        ("src/application/services/x_service.rs", Kind::FlowService),
        (
            "src/application/services/media_pipeline_service/x_service.rs",
            Kind::FlowService,
        ),
        ("src/application/services/x_consumer.rs", Kind::Consumer),
        (
            "src/infrastructure/persistence/x_consumer_store.rs",
            Kind::ConsumerStore,
        ),
        ("src/presentation/http/x_handler.rs", Kind::Handler),
        (
            "src/infrastructure/persistence/x_repository.rs",
            Kind::RepositoryAdapter,
        ),
        ("src/domain/entities/x_refusal.rs", Kind::Refusal),
        ("src/domain/value_objects/x.rs", Kind::ValueObject),
        ("src/domain/services/x.rs", Kind::DomainService),
        ("src/domain/aggregates/x.rs", Kind::Aggregate),
        ("migrations/20260101000000_x.up.sql", Kind::Migration),
    ];
    for (path, kind) in cases {
        assert_eq!(kind_of(&r, path, ""), Some(kind), "{path}");
    }
    for path in [
        "src/application/services/x_service_tests.rs",
        "src/application/services/mod.rs",
        "src/presentation/http/x_handler.ext.rs",
        "src/bootstrap/x_service.rs",
        "migrations/20260101000000_x.down.sql",
        "tests/x_service.rs",
        "src/domain/entities/x.rs",
        "src/shared/state_spec_test_support.rs",
    ] {
        assert_eq!(kind_of(&r, path, ""), None, "{path}");
    }
}

#[test]
fn a_value_object_by_shape() {
    let r = rules();
    let shape = "pub struct StoreCode(String);\nimpl StoreCode { pub fn parse(raw: &str) -> Result<Self, E> { todo!() } }";
    assert_eq!(
        kind_of(&r, "src/domain/entities/store_code.rs", shape),
        Some(Kind::ValueObject)
    );
    assert_eq!(
        kind_of(&r, "src/domain/entities/order.rs", shape),
        None,
        "not named after the file"
    );
    let maybe = shape.replace("Result<Self, E>", "Option<Self>");
    assert_eq!(
        kind_of(&r, "src/domain/entities/store_code.rs", &maybe),
        None
    );
    assert_eq!(
        kind_of(&r, "src/domain/repositories/store_code.rs", shape),
        None
    );
}

#[test]
fn a_port_in_domain_services_is_no_domain_service() {
    let r = rules();
    assert_eq!(
        kind_of(
            &r,
            "src/domain/services/x_gate.rs",
            "pub trait XGate: Send + Sync {}"
        ),
        None
    );
    assert_eq!(
        kind_of(
            &r,
            "src/domain/services/x.rs",
            "// a trait Foo in a comment\npub fn f() {}"
        ),
        Some(Kind::DomainService)
    );
}

#[test]
fn a_departure_needs_a_reason_near_the_top() {
    let r = rules();
    let reason = "a sweep with no caller, so no typed refusal";
    assert_eq!(
        departure(&r, &format!("// scaffold-departure: {reason}\n")).as_deref(),
        Some(reason)
    );
    assert_eq!(
        departure(&r, "-- scaffold-departure: seeded once and never written\n").as_deref(),
        Some("seeded once and never written")
    );
    assert_eq!(
        departure(
            &r,
            "//! scaffold-departure: kept from before the scaffold\n"
        )
        .as_deref(),
        Some("kept from before the scaffold")
    );
    assert_eq!(
        departure(&r, "// scaffold-departure: why not\n"),
        None,
        "too short"
    );
    let late = format!(
        "{}// scaffold-departure: {reason}\n",
        "\n".repeat(TOP_LINES)
    );
    assert_eq!(departure(&r, &late), None, "too late");
}

#[test]
fn a_shared_named_error_is_a_typed_error() {
    let r = rules();
    let path = "src/application/services/a_service.rs";
    let tree = MemTree::default();
    let shared = "use crate::x::StoreError;\npub fn f() -> Result<(), StoreError> { Ok(()) }\n";
    assert!(!rust_marks(&r, Kind::FlowService, path, shared, &tree).contains(&Mark::TypedError));
    let bare = "pub fn f() -> Result<(), String> { Ok(()) }\n";
    assert!(rust_marks(&r, Kind::FlowService, path, bare, &tree).contains(&Mark::TypedError));
    let infallible = "pub fn f() -> u8 { 1 }\n";
    assert!(!rust_marks(&r, Kind::FlowService, path, infallible, &tree).contains(&Mark::TypedError));
}

#[test]
fn the_sibling_test_file_must_exist() {
    let r = rules();
    let path = "src/domain/aggregates/order.rs";
    let text = "#[cfg(test)]\n#[path = \"order_tests.rs\"]\nmod tests;\n";
    let mut tree = MemTree::default();
    assert!(rust_marks(&r, Kind::Aggregate, path, text, &tree).contains(&Mark::Tests));
    tree.0
        .insert("src/domain/aggregates/order_tests.rs".into(), String::new());
    assert_eq!(
        rust_marks(&r, Kind::Aggregate, path, text, &tree),
        Vec::<Mark>::new()
    );
    let swapped = "#[path = \"order_tests.rs\"] #[cfg(test)] pub(crate) mod tests;";
    assert_eq!(
        rust_marks(&r, Kind::Aggregate, path, swapped, &tree),
        Vec::<Mark>::new()
    );
    let commented = "// #[cfg(test)] #[path = \"order_tests.rs\"] mod tests;";
    assert!(rust_marks(&r, Kind::Aggregate, path, commented, &tree).contains(&Mark::Tests));
}

#[test]
fn an_open_route_needs_a_reason_on_or_above_it() {
    let r = rules();
    let tree = MemTree::default();
    let path = "src/presentation/http/a_handler.rs";
    let open = "Router::new()\n    .route(\"/a\", get(read))";
    assert!(rust_marks(&r, Kind::Handler, path, open, &tree).contains(&Mark::GuardedRoutes));
    let above = "Router::new()\n    // unguarded: a public page with no session\n    .route(\"/a\", get(read))";
    assert!(!rust_marks(&r, Kind::Handler, path, above, &tree).contains(&Mark::GuardedRoutes));
    let guarded = "Router::new().route(\"/a\", guarded(get(read), \"a:read\"))";
    assert!(!rust_marks(&r, Kind::Handler, path, guarded, &tree).contains(&Mark::GuardedRoutes));
    let crud = "Router::new().route(\"/a\", banner_routes_guarded(state))";
    assert!(!rust_marks(&r, Kind::Handler, path, crud, &tree).contains(&Mark::GuardedRoutes));
}

#[test]
fn a_bare_pool_query_through_a_const_definer_call_is_fenced() {
    let r = rules();
    let tree = MemTree::default();
    let path = "src/infrastructure/persistence/a_repository.rs";
    let definer = "const FIND: &str = \"SELECT * FROM app.a_public($1)\";\nfn f(&self) { sqlx::query(FIND).fetch_optional(&self.pool); }";
    assert_eq!(
        rust_marks(&r, Kind::RepositoryAdapter, path, definer, &tree),
        Vec::<Mark>::new()
    );
    let table = definer.replace("app.a_public($1)", "app.a WHERE id = $1");
    assert_eq!(
        rust_marks(&r, Kind::RepositoryAdapter, path, &table, &tree),
        vec![Mark::Fenced]
    );
    let insert =
        "fn f(&self) { sqlx::query(\"INSERT INTO app.a (x) VALUES (1)\").execute(&*pool); }";
    assert_eq!(
        rust_marks(&r, Kind::RepositoryAdapter, path, insert, &tree),
        vec![Mark::Fenced]
    );
}

#[test]
fn a_migration_is_fenced_forced_and_undone() {
    let r = rules();
    let up_path = "migrations/1_x.up.sql";
    let up = "CREATE TABLE x (\n    id UUID,\n    org_unit_id UUID NOT NULL\n);\nALTER TABLE x ENABLE ROW LEVEL SECURITY;\nALTER TABLE x FORCE ROW LEVEL SECURITY;\n";
    let mut tree = MemTree::default();
    assert_eq!(
        migration_marks(&r, up_path, up, &tree),
        vec![Mark::DownFile, Mark::RlsSet]
    );
    tree.0.insert(
        "migrations/1_x.down.sql".into(),
        "DROP TABLE IF EXISTS x CASCADE;\n".into(),
    );
    assert_eq!(migration_marks(&r, up_path, up, &tree), Vec::<Mark>::new());
    let unforced = up.replace("ALTER TABLE x FORCE ROW LEVEL SECURITY;\n", "");
    assert_eq!(
        migration_marks(&r, up_path, &unforced, &tree),
        vec![Mark::RlsSet]
    );
    let unfenced = "CREATE TABLE x (\n    org_unit_id UUID NOT NULL\n);\n";
    assert_eq!(
        migration_marks(&r, up_path, unfenced, &tree),
        vec![Mark::RlsApplies]
    );
    let closed = format!("{unfenced}REVOKE ALL ON x FROM app_role;\n");
    assert_eq!(
        migration_marks(&r, up_path, &closed, &tree),
        Vec::<Mark>::new()
    );
    let public = format!("{unfenced}REVOKE ALL ON x FROM PUBLIC;\n");
    assert_eq!(
        migration_marks(&r, up_path, &public, &tree),
        vec![Mark::RlsApplies]
    );
    let dynamic = format!("{unfenced}EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', t);\nEXECUTE format('ALTER TABLE %I FORCE ROW LEVEL SECURITY', t);\n");
    assert_eq!(
        migration_marks(&r, up_path, &dynamic, &tree),
        Vec::<Mark>::new()
    );
}

#[test]
fn judge_skips_what_no_scaffold_writes_and_lists_departures() {
    let r = rules();
    let mut tree = MemTree::default();
    tree.0
        .insert("src/domain/events/x.rs".into(), "pub struct X;".into());
    tree.0.insert(
        "src/domain/aggregates/x.rs".into(),
        "// scaffold-departure: kept as it was before the template existed\nfn f() { Utc::now(); }"
            .into(),
    );
    assert_eq!(judge(&r, "src/domain/events/x.rs", &tree), None);
    assert_eq!(judge(&r, "src/missing.rs", &tree), None);
    let v = judge(&r, "src/domain/aggregates/x.rs", &tree).unwrap_or_else(|| panic!("judged"));
    assert_eq!(v.missing, Vec::<Mark>::new());
    assert_eq!(
        v.departure.as_deref(),
        Some("kept as it was before the template existed")
    );
}

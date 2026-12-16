//! The generated code must build, pass clippy with the house lints, and pass its own tests.
//!
//! This renders every command into a throwaway crate that depends on the released Backbone and
//! database crates, then runs `cargo fmt`, `cargo clippy` (pedantic, with the panic and
//! swallowed-error lints the house gate sets) and `cargo test` on it. It needs the dependencies in
//! the local cargo registry (or network access) and takes minutes on a cold cache, so it is
//! ignored by default and belongs to the weekly run:
//!
//! ```text
//! cargo test --test template_compile -- --ignored --nocapture
//! ```
//!
//! Set `CARGO_TARGET_DIR` to a shared folder to reuse compiled dependencies between runs.

use metaphor_codegen::commands::make::{plan, write_all, Layout, MakeAction};
use std::fs;
use std::path::Path;
use std::process::Command;

const MANIFEST: &str = r#"[package]
name = "generated_sample"
version = "0.1.0"
edition = "2021"
publish = false

[dependencies]
async-trait = "0.1"
axum = "0.7"
backbone-core = "3"
backbone-orm = "3"
backbone-outbox = "3"
chrono = { version = "0.4", features = ["serde"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
sqlx = { version = "0.8", default-features = false, features = ["postgres", "runtime-tokio-rustls", "uuid", "chrono"] }
tracing = "0.1"
uuid = { version = "1", features = ["serde"] }

[dev-dependencies]
serde_yaml = "0.9"
tokio = { version = "1", features = ["macros", "rt"] }
tower = { version = "0.5", features = ["util"] }
"#;

/// The module tree above the folders `make` fills.
const LIB: &str =
    "pub mod application;\npub mod domain;\npub mod infrastructure;\npub mod presentation;\n";
const MODULES: [(&str, &str); 4] = [
    ("src/application/mod.rs", "pub mod commands;\npub mod queries;\npub mod services;\n"),
    (
        "src/domain/mod.rs",
        "pub mod aggregates;\npub mod entities;\npub mod events;\npub mod repositories;\npub mod services;\npub mod specifications;\npub mod value_objects;\n",
    ),
    ("src/infrastructure/mod.rs", "pub mod persistence;\n"),
    ("src/presentation/mod.rs", "pub mod http;\n"),
];

fn actions() -> Vec<MakeAction> {
    let s = String::from;
    vec![
        MakeAction::Command {
            name: s("CreateWidget"),
            module: None,
            entity: s("Widget"),
        },
        MakeAction::Query {
            name: s("ListWidgets"),
            module: None,
            entity: s("Widget"),
        },
        MakeAction::Repository {
            name: s("Widget"),
            module: None,
            database: s("postgres"),
        },
        MakeAction::Repository {
            name: s("WidgetLine"),
            module: None,
            database: s("postgres"),
        },
        MakeAction::Handler {
            name: s("Widget"),
            module: None,
            crud: false,
            error_helper: None,
        },
        MakeAction::Handler {
            name: s("Gadget"),
            module: None,
            crud: true,
            error_helper: None,
        },
        MakeAction::Flow {
            name: s("Invoice"),
            module: None,
            entity: s("Invoice"),
            verb: s("set_line"),
        },
        MakeAction::Refusal {
            name: s("Parcel"),
            module: None,
        },
        MakeAction::Consumer {
            name: s("Commission"),
            module: None,
            event: s("WidgetCreated"),
            once_by: None,
            delivery_error: None,
        },
        MakeAction::Consumer {
            name: s("Payout"),
            module: None,
            event: s("WidgetCreated"),
            once_by: Some(s("uq_payouts_widget_payee")),
            delivery_error: None,
        },
        // A second natural-key consumer shares the first one's `DeliveryError`.
        MakeAction::Consumer {
            name: s("Refund"),
            module: None,
            event: s("WidgetCreated"),
            once_by: Some(s("uq_refunds_widget")),
            delivery_error: None,
        },
        MakeAction::Aggregate {
            name: s("Widget"),
            module: None,
        },
        MakeAction::Service {
            name: s("WidgetChecker"),
            module: None,
        },
        MakeAction::Event {
            name: s("WidgetCreated"),
            module: None,
            entity: Some(s("Widget")),
        },
        MakeAction::ValueObject {
            name: s("WidgetCode"),
            module: None,
        },
        MakeAction::Specification {
            name: s("WidgetIsActive"),
            module: None,
        },
        MakeAction::StateSpecSupport { module: None },
    ]
}

fn cargo(root: &Path, target: &Path, args: &[&str]) {
    let status = Command::new("cargo")
        .args(args)
        .current_dir(root)
        .env("CARGO_TARGET_DIR", target)
        .status()
        .expect("cargo runs");
    assert!(
        status.success(),
        "`cargo {}` failed in {}",
        args.join(" "),
        root.display()
    );
}

#[test]
#[ignore = "builds a crate against the released Backbone crates; run weekly"]
fn every_generated_file_builds_passes_clippy_and_passes_its_own_tests() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let root = dir.path();
    fs::write(root.join("Cargo.toml"), MANIFEST).expect("write the manifest");
    fs::create_dir_all(root.join("src")).expect("create src");
    fs::write(root.join("src/lib.rs"), LIB).expect("write lib.rs");
    for (path, text) in MODULES {
        let target = root.join(path);
        fs::create_dir_all(target.parent().expect("a parent")).expect("create dirs");
        fs::write(target, text).expect("write a module file");
    }

    let layout = Layout::new(root);
    let now = chrono::Utc::now();
    for action in actions() {
        let files = plan(&action, &layout, now).unwrap_or_else(|e| panic!("{action:?}: {e}"));
        write_all(root, &files).unwrap_or_else(|e| panic!("{action:?}: {e}"));
    }

    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| root.join("target"), std::path::PathBuf::from);
    cargo(root, &target, &["fmt"]);
    cargo(
        root,
        &target,
        &[
            "clippy",
            "--all-targets",
            "--",
            "-D",
            "warnings",
            "-W",
            "clippy::pedantic",
            "-W",
            "clippy::unwrap_used",
            "-W",
            "clippy::expect_used",
            "-W",
            "clippy::panic",
            "-W",
            "clippy::dbg_macro",
            "-W",
            "clippy::let_underscore_must_use",
            "-W",
            "clippy::allow_attributes_without_reason",
        ],
    );
    cargo(root, &target, &["test"]);
}

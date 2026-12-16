use super::*;

fn run_in(dir: &Path, args: &[&str]) -> (u8, Captured) {
    let mut out = Captured::default();
    let args: Vec<String> = args.iter().map(|a| (*a).to_string()).collect();
    (run(dir, &args, &mut out), out)
}

#[test]
fn help_lists_the_kinds_and_exits_zero() {
    let (status, out) = run_in(Path::new("."), &["--help"]);
    assert_eq!(status, 0);
    assert!(out.out.contains("Usage: metaphor make check"));
    assert!(out
        .out
        .contains("repository_adapter  src/infrastructure/**/*_repository.rs"));
}

#[test]
fn an_unknown_option_exits_two_with_its_fix_and_the_given_see() {
    let (status, out) = run_in(Path::new("."), &["--bogus", "--see", "CLAUDE.md#gate"]);
    assert_eq!(status, 2);
    assert!(out.err.contains("unexpected argument '--bogus'"));
    assert!(out.err.contains("  fix: run `metaphor make check --help`"));
    assert!(out.err.contains("  see: CLAUDE.md#gate"));
    let (status, out) = run_in(Path::new("."), &["--history", "soon"]);
    assert_eq!(status, 2, "{out:?}");
    assert!(out.err.contains(DEFAULT_SEE));
}

#[test]
fn a_root_without_git_could_not_run() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let (status, out) = run_in(dir.path(), &["--see", "x.md#y"]);
    assert_eq!(status, 2);
    assert!(
        out.err
            .starts_with("FAIL scaffold check could not run: git merge-base origin/main HEAD:"),
        "{}",
        out.err
    );
    assert!(out
        .err
        .contains("  fix: run it in a clone that has the base ref"));
    assert!(out.err.contains("  see: x.md#y"));
}

#[test]
fn named_paths_need_no_git_and_a_missing_file_list_could_not_run() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let (status, out) = run_in(
        dir.path(),
        &["--paths", "src/application/services/none_service.rs"],
    );
    assert_eq!(status, 0, "{out:?}");
    assert_eq!(
        out.out,
        "ok   scaffold guard: 0 new scaffolded file(s) carry their marks\n"
    );
    let (status, out) = run_in(dir.path(), &["--files", "none.tsv", "--paths"]);
    assert_eq!(status, 2);
    assert!(out.err.contains("could not run: reading"), "{}", out.err);
}

#[test]
fn the_examples_see_is_the_pages_first_heading() {
    let page = "```\n# not this\n```\n# Worked examples, one per code pattern\n";
    assert_eq!(
        page_with_heading("docs/patterns/examples.md", Some(page)),
        "docs/patterns/examples.md#worked-examples-one-per-code-pattern"
    );
    assert_eq!(page_with_heading("p.md", None), "p.md");
    assert_eq!(
        github_slug("The Rust gate (NS12 adoption)"),
        "the-rust-gate-ns12-adoption"
    );
}

// Which checks a change starts.

use super::needs;

fn git(dir: &std::path::Path, args: &[&str]) {
    let said = karo_os::testkit::git::run(&dir.to_string_lossy(), args);
    assert!(said.ok(), "{args:?}: {}", said.err);
}

fn repo(tag: &str) -> karo_os::tempdir::TempDir {
    let dir = karo_gate_core::checks::scratch(tag);
    git(&dir, &["init", "-q", "-b", "main"]);
    dir
}

fn put(dir: &std::path::Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn commit(dir: &std::path::Path) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", "c"]);
}

fn based(dir: &std::path::Path) {
    git(dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
}

#[test]
fn a_rust_only_change_starts_none_of_the_python_checks() {
    karo_project::testkit::shop();
    let dir = repo("needs");
    put(&dir, "rust/a.rs", "fn f() {}\n");
    commit(&dir);
    based(&dir);
    let four = [
        "duplicate-defs",
        "function-cap",
        "partial-citations",
        "entry-headings",
    ];
    let ran = |dir: &std::path::Path| four.map(|c| needs(c, dir) == 0);
    put(&dir, "rust/a.rs", "fn f() { }\n");
    assert_eq!(ran(&dir), [false, false, false, false]);
    put(&dir, "pyproject.toml", "");
    assert_eq!(ran(&dir), [false, true, false, false]);
    std::fs::remove_file(dir.join("pyproject.toml")).unwrap();
    // each path is given to the rule that `needs` asks of every changed path, and is not put in the tree: that would ask git three
    // times a check and take several times the tenth of a second a test may take. `needs` itself is tested above and below
    let alone = |rel: &str, want: [bool; 4]| {
        assert_eq!(four.map(|c| super::reads(c, rel)), want, "{rel}");
    };
    alone("tools/a.py", [false, false, false, false]);
    alone("scripts/a.py", [false, true, false, false]);
    alone("tests/a.py", [true, true, false, false]);
    alone("pool/a.py", [true, true, false, false]);
    // the frozen maps' scripts are no function-cap's
    alone("pool/legacy/a.py", [true, false, false, false]);
    alone("ledgers/a.py", [true, true, false, false]);
    alone("ledgers/interactive/a.py", [true, true, false, false]);
    alone(
        "ledgers/interactive/assets/texts/x.md",
        [false, false, false, true],
    );
    alone("research/x.txt", [false, false, false, false]);
    alone(
        "research/questions/0001-a.html",
        [false, false, false, true],
    );
    alone(
        "research/questions/0001-a.notes.html",
        [false, false, true, true],
    );
    alone(
        "research/sources/010-works-cited/k.html",
        [false, false, true, false],
    );
    alone("research/archive/a/b.json", [false, false, true, false]);
    alone("research/source-access.json", [false, false, true, false]);
    alone(
        "research/to-download/part-003.md",
        [false, false, true, false],
    );
    alone("scripts/record/access_tags.py", [false, true, false, false]);
    alone(
        "rust/gate/crates/downloads/src/record/access_tags.rs",
        [false, false, true, false],
    );
    alone(
        "rust/gate/crates/downloads/src/record/downloads/parse.rs",
        [false, false, true, false],
    );
    alone(
        "ledgers/interactive/assets/siblings.json",
        [false, false, false, true],
    );
    alone(
        "rust/gate/crates/registry/src/kinds.rs",
        [false, false, false, true],
    );
    alone(
        "scripts/gates/check-duplicate-defs.py",
        [true, true, false, false],
    );
    // the program of a check that the project lists as its own; a list that cannot be read lets nothing pass unasked
    put(
        &dir,
        "rust/shop/stock/src/a.rs",
        "
",
    );
    assert_eq!(ran(&dir), [false, false, false, false]);
    let list = ".settings/project/checks.toml";
    let line = "partial-citations = \"tools/start project rust/shop/stock\"
";
    put(&dir, list, line);
    assert_eq!(ran(&dir), [false, false, true, false]);
    put(
        &dir,
        list,
        "partial-citations = 3
",
    );
    assert_eq!(ran(&dir), [true, true, true, true]);
    std::fs::remove_file(dir.join(list)).unwrap();
    assert_eq!(needs("something-else", &dir), 0);
    assert_eq!(needs("function-cap", &repo("needs-base")), 0);
}

// A file a check reads, moved to where it reads nothing, still starts the check: what it read is gone.
#[test]
fn a_file_moved_out_of_what_a_check_reads_starts_it() {
    let dir = repo("needs-moved");
    put(&dir, "scripts/a.py", "x = 1\n");
    put(&dir, "docs/a.md", "a\n");
    commit(&dir);
    based(&dir);
    git(&dir, &["mv", "scripts/a.py", "docs/a.py"]);
    assert_eq!(needs("function-cap", &dir), 0);
}

#[test]
fn needs_run_is_needs_exit_zero() {
    let dir = repo("needs-run");
    assert!(super::needs_run("function-cap", &dir));
}

// The checkout the tests run in, which the real git alone knows.
mod e2e {
    #[test]
    fn the_top_is_the_repository() {
        assert!(crate::top().join("rust").is_dir());
    }
}

// At a hand-in a check is started by the work applied on the base it names, not by a staged batch below that base.
#[test]
fn at_a_hand_in_a_row_is_started_by_the_work_on_the_base_it_names() {
    let dir = repo("needs-hand-in");
    put(&dir, "rust/a.rs", "fn f() {}\n");
    commit(&dir);
    based(&dir);
    put(&dir, "pyproject.toml", "");
    commit(&dir);
    let base = karo_gate_core::record::repo::git(&dir, &["rev-parse", "HEAD"]);
    let at = |f: &dyn Fn() -> i32| karo_gate_core::delta_base::with(base.trim(), f);
    assert_eq!(needs("function-cap", &dir), 0);
    assert_eq!(at(&|| needs("function-cap", &dir)), 1);
    // ...and the work's own file, uncommitted on the base, starts it
    put(&dir, "scripts/a.py", "");
    assert_eq!(at(&|| needs("function-cap", &dir)), 0);
}

// The items that the text checks and the process checks share.

#[test]
fn an_outcome_answers_each_way_and_a_self_test_by_its_verdict() {
    use super::Outcome;
    let ok = Outcome::selftest(true, "fine", "bad".to_owned());
    assert_eq!(
        (ok.stdout.as_str(), ok.stderr.as_str(), ok.code),
        ("fine", "", 0)
    );
    let bad = Outcome::selftest(false, "fine", "bad".to_owned());
    assert_eq!(
        (bad.stdout.as_str(), bad.stderr.as_str(), bad.code),
        ("", "bad", 1)
    );
    let usage = Outcome::usage("usage: x");
    assert_eq!(
        (usage.stdout.as_str(), usage.stderr.as_str(), usage.code),
        ("", "usage: x", 2)
    );
}

#[test]
fn the_delta_holds_the_changed_and_the_untracked_and_git_z_is_none_outside_a_repository() {
    let dir = repo("tree-delta-files");
    put(&dir, "a.md", "a\n");
    put(&dir, "b.md", "b\n");
    commit(&dir);
    based(&dir);
    put(&dir, "a.md", "a2\n");
    put(&dir, "new.md", "n\n");
    let mut got = super::delta_files(&dir);
    got.sort();
    assert_eq!(got, ["a.md", "new.md"]);
    // and once each from the tree read whole, whether or not its new file is staged
    let git = |args: &[&str]| karo_gate_core::ci::fixtures::git(&dir, args);
    git(&["add", "-A"]);
    let read = format!("{} {}", git(&["write-tree"]), dir.display());
    git(&["reset", "-q"]);
    let by_read = karo_base::untracked::given(&read, || super::delta_files(&dir));
    assert_eq!(by_read, got);
    let nowhere = karo_gate_core::checks::scratch("tree-not-a-repo");
    assert_eq!(super::git_z(&nowhere, &["status", "-z"]), None);
}

#[test]
fn frontmatter_reads_both_keys_and_refuses_a_file_without_any() {
    let fm =
        super::frontmatter("---\nname: x\nmodel: opus\neffort: high\ndescription: a: b\n---\nbody")
            .unwrap();
    assert_eq!(fm.get("model").map(String::as_str), Some("opus"));
    assert_eq!(fm.get("effort").map(String::as_str), Some("high"));
    assert_eq!(fm.get("description").map(String::as_str), Some("a: b"));
    assert_eq!(super::frontmatter("no frontmatter here"), None);
}

// Where no landing base is named and git finds none, the delta is read from HEAD.
#[test]
fn a_tree_with_no_base_reads_its_delta_from_head() {
    let _none = karo_os::testkit::git::elsewhere();
    let d = karo_os::tempdir::TempDir::new("delta-base-none");
    assert_eq!(super::delta_base(&d), "HEAD");
}

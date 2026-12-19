// Which reds a re-check on `staging`'s tip answers (465 T20), and over which crates (465 T22).

use super::*;
use l7r_gate_core::ci::fixtures::{put, scratch};

fn units(us: &[&str]) -> Vec<String> {
    us.iter().map(|u| (*u).to_owned()).collect()
}

fn owned(xs: &[&str]) -> Vec<String> {
    units(xs)
}

#[test]
fn one_step_over_crate_units_is_checkable_each_crate_once() {
    let got = checkable(&units(&[
        "rust/gate lint",
        "rust/gate/crates/lane rust/gate lint",
    ]));
    assert_eq!(
        got,
        Some((
            "lint".to_owned(),
            vec!["rust/gate".to_owned(), "rust/gate/crates/lane".to_owned()]
        ))
    );
}

// 465 T22: a cover-build or cover-run unit is the crate-scoped `cover` step over its crates, a file the cover step names one of them.
#[test]
fn cover_units_are_one_cover_step_over_their_crates_and_files() {
    let got = checkable(&units(&[
        "rust/a rust/b cover-build",
        "rust/b cover-run",
        "rust/c/src/x.rs cover-run",
    ]));
    let want = owned(&["rust/a", "rust/b", "rust/c/src/x.rs"]);
    assert_eq!(got, Some(("cover".to_owned(), want)));
}

// 465 T22: a failing test's file is the `test` step beside a crate's red test line.
#[test]
fn a_failing_test_s_file_is_the_test_step() {
    let got = checkable(&units(&["rust/a/src/x.rs test", "rust/b test"]));
    let want = owned(&["rust/a/src/x.rs", "rust/b"]);
    assert_eq!(got, Some(("test".to_owned(), want)));
}

// 465 T22's f97: the recorded shape of a failing test under coverage - its crate's `cover-run` beside its file's `test` - is one
// `cover` run over both, whichever comes first.
#[test]
fn a_test_beside_a_cover_run_is_one_cover_step() {
    let got = checkable(&units(&[
        "rust/a cover-run",
        "rust/a/src/t.rs test",
        "rust/a cover-run",
    ]));
    let want = owned(&["rust/a", "rust/a/src/t.rs"]);
    assert_eq!(got, Some(("cover".to_owned(), want)));
    let got = checkable(&units(&["rust/b/src/t.rs test", "rust/a cover-build"]));
    let want = owned(&["rust/b/src/t.rs", "rust/a"]);
    assert_eq!(got, Some(("cover".to_owned(), want)));
}

#[test]
fn other_reds_are_not_checkable() {
    for us in [
        &["a build"][..],
        &["lint"],
        &["a b c (+2 more) lint"],
        &["a b c (+2 more) cover-build"],
        &["a lint", "b test"],
        &["a lint", "b cover-run"],
        &["a test", "b format"],
        &["hooks agent-model-hooks.sh"],
        &["first-pass T01: refused"],
        &[],
    ] {
        assert_eq!(checkable(&units(us)), None, "{us:?}");
    }
}

// A tree with a workspace manifest at `rust/`, the crate `rust/x` and its file, and a file under no crate.
fn tree(tag: &str) -> l7r_base::tempdir::TempDir {
    let d = scratch(tag);
    put(
        d.path(),
        "rust/Cargo.toml",
        "[workspace]\nmembers = [\"x\"]\n",
    );
    put(d.path(), "rust/x/Cargo.toml", "[package]\nname = \"x\"\n");
    put(d.path(), "rust/x/src/deep/a.rs", "\n");
    put(d.path(), "rust/top.rs", "\n");
    d
}

// 465 T22: a crate is itself, a file is the nearest crate holding it (`[package]`, not the workspace's manifest), each once.
#[test]
fn a_file_s_crate_is_the_nearest_package_above_it() {
    let d = tree("recheck-crates");
    let got = crates_of(d.path(), &owned(&["rust/x/src/deep/a.rs", "rust/x"]));
    assert_eq!(got, Some(owned(&["rust/x"])));
}

// 465 T22: a path the tip lacks, or a file under no crate, leaves the red as it was (no re-check).
#[test]
fn a_missing_path_or_a_file_under_no_crate_is_not_checkable() {
    let d = tree("recheck-none");
    assert_eq!(crates_of(d.path(), &owned(&["rust/gone"])), None);
    assert_eq!(
        crates_of(d.path(), &owned(&["rust/x", "rust/top.rs"])),
        None
    );
}

#[test]
fn only_a_green_re_check_of_the_frozen_snapshot_waits() {
    let lane = vec![
        json!({"event": EVENT, "code": 1, "frozen": "d1"}),
        json!({"event": EVENT, "code": 0, "frozen": "d2"}),
    ];
    assert!(!waits(&lane, "d1"));
    assert!(waits(&lane, "d2"));
    assert!(!waits(&lane, "d3"));
}

// A clone at `base` holding the crate `rust/c`, with `staging` (where `staged`) one commit on, `f.txt` changed there.
struct World {
    _dir: l7r_base::tempdir::TempDir,
    root: std::path::PathBuf,
    common: std::path::PathBuf,
    base: String,
}

fn world(tag: &str, staged: bool) -> World {
    use l7r_gate_core::ci::fixtures::{commit, git as fx};
    let dir = l7r_base::tempdir::TempDir::new(tag);
    let root = dir.join("clone");
    std::fs::create_dir_all(&root).unwrap();
    fx(&root, &["init", "-q", "-b", "main"]);
    fx(&root, &["config", "user.email", "t@t"]);
    fx(&root, &["config", "user.name", "t"]);
    commit(&root, "rust/c/Cargo.toml", "[package]\n");
    commit(&root, "f.txt", "x\n");
    let base = fx(&root, &["rev-parse", "HEAD"]);
    if staged {
        commit(&root, "f.txt", "y\n");
        fx(&root, &["branch", "staging"]);
        fx(&root, &["checkout", "-q", "--detach", &base]);
    }
    let common = root.join(".git");
    World {
        _dir: dir,
        root,
        common,
        base,
    }
}

fn lane(w: &World) -> Lane<'_> {
    Lane {
        common: &w.common,
        now: &|| 0.0,
        env: &|_| None,
        moved: Box::leak(Box::default()),
    }
}

fn red(units: &[&str], attempt: &str) -> Redden {
    Redden {
        n: 1,
        attempt: attempt.to_owned(),
        units: units.iter().map(|u| (*u).to_owned()).collect(),
        one_pass: Vec::new(),
        verdict: crate::attribute::Verdict::Unplaced,
        review: Vec::new(),
        own: Vec::new(),
        stray: crate::attribute::Verdict::Unplaced,
        lint: crate::run::fixup::head::Lint::default(),
    }
}

fn head(w: &World) -> String {
    l7r_gate_core::ci::fixtures::git(&w.root, &["rev-parse", "HEAD"])
}

fn rechecks(w: &World) -> Vec<Value> {
    log::read(&w.common)
        .to_vec()
        .into_iter()
        .filter(|x| x["event"] == EVENT)
        .collect()
}

#[test]
fn no_staging_branch_drops_nothing_and_runs_nothing() {
    let w = world("lane-recheck-nostaging", false);
    let l = lane(&w);
    // the fixture's clock and environment, which no re-check reads
    assert_eq!(((l.now)(), (l.env)("X")), (0.0, None));
    let r = red(&["rust/c lint"], "/nowhere/lane-1-1.log");
    let got = dropped(&l, "lane-1", &w.base, &w.root, &[], &r).unwrap();
    assert_eq!(got, None);
    assert!(rechecks(&w).is_empty());
}

#[test]
fn a_checkout_of_the_tip_that_fails_puts_head_back_and_drops_nothing() {
    let w = world("lane-recheck-checkout", true);
    // an uncommitted edit to the file the tip changes: git refuses the checkout
    l7r_gate_core::ci::fixtures::put(&w.root, "f.txt", "dirty\n");
    let r = red(&["rust/c lint"], "/nowhere/lane-1-1.log");
    let got = dropped(&lane(&w), "lane-1", &w.base, &w.root, &[], &r).unwrap();
    assert_eq!(got, None);
    assert_eq!(head(&w), w.base);
    assert!(rechecks(&w).is_empty());
}

#[test]
fn a_crate_the_tip_lacks_runs_nothing_and_drops_nothing() {
    let w = world("lane-recheck-nocrate", true);
    let r = red(&["rust/gone lint"], "/nowhere/lane-1-1.log");
    let got = dropped(&lane(&w), "lane-1", &w.base, &w.root, &[], &r).unwrap();
    assert_eq!(got, None);
    assert_eq!(head(&w), w.base);
    assert!(rechecks(&w).is_empty());
}

#[test]
fn an_attempt_file_that_cannot_be_created_is_a_run_that_could_not_start() {
    let w = world("lane-recheck-noattempt", true);
    let attempt = w.root.join("no-such-dir").join("lane-1-1.log");
    let r = red(&["rust/c lint"], &attempt.to_string_lossy());
    let got = dropped(&lane(&w), "lane-1", &w.base, &w.root, &[], &r).unwrap();
    assert_eq!(got, None);
    assert_eq!(head(&w), w.base);
    let lines = rechecks(&w);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["code"], -1);
    assert_eq!(lines[0]["step"], "lint");
}

// A staged world whose crate `rust/c` holds the test file `src/t.rs` and one feature directory (a re-check's `SPECIFY_FEATURE`), and beside it `extra` (a path and its text) where given.
fn world_with(tag: &str, extra: Option<(&str, &str)>) -> World {
    use l7r_gate_core::ci::fixtures::{commit, git as fx};
    let w = world(tag, false);
    commit(&w.root, "rust/c/src/t.rs", "\n");
    commit(&w.root, "specs/001-x/spec.md", "\n");
    if let Some((path, text)) = extra {
        commit(&w.root, path, text);
    }
    let base = fx(&w.root, &["rev-parse", "HEAD"]);
    commit(&w.root, "f.txt", "y\n");
    fx(&w.root, &["branch", "staging"]);
    fx(&w.root, &["checkout", "-q", "--detach", &base]);
    World { base, ..w }
}

// 465 T23 (lane-59's f98): a `test` unit is folded into `cover` only where its crate's `cargo test` is its unit tests alone
// (`rustc`'s `unit_tests_only`), as the gate lets a green cover answer only there. A crate with an integration test (`tests/`), whose
// `test` unit a coverage build (`--lib`) never runs, beside a `cover-run`: no re-check, the red goes on as before.
#[test]
fn a_test_of_a_crate_with_more_than_unit_tests_beside_a_cover_run_is_not_re_checked() {
    let w = world_with(
        "lane-recheck-notunit",
        Some(("rust/c/tests/it.rs", "#[test]\nfn t() {}\n")),
    );
    let attempt = w.root.with_file_name("lane-1-1.log");
    let r = red(
        &["rust/c cover-run", "rust/c/src/t.rs test"],
        &attempt.to_string_lossy(),
    );
    let got = dropped(&lane(&w), "lane-1", &w.base, &w.root, &[], &r).unwrap();
    assert_eq!(got, None);
    assert_eq!(head(&w), w.base);
    assert!(rechecks(&w).is_empty());
}

// 465 T23: the same red over a crate of unit tests alone is one `cover` re-check (red here: the fixture has no Makefile).
#[test]
fn a_test_of_a_unit_tests_only_crate_beside_a_cover_run_is_one_cover_re_check() {
    let w = world_with("lane-recheck-unit", None);
    let attempt = w.root.with_file_name("lane-1-1.log");
    let r = red(
        &["rust/c cover-run", "rust/c/src/t.rs test"],
        &attempt.to_string_lossy(),
    );
    let got = dropped(&lane(&w), "lane-1", &w.base, &w.root, &[], &r).unwrap();
    assert_eq!(got, None);
    assert_eq!(head(&w), w.base);
    let lines = rechecks(&w);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["step"], "cover");
    assert_eq!(lines[0]["crates"], json!(["rust/c"]));
    assert_ne!(lines[0]["code"], 0);
}

// 489 T77 (lane-587): a red is asked again only where `staging` moved since the batch's re-check; another batch's re-check is not its own.
#[test]
fn a_batch_is_asked_once_a_tip() {
    let line = |id: &str, tip: &str| json!({"event": EVENT, "batch": id, "staging": tip});
    let lines = [line("lane-1", "a"), line("lane-2", "b")];
    assert!(asked(&lines, "lane-1", Some("a")));
    assert!(!asked(&lines, "lane-1", Some("b")));
    assert!(!asked(&lines, "lane-1", None));
}

// 465 T20: a green re-check's end line names the units, the tip, the step and its output; only such a batch's frozen tip waits.
#[test]
fn a_green_re_check_ends_the_batch_by_its_line_and_holds_its_frozen_tip() {
    use crate::run::fixup::tests::{changes, gap, redden, reds};
    let r = redden(&reds(&[], &gap("a.txt")), &changes(&["a.txt"]));
    let said = mended(
        "lane-1",
        "0123456789ab",
        &r,
        ("cover", "fedcba987654", "kept.log"),
    );
    for words in [
        "develop's snapshot 0123456789)",
        "in a.txt cover-run - green on staging's tip fedcba9876 (cover over",
        "repair dropped, nothing ejected",
        "next snapshot: kept.log",
    ] {
        assert!(said.contains(words), "{said}");
    }
    let line = |code: i32| [json!({"event": EVENT, "code": code, "frozen": "d"})];
    assert!(waits(&line(0), "d"));
    assert!(!waits(&line(1), "d") && !waits(&line(0), "e"));
}

// Which reds a re-check on `staging`'s tip answers, and over which crates.

use super::*;
use crate::run::seam::Action;
use karo_gate_core::ci::fixtures::{put, scratch};

fn units(us: &[&str]) -> Vec<String> {
    us.iter().map(|u| (*u).to_owned()).collect()
}

fn owned(xs: &[&str]) -> Vec<String> {
    units(xs)
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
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

// A cover-build or cover-run unit is the `cover` step over its crates, a file that the cover step names among them.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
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

// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_failing_test_s_file_is_the_test_step() {
    let got = checkable(&units(&["rust/a/src/x.rs test", "rust/b test"]));
    let want = owned(&["rust/a/src/x.rs", "rust/b"]);
    assert_eq!(got, Some(("test".to_owned(), want)));
}

// A test that fails under coverage is recorded as its crate's `cover-run` beside its file's `test`. The two are one `cover` run
// over both, whichever comes first.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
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

// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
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
fn tree(tag: &str) -> karo_os::tempdir::TempDir {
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

// A crate is itself, and a file's crate is the nearest one holding it (`[package]`, not the workspace's manifest), each once.
#[test]
fn a_file_s_crate_is_the_nearest_package_above_it() {
    let d = tree("recheck-crates");
    let got = crates_of(d.path(), &owned(&["rust/x/src/deep/a.rs", "rust/x"]));
    assert_eq!(got, Some(owned(&["rust/x"])));
}

// Where the tip lacks a path, or a file is under no crate, no re-check is made and the red stands.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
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

// A lane whose log is under `common`, its clock and environment read by no re-check.
fn lane_at(common: &std::path::Path) -> Lane<'_> {
    Lane {
        common,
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
        reds: Vec::new(),
        one_pass: Vec::new(),
        verdict: crate::attribute::Verdict::Unplaced,
        review: Vec::new(),
        own: Vec::new(),
        stray: crate::attribute::Verdict::Unplaced,
        lint: crate::run::fixup::head::Lint::default(),
    }
}

fn rechecks(common: &std::path::Path) -> Vec<Value> {
    log::read(common)
        .to_vec()
        .into_iter()
        .filter(|x| x["event"] == EVENT)
        .collect()
}

// With no `staging` tip the step ends at once, nothing run or written.
#[test]
fn no_staging_branch_drops_nothing_and_runs_nothing() {
    let check = checkable(&units(&["rust/c lint"]));
    let desc = described(&[], ("lane-1", "d1"), check.clone(), None, "c1".to_owned());
    assert_eq!(desc.tip, None);
    assert_eq!(step::next(&desc, &[]), Action::End(false));
    // the snapshot the batch first froze, and its re-check at this tip already, read off the log
    let lines = [
        json!({"event": "run", "batch": "lane-1", "snapshot": "d8"}),
        json!({"event": "batch", "batch": "lane-0", "snapshot": "d9"}),
        json!({"event": "batch", "batch": "lane-1", "snapshot": "d0"}),
        json!({"event": EVENT, "batch": "lane-1", "staging": "s1"}),
    ];
    let desc = described(
        &lines,
        ("lane-1", "d1"),
        check,
        Some("s1".to_owned()),
        "c1".to_owned(),
    );
    let want = (["d1".to_owned(), "d0".to_owned()], true, "c1".to_owned());
    assert_eq!((desc.snapshots, desc.done, desc.back), want);
}

// What the tip's files say: the red's crates there, none where a path is gone; and whether a `cover` run answers its `test` units,
// which it does for a crate of unit tests alone and not for one with an integration test (`tests/`), which a coverage build
// (`--lib`) never runs.
#[test]
fn a_crate_the_tip_lacks_or_more_than_unit_tests_is_read_off_the_tip_s_files() {
    let d = tree("recheck-on-tip");
    let desc = |paths: &[&str]| Desc {
        check: Some(("cover".to_owned(), owned(paths))),
        ..Desc::default()
    };
    let us = owned(&["rust/x cover-run", "rust/x/src/deep/a.rs test"]);
    let unit = on_tip(d.path(), &desc(&["rust/x", "rust/x/src/deep/a.rs"]), &us);
    let want = OnTip {
        crates: Some(owned(&["rust/x"])),
        cover: true,
    };
    assert_eq!(unit, want);
    let gone = on_tip(d.path(), &desc(&["rust/gone"]), &owned(&["rust/gone lint"]));
    assert_eq!(gone.crates, None);
    put(d.path(), "rust/x/tests/it.rs", "#[test]\nfn t() {}\n");
    assert!(!on_tip(d.path(), &desc(&["rust/x"]), &us).cover);
}

// An attempt file that cannot be created is a run that could not start (-1): no `make` is asked, and the line says so.
#[test]
fn an_attempt_file_that_cannot_be_created_is_a_run_that_could_not_start() {
    let d = tree("recheck-noattempt");
    let kept = d.path().join("no-such-dir").join("lane-1-1.log");
    let kept = kept.to_string_lossy().into_owned();
    let crates = owned(&["rust/x"]);
    assert_eq!(run(d.path(), "lane-1", &[], "lint", &crates, &kept), Ok(-1));
    let l = lane_at(d.path());
    // the fixture's clock and environment, which no re-check reads
    assert_eq!(((l.now)(), (l.env)("X")), (0.0, None));
    let check = checkable(&units(&["rust/x lint"]));
    let desc = described(
        &[],
        ("lane-1", "d1"),
        check,
        Some("s1".to_owned()),
        "c1".to_owned(),
    );
    let r = red(&["rust/x lint"], &kept);
    let on = On {
        id: "lane-1",
        tree: d.path(),
        set: &[],
        r: &r,
        kept: kept.clone(),
    };
    let said = act(&l, &on, &desc, Do::Line { code: -1, crates });
    assert_eq!(said, Ok(Outcome::Line { code: -1 }));
    let lines = rechecks(d.path());
    assert_eq!(lines.len(), 1);
    let got = (&lines[0]["code"], &lines[0]["step"], &lines[0]["staging"]);
    assert_eq!(got, (&json!(-1), &json!("lint"), &json!("s1")));
}

// A red is checked again only where `staging` has moved since the batch's last re-check; another batch's does not count.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_batch_is_asked_once_a_tip() {
    let line = |id: &str, tip: &str| json!({"event": EVENT, "batch": id, "staging": tip});
    let lines = [line("lane-1", "a"), line("lane-2", "b")];
    assert!(asked(&lines, "lane-1", Some("a")));
    assert!(!asked(&lines, "lane-1", Some("b")));
    assert!(!asked(&lines, "lane-1", None));
}

// A green re-check's end line names the units, the tip, the step and its output. Only the tip such a batch froze is waited on.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_green_re_check_ends_the_batch_by_its_line_and_holds_its_frozen_tip() {
    use crate::run::bare::{changes, gap, redden, reds};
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

// The re-check whole on a real clone: `staging`'s tip read by git and checked out, the run asked for, and the tree put back. That
// is git's own work, which no description can stand in for; the decisions are tested in `step/tests.rs` and above.
mod e2e {
    use super::*;

    // A clone at `base` holding the crate `rust/c` and `f.txt`.
    struct World {
        _dir: karo_os::tempdir::TempDir,
        root: std::path::PathBuf,
        common: std::path::PathBuf,
        base: String,
    }

    fn world(tag: &str) -> World {
        use karo_gate_core::ci::fixtures::{commit, git as fx};
        let dir = karo_os::tempdir::TempDir::new(tag);
        let root = dir.join("clone");
        std::fs::create_dir_all(&root).unwrap();
        fx(&root, &["init", "-q", "-b", "main"]);
        fx(&root, &["config", "user.email", "t@t"]);
        fx(&root, &["config", "user.name", "t"]);
        commit(&root, "rust/c/Cargo.toml", "[package]\n");
        commit(&root, "f.txt", "x\n");
        let base = fx(&root, &["rev-parse", "HEAD"]);
        let common = root.join(".git");
        World {
            _dir: dir,
            root,
            common,
            base,
        }
    }

    fn lane(w: &World) -> Lane<'_> {
        lane_at(&w.common)
    }

    fn head(w: &World) -> String {
        karo_gate_core::ci::fixtures::git(&w.root, &["rev-parse", "HEAD"])
    }

    // A world whose crate `rust/c` holds the test file `src/t.rs` and one feature directory (a re-check's `SPECIFY_FEATURE`), with
    // `staging` one commit on, `f.txt` changed there.
    fn world_with(tag: &str) -> World {
        use karo_gate_core::ci::fixtures::{commit, git as fx};
        let w = world(tag);
        commit(&w.root, "rust/c/src/t.rs", "\n");
        commit(&w.root, "specs/open/features/001-x/spec.md", "\n");
        let base = fx(&w.root, &["rev-parse", "HEAD"]);
        commit(&w.root, "f.txt", "y\n");
        fx(&w.root, &["branch", "staging"]);
        fx(&w.root, &["checkout", "-q", "--detach", &base]);
        World { base, ..w }
    }

    // The red of a crate of unit tests alone is one `cover` re-check. It is red here, since the fixture has no Makefile.
    // Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
    #[test]
    fn a_test_of_a_unit_tests_only_crate_beside_a_cover_run_is_one_cover_re_check() {
        let w = world_with("lane-recheck-unit");
        let attempt = w.root.with_file_name("lane-1-1.log");
        let r = red(
            &["rust/c cover-run", "rust/c/src/t.rs test"],
            &attempt.to_string_lossy(),
        );
        let got = dropped(&lane(&w), "lane-1", &w.base, &w.root, &[], &r).unwrap();
        assert_eq!(got, None);
        assert_eq!(head(&w), w.base);
        let lines = rechecks(&w.common);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0]["step"], "cover");
        assert_eq!(lines[0]["crates"], json!(["rust/c"]));
        assert_ne!(lines[0]["code"], 0);
    }
}

// A test or a coverage run asks the machine as it is now; a lint and a format read the tree alone and stand on their kept greens.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_afresh.
#[test]
fn a_re_check_of_tests_stands_on_no_kept_green() {
    for (step, fresh) in [
        ("test", true),
        ("cover", true),
        ("lint", false),
        ("format", false),
    ] {
        let words = words(step, &owned(&["rust/a", "rust/b"]));
        assert_eq!(
            words[2..4],
            [format!("STEP={step}"), "CRATE=rust/a rust/b".to_owned()]
        );
        let asked = words.iter().any(|w| w == "KARO_RUST_FRESH=1");
        assert_eq!(asked, fresh, "{step}");
    }
}

// A red that no one run answers is not re-checked, and nothing more is read of it.
#[test]
fn a_red_no_one_run_answers_reads_no_tip() {
    let dir = karo_os::tempdir::TempDir::new("lane-recheck-none");
    let r = red(&["review f1 scope"], "/a.log");
    let desc = read(&lane_at(dir.path()), "lane-1", "d1", dir.path(), &r);
    assert_eq!(desc, Ok(Desc::default()));
}

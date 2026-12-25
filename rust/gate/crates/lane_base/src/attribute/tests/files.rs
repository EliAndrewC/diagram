// A red that names a file goes to the change holding that file: a line no test reaches, a failing test, a check of the whole tree.

use super::*;

// A real batch's coverage red: the gate's lines no test reaches, verbatim, under the lane's tree. Both crates' `cover-run` Phase
// lines were green, so these lines are all the record holds of it.
const LANE: &str = "/diagram/.clones/diagram-backlog-land";
const T545: &str = "rust-checks: cover FAILED on rust/gate/crates/plan
/diagram/.clones/diagram-backlog-land/rust/gate/crates/plan/src/plan/split.rs - lines no test reaches: 88, 208
/diagram/.clones/diagram-backlog-land/rust/gate/crates/plan/src/plan/split/tests.rs - lines no test reaches: 70, 99, 130, 196

rust-checks: cover FAILED on rust/guard/shared
\u{1b}[1m/diagram/.clones/diagram-backlog-land/rust/guard/shared/records/src/features/archive/report.rs - lines no test reaches: 127\u{1b}[0m
/diagram/.clones/diagram-backlog-land/rust/guard/shared/records/src/features/archive/report/tests.rs - lines no test reaches: 62
";

fn batch_462_3() -> [Change; 6] {
    [
        change(
            &[
                "rust/gate/crates/plan/src/plan.rs",
                "rust/gate/crates/plan/src/plan/history.rs",
            ],
            &["T543"],
        ),
        change(
            &[
                "rust/gate/crates/plan/src/plan.rs",
                "rust/gate/crates/plan/src/plan/split.rs",
                "rust/gate/crates/plan/src/plan/split/tests.rs",
                "rust/guard/shared/records/src/features/archive/report.rs",
                "rust/guard/shared/records/src/features/archive/report/tests.rs",
            ],
            &["T545", "T555"],
        ),
        change(
            &["rust/gate/crates/rustc/src/rustc/cover.rs"],
            &["T146", "T206"],
        ),
        change(
            &["rust/gate/crates/bundle/src/record/bundle/depiction.rs"],
            &["T107", "T173"],
        ),
        change(
            &["rust/guard/shared/records/src/checks/planhold.rs"],
            &["T120"],
        ),
        change(
            &["rust/gate/crates/measure/src/measure/task_time.rs"],
            &["T544"],
        ),
    ]
}

#[test]
fn a_line_no_test_reaches_names_the_change_that_touches_its_file() {
    let (start, end) = ("2026-11-28T03:01:00.000Z", "2026-11-28T03:02:00.000Z");
    let events = [
        phase("cover-run", 0, start, end, LANE, &["rust/gate/crates/plan"]),
        phase("cover-run", 0, start, end, LANE, &["rust/guard/shared"]),
    ];
    let read = reds(&events, SPAN, &at(LANE), T545);
    let shown: Vec<&str> = read.iter().map(|u| u.unit.as_str()).collect();
    let files = [
        "rust/gate/crates/plan/src/plan/split.rs cover-run",
        "rust/gate/crates/plan/src/plan/split/tests.rs cover-run",
        "rust/guard/shared/records/src/features/archive/report.rs cover-run",
        "rust/guard/shared/records/src/features/archive/report/tests.rs cover-run",
    ];
    assert_eq!(shown, files);
    assert_eq!(
        attribute(&read, &batch_462_3()),
        Verdict::Placed(vec![(1, files.iter().map(|f| (*f).to_owned()).collect())])
    );
    // a file that two changes touch makes them the candidates of a halving; files no change touches are unplaced
    let mut two = batch_462_3();
    two[0]
        .files
        .push("rust/gate/crates/plan/src/plan/split.rs".to_owned());
    assert_eq!(attribute(&read, &two), Verdict::Candidates(vec![0, 1]));
    let none = &batch_462_3()[2..];
    assert_eq!(attribute(&read, none), Verdict::Unplaced);
    // beside another red unit, each is placed on its own change
    let lint = [phase(
        "lint",
        1,
        start,
        end,
        LANE,
        &["rust/gate/crates/rustc"],
    )];
    let mut both = reds(&lint, SPAN, &at(LANE), T545);
    assert_eq!(both.len(), 5);
    let verdict = attribute(&both, &batch_462_3());
    assert!(
        matches!(&verdict, Verdict::Placed(p) if p.iter().map(|(i, _)| *i).collect::<Vec<_>>() == [1, 2])
    );
    // a path outside the tree is kept whole, and names a change only by that whole path
    both = reds(
        &[],
        SPAN,
        &at("/lane"),
        "/elsewhere/x.rs - lines no test reaches: 3\n",
    );
    assert_eq!(both[0].unit, "/elsewhere/x.rs cover-run");
    assert_eq!(
        attribute(&both, &[change(&["x.rs"], &["T01"])]),
        Verdict::Unplaced
    );
}

// A real failing test, as cargo prints it: its file from the workspace's root, `rust/`.
const PANIC: &str = "---- record::bundle::depiction::tests::a_depiction_bundle_with_its_crop stdout ----

thread 'record::bundle::depiction::tests::a_depiction_bundle_with_its_crop' panicked at gate/crates/bundle/src/record/bundle/depiction/tests.rs:63:5:
";

// A failing test is placed on the change whose delta holds its file, where its crate's red alone names every change under the
// crate.
#[test]
fn a_failing_test_names_the_change_that_holds_its_file_over_its_crate_s_others() {
    let (a, b) = ("2026-11-28T03:01:00.000Z", "2026-11-28T03:02:00.000Z");
    let events = [phase(
        "test",
        101,
        a,
        b,
        "/lane",
        &["rust/gate/crates/bundle"],
    )];
    let batch = [
        change(
            &["rust/gate/crates/bundle/src/record/bundle/check.rs"],
            &["T1"],
        ),
        change(
            &["rust/gate/crates/bundle/src/record/bundle/depiction/tests.rs"],
            &["T2"],
        ),
    ];
    let r = reds(&events, SPAN, &at("/lane"), PANIC);
    assert_eq!(
        attribute(&r, &batch),
        Verdict::Placed(vec![(
            1,
            vec!["rust/gate/crates/bundle/src/record/bundle/depiction/tests.rs test".to_owned()]
        )])
    );
    // a failing test in a file no change holds leaves the crate's red to name them
    let elsewhere = PANIC.replace("depiction/tests.rs", "other.rs");
    let r = reds(&events, SPAN, &at("/lane"), &elsewhere);
    assert_eq!(attribute(&r, &batch), Verdict::Candidates(vec![0, 1]));
    assert_eq!(refusal(&r, &batch), Refusal::None);
}

// A real failing test of the file-size check, its panic message whole.
const FILE_SCALE: &str = "\
---- checks::file_scale::tests::the_repository_itself_is_under_the_bar_and_a_relative_root_prints_relative_paths stdout ----

thread 'checks::file_scale::tests::the_repository_itself_is_under_the_bar_and_a_relative_root_prints_relative_paths' panicked at gate/crates/checks/src/checks/file_scale/tests.rs:208:5:
assertion `left == right` failed
  left: [(\"rust/guard/shared/records/src/tree.rs\", 1005)]
 right: []
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    checks::file_scale::tests::the_repository_itself_is_under_the_bar_and_a_relative_root_prints_relative_paths
";

// A real failing test of the regex check, its panic message whole.
const REGEX_SCANS: &str = "\
---- checks::documents::regex_scans::every_regex_is_built_unlimited_and_every_scan_ends_on_its_error stdout ----

thread 'checks::documents::regex_scans::every_regex_is_built_unlimited_and_every_scan_ends_on_its_error' panicked at gate/crates/checks/src/checks/documents/regex_scans.rs:129:5:
assertion `left == right` failed
  left: [\"rust/guard/src/suite_tools/deps/own/readers.rs:94: `Regex::new` keeps fancy_regex's 1,000,000-step limit, past which a search errs (a scan spins, a single search reads as no match) - build it with `l7r_text::regex::build(pattern)` (in the guard crate `l7r_text::regex::build`), or `regex::builder(pattern)` to set another option first\"]
 right: []
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
";

// The three changes of the snapshot those two reds came from: one touched only the checks crate the repo-wide tests live in, one
// grew `tree.rs` past the bar, one wrote `readers.rs`'s `Regex::new`.
fn snapshot_558_560() -> [Change; 3] {
    [
        change(
            &["rust/gate/crates/checks/src/checks/claims_pointers.rs"],
            &["463:T043"],
        ),
        change(&["rust/guard/shared/records/src/tree.rs"], &["467:T06"]),
        change(
            &["rust/guard/src/suite_tools/deps/own/readers.rs"],
            &["467:T38"],
        ),
    ]
}

// A repo-wide check's red names the paths its failure names: a path the panic's message names that a change holds is placed on
// that change before the test's crate, whose own change did nothing wrong.
#[test]
fn a_repo_wide_check_s_red_names_the_change_holding_a_path_its_failure_names_over_the_test_s_crate()
{
    let (a, b) = ("2026-11-28T03:01:00.000Z", "2026-11-28T03:02:00.000Z");
    let events = [phase(
        "test",
        101,
        a,
        b,
        "/lane",
        &["rust/gate/crates/checks"],
    )];
    let batch = snapshot_558_560();
    let test = "rust/gate/crates/checks/src/checks/file_scale/tests.rs";
    let r = reds(&events, SPAN, &at("/lane"), FILE_SCALE);
    assert_eq!(
        attribute(&r, &batch),
        Verdict::Placed(vec![(
            1,
            vec![format!(
                "rust/guard/shared/records/src/tree.rs named by {test} test"
            )]
        )])
    );
    let test = "rust/gate/crates/checks/src/checks/documents/regex_scans.rs";
    let r = reds(&events, SPAN, &at("/lane"), REGEX_SCANS);
    assert_eq!(
        attribute(&r, &batch),
        Verdict::Placed(vec![(
            2,
            vec![format!(
                "rust/guard/src/suite_tools/deps/own/readers.rs named by {test} test"
            )]
        )])
    );
    // a named path no change holds is dropped, and the test's crate names its change
    let r = reds(&events, SPAN, &at("/lane"), FILE_SCALE);
    assert_eq!(
        attribute(&r, &batch[..1]),
        Verdict::Placed(vec![(0, vec!["rust/gate/crates/checks test".to_owned()])])
    );
    // an absolute path under the tree is read from its root; a URL, a bare word and a module path are no path
    let other = FILE_SCALE.replace(
        "\"rust/guard/shared/records/src/tree.rs\"",
        "\"/lane/rust/guard/shared/records/src/tree.rs\", https://example.org/a.rs l7r_text::regex",
    );
    let r = reds(&events, SPAN, &at("/lane"), &other);
    assert_eq!(
        attribute(&r, &batch),
        Verdict::Placed(vec![(
            1,
            vec![format!(
                "rust/guard/shared/records/src/tree.rs named by {} test",
                "rust/gate/crates/checks/src/checks/file_scale/tests.rs"
            )]
        )])
    );
    let named: Vec<String> = r
        .into_iter()
        .map(|u| u.unit)
        .filter(|u| u.contains(" named by "))
        .collect();
    assert_eq!(named.len(), 1);
}

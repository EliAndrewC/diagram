//! The attribution's readers and its phase-2 verdict (feature 461 T15).

use std::path::Path;

use serde_json::{json, Value};

use super::{
    attribute, drop_own_review_row, reds, refusal, static_reds, Change, Kind, Red, Refusal, Verdict,
};

const SPAN: (&str, &str) = ("2026-11-28T03:00:00.000Z", "2026-11-28T03:10:00.000Z");

fn phase(step: &str, code: i32, t0: &str, t1: &str, clone: &str, crates: &[&str]) -> Value {
    json!({"ev": "Phase", "src": "rust", "step": step, "t0": t0, "t1": t1, "code": code, "clone": clone, "crates": crates})
}

fn units(events: &[Value], output: &str) -> Vec<String> {
    reds(events, SPAN, Path::new("/lane"), output)
        .into_iter()
        .map(|r| r.unit)
        .collect()
}

fn change(files: &[&str], tasks: &[&str]) -> Change {
    Change {
        files: files.iter().map(|f| (*f).to_owned()).collect(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
    }
}

#[test]
fn a_red_phase_line_in_the_attempt_s_span_and_tree_names_its_crates_once() {
    let (a, b) = ("2026-11-28T03:01:00.000Z", "2026-11-28T03:02:00.000Z");
    let events = [
        phase(
            "test",
            101,
            a,
            b,
            "/lane",
            &["rust/gate/crates/land", "rust/guard"],
        ),
        // one crate of it alone is a unit of its own, and the same unit twice is kept once
        phase("test", 101, a, b, "/lane", &["rust/gate/crates/land"]),
        phase("test", 101, a, b, "/lane", &["rust/gate/crates/land"]),
        // a line naming no crate is no unit
        phase("build", 101, a, b, "/lane", &[]),
        phase("lint", 1, a, b, "/lane", &["rust/gate/crates/lane/"]),
        // green, another tree's, before the span, after it, a step that names no crate's red, not a Phase line
        phase("test", 0, a, b, "/lane", &["rust/gate/crates/green"]),
        phase("test", 101, a, b, "/b1", &["rust/gate/crates/other"]),
        phase(
            "test",
            101,
            "2026-11-28T02:59:59.999Z",
            b,
            "/lane",
            &["rust/early"],
        ),
        phase(
            "test",
            101,
            a,
            "2026-11-28T03:10:00.001Z",
            "/lane",
            &["rust/late"],
        ),
        phase("test", 101, a, "", "/lane", &["rust/unended"]),
        phase("slot-wait", 1, a, b, "/lane", &["rust/fmt"]),
        json!({"ev": "PreToolUse", "step": "test", "code": 1, "t0": a, "t1": b, "clone": "/lane", "crates": ["rust/tool"]}),
    ];
    assert_eq!(
        units(&events, ""),
        [
            "rust/gate/crates/land rust/guard test",
            "rust/gate/crates/land test",
            "rust/gate/crates/lane/ lint"
        ]
    );
}

/// A red `cover-build` is one compile of a crate family: its red names the family, never a change under each crate of it, so two
/// changes under two of its crates are unplaced, and a change under one of them alone is placed with the one unit.
#[test]
fn a_red_line_naming_several_crates_is_one_unit_over_all_of_them() {
    let (a, b) = ("2026-11-28T03:01:00.000Z", "2026-11-28T03:02:00.000Z");
    let family = [phase(
        "cover-build",
        101,
        a,
        b,
        "/lane",
        &["rust/a", "rust/b", "rust/c", "rust/d", "rust/e"],
    )];
    let read = reds(&family, SPAN, Path::new("/lane"), "");
    let shown: Vec<&str> = read.iter().map(|r| r.unit.as_str()).collect();
    assert_eq!(shown, ["rust/a rust/b rust/c (+2 more) cover-build"]);
    let under_a = change(&["rust/a/src/x.rs"], &["T01"]);
    let under_e = change(&["rust/e/src/y.rs"], &["T02"]);
    let elsewhere = change(&["docs/z.md"], &["T03"]);
    assert_eq!(
        attribute(&read, &[under_a.clone(), under_e.clone()]),
        Verdict::Candidates(vec![0, 1])
    );
    assert_eq!(
        attribute(&read, &[elsewhere, under_e]),
        Verdict::Placed(vec![(
            1,
            vec!["rust/a rust/b rust/c (+2 more) cover-build".to_owned()]
        )])
    );
    let two = [phase("test", 101, a, b, "/lane", &["rust/a", "rust/b"])];
    let read = reds(&two, SPAN, Path::new("/lane"), "");
    assert_eq!(read[0].unit, "rust/a rust/b test");
    assert_eq!(
        attribute(&read, &[under_a]),
        Verdict::Placed(vec![(0, vec!["rust/a rust/b test".to_owned()])])
    );
}

#[test]
fn a_red_suite_and_the_first_pass_s_rows_are_read_from_the_output() {
    let output = "\n\u{1b}[1mHOOK TESTS FAILED: agent-model-hooks.sh.3 (whole log kept: /g/x)\u{1b}[0m\n  a line of its log\n\
        HOOK TESTS FAILED: test-sync-with-main.sh\n\
        HOOK TESTS FAILED: review-gate.sh.x\n\
        land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  T13: the plan review is owed\n  push-checks: docs/make-targets.html is stale\n\n  after a blank, no row\n";
    assert_eq!(
        units(&[], output),
        [
            "hooks agent-model-hooks.sh",
            "hooks sync-with-main.sh",
            "hooks review-gate.sh.x",
            "first-pass T13: the plan review is owed",
            "first-pass push-checks: docs/make-targets.html is stale"
        ]
    );
    // a long row's unit is cut, its whole text still matched
    let long = format!("Every refusal:\n  {}rust/x.rs\n", "y".repeat(200));
    let cut = reds(&[], SPAN, Path::new("/lane"), &long);
    assert_eq!(cut[0].unit.chars().count(), "first-pass ".len() + 120);
    let v = attribute(
        &cut,
        &[change(&["rust/x.rs"], &["T01"]), change(&["b"], &["T02"])],
    );
    assert_eq!(v, Verdict::Placed(vec![(0, vec![cut[0].unit.clone()])]));
}

#[test]
fn each_unit_naming_one_change_places_that_change_with_its_units() {
    let (a, b) = ("2026-11-28T03:01:00.000Z", "2026-11-28T03:02:00.000Z");
    let events = [
        phase(
            "test",
            101,
            a,
            b,
            "/lane",
            &["rust/gate/crates/land", "rust/gate"],
        ),
        phase("lint", 1, a, b, "/lane", &["rust/gate/crates/land"]),
    ];
    let output = "HOOK TESTS FAILED: agent-model-hooks.sh\nHOOK TESTS FAILED: sync-with-main.sh\nEvery refusal:\n  T07, T09: owed\n  push-checks: docs/x.md is stale\n";
    let r = reds(&events, SPAN, Path::new("/lane"), output);
    let changes = [
        change(&["docs/y.md"], &["T01"]),
        // `rust/gate/crates/land/` and `rust/gate/` both hold it: one unit of the line's two crates, and the lint's, one change
        change(&["rust/gate/crates/land/src/a.rs"], &["T02"]),
        change(
            &["rust/guard/shared/src/guards/agent_model_hooks/x.rs"],
            &["T03"],
        ),
        change(&["scripts/sync-with-main.sh"], &["T04"]),
        change(&["specs/x/tasks.md"], &["T09"]),
        change(&["docs/x.md"], &["T05"]),
    ];
    assert_eq!(
        attribute(&r, &changes),
        Verdict::Placed(vec![
            (
                1,
                vec![
                    "rust/gate/crates/land rust/gate test".to_owned(),
                    "rust/gate/crates/land lint".to_owned()
                ]
            ),
            (2, vec!["hooks agent-model-hooks.sh".to_owned()]),
            (3, vec!["hooks sync-with-main.sh".to_owned()]),
            (4, vec!["first-pass T07, T09: owed".to_owned()]),
            (
                5,
                vec!["first-pass push-checks: docs/x.md is stale".to_owned()]
            ),
        ])
    );
}

#[test]
fn a_suite_names_its_tests_and_its_guard_s_sources_but_a_guard_s_sources_only_for_a_hooks_suite() {
    let r = reds(
        &[],
        SPAN,
        Path::new("/lane"),
        "HOOK TESTS FAILED: agent-model-hooks.sh\n",
    );
    for files in [
        &["tests/hooks/test-agent-model-hooks.sh"][..],
        &["tests/hooks/test-agent-model-hooks.2.sh"],
        &["rust/guard/src/guards/agent_model_hooks.rs"],
    ] {
        let placed = Verdict::Placed(vec![(0, vec!["hooks agent-model-hooks.sh".to_owned()])]);
        let got = (files, attribute(&r, &[change(files, &["T01"])]));
        assert_eq!(got, (files, placed));
    }
    let gate = reds(
        &[],
        SPAN,
        Path::new("/lane"),
        "HOOK TESTS FAILED: review-gate.sh\n",
    );
    let not_a_guard = change(&["rust/guard/src/guards/review_gate.rs"], &["T01"]);
    assert_eq!(attribute(&gate, &[not_a_guard]), Verdict::Unplaced);
}

#[test]
fn a_red_no_unit_or_no_single_change_places_is_unplaced() {
    let (a, b) = ("2026-11-28T03:01:00.000Z", "2026-11-28T03:02:00.000Z");
    let one = [phase(
        "test",
        101,
        a,
        b,
        "/lane",
        &["rust/gate/crates/land"],
    )];
    let r = reds(&one, SPAN, Path::new("/lane"), "");
    // nothing read
    assert_eq!(
        attribute(&[], &[change(&["x"], &["T01"])]),
        Verdict::Unplaced
    );
    // no change under the crate: `rust/gate/crates/landing/` is not `rust/gate/crates/land/`
    assert_eq!(
        attribute(
            &r,
            &[change(
                &["rust/gate/crates/landing/a.rs", "rust/gate/crates/land"],
                &["T01"]
            )]
        ),
        Verdict::Unplaced
    );
    // two changes under it: the candidates a halving runs over (461 T78)
    let both = [
        change(&["rust/gate/crates/land/a.rs"], &["T01"]),
        change(&["rust/gate/crates/land/b.rs"], &["T02"]),
    ];
    assert_eq!(attribute(&r, &both), Verdict::Candidates(vec![0, 1]));
    // beside a unit naming a third change alone, that one joins them
    let mut third = both.to_vec();
    third.push(change(&["docs/z.md"], &["T03"]));
    let mut with_row = r.clone();
    with_row.extend(reds(
        &[],
        SPAN,
        Path::new("/lane"),
        "Every refusal:\n  T03: owes its round\n",
    ));
    assert_eq!(
        attribute(&with_row, &third),
        Verdict::Candidates(vec![0, 1, 2])
    );
    // one unit placed, another not: the batch is unplaced
    let output = "Every refusal:\n  push-checks: nothing named\n  Tx: not a task\n";
    let mut more = r.clone();
    more.extend(reds(&[], SPAN, Path::new("/lane"), output));
    assert_eq!(attribute(&more, &both[..1]), Verdict::Unplaced);
    let tx = reds(
        &[],
        SPAN,
        Path::new("/lane"),
        "Every refusal:\n  T: x\n  T1x: y\n",
    );
    assert_eq!(
        attribute(&tx[..1], &[change(&["a"], &["T"])]),
        Verdict::Unplaced
    );
    assert_eq!(
        attribute(&tx[1..], &[change(&["a"], &["T1x"])]),
        Verdict::Unplaced
    );
}

/// Batch 462-2's first pass (461 T76; `l7r-lane/attempts/462-2-1.log`, 2026-11-28): ONE refusal of T278's over five lines, as `make
/// land` prints it since T76 - a row's own continuation lines four spaces deeper than the rows ([`super::ROWS`]).
const T278: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  T278: tick: refused - 
      (1) tick: refused - 462-efficiency-backlog's plan decisions have no current CLEAR review (feature 243).
      2 block(s) of plan.md changed since their review by more than a typo (feature 375 FR-043): ### T278 (<why: the finding or measurement that files it>), ### T278 Approach (checklist part A) - `make plan-delta F=<n>` builds the review of those blocks alone
      A case that is genuinely exempt: PLAN_REVIEW_OK=\"<reason>\", which is recorded.
      (2) T278's Approach block leaves part A item(s) 12 unanswered (feature 385 D8)
make: *** [Makefile:662: land] Error 2
";

#[test]
fn a_row_s_continuation_lines_are_that_row_so_a_task_s_refusal_over_several_lines_names_its_change()
{
    let batch = [
        change(&["specs/462-efficiency-backlog/plan.md"], &["T278"]),
        change(&["rust/x.rs"], &["T279"]),
    ];
    let r = reds(&[], SPAN, Path::new("/lane"), T278);
    assert_eq!(r.len(), 1);
    assert!(r[0].unit.starts_with("first-pass T278: tick: refused - (1) tick: refused - 462-efficiency-backlog's plan decisions"));
    assert!(
        matches!(refusal(&r, &batch), Refusal::Named(n) if n.len() == 1 && n[0].0 == 0 && n[0].1[0].ends_with("(feature 385 D8)"))
    );
    assert_eq!(
        attribute(&r, &batch),
        Verdict::Placed(vec![(0, vec![r[0].unit.clone()])])
    );
    // a hold after it is a row of its own, holding T278 by task: T278's change waits, nothing ejected (461 T109; T15 stopped here)
    let held = T278.replace(
        "make: *** [Makefile:662: land] Error 2\n",
        "  held by 462 T270 - and T278 cannot land beside it (451 T101): not started (make land F=462 T=\"T278 T270\")\n",
    );
    let r = reds(&[], SPAN, Path::new("/lane"), &held);
    assert_eq!(r.len(), 2);
    assert_eq!(
        refusal(&r, &batch),
        Refusal::Held {
            rows: vec![r[1].unit.clone()],
            commands: vec!["make land F=462 T=\"T278 T270\"".to_owned()],
            waiting: vec![0],
            out: vec![],
        }
    );
    // a hold naming none of the batch's tasks names no change, though its text names a path of one (461 T109)
    let other = held.replace("and T278 cannot", "and T999 cannot") + "  held by T1 x\n";
    let r = reds(
        &[],
        SPAN,
        Path::new("/lane"),
        &other.replace("not started", "specs/462-efficiency-backlog/plan.md"),
    );
    assert!(matches!(refusal(&r, &batch), Refusal::Unnamed(rows) if rows.len() == 2));
    // the attempt file as the first pass wrote it before T76, every line two spaces in: four rows of five name no change
    let before = T278.replace("\n      ", "\n  ");
    let r = reds(&[], SPAN, Path::new("/lane"), &before);
    assert_eq!(r.len(), 5);
    assert!(matches!(refusal(&r, &batch), Refusal::Unnamed(rows) if rows.len() == 4));
}

/// Batch 462-3's coverage red (461 T86; `l7r-lane/attempts/462-3-1.log`, 2026-11-28): the gate's lines no test reaches, verbatim,
/// under the lane's tree. Both crates' `cover-run` Phase lines were `code` 0, so the record held no red unit and the batch of six
/// was ejected unplaced; each file is touched by 462 T545/T555's change alone.
const LANE: &str = "/diagram/.clones/diagram-backlog-land";
const T545: &str = "rust-checks: cover FAILED on rust/gate/crates/plan
/diagram/.clones/diagram-backlog-land/rust/gate/crates/plan/src/plan/split.rs - lines no test reaches: 88, 208
/diagram/.clones/diagram-backlog-land/rust/gate/crates/plan/src/plan/split/tests.rs - lines no test reaches: 70, 99, 130, 196

rust-checks: cover FAILED on rust/guard/shared
\u{1b}[1m/diagram/.clones/diagram-backlog-land/rust/guard/shared/src/speckit/archive/report.rs - lines no test reaches: 127\u{1b}[0m
/diagram/.clones/diagram-backlog-land/rust/guard/shared/src/speckit/archive/report/tests.rs - lines no test reaches: 62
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
                "rust/guard/shared/src/speckit/archive/report.rs",
                "rust/guard/shared/src/speckit/archive/report/tests.rs",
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
        change(&["rust/guard/shared/src/checks/planhold.rs"], &["T120"]),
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
    let read = reds(&events, SPAN, Path::new(LANE), T545);
    let shown: Vec<&str> = read.iter().map(|u| u.unit.as_str()).collect();
    let files = [
        "rust/gate/crates/plan/src/plan/split.rs cover-run",
        "rust/gate/crates/plan/src/plan/split/tests.rs cover-run",
        "rust/guard/shared/src/speckit/archive/report.rs cover-run",
        "rust/guard/shared/src/speckit/archive/report/tests.rs cover-run",
    ];
    assert_eq!(shown, files);
    assert_eq!(
        attribute(&read, &batch_462_3()),
        Verdict::Placed(vec![(1, files.iter().map(|f| (*f).to_owned()).collect())])
    );
    // a file no change touches, or one two changes touch, is the halving's: one two changes touch its candidates (461 T78), one none touch unplaced (461 T24)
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
    let mut both = reds(&lint, SPAN, Path::new(LANE), T545);
    assert_eq!(both.len(), 5);
    let verdict = attribute(&both, &batch_462_3());
    assert!(
        matches!(&verdict, Verdict::Placed(p) if p.iter().map(|(i, _)| *i).collect::<Vec<_>>() == [1, 2])
    );
    // a path outside the tree is kept whole, and names a change only by that whole path
    both = reds(
        &[],
        SPAN,
        Path::new("/lane"),
        "/elsewhere/x.rs - lines no test reaches: 3\n",
    );
    assert_eq!(both[0].unit, "/elsewhere/x.rs cover-run");
    assert_eq!(
        attribute(&both, &[change(&["x.rs"], &["T01"])]),
        Verdict::Unplaced
    );
}

/// Batch 461-4 attempt 1's failing test, as cargo prints it (`l7r-lane/attempts/461-4-1.log`, 2026-11-28): its file from the
/// workspace's root, `rust/`.
const PANIC: &str = "---- record::bundle::depiction::tests::a_depiction_bundle_with_its_crop stdout ----

thread 'record::bundle::depiction::tests::a_depiction_bundle_with_its_crop' panicked at gate/crates/bundle/src/record/bundle/depiction/tests.rs:63:5:
";

/// The round arbiter's ruling on `ask:lane-T301`, its second half (461 T109): a failing test is placed on the change whose delta holds
/// its file, where its crate's red alone names every change under the crate.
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
    let r = reds(&events, SPAN, Path::new("/lane"), PANIC);
    assert_eq!(
        attribute(&r, &batch),
        Verdict::Placed(vec![(
            1,
            vec!["rust/gate/crates/bundle/src/record/bundle/depiction/tests.rs test".to_owned()]
        )])
    );
    // a failing test in a file no change holds leaves the crate's red to name them, as before
    let elsewhere = PANIC.replace("depiction/tests.rs", "other.rs");
    let r = reds(&events, SPAN, Path::new("/lane"), &elsewhere);
    assert_eq!(attribute(&r, &batch), Verdict::Candidates(vec![0, 1]));
    assert_eq!(refusal(&r, &batch), Refusal::None);
}

/// A ROW OF A LANDING OF SEVERAL FEATURES NAMES ITS TASK WITH ITS FEATURE (461 T101): `462:T1`'s row names 462's change and not
/// 461's task of the same id; a head that is no task - a word before the colon - names none by task.
#[test]
fn a_row_naming_a_task_with_its_feature_names_that_feature_s_change_alone() {
    let batch = [
        change(&["a.rs"], &["461:T1"]),
        change(&["b.rs"], &["462:T1"]),
    ];
    let out = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  462:T1: tick: refused - its plan section is a stub\n";
    let r = reds(&[], SPAN, Path::new("/lane"), out);
    assert!(matches!(refusal(&r, &batch), Refusal::Named(n) if n.len() == 1 && n[0].0 == 1));
    let out = out.replace("462:T1: tick", "gate:T1: tick");
    let r = reds(&[], SPAN, Path::new("/lane"), &out);
    let named_gate = [change(&["a.rs"], &["gate:T1"])];
    assert!(matches!(refusal(&r, &named_gate), Refusal::Unnamed(rows) if rows.len() == 1));
}

/// 461 T120 (FR-004 as amended 2026-11-28): what one pass of a fix-up builder fixes is a file the cover step lists, a lint and a
/// format - the last read as a unit at all only since then - and never a failed run, a failing test, a suite or a row.
#[test]
fn what_one_pass_fixes_is_a_file_no_test_reaches_a_lint_and_a_format() {
    let (a, b) = SPAN;
    let events = [
        phase("lint", 1, a, b, "/lane", &["rust/x"]),
        phase("format", 1, a, b, "/lane", &["rust/x"]),
        phase("cover-run", 1, a, b, "/lane", &["rust/x"]),
        phase("test", 101, a, b, "/lane", &["rust/format"]),
    ];
    let out = "rust/x/a.rs - lines no test reaches: 3\nHOOK TESTS FAILED: agent-model-hooks.sh\nEvery refusal:\n  T1: tick: refused\n";
    let r = reds(&events, SPAN, Path::new("/lane"), out);
    let got: Vec<(&str, bool)> = r.iter().map(|x| (x.unit.as_str(), x.one_pass())).collect();
    assert_eq!(
        got,
        [
            ("rust/x lint", true),
            ("rust/x format", true),
            ("rust/x cover-run", false),
            ("rust/format test", false),
            ("rust/x/a.rs cover-run", true),
            ("hooks agent-model-hooks.sh", false),
            ("first-pass T1: tick: refused", false),
        ]
    );
}

/// 464 T127: the batch's own review row is read by the batch id it names, its head cut or whole (lane-36's `ew-red)`), never another
/// batch's, and never where another owed entry's head stands beside it.
#[test]
fn the_own_review_row_is_read_by_its_batch_id() {
    let lane36 = "plan-gate.sh: ew-red) | batch lane-36 has tier review findings open (review f57 edge; review f58 edge; review f59 edge; review f60 edge; review f61 prose; review f62 edge; review f63 scope) - the batch's one fix-up builder's (FR-004); its commit then: make tier-review DO=fixed BATCH=lane-36 COMMIT=<sha>, which bundles the fix-up's check, and its reply with REPLY= (464 T28) | The reviewer reads the whole plan against request.md and spec.md, lists its decisions and rules on | each one that narrows what was asked. If a case is genuinely exempt, set | PLAN_REVIEW_OK=\"<reason>\" so the reason ships with the push.";
    let row = |t: &str| {
        vec![Red {
            unit: t.to_owned(),
            kind: Kind::Row(t.to_owned()),
        }]
    };
    let mut reds = row(lane36);
    assert!(reds[0].is_row());
    assert!(drop_own_review_row(&mut reds, "lane-36"));
    assert!(reds.is_empty());
    // its head cut mid-id: still the batch's
    let mut reds = row(&lane36.replace("ew-red)", "e-36 (tier-review-red)"));
    assert!(drop_own_review_row(&mut reds, "lane-36"));
    // another batch's id, a prefix of it or not
    for other in ["lane-3", "lane-6"] {
        let mut reds = row(&lane36.replace("lane-36", other));
        assert!(!drop_own_review_row(&mut reds, "lane-36"), "{other}");
        assert_eq!(reds.len(), 1);
    }
    // another owed entry's head beside it
    let mut reds = row(&lane36.replace(
        "ew-red) |",
        "ew-red) | 999-elsewhere (no-plan-review) | its plan has no review |",
    ));
    assert!(!drop_own_review_row(&mut reds, "lane-36"));
    // no plan-gate row
    let mut reds = row(&lane36.replace("plan-gate.sh:", "push-checks:"));
    assert!(!drop_own_review_row(&mut reds, "lane-36"));
}

/// Two of the nine wordings batch lane-42's gate named, as `l7r-lane/attempts/lane-42-1.log` holds them (464 T142), and the third
/// form, one whose review failed.
const LANE_42: &str = "\u{1b}[1m== hooks-test ==\u{1b}[0m\n\
GUARD MESSAGE NEW OR CHANGED, NOT REVIEWED: no-branch-hooks refuse, key 36ecfd27bbce1891, 642 characters, budget 1800 (a GUESS, suite_tools/messages.rs):\n\
  | BLOCKED (no-branch): the guard cannot read what `git update-ref --stdin` moves `staging` to, so cannot tell whether it\n\
  fix: make guard-messages BUNDLE=1, dispatch message-check on its unit, then record the verdict: make guard-messages KEY=36ecfd27bbce1891 VERDICT=PASS BY=\"<the agent's id>\"\n\
\n\
GUARD MESSAGE NEW OR CHANGED AND OVER BUDGET: no-branch-hooks notice, key 43140ba85aff3a84, 1901 characters, budget 900 (a GUESS, suite_tools/messages.rs):\n\
  | BLOCKED (no-branch): `git push origin HEAD:refs/heads/staging` pushes `staging`.\n\
GUARD MESSAGE FAILED ITS REVIEW: review-gate refuse, key 97006cc2c4e7d582, 715 characters, budget 1800 (a GUESS, suite_tools/messages.rs):\n\
  | BLOCKED (review-gate): ...\n\
guard-messages: 3 of 410 wordings owe a review or a cut (451 T170)\n\n\u{1b}[1mhooks-test FAILED: guard-messages\u{1b}[0m\n";

/// A GUARD MESSAGE THE GATE NAMES IS A UNIT (464 T142): batch lane-42's nine no-branch-hooks wordings were read as no unit, a red
/// the record does not hold; each is one now, naming its change as its guard's suite does - and none of lane-42's seven changes
/// held the guard, so its wordings are the base's, placed on no change.
#[test]
fn a_guard_message_the_gate_names_is_a_unit_naming_the_change_that_carries_its_guard() {
    let read = reds(&[], SPAN, Path::new("/lane"), LANE_42);
    let named: Vec<&str> = read.iter().map(|r| r.unit.as_str()).collect();
    assert_eq!(
        named,
        [
            "guard-message 36ecfd27bbce1891 no-branch-hooks refuse: NEW OR CHANGED, NOT REVIEWED",
            "guard-message 43140ba85aff3a84 no-branch-hooks notice: NEW OR CHANGED AND OVER BUDGET",
            "guard-message 97006cc2c4e7d582 review-gate refuse: FAILED ITS REVIEW"
        ]
    );
    // a wording no review has ruled on rides to the fix-up, one pass's; one its review failed is its change's
    let rides: Vec<bool> = read.iter().map(Red::rides).collect();
    assert_eq!(rides, [true, true, false]);
    let one_pass: Vec<bool> = read.iter().map(Red::one_pass).collect();
    assert_eq!(one_pass, [true, true, false]);
    let changes = [
        change(&["rust/guard/src/guards/no_branch_hooks.rs"], &["T52"]),
        change(&["tests/hooks/test-review-gate.sh"], &["T53"]),
        change(&["specs/464/tasks.md"], &["T54"]),
    ];
    assert_eq!(
        attribute(&read, &changes),
        Verdict::Placed(vec![
            (0, vec![named[0].to_owned(), named[1].to_owned()]),
            (1, vec![named[2].to_owned()])
        ])
    );
    // lane-42's own: no change of the set carries the guard
    let lane_42 = [change(&["rust/gate/crates/land/src/land.rs"], &["T69"])];
    assert_eq!(attribute(&read[..1], &lane_42), Verdict::Unplaced);
    // a line of another form is no unit
    assert!(units(&[], "GUARD MESSAGE: nothing\nGUARD MESSAGE X: y z\n").is_empty());
}

/// Batch lane-42's push-checks row, as `l7r-lane/attempts/lane-42-1.log` line 5 holds it (464 T146): the audit register's refusal cut
/// to its last 600 characters, the entry's skeleton with `covers: TRIES` and no path.
const LANE_42_AUDIT: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  push-checks: <the measurement that would show it costs more than it saves> | threshold: <the falsifier's number (GUESS where no record states one)> | cost: <where make task-time books its cost> | last-audited: <YYYY-MM-DD, or never> | cadence-days: <a whole number of days between audits> | covers: TRIES | --- | <the reasoning: why it exists, what was weighed> | audit-register: an optimization or procedure that costs time or tokens arrives with its measurement and its falsifier (451 T259, the GM 2026-11-25); `make audits` lists the register. A thing this misreads as one: AUDIT_ENTRY_OK=\"<reason>\" (recorded) | sync-with-main: a guard module, threshold, gate-chain make target or agent file this push adds has no audit entry, or an entry is malformed (above) - 451 T259; write the entry the lines above give (dev/audits/<slug>.md), or AUDIT_ENTRY_OK=\"<reason>\" (recorded)\nmake: *** [Makefile:729: land] Error 2\n";

/// AN AUDIT-REGISTER ROW IS ROUTED TO THE CHANGE ADDING ITS ITEM (464 T146): lane-42's row named no path, so it named no change and
/// stopped the runner; the refusal now ends with the item's line naming the file adding it, so it routes to the change holding that
/// file, never a stop.
#[test]
fn an_audit_register_row_naming_its_file_routes_to_the_change_adding_it() {
    let changes = [
        change(&["rust/gate/crates/lane/src/end/carry.rs"], &["T69"]),
        change(&["specs/464/tasks.md"], &["T70"]),
    ];
    // lane-42's own row, as it stood: a template naming no change
    let r = reds(&[], SPAN, Path::new("/lane"), LANE_42_AUDIT);
    assert_eq!(r.len(), 1);
    assert!(matches!(refusal(&r, &changes), Refusal::Unnamed(rows) if rows.len() == 1));
    // the row as the refusal now ends: the item's line with its file
    let now = LANE_42_AUDIT.replace(
        " | sync-with-main:",
        " | audit-register: REFUSED - this delta adds a numeric constant `TRIES` (rust/gate/crates/lane/src/end/carry.rs) that no entry under dev/audits/ names in a `covers:` line | sync-with-main:",
    );
    let r = reds(&[], SPAN, Path::new("/lane"), &now);
    assert!(
        matches!(refusal(&r, &changes), Refusal::Named(named) if named.len() == 1 && named[0].0 == 0)
    );
}

/// 464 T166 (lane-45's f81): only a crate's red `test` line names crates the correctness tier probes on `develop` alone (464 T103);
/// a crate's red line of any other step names none.
#[test]
fn only_a_crate_s_red_test_line_names_crates_to_probe() {
    let (a, b) = ("2026-11-28T03:01:00.000Z", "2026-11-28T03:02:00.000Z");
    let events = [
        phase("test", 101, a, b, "/lane", &["rust/guard"]),
        phase("format", 1, a, b, "/lane", &["rust/gate"]),
    ];
    let found = reds(&events, SPAN, Path::new("/lane"), "");
    let test = found.iter().find(|r| r.unit.ends_with(" test")).unwrap();
    assert_eq!(test.tested_crates(), ["rust/guard"]);
    let format = found.iter().find(|r| r.unit.ends_with(" format")).unwrap();
    assert!(format.tested_crates().is_empty(), "{found:?}");
}

/// 462 T627: a `push-checks` first-pass row red in spec-lint alone is one a fix-up's one pass fixes, read by its refusing rows
/// though its cut text names no path (lane-63); a row with another refusing row beside it, a row naming none, and another gate's
/// row are not, and the unit is cut where the row's text stays whole.
#[test]
fn a_push_checks_row_red_in_spec_lint_alone_is_one_pass() {
    let row = |text: &str| {
        let out = format!("land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  {text}\n");
        reds(&[], ("", ""), Path::new("/nowhere"), &out).remove(0)
    };
    let lint = "push-checks:  that measured it, or label it | spec-lint: 1 finding(s). | sync-with-main: spec-lint found something a review round would otherwise spend itself on (above) - it said: ot observation";
    let r = row(&format!("{lint}{}", " x".repeat(80)));
    assert!(r.one_pass());
    assert!(r.unit.chars().count() < r.row_text().unwrap().chars().count());
    assert!(r.row_text().unwrap().ends_with(" x x"));
    let both = format!("{lint} | sync-with-main: a tracked file still carries an unresolved merge conflict (above)");
    assert!(!row(&both).one_pass());
    assert!(!row("push-checks: an audit entry is owed").one_pass());
    assert!(!row("plan-gate.sh: sync-with-main: spec-lint found something").one_pass());
    let suite = Red {
        unit: "hooks x.sh".to_owned(),
        kind: Kind::Suite("x.sh".to_owned()),
    };
    assert_eq!(suite.row_text(), None);
}

/// Batch lane-65's first pass (462 T636; `l7r-lane/attempts/lane-65-1.log`, 2026-12-01), its rows verbatim: 358 T15's tick would
/// close 358 with no report.md, and its polder.rs claim was owed a check with none in flight - both answered by a filing the session
/// made within minutes, yet the change was ejected `refusal` and repair r101 owed a fresh builder only to hand the same commit in
/// again. The plan gate's row is the batch's own tier review's (464 T113), dropped before the refusal is read.
const LANE_65: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  358:T15: tick: refused - this tick would close the feature, and:
      358-found-feature280-settlement-reviews-measured-fixed has no report.md - `make feature-report F=358 WRITE=1` writes it (FR-009)
  claims-gate.sh: a claim is owed a check and none is in flight - owed (code changed): rust/phases/src/field/polder.rs::ditches#a creek's mouth on the ring canal. Run `make claims-triage` / `make claims-bundle OWED=1`, dispatch the agent on its MANIFEST, record its reply (`make claims-triaged` / `make claims-checked`) - then run make land again
  plan-gate.sh: ATE: a feature with ticked tasks has no current CLEAR plan review.\u{1b}[0m | lane batch lane-65 (tier-review-red) | batch lane-65 has tier review findings open (review f102 prose) - the batch's one fix-up builder's (FR-004); its commit then: make tier-review DO=fixed BATCH=lane-65 COMMIT=<sha>, which bundles the fix-up's check, and its reply with REPLY= (464 T28) | The reviewer reads the whole plan against request.md and spec.md, lists its decisions and rules on | each one that narrows what was asked. If a case is genuinely exempt, set | PLAN_REVIEW_OK=\"<reason>\" so the reason ships with the push.
make: *** [Makefile:729: land] Error 2
";

/// 462 T636: a refusal whose every row naming a change is a FILING - the feature's report owed at its closing tick, a claim owed its
/// check with none in flight - holds that change, the rows' commands named, never ejecting it; a closing tick owing anything else
/// beside the report, a change another row also names, and a claims refusal a check cannot cure are routed as before.
#[test]
fn a_refusal_a_filing_answers_holds_its_change_with_the_commands_named() {
    let batch = [
        change(&["rust/gate/crates/lane/src/attribute.rs"], &["462:T627"]),
        change(
            &[
                "rust/phases/src/field/polder.rs",
                "specs/358-found-feature280-settlement-reviews-measured-fixed/tasks.md",
            ],
            &["358:T08", "358:T15"],
        ),
    ];
    let read = |out: &str| {
        let mut r = reds(&[], SPAN, Path::new("/lane"), out);
        assert!(drop_own_review_row(&mut r, "lane-65"));
        r
    };
    let r = read(LANE_65);
    assert_eq!(r.len(), 2);
    assert_eq!(
        refusal(&r, &batch),
        Refusal::Held {
            rows: vec![r[0].unit.clone(), r[1].unit.clone()],
            commands: [
                "make feature-report F=358 WRITE=1",
                "make claims-triage",
                "make claims-bundle OWED=1",
                "make claims-triaged",
                "make claims-checked",
            ]
            .map(str::to_owned)
            .to_vec(),
            waiting: vec![1],
            out: vec![],
        }
    );
    // a closing tick owing a carried measurement too is no filing: the change is routed with both rows
    let carried = LANE_65.replace(
        "writes it (FR-009)\n",
        "writes it (FR-009)\n      357's SC-002 is carried here and `k` is not in 358-x/measurements.json (FR-014)\n",
    );
    assert!(
        matches!(refusal(&read(&carried), &batch), Refusal::Named(n) if n.len() == 1 && n[0].0 == 1 && n[0].1.len() == 2)
    );
    // a change another row also names is routed with every row, the filing's among them
    let stub = LANE_65.replace(
        "  claims-gate.sh",
        "  358:T08: tick: refused - its plan section is a stub\n  claims-gate.sh",
    );
    assert!(
        matches!(refusal(&read(&stub), &batch), Refusal::Named(n) if n.len() == 1 && n[0].0 == 1 && n[0].1.len() == 3)
    );
    // a claims finding no check in flight can cure is no filing
    let cure = LANE_65.replace(
        "claims-gate.sh: a claim is owed a check and none is in flight",
        "claims-gate.sh refuses on a finding no check in flight can cure",
    );
    assert!(matches!(refusal(&read(&cure), &batch), Refusal::Named(n) if n[0].1.len() == 2));
}

#[test]
fn a_red_static_step_s_kept_log_and_findings_are_read_in_span_and_tree_and_a_green_or_another_s_is_not(
) {
    let (a, b) = ("2026-11-28T03:01:00.000Z", "2026-11-28T03:02:00.000Z");
    let line = |code: i32, t0: &str, clone: &str, log: &str| {
        json!({"ev": "Phase", "src": "static", "step": "static", "name": "rust cover", "t0": t0, "t1": b, "code": code,
            "clone": clone, "log": log, "findings": ["x.rs - lines no test reaches: 3"]})
    };
    let events = [
        line(1, a, "/lane", "l7r-static-failed/one.log"),
        line(0, a, "/lane", ""),
        line(1, a, "/other", "l7r-static-failed/two.log"),
        line(
            1,
            "2026-11-28T02:59:00.000Z",
            "/lane",
            "l7r-static-failed/three.log",
        ),
        phase("lint", 101, a, b, "/lane", &["lib"]),
        json!({"ev": "Phase", "step": "static", "t0": a, "t1": b, "code": 2, "clone": "/lane"}),
    ];
    assert_eq!(
        static_reds(&events, SPAN, Path::new("/lane")),
        [
            (
                "l7r-static-failed/one.log".to_owned(),
                vec!["x.rs - lines no test reaches: 3".to_owned()]
            ),
            (String::new(), vec![]),
        ]
    );
}

/// check-558's failing test (`l7r-lane/attempts/check-558.log`, 2026-12-01), its panic message whole.
const FILE_SCALE: &str = "\
---- checks::file_scale::tests::the_repository_itself_is_under_the_bar_and_a_relative_root_prints_relative_paths stdout ----

thread 'checks::file_scale::tests::the_repository_itself_is_under_the_bar_and_a_relative_root_prints_relative_paths' panicked at gate/crates/checks/src/checks/file_scale/tests.rs:208:5:
assertion `left == right` failed
  left: [(\"rust/guard/shared/src/tree.rs\", 1005)]
 right: []
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    checks::file_scale::tests::the_repository_itself_is_under_the_bar_and_a_relative_root_prints_relative_paths
";

/// check-560's failing test (`l7r-lane/attempts/check-560.log`, 2026-12-01), its panic message whole.
const REGEX_SCANS: &str = "\
---- checks::documents::regex_scans::every_regex_is_built_unlimited_and_every_scan_ends_on_its_error stdout ----

thread 'checks::documents::regex_scans::every_regex_is_built_unlimited_and_every_scan_ends_on_its_error' panicked at gate/crates/checks/src/checks/documents/regex_scans.rs:129:5:
assertion `left == right` failed
  left: [\"rust/guard/src/suite_tools/deps/own/readers.rs:94: `Regex::new` keeps fancy_regex's 1,000,000-step limit, past which a search errs (a scan spins, a single search reads as no match) - build it with `l7r_shared::regex::build(pattern)` (in the guard crate `crate::shared::regex::build`), or `regex::builder(pattern)` to set another option first\"]
 right: []
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
";

/// The correctness tier's snapshot of 2026-12-01 as these two reds met it: 463 T043 touched only the checks crate the repo-wide
/// tests live in, 467 T06 grew `tree.rs` past the bar, 467 T38 wrote `readers.rs`'s `Regex::new`.
fn snapshot_558_560() -> [Change; 3] {
    [
        change(
            &["rust/gate/crates/checks/src/checks/claims_pointers.rs"],
            &["463:T043"],
        ),
        change(&["rust/guard/shared/src/tree.rs"], &["467:T06"]),
        change(
            &["rust/guard/src/suite_tools/deps/own/readers.rs"],
            &["467:T38"],
        ),
    ]
}

/// A REPO-WIDE CHECK'S RED NAMES THE PATHS ITS FAILURE NAMES (468 T48): check-558 (`file_scale` naming `tree.rs` at 1005 lines) and
/// check-560 (`regex_scans` naming `readers.rs:94`) both ejected 463 T043, whose one link was the checks crate the tests live in;
/// a path the panic's message names that a change holds is placed on that change before the test's crate.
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
    let r = reds(&events, SPAN, Path::new("/lane"), FILE_SCALE);
    assert_eq!(
        attribute(&r, &batch),
        Verdict::Placed(vec![(
            1,
            vec![format!(
                "rust/guard/shared/src/tree.rs named by {test} test"
            )]
        )])
    );
    let test = "rust/gate/crates/checks/src/checks/documents/regex_scans.rs";
    let r = reds(&events, SPAN, Path::new("/lane"), REGEX_SCANS);
    assert_eq!(
        attribute(&r, &batch),
        Verdict::Placed(vec![(
            2,
            vec![format!(
                "rust/guard/src/suite_tools/deps/own/readers.rs named by {test} test"
            )]
        )])
    );
    // a named path no change holds is dropped, and the test's crate names its change as before
    let r = reds(&events, SPAN, Path::new("/lane"), FILE_SCALE);
    assert_eq!(
        attribute(&r, &batch[..1]),
        Verdict::Placed(vec![(0, vec!["rust/gate/crates/checks test".to_owned()])])
    );
    // an absolute path under the tree is read from its root; a URL, a bare word and a module path are no path
    let other = FILE_SCALE.replace(
        "\"rust/guard/shared/src/tree.rs\"",
        "\"/lane/rust/guard/shared/src/tree.rs\", https://example.org/a.rs crate::shared::regex",
    );
    let r = reds(&events, SPAN, Path::new("/lane"), &other);
    assert_eq!(
        attribute(&r, &batch),
        Verdict::Placed(vec![(
            1,
            vec![format!(
                "rust/guard/shared/src/tree.rs named by {} test",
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

/// Lane-170's first pass (468 T164; `l7r-lane/attempts/lane-170-1.log`, 2026-12-05 04:05Z), its rows' heads verbatim: 463's and
/// 468's ticks refused while the round arbiter's tooling fix was open - an ORDERING wait, which held 463 T151 out of the batch by a
/// revert that failed and landed none of its 24 changes. Each change every row naming which is such a row waits, held OUT (the rest
/// land past it); one beside a filing or a task's hold waits too, but the batch is cut as before, and a tick refused for that and
/// something more is routed.
const LANE_170: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  463:T151, 463:T150: tick: refused - the round arbiter's tooling fix is open - make it, with its test, in this feature before going on (feature 379
        ask:tier-463-T149-T153-T155-stuck: In the lane's correctness tier (rust/gate/crates/lane, its check attribute/eject path)
      made:     make arbiter-fix-done ID=\"<trigger>\" NOTE=\"<what was built>\" TEST=<its test under tests/> F=<feature> TICK=<the task>
  468:T153: tick: refused - the round arbiter's tooling fix is open - make it, with its test, in this feature before going on (feature 379
        ask:468-lane-169-stopped: The lane runner (rust/gate/crates/lane)
make: *** [Makefile:784: land] Error 2
";

#[test]
fn a_tick_refused_for_an_open_arbiter_fix_alone_holds_its_changes_out_never_routes_them() {
    let batch = [
        change(&["rust/a.rs"], &["470:T108"]),
        change(&["rust/b.rs"], &["463:T151"]),
        change(&["rust/c.rs"], &["463:T150"]),
        change(&["rust/d.rs"], &["468:T153"]),
    ];
    let r = reds(&[], SPAN, Path::new("/lane"), LANE_170);
    assert_eq!(r.len(), 2);
    assert_eq!(waits(refusal(&r, &batch)), (vec![1, 2, 3], vec![1, 2, 3]));
    // beside a filing's wait on another change, every change waits and none is held out: the batch is cut as before
    let filing = LANE_170.replace(
        "make: ***",
        "  470:T108: tick: refused - this tick would close the feature, and:\n      470-x has no report.md - `make feature-report F=470 WRITE=1` writes it (FR-009)\nmake: ***",
    );
    let r = reds(&[], SPAN, Path::new("/lane"), &filing);
    assert_eq!(waits(refusal(&r, &batch)), (vec![0, 1, 2, 3], vec![]));
    // a tick refused for the open fix and something more is no ordering wait: its change is not held, left to meet its row afresh
    let more = LANE_170.replace(
        "  468:T153: tick: refused - the round arbiter's tooling fix is open",
        "  468:T153: tick: refused - \n      (1) the round arbiter's tooling fix is open",
    );
    let r = reds(&[], SPAN, Path::new("/lane"), &more);
    assert_eq!(waits(refusal(&r, &batch)), (vec![1, 2], vec![1, 2]));
    // and alone it is routed to its change, as before
    let alone = format!("land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  468:T153{}", more.split_once("  468:T153").map_or("", |(_, r)| r));
    let r = reds(&[], SPAN, Path::new("/lane"), &alone);
    let got = refusal(&r, &batch);
    assert!(matches!(got, Refusal::Named(_)), "{got:?}");
    assert_eq!(waits(got), (vec![], vec![]));
}

/// A hold's waiting changes and those held out; none of either for a refusal of another kind.
fn waits(r: Refusal) -> (Vec<usize>, Vec<usize>) {
    match r {
        Refusal::Held { waiting, out, .. } => (waiting, out),
        _ => (Vec::new(), Vec::new()),
    }
}

/// An ordering wait is read from a row's first line alone: the open fix said on a later line of a row is no such wait.
#[test]
fn an_ordering_wait_is_read_from_the_row_s_first_line() {
    let open = "468:T153: tick: refused - the round arbiter's tooling fix is open - make it";
    assert!(super::ordering(open));
    assert!(super::ordering(&format!("{open}\n      ask:x")));
    assert!(!super::ordering(&format!(
        "468:T153: tick: refused - \n      (1){}",
        open.split_once(" -").map_or("", |(_, r)| r)
    )));
}

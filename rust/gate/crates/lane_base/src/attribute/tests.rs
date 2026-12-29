// The attribution's readers and its verdict.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::{
    attribute, drop_own_review_row, reds, refusal, static_reds, Change, Kind, Red, Refusal, Rerun,
    Verdict,
};
use crate::place::Place;

mod files;
mod refusals;

const SPAN: (&str, &str) = ("2026-11-28T03:00:00.000Z", "2026-11-28T03:10:00.000Z");

// The tree at `tree` and no clone read: a path in memory, each clone as its event names it.
fn at(tree: &str) -> Place {
    Place {
        tree: tree.into(),
        canon: tree.into(),
        clones: BTreeMap::new(),
    }
}

fn phase(step: &str, code: i32, t0: &str, t1: &str, clone: &str, crates: &[&str]) -> Value {
    json!({"ev": "Phase", "src": "rust", "step": step, "t0": t0, "t1": t1, "code": code, "clone": clone, "crates": crates})
}

fn units(events: &[Value], output: &str) -> Vec<String> {
    reds(events, SPAN, &at("/lane"), output)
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
        // one a signal stopped, as every other is when the first red ends an attempt
        json!({"ev": "Phase", "step": "build", "code": 143, "cut": true, "t0": a, "t1": b, "clone": "/lane", "crates": ["rust/stopped"]}),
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

// A red `cover-build` is one compile of a crate family: its red names the family, never a change under each crate of it, so two
// changes under two of its crates are unplaced, and a change under one of them alone is placed with the one unit.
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
    let read = reds(&family, SPAN, &at("/lane"), "");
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
    let read = reds(&two, SPAN, &at("/lane"), "");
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
        land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  T13: the plan review is owed\n  push-checks: docs/generated/make-targets.html is stale\n\n  after a blank, no row\n";
    assert_eq!(
        units(&[], output),
        [
            "hooks agent-model-hooks.sh",
            "hooks sync-with-main.sh",
            "hooks review-gate.sh.x",
            "first-pass T13: the plan review is owed",
            "first-pass push-checks: docs/generated/make-targets.html is stale"
        ]
    );
    // a long row's unit is cut, its whole text still matched
    let long = format!("Every refusal:\n  {}rust/x.rs\n", "y".repeat(200));
    let cut = reds(&[], SPAN, &at("/lane"), &long);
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
    let r = reds(&events, SPAN, &at("/lane"), output);
    let changes = [
        change(&["docs/y.md"], &["T01"]),
        // `rust/gate/crates/land/` and `rust/gate/` both hold it: one unit of the line's two crates, and the lint's, one change
        change(&["rust/gate/crates/land/src/a.rs"], &["T02"]),
        change(
            &["rust/guard/session/src/guards/agent_model_hooks/x.rs"],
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
        &at("/lane"),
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
        &at("/lane"),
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
    let r = reds(&one, SPAN, &at("/lane"), "");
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
    // two changes under it: the candidates a halving runs over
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
        &at("/lane"),
        "Every refusal:\n  T03: owes its round\n",
    ));
    assert_eq!(
        attribute(&with_row, &third),
        Verdict::Candidates(vec![0, 1, 2])
    );
    // one unit placed, another not: the batch is unplaced
    let output = "Every refusal:\n  push-checks: nothing named\n  Tx: not a task\n";
    let mut more = r.clone();
    more.extend(reds(&[], SPAN, &at("/lane"), output));
    assert_eq!(attribute(&more, &both[..1]), Verdict::Unplaced);
    let tx = reds(
        &[],
        SPAN,
        &at("/lane"),
        "Every refusal:\n  T: x\n  T1xy: y\n",
    );
    assert_eq!(
        attribute(&tx[..1], &[change(&["a"], &["T"])]),
        Verdict::Unplaced
    );
    assert_eq!(
        attribute(&tx[1..], &[change(&["a"], &["T1xy"])]),
        Verdict::Unplaced
    );
}

// A real first pass's one refusal over five lines, as `make land` prints it: a row's own continuation lines stand four spaces
// deeper than the rows ([`super::ROWS`]).
const T278: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  T278: tick: refused - 
      (1) tick: refused - 462-efficiency-backlog's plan decisions have no current CLEAR review (feature 243).
      2 block(s) of plan.md changed since their review by more than a typo (feature 375 FR-043): ### T278 (<why: the finding or measurement that files it>), ### T278 Approach (checklist part A) - `make plan-delta F=<n>` builds the review of those blocks alone
      A case that is genuinely exempt: PLAN_REVIEW_OK=\"<reason>\", which is recorded.
      (2) T278's Approach block leaves part A item(s) 12 unanswered (feature 385 D8)
make: *** [Makefile:662: land] Error 2
";

// Asserts FOREIGN_RED_EJECTS_NOTHING.foreign_row_ejects_nothing.
#[test]
fn a_row_s_continuation_lines_are_that_row_so_a_task_s_refusal_over_several_lines_names_its_change()
{
    let batch = [
        change(
            &["specs/open/features/462-efficiency-backlog/plan.md"],
            &["T278"],
        ),
        change(&["rust/x.rs"], &["T279"]),
    ];
    let r = reds(&[], SPAN, &at("/lane"), T278);
    assert_eq!(r.len(), 1);
    assert!(r[0].unit.starts_with("first-pass T278: tick: refused - (1) tick: refused - 462-efficiency-backlog's plan decisions"));
    assert!(
        matches!(refusal(&r, &batch), Refusal::Named(n) if n.len() == 1 && n[0].0 == 0 && n[0].1[0].ends_with("(feature 385 D8)"))
    );
    assert_eq!(
        attribute(&r, &batch),
        Verdict::Placed(vec![(0, vec![r[0].unit.clone()])])
    );
    // a hold after it is a row of its own, holding T278 by task: T278's change waits, nothing ejected
    let held = T278.replace(
        "make: *** [Makefile:662: land] Error 2\n",
        "  held by 462 T270 - and T278 cannot land beside it (451 T101): not started (make land F=462 T=\"T278 T270\")\n",
    );
    let r = reds(&[], SPAN, &at("/lane"), &held);
    assert_eq!(r.len(), 2);
    assert_eq!(
        refusal(&r, &batch),
        Refusal::Held {
            rows: vec![r[1].unit.clone()],
            commands: vec!["make land F=462 T=\"T278 T270\"".to_owned()],
            waiting: vec![0],
        }
    );
    // a hold naming none of the batch's tasks names no change, though its text names a path of one
    let other = held.replace("and T278 cannot", "and T999 cannot") + "  held by T1 x\n";
    let r = reds(
        &[],
        SPAN,
        &at("/lane"),
        &other.replace(
            "not started",
            "specs/open/features/462-efficiency-backlog/plan.md",
        ),
    );
    assert!(matches!(refusal(&r, &batch), Refusal::Unnamed(rows) if rows.len() == 2));
    // the same refusal with every line two spaces in, each line then a row: four rows of five name no change
    let before = T278.replace("\n      ", "\n  ");
    let r = reds(&[], SPAN, &at("/lane"), &before);
    assert_eq!(r.len(), 5);
    assert!(matches!(refusal(&r, &batch), Refusal::Unnamed(rows) if rows.len() == 4));
}

// A row of a landing of several features names its task with its feature: `462:T1`'s row names 462's change and not 461's task of
// the same id. A head that is no task, a word before the colon, names none by task.
#[test]
fn a_row_naming_a_task_with_its_feature_names_that_feature_s_change_alone() {
    let batch = [
        change(&["a.rs"], &["461:T1"]),
        change(&["b.rs"], &["462:T1"]),
    ];
    let out = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  462:T1: tick: refused - its plan section is a stub\n";
    let r = reds(&[], SPAN, &at("/lane"), out);
    assert!(matches!(refusal(&r, &batch), Refusal::Named(n) if n.len() == 1 && n[0].0 == 1));
    // a late note's lettered task is named as any is
    let lettered = [change(&["a.rs"], &["T1"]), change(&["b.rs"], &["S1a"])];
    let r = reds(&[], SPAN, &at("/lane"), &out.replace("462:T1", "S1a"));
    assert!(matches!(refusal(&r, &lettered), Refusal::Named(n) if n.len() == 1 && n[0].0 == 1));
    let out = out.replace("462:T1: tick", "gate:T1: tick");
    let r = reds(&[], SPAN, &at("/lane"), &out);
    let named_gate = [change(&["a.rs"], &["gate:T1"])];
    assert!(matches!(refusal(&r, &named_gate), Refusal::Unnamed(rows) if rows.len() == 1));
}

// What one pass of a fix-up builder fixes is a file the cover step lists, a lint and a format, and never a failed run, a failing
// test, a suite or a row.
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
    let r = reds(&events, SPAN, &at("/lane"), out);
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

// The batch's own review row is read by the batch id it names, its head cut or whole, never another batch's, and never where
// another owed entry's head stands beside it.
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

// A crate's red `test` or `build` line names the crates the correctness tier probes on `develop`; its red line of any other step names
// none, and `tested_crates` a `test` line's alone.
#[test]
fn only_a_crate_s_red_test_or_build_line_names_crates_to_probe() {
    let (a, b) = ("2026-11-28T03:01:00.000Z", "2026-11-28T03:02:00.000Z");
    let events = [
        phase("test", 101, a, b, "/lane", &["rust/guard"]),
        phase("format", 1, a, b, "/lane", &["rust/gate"]),
        phase("build", 1, a, b, "/lane", &["rust/hooks"]),
    ];
    let found = reds(&events, SPAN, &at("/lane"), "");
    let build = found.iter().find(|r| r.unit.ends_with(" build")).unwrap();
    assert_eq!(build.probed_crates(), ["rust/hooks"]);
    assert!(build.tested_crates().is_empty(), "{found:?}");
    let test = found.iter().find(|r| r.unit.ends_with(" test")).unwrap();
    assert_eq!(test.tested_crates(), ["rust/guard"]);
    assert_eq!(test.probed_crates(), ["rust/guard"]);
    let format = found.iter().find(|r| r.unit.ends_with(" format")).unwrap();
    assert!(format.tested_crates().is_empty(), "{found:?}");
    assert!(format.probed_crates().is_empty(), "{found:?}");
}

// A failing test's file, and a path its message names, say the test's file; a path a shell check's finding names, and a crate's red, none.
#[test]
fn a_failing_test_s_units_name_its_file_and_a_check_s_finding_none() {
    let out = "thread 't' panicked at guard/src/x.rs:1:1:\nsee docs/a.md\n\npipe-race: scripts/b.sh:6: x\nhooks-test FAILED: pipe-race\n";
    let found = reds(&[], SPAN, &at("/lane"), out);
    let file = |unit: &str| {
        let red = found.iter().find(|r| r.unit.starts_with(unit)).unwrap();
        red.test_file().map(str::to_owned)
    };
    let test = Some("rust/guard/src/x.rs".to_owned());
    assert_eq!(file("rust/guard/src/x.rs test"), test);
    assert_eq!(file("docs/a.md named by"), test);
    assert_eq!(file("scripts/b.sh named by"), None);
}

// A `push-checks` first-pass row red in spec-lint alone is one a fix-up's one pass fixes, read by its refusing rows though its
// cut text names no path. A row with another refusing row beside it, a row naming none, and another gate's row are not. The unit
// is cut where the row's text stays whole.
#[test]
fn a_push_checks_row_red_in_spec_lint_alone_is_one_pass() {
    let row = |text: &str| {
        let out = format!("land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  {text}\n");
        reds(&[], ("", ""), &at("/nowhere"), &out).remove(0)
    };
    let lint = "push-checks:  that measured it, or label it | spec-lint: 1 finding(s). | sync-with-main: spec-lint found something a review round would otherwise spend itself on (above) - it said: ot observation";
    let r = row(&format!("{lint}{}", " x".repeat(80)));
    assert!(r.one_pass());
    assert!(r.unit.chars().count() < r.row_text().unwrap().chars().count());
    assert!(r.row_text().unwrap().ends_with(" x x"));
    let paths = "sync-with-main: spec-paths found a new reference to a feature or a task by its path (above)";
    assert!(row(&format!("push-checks: {paths}")).one_pass());
    assert!(row(&format!("{lint} | {paths}")).one_pass());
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

#[test]
fn a_red_static_step_s_kept_log_and_findings_are_read_in_span_and_tree_and_a_green_or_another_s_is_not(
) {
    let (a, b) = ("2026-11-28T03:01:00.000Z", "2026-11-28T03:02:00.000Z");
    let line = |code: i32, t0: &str, clone: &str, log: &str| {
        json!({"ev": "Phase", "src": "static", "step": "static", "name": "rust cover", "t0": t0, "t1": b, "code": code,
            "clone": clone, "log": log, "findings": ["x.rs - lines no test reaches: 3"]})
    };
    let events = [
        line(1, a, "/lane", "karo-static-failed/one.log"),
        line(0, a, "/lane", ""),
        line(1, a, "/other", "karo-static-failed/two.log"),
        line(
            1,
            "2026-11-28T02:59:00.000Z",
            "/lane",
            "karo-static-failed/three.log",
        ),
        phase("lint", 101, a, b, "/lane", &["lib"]),
        json!({"ev": "Phase", "step": "static", "t0": a, "t1": b, "code": 2, "clone": "/lane"}),
    ];
    assert_eq!(
        static_reds(&events, SPAN, &at("/lane")),
        [
            (
                "karo-static-failed/one.log".to_owned(),
                vec!["x.rs - lines no test reaches: 3".to_owned()]
            ),
            (String::new(), vec![]),
        ]
    );
}

mod answers;
mod located;
mod md_size;
mod phases;
mod preflight;
mod stamp;

// The canonical paths are handed in, so a tree and a clone spelled two ways meet with no directory on the disk.
#[test]
fn a_red_whose_clone_is_the_tree_by_another_path_is_read_from_the_place_handed_in() {
    let (a, b) = ("2026-11-28T03:01:00.000Z", "2026-11-28T03:02:00.000Z");
    let events = [
        phase("lint", 1, a, b, "/by-link", &["rust/x"]),
        phase("lint", 1, a, b, "/elsewhere", &["rust/y"]),
    ];
    let place = Place {
        tree: "/link".into(),
        canon: "/lane".into(),
        clones: BTreeMap::from([("/by-link".to_owned(), "/lane".into())]),
    };
    let output =
        "/link/lib/a.txt - lines no test reaches: 3\n/lane/lib/b.txt - lines no test reaches: 4\n";
    let read: Vec<String> = reds(&events, SPAN, &place, output)
        .into_iter()
        .map(|r| r.unit)
        .collect();
    assert_eq!(
        read,
        ["rust/x lint", "lib/a.txt cover-run", "lib/b.txt cover-run"]
    );
}

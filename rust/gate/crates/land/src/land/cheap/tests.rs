//! The first pass: each refusal, the records the landing commits for itself, the phase checklist and the Rust stage's open claims.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::tests::{fx, tool, NOTE, TASKS};
use super::super::Group;
use super::{boxes_in, phase_of, task_block};

fn tasks(t: &[&str]) -> Vec<String> {
    t.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_refusal_shared_by_tasks_is_said_once_naming_them_all() {
    // an open arbiter tooling fix refuses every task alike; T3 is ticked already; T2's box is open, kept for the tick's `--boxes`
    let mut fx = fx("cheap-shared");
    let d = fx.root.join("specs/449-x");
    put(&d, "tasks.md", "- [ ] T1 one\n- [ ] T2 two\n      research: physical\n      - [ ] research pass\n- [x] T3 three\n- [ ] T4 four\n");
    put(
        &d,
        "arbiter.jsonl",
        "{\"trigger\": \"round:x\", \"fix\": \"open\", \"tooling_fix\": \"the fix\"}\n",
    );
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "the tasks"]);
    fx.land.boxes = true;
    let mut later = Vec::new();
    let stops = fx
        .land
        .cheap_refusals(
            &d,
            &tasks(&["T1", "T2", "T3"]),
            NOTE,
            &crate::land::Pass::Landing,
            Some(&mut later),
        )
        .unwrap();
    assert_eq!(stops.len(), 2, "{stops:?}");
    assert!(stops[0].starts_with("T1, T2: tick: refused - the round arbiter's tooling fix is open"));
    assert_eq!(stops[1], "T3: T3 is already ticked");
    assert!(later.is_empty());
    // the open box is kept for the tick's `--boxes` choice (feature 449 T121)
    assert_eq!(*fx.land.box_open.borrow(), vec!["449-x T2".to_owned()]);
}

#[test]
fn the_tick_check_is_asked_in_process_and_its_raise_is_the_landing_s() {
    let fx = fx("cheap-check");
    let d = fx.root.join("specs/449-x");
    // a plan the tick check cannot read raises (feature 449 T131, where `tick-task.py --land-check` was run by path)
    std::fs::write(d.join("plan.md"), [0xff]).unwrap();
    assert!(fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::land::Pass::Landing, None)
        .is_err());
    std::fs::remove_file(d.join("plan.md")).unwrap();
    std::fs::write(d.join("tasks.md"), [0xff]).unwrap();
    assert!(fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::land::Pass::Landing, None)
        .is_err());
}

/// A landing whose claims gate says a claim is owed and whose plan gate refuses.
fn gates(tag: &str) -> super::super::tests::Fx {
    let fx = fx(tag);
    let claims = tool("gates/claims-gate.sh");
    fx.answer(&claims, "rc", "1");
    fx.answer(&claims, "out", "owed (impl-drift) k\n");
    fx.answer(&tool("gates/plan-gate.sh"), "rc", "1");
    fx
}

#[test]
fn the_gates_refuse_and_a_claims_refusal_is_deferred_only_where_a_wait_may_cure_it() {
    let fx = gates("cheap-gates");
    let d = fx.root.join("specs/449-x");
    // owed, none in flight: a stop now, with its cure
    let mut later = Vec::new();
    let stops = fx
        .land
        .cheap_refusals(
            &d,
            &tasks(&["T1"]),
            NOTE,
            &crate::land::Pass::Landing,
            Some(&mut later),
        )
        .unwrap();
    assert!(stops[0].starts_with("claims-gate.sh: a claim is owed a check and none is in flight"));
    assert_eq!(stops[1], "plan-gate.sh: ");
}

/// 468 T08 (462 T644), red first on a lane-63-shaped plan-gate refusal: the gate's first line names its file and its explanation runs
/// past 600 characters, so `tail(kept_lines(out), 600)` began mid-sentence ("so the reason ship...") with the path cut away. A refusing
/// gate is said by its heads, as `push-checks --every`'s rows are (`cohort/src/push.rs`, `bounded`): its first lines, a count, its summary.
#[test]
fn a_refusing_gate_is_said_by_its_heads_not_a_blind_tail() {
    let fx = fx("cheap-gate-heads");
    let d = fx.root.join("specs/449-x");
    let path = "specs/468-landing-lane-pipeline/plan.md:212:";
    let explanation = "the section of T08 carries no verdict line ".repeat(20);
    let out = format!(
        "{path} {explanation}so the reason ship\nfinding two\nfinding three\nfinding four\nfinding five\nplan-gate: 5 finding(s)\n"
    );
    let plan = tool("gates/plan-gate.sh");
    fx.answer(&plan, "rc", "1");
    fx.answer(&plan, "out", &out);
    let stops = fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::land::Pass::Landing, None)
        .unwrap();
    let said = stops
        .iter()
        .find(|s| s.starts_with("plan-gate.sh: "))
        .expect("plan-gate.sh refused");
    assert!(said.starts_with(&format!("plan-gate.sh: {path}")), "{said}");
    assert!(said.contains("(+2 more line(s))"), "{said}");
    assert!(said.ends_with("plan-gate: 5 finding(s)"), "{said}");
    assert!(!said.contains("finding four"), "{said}");
}

/// The owed claim with a check in flight, apart from the stop above (feature 449 T167: the four first passes in one test ran over
/// FR-008's tenth of a second).
#[test]
fn an_owed_claim_with_a_check_in_flight_waits_and_an_unreadable_flight_mark_raises() {
    let fx = gates("cheap-gates-flight");
    let d = fx.root.join("specs/449-x");
    let mut later = Vec::new();
    // one in flight: deferred to the wait
    fx.answers.flight.borrow_mut().push("b".to_owned());
    let stops = fx
        .land
        .cheap_refusals(
            &d,
            &tasks(&["T1"]),
            NOTE,
            &crate::land::Pass::Landing,
            Some(&mut later),
        )
        .unwrap();
    assert_eq!((stops.len(), later.len()), (1, 1));
    // no wait at all: said as it is
    let stops = fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::land::Pass::Landing, None)
        .unwrap();
    assert_eq!(stops[0], "claims-gate.sh: owed (impl-drift) k");
    // a flight mark that cannot be read is the landing's raise
    *fx.answers.flight_fails.borrow_mut() = true;
    assert!(fx
        .land
        .cheap_refusals(
            &d,
            &tasks(&["T1"]),
            NOTE,
            &crate::land::Pass::Landing,
            Some(&mut later)
        )
        .is_err());
}

#[test]
fn a_red_gate_tripwire_holds_an_engine_landing_unless_escaped() {
    let mut fx = fx("cheap-arbiter");
    fx.in_delta("rust/gate/src/a.rs", "fn a() {}\n");
    fx.answer(
        &format!("{} arbiter gate-held", tool("gates/l7r-gate.sh")),
        "rc",
        "1",
    );
    fx.answer(
        &format!("{} arbiter gate-held", tool("gates/l7r-gate.sh")),
        "out",
        "make done: refused - the tripwire holds\n",
    );
    let d = fx.root.join("specs/449-x");
    let stops = fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::land::Pass::Landing, None)
        .unwrap();
    assert_eq!(stops, vec!["the tripwire holds"]);
    fx.land.arbiter_ok = true;
    assert!(fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::land::Pass::Landing, None)
        .unwrap()
        .is_empty());
}

#[test]
fn the_first_pass_commits_its_own_records() {
    let fx = fx("cheap-records");
    let d = fx.root.join("specs/449-x");
    *fx.answers.ledger_writes.borrow_mut() =
        Some(fx.root.join("docs/records/review-ledger/2026-11.md"));
    // a real Makefile and a stale page: the check asked in process finds it stale and the page is written (feature 449 T135)
    put(&fx.root, "Makefile", "a:   ## [tests] a target\n\techo a\n");
    put(&fx.root, "docs/generated/make-targets.html", "stale\n");
    git(
        &fx.root,
        &["add", "Makefile", "docs/generated/make-targets.html"],
    );
    fx.answers
        .claims
        .borrow_mut()
        .insert("rekey".to_owned(), (0, String::new()));
    put(&fx.root, "docs/generated/claims-index.json", "{}\n");
    // the deferred list a port's rekey re-keyed is committed with the rows (feature 449 T166)
    put(&fx.root, "docs/settings/claims-deferred.json", "{}\n");
    git(
        &fx.root,
        &[
            "add",
            "docs/generated/claims-index.json",
            "docs/settings/claims-deferred.json",
        ],
    );
    fx.answers.claims.borrow_mut().insert(
        "carry".to_owned(),
        (0, "claims-carry: 1 filed into 405-engine T7\n".to_owned()),
    );
    put(&fx.root, "specs/405-engine/tasks.md", "- [ ] T7 carried\n");
    put(&fx.root, "specs/405-engine/claims-carried.jsonl", "{}\n");
    fx.answers.claims.borrow_mut().insert(
        "known".to_owned(),
        (0, "claims-known: recorded 1\n".to_owned()),
    );
    put(&fx.root, "specs/449-x/gm-review.jsonl", "{}\n");
    let stops = fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::land::Pass::Landing, None)
        .unwrap();
    assert!(stops.is_empty());
    assert!(fx
        .land
        .dirty(&["docs/settings/claims-deferred.json"])
        .unwrap()
        .is_empty());
    let subjects = fx.subjects();
    for s in [
        "the review passes' ledger rows",
        "docs/generated/make-targets.html regenerated",
        "claim rows carried",
        "claims findings outside the change filed as a task",
        "known drifts recorded",
    ] {
        assert!(subjects.contains(s), "{s}: {subjects}");
    }
    // an escape's record is written to the run records' store, never committed (462 T595)
    assert!(!subjects.contains("the landing's escape records"));
    assert!(fx
        .said()
        .0
        .contains("land: claims-carry: 1 filed into 405-engine T7"));
    assert_eq!(l7r_gate_cohort::make_docs::check(&fx.root).code, 0);
}

/// The carry of [`the_first_pass_commits_its_own_records`] that names no feature, a test of its own after the one carry that pass filed
/// (feature 449 T167: the first pass, this carry and a second pass in one test ran over FR-008's tenth of a second).
#[test]
fn a_carry_that_names_no_feature_is_filed_into_this_one() {
    let fx = fx("cheap-carry");
    let d = fx.root.join("specs/449-x");
    // the carry the first pass filed, into the feature it names
    fx.answers.claims.borrow_mut().insert(
        "carry".to_owned(),
        (0, "claims-carry: 1 filed into 405-engine T7\n".to_owned()),
    );
    put(&fx.root, "specs/405-engine/tasks.md", "- [ ] T7 carried\n");
    put(&fx.root, "specs/405-engine/claims-carried.jsonl", "{}\n");
    fx.land.file_carries(&d).unwrap();
    // a carry that names no feature is filed into this one
    fx.answers.claims.borrow_mut().insert(
        "carry".to_owned(),
        (0, "filed into nothing named\n".to_owned()),
    );
    put(&fx.root, "specs/449-x/claims-carried.jsonl", "{}\n");
    fx.land.file_carries(&d).unwrap();
    assert!(fx.subjects().matches("filed as a task").count() == 2);
}

/// The second pass of [`the_first_pass_commits_its_own_records`], after a pass that regenerated the stale page, a test of its own
/// (feature 449 T167).
#[test]
fn a_second_pass_regenerates_and_commits_no_current_page() {
    let fx = fx("cheap-second-pass");
    let d = fx.root.join("specs/449-x");
    put(&fx.root, "Makefile", "a:   ## [tests] a target\n\techo a\n");
    put(&fx.root, "docs/generated/make-targets.html", "stale\n");
    git(
        &fx.root,
        &["add", "Makefile", "docs/generated/make-targets.html"],
    );
    fx.land
        .records_on_the_way(&[Group::one(&d, &tasks(&["T1"]))])
        .unwrap();
    // the page current now: a second pass regenerates and commits nothing
    let before = fx
        .subjects()
        .matches("docs/generated/make-targets.html regenerated")
        .count();
    assert_eq!(before, 1, "the first pass regenerated the stale page");
    fx.land
        .records_on_the_way(&[Group::one(&d, &tasks(&["T1"]))])
        .unwrap();
    assert_eq!(
        fx.subjects()
            .matches("docs/generated/make-targets.html regenerated")
            .count(),
        before
    );
}

#[test]
fn a_stale_exempt_entry_is_named_and_the_record_s_failure_said() {
    let fx = fx("cheap-exempt");
    let line = format!("{} coverage-exempt stale", tool("gates/l7r-gate.sh"));
    assert_eq!(fx.land.stale_exempt_refusal(), Ok(String::new()));
    fx.answer(&line, "out", "a.py\twhy\n");
    assert!(fx
        .land
        .stale_exempt_refusal()
        .unwrap()
        .contains("1 stale entry (a.py)"));
    fx.answer(&line, "out", "a.py\twhy\nb.py\n");
    assert!(fx
        .land
        .stale_exempt_refusal()
        .unwrap()
        .contains("2 stale entries (a.py, b.py)"));
    fx.answer(&line, "rc", "1");
    fx.answer(&line, "err", " broken record \n");
    assert_eq!(
        fx.land.stale_exempt_refusal(),
        Ok("broken record".to_owned())
    );
    let mut gone = fx;
    gone.land.scripts = gone.dir.join("none");
    assert!(gone.land.stale_exempt_refusal().is_err());
}

const PHASE_TASKS: &str = "- [ ] T1 the seat\n      phase: seat\n- [ ] T2 other\n";
const TEMPLATE: &str = "- [ ] 1. **one** a\n- [ ] 2. **two** b\n";

#[test]
fn a_phase_task_lands_only_with_its_checklist_ticked() {
    let fx = fx("cheap-phase");
    let d = fx.root.join("specs/444-x");
    std::fs::create_dir_all(&d).unwrap();
    assert_eq!(
        fx.land
            .phase_refusal(&fx.root.join("specs/449-x"), PHASE_TASKS, "T1"),
        Ok(String::new())
    );
    assert_eq!(
        fx.land.phase_refusal(&d, PHASE_TASKS, "T2"),
        Ok(String::new())
    );
    assert!(fx.land.phase_refusal(&d, PHASE_TASKS, "T1").is_err());
    put(&fx.root, ".specify/templates/phase-checklist.md", TEMPLATE);
    assert!(fx
        .land
        .phase_refusal(&d, PHASE_TASKS, "T1")
        .unwrap()
        .contains("no checklist at specs/444-x/phases/seat.md"));
    put(&d, "phases/seat.md", "- [x] 1. **one** done\n");
    assert!(fx
        .land
        .phase_refusal(&d, PHASE_TASKS, "T1")
        .unwrap()
        .contains("lacks the box `2. **two**`"));
    put(
        &d,
        "phases/seat.md",
        "- [x] 1. **one** done\n- [ ] 2. **two** not\n",
    );
    assert!(fx
        .land
        .phase_refusal(&d, PHASE_TASKS, "T1")
        .unwrap()
        .contains("has `2. **two**` unticked"));
    put(
        &d,
        "phases/seat.md",
        "- [x] 1. **one** done\n- [X] 2. **two** done\n",
    );
    assert_eq!(
        fx.land.phase_refusal(&d, PHASE_TASKS, "T1"),
        Ok(String::new())
    );
}

#[test]
fn a_rust_stage_lands_with_no_open_claim_in_its_own_code() {
    let fx = fx("cheap-open-claims");
    let d = fx.root.join("specs/444-x");
    assert_eq!(
        fx.land.open_claims_refusal(&d, PHASE_TASKS, "T2"),
        Ok(String::new())
    );
    assert_eq!(
        fx.land.open_claims_refusal(&d, PHASE_TASKS, "T1"),
        Ok(String::new())
    );
    fx.in_delta("rust/phases/src/seat.rs", "fn seat() {}\n");
    assert_eq!(
        fx.land.open_claims_refusal(&d, PHASE_TASKS, "T1"),
        Ok(String::new())
    );
    fx.answers
        .own
        .borrow_mut()
        .extend((1..=6).map(|i| format!("DRIFTED  rust/phases/src/seat.rs::f{i}")));
    let why = fx.land.open_claims_refusal(&d, PHASE_TASKS, "T1").unwrap();
    assert!(why.starts_with("T1 is a Rust stage's landing with 6 open claim finding(s)"));
    assert!(why.ends_with(" and 1 more"));
    let asked = fx.answers.asked.borrow();
    let split_no_seam = asked
        .iter()
        .any(|a| a.starts_with("split") && a.ends_with(" 0"));
    assert!(split_no_seam, "{asked:?}");
}

#[test]
fn the_text_helpers_read_as_the_python_did() {
    assert_eq!(
        l7r_gate_cohort::push::heads(" a \n\n b pre-existing\nc"),
        "a | c"
    );
    assert_eq!(phase_of(Path::new("specs/449-x"), PHASE_TASKS, "T1"), None);
    assert_eq!(
        phase_of(Path::new("specs/444-x"), PHASE_TASKS, "T1").as_deref(),
        Some("seat")
    );
    assert_eq!(task_block(TASKS, "T9"), "");
    assert!(task_block(PHASE_TASKS, "T1").contains("phase: seat"));
    assert!(!task_block(PHASE_TASKS, "T1").contains("T2"));
    assert_eq!(boxes_in(TEMPLATE).len(), 2);
}

#[test]
fn a_phase_task_s_refusals_and_a_stale_exempt_entry_join_the_first_pass() {
    let fx = fx("cheap-phase-pass");
    let d = fx.root.join("specs/444-x");
    put(&d, "tasks.md", PHASE_TASKS);
    // the plan reviewed CLEAR, as the fixture's 449-x has it
    for f in ["plan.md", "plan-review.json"] {
        std::fs::copy(fx.root.join("specs/449-x").join(f), d.join(f)).unwrap();
    }
    put(&fx.root, ".specify/templates/phase-checklist.md", TEMPLATE);
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "444"]);
    fx.answer(
        &format!("{} coverage-exempt stale", tool("gates/l7r-gate.sh")),
        "out",
        "a.py\n",
    );
    let stops = fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::land::Pass::Landing, None)
        .unwrap();
    assert_eq!(stops.len(), 2);
    assert!(stops[0].starts_with("T1: phase seat: no checklist at specs/444-x/phases/seat.md"));
    assert!(stops[1].contains("1 stale entry (a.py)"));
}

/// THE PUSH'S OWN CHECKS BEFORE THE GATE (451 T307 part 2): a row of the push's table and the record gate each refused a landing only
/// after its gate had run; the first pass asks both, told what the push is told, and says every refusal with the rest.
#[test]
fn the_push_s_table_and_the_record_gate_are_asked_in_the_first_pass() {
    let mut fx = fx("cheap-push-table");
    let d = fx.root.join("specs/449-x");
    let call = format!(
        "{} push-checks {} --every --skip gate-stamp selftest --skip gate-stamp --skip ledger-owed",
        tool("gates/l7r-gate.sh"),
        fx.root.display()
    );
    fx.answer(&call, "rc", "1");
    fx.answer(
        &call,
        "sh",
        "echo \"sync-with-main: told $L7R_LAND_TICKS $SPECIFY_FEATURE\"\n",
    );
    fx.answer(
        &call,
        "err",
        "sync-with-main: a Rust file is past the bar\n",
    );
    fx.answer(&tool("gates/entry-gate.sh"), "rc", "1");
    fx.answer(&tool("gates/entry-gate.sh"), "out", "an entry drifted\n");
    let stops = fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::land::Pass::Landing, None)
        .unwrap();
    assert_eq!(stops.len(), 2, "{stops:?}");
    assert_eq!(stops[0], "entry-gate.sh: an entry drifted");
    assert_eq!(
        stops[1],
        "push-checks: sync-with-main: told T1 449-x | sync-with-main: a Rust file is past the bar"
    );
    // a CLOSE_OK that states a reason skips the closing row, as the push skips it
    let escaped = [("CLOSE_OK", "its report is carried by 450")];
    fx.land.root = l7r_shared::env::Rooted::with(fx.root.clone(), &escaped);
    fx.land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::land::Pass::Landing, None)
        .unwrap();
    assert!(fx.log().contains("--skip ledger-owed --skip closing\n"));
    // the rows left to the push are rows of its table, and only the gate's own stamp and the ledger's
    let listed = l7r_gate_cohort::push::checks_cli(&["--list".to_owned()], &fx.root, true).stdout;
    let skipped: Vec<&str> = super::AFTER_GATE
        .iter()
        .chain(&super::OWN_FORM)
        .copied()
        .collect();
    assert_eq!(
        skipped,
        ["gate-stamp selftest", "gate-stamp", "ledger-owed"]
    );
    assert!(skipped.iter().all(|s| listed.lines().any(|l| l == *s)));
}

/// `--every`'s rows each said whole, however long the rows' own output before them (451 T307 part 2: one tail of the whole cut the
/// earliest refusals where several refused).
#[test]
fn every_refusing_row_of_the_push_s_table_is_said_whole() {
    let rows: String = (1..=30)
        .flat_map(|i| {
            [
                "sync-with-main: row ".to_owned(),
                format!("{i:02} refused, its fix named at length here\n"),
            ]
        })
        .collect();
    let out = format!("{}\n{rows}", "x".repeat(2000));
    let said = super::every_row_said(&out);
    assert!(said.contains("row 01 refused") && said.contains("row 30 refused"));
    // the rows' output before them is not said beside the rows (462 T631)
    assert!(said.starts_with("sync-with-main: row 01") && !said.contains("xxx"));
    assert_eq!(
        super::every_row_said("sync-with-main: one\n"),
        "sync-with-main: one"
    );
}

/// 464 T152: a refusing row's own lines, on its line as `push-checks --every` now gives them, are said whole however much a later
/// row printed after them - the file audit-register's item line names reaches the lane (`attribute.rs`, `touches`).
#[test]
fn a_refusing_row_s_own_lines_survive_a_later_row_s_output() {
    let out = format!(
        "docs/process/audits/x.md: no entry\n{}\nsync-with-main: a guard module has no audit entry - it said: docs/process/audits/x.md: no entry\nsync-with-main: closing refused\n",
        "later row ".repeat(200)
    );
    let said = super::every_row_said(&out);
    let kept = "- it said: docs/process/audits/x.md: no entry | sync-with-main: closing refused";
    assert!(said.contains(kept), "{said}");
}

/// 462 T631, red first on lane-63's push-checks output (2026-12-01, attempts/lane-63-1.log): the 600-character tail of every row's
/// output began mid-sentence of spec-lint's finding (" that measured it, ...") and ran on through the PASSING rows' lines, the finding's
/// path cut away. Where the refusing rows carry their own lines, they are what is said: no fragment, no passing row's line.
#[test]
fn the_refusing_rows_are_said_without_a_tail_of_every_row_s_output() {
    let finding = "specs/358-x/research.md:41: the figure '0.5 ft' carries no `m:<key>` - record it with the harness that measured it, or label it as a one-shot observation, `observed <YYYY-MM-DD>, method: <how it was measured>` in the same sentence or clause, e.g. `(observed 2026-11-27, method: a stopwatch)`";
    let summary = "spec-lint: 1 finding(s). Each is a thing a review round would otherwise spend itself on (feature 236, the GM: mistakes caught early and cheaply).";
    let out = format!(
        "{finding}\n\n{summary}\naudit-register: 77 entries well formed; the delta's 0 mechanism(s) each named by one\nconflict-markers: none in 22343 tracked file(s)\nrecord: builds cleanly (4426 page(s))\nglossary: in sync (2889 terms)\nsync-with-main: spec-lint found something - it said: {finding} | {summary}\n"
    );
    let said = super::every_row_said(&out);
    let opens = said.starts_with(
        "sync-with-main: spec-lint found something - it said: specs/358-x/research.md:41:",
    );
    assert!(opens, "{said}");
    let quiet = !said.contains("conflict-markers") && !said.contains("glossary: in sync");
    assert!(quiet, "{said}");
    // no row line at all (the command itself failed): its output's tail is still said
    assert_eq!(
        super::every_row_said("push_checks: unknown argument 'x'\n"),
        "push_checks: unknown argument 'x'"
    );
}

mod hand_in;
mod push_parity;

/// 461 T155: a batch's fix-up commit rides the landing's HEAD owned by no task of `T=` - no done ref, no start, a free subject,
/// files under `rust/` no task's words name. The first pass reads the delta and the tasks, never a commit's owner: what it says of
/// `T=` is the same with the commit as without it.
#[test]
fn a_commit_on_head_no_task_owns_changes_nothing_the_first_pass_says() {
    let fx = fx("cheap-fixup-commit");
    let d = fx.root.join("specs/449-x");
    let ask = || {
        let landing = crate::land::Pass::Landing;
        let all = tasks(&["T1"]);
        fx.land.cheap_refusals(&d, &all, NOTE, &landing, None)
    };
    let before = ask().unwrap();
    put(
        &fx.root,
        "rust/gate/crates/x/tests/reach.rs",
        "fn reach() {}\n",
    );
    put(&fx.root, "rust/gate/crates/x/src/lib.rs", "fn tidy() {}\n");
    git(&fx.root, &["add", "-A"]);
    git(
        &fx.root,
        &["commit", "-qm", "the batch's fix-up: a test and a lint"],
    );
    assert_eq!(ask().unwrap(), before);
}

/// A new-layout ident's decision files, no `refs.json` yet.
fn an_ident(root: &Path, name: &str) {
    put(
        root,
        &format!("docs/process/{name}/CLAUDE.md"),
        "the summary\n\nThe rule.\n",
    );
    put(root, &format!("docs/process/{name}/why.md"), "Why.\n");
}

#[test]
fn the_landing_regenerates_and_commits_the_refs_its_delta_moved_and_a_hand_in_none() {
    // RED FIRST (483 T32; the GM 2026-12-12 settling T09): before this the landing committed no refs.json, so a batch that began to
    // name an ident left main's copy stale
    let fx = fx("cheap-refs");
    let d = fx.root.join("specs/449-x");
    an_ident(&fx.root, "HELD_RULE");
    an_ident(&fx.root, "OTHER_RULE");
    // OTHER_RULE is named by a file the delta leaves alone: its refs.json is not written
    put(&fx.root, "docs/other.md", "OTHER_RULE\n");
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "the idents"]);
    git(&fx.root, &["push", "-q", "origin", "HEAD:main"]);
    git(&fx.root, &["fetch", "-q", "origin"]);
    fx.in_delta("docs/named.md", "held by HELD_RULE\n");
    // at hand-in nothing is written: the hand-in base set
    fx.land.hand_in.replace(Some("origin/main".to_owned()));
    fx.land
        .records_on_the_way(&[Group::one(&d, &tasks(&["T1"]))])
        .unwrap();
    assert!(!fx.root.join("docs/process/HELD_RULE/refs.json").exists());
    fx.land.hand_in.replace(None);
    fx.land
        .records_on_the_way(&[Group::one(&d, &tasks(&["T1"]))])
        .unwrap();
    let subjects = fx.subjects();
    let said = "docs/process/HELD_RULE/refs.json regenerated at landing";
    assert!(subjects.contains(said), "{subjects}");
    let stored = git(&fx.root, &["show", "HEAD:docs/process/HELD_RULE/refs.json"]);
    assert!(stored.contains("\"docs/named.md\""), "{stored}");
    assert!(!fx.root.join("docs/process/OTHER_RULE/refs.json").exists());
    assert_eq!(git(&fx.root, &["status", "--porcelain"]), "");
}

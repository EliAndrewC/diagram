// The first pass: each refusal, the records the landing and a hand-in write, the phase checklist and the Rust stage's open claims.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put, task_files};

use super::super::tests::{fx, given, has, tool, NOTE, TASKS};
use super::super::Group;
use super::{boxes_in, phase_of, task_block};

fn tasks(t: &[&str]) -> Vec<String> {
    t.iter().map(|s| (*s).to_owned()).collect()
}

// The section of `task` in the feature directory `d` reviewed CLEAR as it stands.
fn reviewed(d: &Path, task: &str) {
    let plan = l7r_records::features::archive::plan_parts::full(d);
    let section = l7r_os::plan_text::task_sections(&plan)[task].clone();
    let sha = l7r_base::sha256::hex(section.as_bytes());
    let review = serde_json::json!({"plan_sha256": super::super::tests::PLAN_SHA, "verdict": "CLEAR", "decisions": [],
        "tasks": {task: {"section_sha256": sha, "verdict": "CLEAR", "reviewed": "2026-12-18"}}});
    l7r_records::features::testkit::review(d, review.to_string());
}

#[test]
fn a_refusal_shared_by_tasks_is_said_once_naming_them_all() {
    // an open arbiter tooling fix refuses every task alike; T3 is ticked already; T2's box is open
    let mut fx = fx("cheap-shared");
    let d = fx.root.join("specs/open/features/449-x");
    let home = "specs/open/features/449-x";
    let own = l7r_gate_core::ci::fixtures::task_file(home, "T2");
    l7r_records::features::task_view::set_field(&fx.root.join(own), "research", "physical")
        .unwrap();
    l7r_gate_core::ci::fixtures::task_text(&fx.root, home, "T2", "      - [ ] research pass\n");
    reviewed(&d, "T2");
    l7r_gate_core::ci::fixtures::tasks(&fx.root, home, &["T4 four"]);
    l7r_gate_core::ci::fixtures::tasks_done(&fx.root, home, &["T3 three"]);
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
            &crate::Pass::Landing,
            Some(&mut later),
        )
        .unwrap();
    assert_eq!(stops.len(), 2, "{stops:?}");
    assert!(stops[0].starts_with("T1, T2: tick: refused - the round arbiter's tooling fix is open"));
    assert_eq!(stops[1], "T3: T3 is already ticked");
    assert!(later.is_empty());
}

// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn the_tick_check_is_asked_in_process_and_its_raise_is_the_landing_s() {
    let fx = fx("cheap-check");
    let d = fx.root.join("specs/open/features/449-x");
    // a plan the tick check cannot read is an error
    std::fs::write(d.join("plan.md"), [0xff]).unwrap();
    assert!(fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::Pass::Landing, None)
        .is_err());
    std::fs::remove_file(d.join("plan.md")).unwrap();
    std::fs::write(d.join("tasks.md"), [0xff]).unwrap();
    assert!(fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::Pass::Landing, None)
        .is_err());
}

// A landing whose claims gate says a claim is owed and whose plan gate refuses.
fn gates(tag: &str) -> super::super::tests::Fx {
    let fx = fx(tag);
    let claims = tool("gates/claims-gate.sh");
    fx.answer(&claims, "rc", "1");
    fx.answer(&claims, "out", "owed (impl-drift) k\n");
    fx.answer(&tool("gates/plan-gate.sh"), "rc", "1");
    fx
}

// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.stopped_before_gate.
// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.owed_unchecked_stops.
#[test]
fn the_gates_refuse_and_a_claims_refusal_is_deferred_only_where_a_wait_may_cure_it() {
    let fx = gates("cheap-gates");
    let d = fx.root.join("specs/open/features/449-x");
    // owed, none in flight: a stop now, with its cure
    let mut later = Vec::new();
    let stops = fx
        .land
        .cheap_refusals(
            &d,
            &tasks(&["T1"]),
            NOTE,
            &crate::Pass::Landing,
            Some(&mut later),
        )
        .unwrap();
    assert!(stops[0].starts_with("claims-gate.sh: a claim is owed a check and none is in flight"));
    assert_eq!(stops[1], "plan-gate.sh: ");
}

// A refusing gate is said by its heads, as `push-checks --every`'s rows are (`cohort/src/push.rs`, `bounded`): its first lines, a
// count, its summary. The gate's first line here names its file and runs past 600 characters, so a tail of the output would begin
// in the middle of a sentence with the path cut away.
#[test]
fn a_refusing_gate_is_said_by_its_heads_not_a_blind_tail() {
    let fx = fx("cheap-gate-heads");
    let d = fx.root.join("specs/open/features/449-x");
    let path = "specs/open/features/468-landing-lane-pipeline/plan.md:212:";
    let explanation = "the section of T08 carries no verdict line ".repeat(20);
    let out = format!(
        "{path} {explanation}so the reason ship\nfinding two\nfinding three\nfinding four\nfinding five\nplan-gate: 5 finding(s)\n"
    );
    let plan = tool("gates/plan-gate.sh");
    fx.answer(&plan, "rc", "1");
    fx.answer(&plan, "out", &out);
    let stops = fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::Pass::Landing, None)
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

// The owed claim with a check in flight, apart from the stop above because the four first passes in one test run over the time a
// test may take.
// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.in_flight_waits.
#[test]
fn an_owed_claim_with_a_check_in_flight_waits_and_an_unreadable_flight_mark_raises() {
    let fx = gates("cheap-gates-flight");
    let d = fx.root.join("specs/open/features/449-x");
    let mut later = Vec::new();
    // one in flight: deferred to the wait
    fx.answers.flight.borrow_mut().push("b".to_owned());
    let stops = fx
        .land
        .cheap_refusals(
            &d,
            &tasks(&["T1"]),
            NOTE,
            &crate::Pass::Landing,
            Some(&mut later),
        )
        .unwrap();
    assert_eq!((stops.len(), later.len()), (1, 1));
    // no wait at all: said as it is
    let stops = fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::Pass::Landing, None)
        .unwrap();
    assert_eq!(stops[0], "claims-gate.sh: owed (impl-drift) k");
    // a flight mark that cannot be read is the landing's error
    *fx.answers.flight_fails.borrow_mut() = true;
    assert!(fx
        .land
        .cheap_refusals(
            &d,
            &tasks(&["T1"]),
            NOTE,
            &crate::Pass::Landing,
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
    let d = fx.root.join("specs/open/features/449-x");
    let stops = fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::Pass::Landing, None)
        .unwrap();
    assert_eq!(stops, vec!["the tripwire holds"]);
    fx.land.arbiter_ok = true;
    assert!(fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::Pass::Landing, None)
        .unwrap()
        .is_empty());
}

// The landing's first pass commits no record of its own: the carries and the known drifts go onto `staging` (`carry_filed.rs`;
// there is no `staging` here, so they are put back and said), and it writes no make-targets page and no claims rows.
// Asserts LANDING_WRITES_NO_TRACKED_FILE.push_adds_nothing.
// Asserts LANDING_WRITES_NO_TRACKED_FILE.landing_tree_put_back.
#[test]
fn the_first_pass_commits_no_record_of_its_own() {
    let fx = fx("cheap-records");
    let d = fx.root.join("specs/open/features/449-x");
    *fx.answers.ledger_writes.borrow_mut() =
        Some(fx.root.join(".tooling/logs/review-ledger/2026-11.md"));
    // a real Makefile and a stale page, committed: a landing leaves the page as it stands, the hand-in's to write
    put(&fx.root, "Makefile", "a:   ## [tests] a target\n\techo a\n");
    put(&fx.root, "docs/generated/make-targets.html", "stale\n");
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "a stale page"]);
    fx.answers.claims.borrow_mut().insert(
        "carry".to_owned(),
        (0, "claims-carry: 1 filed into 405-engine T7\n".to_owned()),
    );
    l7r_gate_core::ci::fixtures::tasks(&fx.root, "specs/open/features/405-engine", &["T7 carried"]);
    put(
        &fx.root,
        "specs/open/features/405-engine/claims-carried.jsonl",
        "{}\n",
    );
    fx.answers.claims.borrow_mut().insert(
        "known".to_owned(),
        (0, "claims-known: recorded 1\n".to_owned()),
    );
    put(
        &fx.root,
        "specs/open/features/449-x/rulings/T1.jsonl",
        "{}\n",
    );
    let stops = fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::Pass::Landing, None)
        .unwrap();
    assert!(stops.is_empty());
    let subjects = fx.subjects();
    // no ledger rows of the landing's own: they ride in the hand-ins
    assert!(!subjects.contains("ledger rows"), "{subjects}");
    for s in [
        "claims findings outside the change filed as a task",
        "known drifts recorded",
        "make-targets.html regenerated",
        "claim rows carried",
    ] {
        assert!(!subjects.contains(s), "{s}: {subjects}");
    }
    assert!(!fx
        .answers
        .asked
        .borrow()
        .iter()
        .any(|a| a == "claims rekey"));
    let page = std::fs::read_to_string(fx.root.join("docs/generated/make-targets.html")).unwrap();
    assert_eq!(page, "stale\n");
    // an escape's record is written to the run records' store, never committed
    assert!(!subjects.contains("the landing's escape records"));
    let (out, err) = fx.said();
    assert!(out.contains("land: claims-carry: 1 filed into 405-engine T7"));
    // no staging to file onto: the rows put back, the tree as HEAD holds it, and said
    has(&err, "its rows in specs/open/features/405-engine/claims-carried.jsonl could not be filed onto staging (no staging to file onto) - put back, not main");
    has(&err, "known drifts recorded with their tasks (make land, feature 430 T06) - its rows in specs/open/features/449-x/rulings/T1.jsonl could not be filed");
    assert_eq!(git(&fx.root, &["status", "--porcelain", "--", "specs"]), "");
}

// The carry that names no feature, apart from [`the_first_pass_commits_no_record_of_its_own`] because the two in one test run
// over the time a test may take.
#[test]
fn a_carry_that_names_no_feature_is_filed_into_this_one() {
    let fx = fx("cheap-carry");
    let d = fx.root.join("specs/open/features/449-x");
    // the carry the first pass filed, into the feature it names
    fx.answers.claims.borrow_mut().insert(
        "carry".to_owned(),
        (0, "claims-carry: 1 filed into 405-engine T7\n".to_owned()),
    );
    l7r_gate_core::ci::fixtures::tasks(&fx.root, "specs/open/features/405-engine", &["T7 carried"]);
    put(
        &fx.root,
        "specs/open/features/405-engine/claims-carried.jsonl",
        "{}\n",
    );
    fx.land.file_carries(&d).unwrap();
    // a carry that names no feature is filed into this one
    fx.answers.claims.borrow_mut().insert(
        "carry".to_owned(),
        (0, "filed into nothing named\n".to_owned()),
    );
    put(
        &fx.root,
        "specs/open/features/449-x/claims-carried.jsonl",
        "{}\n",
    );
    fx.land.file_carries(&d).unwrap();
    // each named, put back where there is no staging, none committed
    let err = fx.said().1;
    for rel in [
        "specs/open/features/405-engine",
        "specs/open/features/449-x",
    ] {
        has(
            &err,
            &format!("its rows in {rel}/claims-carried.jsonl could not be filed"),
        );
    }
    assert!(!fx.subjects().contains("filed as a task"));
}

// A batch of three features whose first ask passes asks the claims once, and one whose asks are refused asks each feature. It would
// catch the ask of every feature of a batch, which read every claim of the tree each time.
#[test]
fn a_batch_s_carries_are_settled_by_the_first_ask_that_passes() {
    let fx = fx("cheap-carry-batch");
    let dirs = [
        "specs/open/features/449-x",
        "specs/open/features/450-y",
        "specs/open/features/451-z",
    ]
    .map(|d| fx.root.join(d));
    let dirs: Vec<&Path> = dirs.iter().map(std::path::PathBuf::as_path).collect();
    let asked = |code: i32| {
        let reply = (code, "claims-carry: said\n".to_owned());
        let mut claims = fx.answers.claims.borrow_mut();
        claims.insert("carry".to_owned(), reply);
        drop(claims);
        fx.answers.asked.borrow_mut().clear();
        fx.land.file_batch_carries(&dirs).unwrap();
        fx.answers.asked.borrow().clone()
    };
    assert_eq!(asked(0), ["claims carry --feature 449"]);
    assert_eq!(
        asked(2),
        ["449", "450", "451"].map(|n| format!("claims carry --feature {n}"))
    );
}

// Asserts COVERAGE_FLOOR_FULL.exempt_record.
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
    let d = fx.root.join("specs/open/features/444-x");
    std::fs::create_dir_all(&d).unwrap();
    assert_eq!(
        fx.land.phase_refusal(
            &fx.root.join("specs/open/features/449-x"),
            PHASE_TASKS,
            "T1"
        ),
        Ok(String::new())
    );
    assert_eq!(
        fx.land.phase_refusal(&d, PHASE_TASKS, "T2"),
        Ok(String::new())
    );
    assert!(fx.land.phase_refusal(&d, PHASE_TASKS, "T1").is_err());
    put(&fx.root, ".tooling/templates/phase-checklist.md", TEMPLATE);
    assert!(fx
        .land
        .phase_refusal(&d, PHASE_TASKS, "T1")
        .unwrap()
        .contains("no checklist at specs/open/features/444-x/phases/seat.md - copy .tooling/templates/phase-checklist.md there"));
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
    // Asserts RESEARCH_CLAIMS_CHECKED.phase_task_clean.
    let fx = fx("cheap-open-claims");
    let d = fx.root.join("specs/open/features/444-x");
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
    assert_eq!(
        phase_of(Path::new("specs/open/features/449-x"), PHASE_TASKS, "T1"),
        None
    );
    assert_eq!(
        phase_of(Path::new("specs/open/features/444-x"), PHASE_TASKS, "T1").as_deref(),
        Some("seat")
    );
    assert_eq!(task_block(TASKS, "T9"), "");
    assert!(task_block(PHASE_TASKS, "T1").contains("phase: seat"));
    assert!(!task_block(PHASE_TASKS, "T1").contains("T2"));
    assert_eq!(boxes_in(TEMPLATE).len(), 2);
}

// Asserts COVERAGE_FLOOR_FULL.exempt_record.
#[test]
fn a_phase_task_s_refusals_and_a_stale_exempt_entry_join_the_first_pass() {
    let fx = fx("cheap-phase-pass");
    let d = fx.root.join("specs/open/features/444-x");
    task_files(&d, PHASE_TASKS);
    // the plan reviewed CLEAR, as the fixture's 449-x has it
    let own = fx.root.join("specs/open/features/449-x");
    std::fs::copy(own.join("plan.md"), d.join("plan.md")).unwrap();
    reviewed(&d, "T1");
    put(&fx.root, ".tooling/templates/phase-checklist.md", TEMPLATE);
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "444"]);
    fx.answer(
        &format!("{} coverage-exempt stale", tool("gates/l7r-gate.sh")),
        "out",
        "a.py\n",
    );
    let stops = fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::Pass::Landing, None)
        .unwrap();
    assert_eq!(stops.len(), 2);
    assert!(stops[0]
        .starts_with("T1: phase seat: no checklist at specs/open/features/444-x/phases/seat.md"));
    assert!(stops[1].contains("1 stale entry (a.py)"));
}

// The push's own checks before the gate: a row of the push's table and the record gate would each refuse a landing only after its
// gate had run. The first pass asks both, told what the push is told, and says every refusal with the rest.
// Asserts FEATURE_CLOSES_WITH_REPORT.push_escape.
#[test]
fn the_push_s_table_and_the_record_gate_are_asked_in_the_first_pass() {
    let mut fx = fx("cheap-push-table");
    let d = fx.root.join("specs/open/features/449-x");
    let call = format!(
        "{} push-checks {} --every --skip gate-stamp selftest --skip gate-stamp --skip ledger-owed",
        tool("gates/l7r-gate.sh"),
        fx.root.display()
    );
    fx.answer(&call, "rc", "1");
    fx.does(&call, |cmd| {
        let (ticks, feature) = (given(cmd, "L7R_LAND_TICKS"), given(cmd, "SPECIFY_FEATURE"));
        format!("sync-with-main: told {ticks} {feature}\n")
    });
    fx.answer(
        &call,
        "err",
        "sync-with-main: a Rust file is past the bar\n",
    );
    fx.answer(&tool("gates/entry-gate.sh"), "rc", "1");
    fx.answer(&tool("gates/entry-gate.sh"), "out", "an entry drifted\n");
    let stops = fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::Pass::Landing, None)
        .unwrap();
    assert_eq!(stops.len(), 2, "{stops:?}");
    assert_eq!(stops[0], "entry-gate.sh: an entry drifted");
    assert_eq!(
        stops[1],
        "push-checks: sync-with-main: told T1 449-x | sync-with-main: a Rust file is past the bar"
    );
    // a CLOSE_OK that states a reason skips the closing row, as the push skips it
    let escaped = [("CLOSE_OK", "its report is carried by 450")];
    fx.land.root = l7r_text::env::Rooted::with(fx.root.clone(), &escaped);
    fx.land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::Pass::Landing, None)
        .unwrap();
    assert!(fx.log().contains("--skip ledger-owed --skip closing\n"));
    // one under the floor skips nothing and is said, at a landing and at a hand-in, beside what the rows refuse
    let asked = fx.log().matches("--skip closing").count();
    for short in ["exempt", " "] {
        fx.land.root = l7r_text::env::Rooted::with(fx.root.clone(), &[("CLOSE_OK", short)]);
        let landing = fx
            .land
            .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &crate::Pass::Landing, None)
            .unwrap();
        let hand_in = fx.land.delta_wide(&d, "HEAD").unwrap();
        for stops in [landing, hand_in] {
            assert_eq!(stops.len(), 3, "{stops:?}");
            has(&stops[1], "CLOSE_OK needs a REASON");
            has(&stops[2], "a Rust file is past the bar");
        }
    }
    assert_eq!(fx.log().matches("--skip closing").count(), asked);
    // the rows left to the push are rows of its table, and only the gate's own stamp and the ledger's
    let listed =
        l7r_gate_cohort::push::checks_cli(&["--list".to_owned()], &fx.root, true, |_| None).stdout;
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

// `--every`'s rows each said whole, however long the rows' own output before them: one tail of the whole would cut the earliest.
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
    // the rows' output before them is not said beside the rows
    assert!(said.starts_with("sync-with-main: row 01") && !said.contains("xxx"));
    assert_eq!(
        super::every_row_said("sync-with-main: one\n"),
        "sync-with-main: one"
    );
}

// A refusing row's own lines, which `push-checks --every` puts on its line, are said whole however much a later row printed after
// them, so the file audit-register's row names reaches the lane (`attribute.rs`, `touches`).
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

// Where the refusing rows carry their own lines, those are what is said: no fragment of a sentence and no passing row's line, as
// a tail of every row's output together would hold.
#[test]
fn the_refusing_rows_are_said_without_a_tail_of_every_row_s_output() {
    let finding = "specs/open/features/358-x/research.md:41: the figure '0.5 ft' carries no `m:<key>` - record it with the harness that measured it, or label it as a one-shot observation, `observed <YYYY-MM-DD>, method: <how it was measured>` in the same sentence or clause, e.g. `(observed 2026-11-27, method: a stopwatch)`";
    let summary = "spec-lint: 1 finding(s). Each is a thing a review round would otherwise spend itself on (feature 236, the GM: mistakes caught early and cheaply).";
    let out = format!(
        "{finding}\n\n{summary}\naudit-register: 77 entries well formed; the delta's 0 mechanism(s) each named by one\nconflict-markers: none in 22343 tracked file(s)\nrecord: builds cleanly (4426 page(s))\nglossary: in sync (2889 terms)\nsync-with-main: spec-lint found something - it said: {finding} | {summary}\n"
    );
    let said = super::every_row_said(&out);
    let opens = said.starts_with(
        "sync-with-main: spec-lint found something - it said: specs/open/features/358-x/research.md:41:",
    );
    assert!(opens, "{said}");
    let quiet = !said.contains("conflict-markers") && !said.contains("glossary: in sync");
    assert!(quiet, "{said}");
    // no row line at all (the command itself failed): its output's heads are still said
    assert_eq!(
        super::every_row_said("push_checks: unknown argument 'x'\n"),
        "push_checks: unknown argument 'x'"
    );
}

mod hand_in;
mod push_parity;

// A batch's fix-up commit rides the landing's HEAD owned by no task of `T=` - no done ref, no start, a free subject, files under
// `rust/` no task's words name. The first pass reads the delta and the tasks, never a commit's owner: what it says of `T=` is the
// same with the commit as without it.
#[test]
fn a_commit_on_head_no_task_owns_changes_nothing_the_first_pass_says() {
    let fx = fx("cheap-fixup-commit");
    let d = fx.root.join("specs/open/features/449-x");
    let ask = || {
        let landing = crate::Pass::Landing;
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

// A new-layout ident's decision files, no `refs.json` yet.
fn an_ident(root: &Path, name: &str) {
    put(
        root,
        &format!("docs/process/{name}/CLAUDE.md"),
        "the summary\n\nThe rule.\n",
    );
    put(root, &format!("docs/process/{name}/why.md"), "Why.\n");
}

#[test]
fn a_hand_in_writes_the_refs_its_work_moved_into_its_commit_and_a_landing_none() {
    // a hand-in writes the `refs.json` its work moved; a landing that wrote one would commit it onto main
    let fx = fx("cheap-refs");
    let d = fx.root.join("specs/open/features/449-x");
    an_ident(&fx.root, "HELD_RULE");
    an_ident(&fx.root, "OTHER_RULE");
    // OTHER_RULE is named by a file the work leaves alone: its refs.json is not written
    put(&fx.root, "docs/other.md", "OTHER_RULE\n");
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "the idents"]);
    git(&fx.root, &["push", "-q", "origin", "HEAD:main"]);
    git(&fx.root, &["fetch", "-q", "origin"]);
    fx.in_delta("docs/named.md", "held by HELD_RULE\n");
    // a landing writes none, its delta moving HELD_RULE
    let head = git(&fx.root, &["rev-parse", "HEAD"]);
    fx.land
        .records_on_the_way(&[Group::one(&d, &tasks(&["T1"]))])
        .unwrap();
    assert!(!fx.root.join("docs/process/HELD_RULE/refs.json").exists());
    assert_eq!(git(&fx.root, &["rev-parse", "HEAD"]), head);
    // the hand-in: its work applied uncommitted on the base, an untracked file of it naming the ident too
    let base = git(&fx.root, &["rev-parse", "HEAD^"]);
    git(&fx.root, &["reset", "-q", "--soft", &base]);
    put(&fx.root, "docs/also.md", "and HELD_RULE again\n");
    let written = l7r_gate_land_filing::process_refs::written(&fx.root, &base).unwrap();
    assert_eq!(written, vec!["docs/process/HELD_RULE/refs.json"]);
    assert_eq!(git(&fx.root, &["rev-parse", "HEAD"]), base);
    let stored = std::fs::read_to_string(fx.root.join("docs/process/HELD_RULE/refs.json")).unwrap();
    assert!(stored.contains("\"docs/named.md\""), "{stored}");
    assert!(stored.contains("\"docs/also.md\""), "{stored}");
    assert!(!fx.root.join("docs/process/OTHER_RULE/refs.json").exists());
}

// A landing's carry and known drift go onto `staging`, the landing's HEAD and tree as they were: committed onto that HEAD, the
// push would take them to main.
// Asserts LANDING_WRITES_NO_TRACKED_FILE.push_adds_nothing.
// Asserts LANDING_WRITES_NO_TRACKED_FILE.rest_filed_to_staging.
#[test]
fn a_landing_s_carry_and_known_drift_go_onto_staging_not_its_head() {
    // Asserts RESEARCH_CLAIMS_CHECKED.carried_filed.
    // Asserts RESEARCH_CLAIMS_CHECKED.known_drift_recorded.
    let fx = fx("cheap-carry-staged");
    let d = fx.root.join("specs/open/features/449-x");
    l7r_gate_core::ci::fixtures::tasks(&fx.root, "specs/open/features/405-engine", &["T07 open"]);
    // each spec FAITHFUL, so the filing holds neither directory back
    let faithful = "# Feature\n\n**Status**: Draft\n**Affects**: tooling\n\n## Review history\n\n- Round 1: spec-fidelity FAITHFUL.\n";
    for f in ["405-engine", "449-x"] {
        put(
            &fx.root,
            &format!("specs/open/features/{f}/spec.md"),
            faithful,
        );
    }
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "the claims feature"]);
    git(&fx.root, &["update-ref", "refs/heads/staging", "HEAD"]);
    let (head, was) = (
        git(&fx.root, &["rev-parse", "HEAD"]),
        git(&fx.root, &["rev-parse", "refs/heads/staging"]),
    );
    // what `claims carry` and `claims known` write in the landing's tree
    fx.answers.claims.borrow_mut().insert(
        "carry".to_owned(),
        (
            0,
            "claims-carry: 1 finding(s) filed into 405-engine T08; commit tasks/F405.T08.md and claims-carried.jsonl with the landing\n".to_owned(),
        ),
    );
    put(
        &fx.root,
        "specs/open/features/405-engine/tasks/F405.T08.md",
        "---\nid: F405.T08\ntitle: carried\ntype: Lane\n---\n",
    );
    put(
        &fx.root,
        "specs/open/features/405-engine/claims-carried.jsonl",
        "{\"task\": \"T08\", \"keys\": [\"a.rs::b#c\"]}\n",
    );
    fx.land.file_carries(&d).unwrap();
    fx.answers.claims.borrow_mut().insert(
        "known".to_owned(),
        (0, "claims-known: recorded 449-x T1: k#c\n".to_owned()),
    );
    put(
        &d,
        "rulings/T1.jsonl",
        "{\"kind\": \"known-drift\", \"claim\": \"k#c\", \"task\": \"T1\"}\n",
    );
    fx.land.file_known().unwrap();
    // the landing's HEAD and tree as they were: nothing for the push to carry to main
    assert_eq!(git(&fx.root, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&fx.root, &["status", "--porcelain", "--", "specs"]), "");
    // staging took both, the carry's task a file at staging's next id
    let now = git(&fx.root, &["rev-parse", "refs/heads/staging"]);
    assert_ne!(now, was, "{:?}", fx.said());
    let show = |rel: &str| git(&fx.root, &["show", &format!("refs/heads/staging:{rel}")]);
    assert!(show("specs/open/features/405-engine/claims-carried.jsonl")
        .contains("\"keys\": [\"a.rs::b#c\"]"));
    let own = show("specs/open/features/405-engine/tasks/F405.T08.md");
    assert!(own.contains("title: Carried by the claims gate"), "{own}");
    // the drift's row stands in its own task's file
    assert!(show("specs/open/features/449-x/tasks/F449.T1.md").contains("k#c"));
    let said = fx.said().0;
    has(&said, "claims findings outside the change filed as a task (make land, 405 T36) - its rows in specs/open/features/405-engine/claims-carried.jsonl filed onto staging");
    has(&said, "known drifts recorded with their tasks");
}

// Catches a fix-up's first pass that keeps the landing's wording or its base: its refusals name `make builder-done`, and the
// hand-in base it was told is put back after.
#[test]
fn a_fixup_s_first_pass_names_the_hand_in_and_puts_its_base_back() {
    let fx = gates("cheap-fixup");
    let d = fx.root.join("specs/open/features/449-x");
    let stops = fx.land.fixup_refusals(&d, "HEAD").unwrap();
    assert!(!stops.is_empty());
    let landing_s = stops
        .iter()
        .filter(|s| s.contains("run make land again"))
        .count();
    assert_eq!(landing_s, 0);
    assert!(fx.land.hand_in.borrow().is_none());
}

// Catches a fix-up's first pass that drops one of its delta-wide refusals: a stale exempt entry and the push's table are each
// said, and a tree on a history main no longer shares is said alone.
// Asserts UNRELATED_HISTORY_REFUSED.first_pass_says_it_alone.
#[test]
fn a_fixup_s_first_pass_says_each_delta_wide_refusal() {
    let fx = fx("cheap-fixup-wide");
    let d = fx.root.join("specs/open/features/449-x");
    let base = git(&fx.root, &["rev-parse", "HEAD"]);
    let stale = format!("{} coverage-exempt stale", tool("gates/l7r-gate.sh"));
    fx.answer(&stale, "out", "a.py\n");
    let push = format!(
        "{} push-checks {} --every --skip gate-stamp selftest --skip gate-stamp --skip ledger-owed",
        tool("gates/l7r-gate.sh"),
        fx.root.display()
    );
    fx.answer(&push, "rc", "1");
    fx.answer(&push, "err", "file-scale: a file past the bar\n");
    let said = fx.land.fixup_refusals(&d, &base).unwrap();
    let both = [
        "docs/settings/coverage-exempt.json names 1 stale entry (a.py) - make coverage-exempt PRUNE=1"
            .to_owned(),
        "push-checks: file-scale: a file past the bar".to_owned(),
    ];
    assert_eq!(said, both);
    git(&fx.root, &["checkout", "-q", "--orphan", "old"]);
    git(&fx.root, &["commit", "-qm", "the old history"]);
    let said = fx.land.fixup_refusals(&d, &base).unwrap();
    assert_eq!(said.len(), 1);
    has(&said[0], "this tree's history shares no commit with main's");
}

// Catches a check over a fix-up's whole delta that the landing's own first pass does not ask: a builder's fix-up is asked none of them
// at its hand-in, so one missing there is asked nowhere. Every one refuses, and each reason is among the landing's too.
#[test]
fn the_landing_s_first_pass_says_every_refusal_a_fix_up_s_delta_can_meet() {
    let fx = fx("cheap-fixup-parity");
    let d = fx.root.join("specs/open/features/449-x");
    let base = git(&fx.root, &["rev-parse", "HEAD"]);
    for &gate in super::GATES {
        let path = tool(&format!("gates/{gate}"));
        for line in [path.clone(), format!("{path} {base}")] {
            fx.answer(&line, "rc", "1");
            fx.answer(&line, "out", &format!("{gate} refuses\n"));
        }
    }
    let stale = format!("{} coverage-exempt stale", tool("gates/l7r-gate.sh"));
    fx.answer(&stale, "out", "a.py\n");
    let push = format!(
        "{} push-checks {} --every --skip gate-stamp selftest --skip gate-stamp --skip ledger-owed",
        tool("gates/l7r-gate.sh"),
        fx.root.display()
    );
    fx.answer(&push, "rc", "1");
    fx.answer(&push, "err", "file-scale: a file past the bar\n");
    let fix_up_s = fx.land.fixup_refusals(&d, &base).unwrap();
    assert_eq!(fix_up_s.len(), super::GATES.len() + 2, "{fix_up_s:#?}");
    let landing = super::Pass::Landing;
    let asked = fx
        .land
        .cheap_refusals(&d, &["T1".to_owned()], "", &landing, None);
    let landing_s = asked.unwrap();
    for why in fix_up_s {
        assert!(landing_s.contains(&why), "{why} in {landing_s:#?}");
    }
}

// The lane's row of a refused gate is the landing's: a plan refusal by its heads, an owed claim a stop with none in flight and no
// row while a check in flight may answer it.
#[test]
fn a_gate_s_row_is_the_landing_s_and_a_claim_in_flight_is_none() {
    let row = super::gate_row("plan-gate.sh", "no CLEAR review\n", &[]);
    assert_eq!(row.as_deref(), Some("plan-gate.sh: no CLEAR review"));
    let owed = |flight: &[String]| super::gate_row(super::CLAIMS, "owed (impl-drift) k\n", flight);
    assert!(owed(&[]).is_some_and(|r| r.contains("none is in flight")));
    assert_eq!(owed(&["b".to_owned()]), None);
}

// The first pass in its hand-in mode. Each fixture stands as a builder's tree does after the hand-in's apply: the work staged on
// top of the base, nothing committed. What the builder can answer is asked there, each refusal with its fixing command; what is
// the lane's (another writer's changes, the active task's hold, the red-gate tripwire) is quiet; the records the pass writes stay
// in the tree uncommitted, HEAD the base.

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::tests::{fx, has, logged, push_call, tool, Fx, NOTE};
use super::{tasks, PHASE_TASKS, TEMPLATE};
use crate::Pass;

// The hand-in mode over `base`.
fn at(base: &str) -> Pass {
    Pass::HandIn {
        base: base.to_owned(),
        section: l7r_gate_task_tick::tick::Section::HandIn,
    }
}

// A file the apply left staged, never committed.
fn staged(fx: &Fx, rel: &str, text: &str) {
    put(&fx.root, rel, text);
    git(&fx.root, &["add", "--", rel]);
}

// The first pass at hand-in of `t` over the fixture's feature, onto the tree's HEAD.
fn pass(fx: &Fx, t: &[&str]) -> Vec<String> {
    let base = git(&fx.root, &["rev-parse", "HEAD"]);
    let d = fx.root.join("specs/open/features/449-x");
    fx.land
        .cheap_refusals(&d, &tasks(t), NOTE, &at(&base), None)
        .unwrap()
}

// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.hand_in_asks_too.
#[test]
fn every_left_column_refusal_fires_at_hand_in_with_its_fixing_command() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.push_refuses.
    let fx = fx("hand-in-left");
    let d = fx.root.join("specs/open/features/449-x");
    l7r_gate_core::ci::fixtures::tasks_done(&fx.root, "specs/open/features/449-x", &["T3 three"]);
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "T3 ticked"]);
    let base = git(&fx.root, &["rev-parse", "HEAD"]);
    staged(&fx, "scripts/work.sh", "true\n");
    // the gates that take a range are given the hand-in base: the working tree against it
    for gate in ["review-gate.sh", "plan-gate.sh"] {
        let line = format!("{} {base}", tool(&format!("gates/{gate}")));
        fx.answer(&line, "rc", "1");
        fx.answer(&line, "out", &format!("{gate} refused at the base\n"));
    }
    fx.answer(&tool("gates/entry-gate.sh"), "rc", "1");
    fx.answer(&tool("gates/entry-gate.sh"), "out", "an entry drifted\n");
    let claims = tool("gates/claims-gate.sh");
    fx.answer(&claims, "rc", "1");
    fx.answer(&claims, "out", "owed (impl-drift) k\n");
    fx.answer(&push_call(&fx), "rc", "1");
    fx.answer(
        &push_call(&fx),
        "err",
        "sync-with-main: a Rust file is past the bar\n",
    );
    let stale = format!("{} coverage-exempt stale", tool("gates/l7r-gate.sh"));
    fx.answer(&stale, "out", "a.py\n");
    *fx.answers.ledger.borrow_mut() = "| ? | a pass |\n".to_owned();
    let stops = pass(&fx, &["T3"]);
    let all = stops.join("\n");
    has(&all, "T3: T3 is already ticked");
    has(&all, "1 stale entry (a.py) - make coverage-exempt PRUNE=1");
    has(
        &all,
        "review passes with no ledger row - make ledger-owed WRITE=",
    );
    has(&all, "review-gate.sh: review-gate.sh refused at the base");
    has(&all, "plan-gate.sh: plan-gate.sh refused at the base");
    has(&all, "entry-gate.sh: an entry drifted");
    // an owed claim with no check in flight: its bundle named, and the builder's command to run again
    has(
        &all,
        "claims-gate.sh: a claim is owed a check and none is in flight",
    );
    has(&all, "`make claims-bundle OWED=1`");
    has(&all, "then run make builder-done again");
    assert!(!all.contains("make land again"), "{all}");
    has(
        &all,
        "push-checks: sync-with-main: a Rust file is past the bar",
    );
    assert_eq!(stops.len(), 8, "{stops:?}");
    // the push's table without the gate's stamp rows, and no coverage run asked
    let log = fx.log();
    has(&log, &push_call(&fx));
    let runs = |w: &str| ["cover", "crate-checks", "done", "rust"].contains(&w);
    assert!(!log.split_whitespace().any(runs), "{log}");
}

// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.hand_in_asks_too.
#[test]
fn an_owed_claim_with_a_round_in_flight_is_the_lane_s_at_hand_in() {
    let fx = fx("hand-in-flight");
    let claims = tool("gates/claims-gate.sh");
    fx.answer(&claims, "rc", "1");
    fx.answer(&claims, "out", "owed (impl-drift) k\n");
    fx.answers.flight.borrow_mut().push("b".to_owned());
    assert!(pass(&fx, &["T1"]).is_empty());
    // ...said to the caller's list where it gives one
    let d = fx.root.join("specs/open/features/449-x");
    let base = git(&fx.root, &["rev-parse", "HEAD"]);
    let mut later = Vec::new();
    let stops = fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &at(&base), Some(&mut later))
        .unwrap();
    assert_eq!((stops.len(), later.len()), (0, 1));
    // a refusal no round answers is the builder's, a round in flight or not
    fx.answer(&claims, "out", "a form problem\n");
    has(
        &pass(&fx, &["T1"]).join("\n"),
        "claims-gate.sh: a form problem",
    );
}

#[test]
fn the_lane_s_checks_are_quiet_at_hand_in() {
    let fx = fx("hand-in-right");
    // an engine change committed past origin/main, the hand-in onto origin/main, and the work staged
    fx.in_delta("rust/gate/src/a.rs", "fn a() {}\n");
    staged(&fx, "rust/gate/src/b.rs", "fn b() {}\n");
    let held = format!("{} arbiter gate-held", tool("gates/l7r-gate.sh"));
    fx.answer(&held, "rc", "1");
    fx.answer(&held, "out", "make done: refused - the tripwire holds\n");
    *fx.answers.holding.borrow_mut() = "T9 nine".to_owned();
    let d = fx.root.join("specs/open/features/449-x");
    let landing = fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &Pass::Landing, None)
        .unwrap()
        .join("\n");
    has(
        &landing,
        "uncommitted changes in the clone, not this landing's",
    );
    has(&landing, "held by T9 nine");
    has(&landing, "the tripwire holds");
    let base = git(&fx.root, &["rev-parse", "origin/main"]);
    let stops = fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &at(&base), None)
        .unwrap();
    assert!(stops.is_empty(), "{stops:?}");
}

// Asserts LANDING_WRITES_NO_TRACKED_FILE.rest_filed_to_staging.
#[test]
fn the_records_are_written_into_the_tree_uncommitted_and_head_stays_the_base() {
    let fx = fx("hand-in-records");
    // the ledger's rows are no first-pass record: the hand-in writes them before its first pass (`hand_in/rows.rs`)
    *fx.answers.ledger_writes.borrow_mut() =
        Some(fx.root.join(".tooling/logs/review-ledger/2026-11.md"));
    // nor are the make-targets page, `refs.json` and the claims' moved rows, which the hand-in writes before it too
    // (`hand_in/page.rs`, `hand_in/generated.rs`)
    fx.answers.claims.borrow_mut().insert(
        "carry".to_owned(),
        (0, "claims-carry: 1 filed into 449-x T7\n".to_owned()),
    );
    put(
        &fx.root,
        "specs/open/features/449-x/claims-carried.jsonl",
        "{}\n",
    );
    fx.answers.claims.borrow_mut().insert(
        "known".to_owned(),
        (0, "claims-known: recorded 1\n".to_owned()),
    );
    staged(&fx, "scripts/work.sh", "true\n");
    let before = git(&fx.root, &["rev-parse", "HEAD"]);
    assert!(pass(&fx, &["T1"]).is_empty());
    assert_eq!(git(&fx.root, &["rev-parse", "HEAD"]), before);
    let status = fx.land.dirty().unwrap();
    assert!(!status.contains("review-ledger"), "{status}");
    for path in [
        "specs/open/features/449-x/claims-carried.jsonl",
        "scripts/work.sh",
    ] {
        has(&status, path);
    }
    // the landing's own pass files them onto staging and puts its tree back: here no staging, so put back and said
    let d = fx.root.join("specs/open/features/449-x");
    git(&fx.root, &["reset", "-q", "--", "scripts/work.sh"]);
    std::fs::remove_file(fx.root.join("scripts/work.sh")).unwrap();
    fx.land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &Pass::Landing, None)
        .unwrap();
    assert_eq!(git(&fx.root, &["rev-parse", "HEAD"]), before);
    assert!(!fx.land.dirty().unwrap().contains("claims-carried.jsonl"));
    has(
        &fx.said().1,
        "claims findings outside the change filed as a task (make land, 405 T36) - its rows in specs/open/features/449-x/claims-carried.jsonl could not be filed onto staging",
    );
}

#[test]
fn a_named_file_is_held_by_the_applied_tree_not_by_the_base() {
    let fx = fx("hand-in-named");
    let d = fx.root.join("specs/open/features/449-x");
    let new = "rust/gate/crates/land/src/land/new.rs";
    let section = format!("### T1 (why)\n\n  - **Where.** A new module, `{new}`.\n");
    l7r_gate_core::ci::fixtures::task_text(&fx.root, "specs/open/features/449-x", "T1", &section);
    git(&fx.root, &["commit", "-qam", "the tasks"]);
    let refused = |stops: Vec<String>| stops.iter().any(|s| s.contains("plan section names"));
    assert!(refused(pass(&fx, &["T1"])));
    staged(&fx, new, "fn new() {}\n");
    assert!(!refused(pass(&fx, &["T1"])));
    // the landing's own pass still reads HEAD, which lacks it
    let landing = fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &Pass::Landing, None);
    assert!(refused(landing.unwrap()));
}

#[test]
fn a_rust_stage_s_checklist_and_open_claims_are_asked_of_the_applied_work() {
    // Asserts RESEARCH_CLAIMS_CHECKED.phase_task_clean.
    let fx = fx("hand-in-phase");
    let d = fx.root.join("specs/open/features/444-x");
    put(&d, "tasks.md", PHASE_TASKS);
    let own = fx.root.join("specs/open/features/449-x");
    std::fs::copy(own.join("plan.md"), d.join("plan.md")).unwrap();
    let cleared = l7r_records::features::review_record::text(&own).unwrap();
    l7r_records::features::testkit::review(&d, cleared);
    put(&fx.root, ".tooling/templates/phase-checklist.md", TEMPLATE);
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "444"]);
    let base = git(&fx.root, &["rev-parse", "HEAD"]);
    // the stage's code is the work, staged and not committed: the delta read against the base holds it
    staged(&fx, "rust/phases/src/seat.rs", "fn seat() {}\n");
    fx.answers
        .own
        .borrow_mut()
        .push("DRIFTED  rust/phases/src/seat.rs::seat".to_owned());
    let stops = fx
        .land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &at(&base), None)
        .unwrap();
    let all = stops.join("\n");
    has(
        &all,
        "phase seat: no checklist at specs/open/features/444-x/phases/seat.md",
    );
    has(
        &all,
        "T1 is a Rust stage's landing with 1 open claim finding(s)",
    );
}

// The checks that read their own delta - the push's table, `record-owed` behind `entry-gate.sh`, the claims gate - are handed the
// hand-in base, and so are the first pass's in-process claims calls. The landing's pass hands them an empty one, so an exported
// base never narrows a landing.
#[test]
fn the_checks_that_read_their_own_delta_are_handed_the_hand_in_base() {
    let fx = fx("hand-in-base");
    for line in [
        tool("gates/entry-gate.sh"),
        tool("gates/claims-gate.sh"),
        push_call(&fx),
    ] {
        let log = fx.stub.join("log");
        fx.does(&line, move |cmd| {
            let base = cmd.get_envs().find(|(k, _)| *k == "L7R_DELTA_BASE");
            let base = base.map_or("unset".into(), |(_, v)| v.unwrap().to_string_lossy());
            logged(&log, &format!("base={base}\n"));
            String::new()
        });
    }
    staged(&fx, "scripts/work.sh", "true\n");
    let base = git(&fx.root, &["rev-parse", "HEAD"]);
    assert!(pass(&fx, &["T1"]).is_empty());
    let handed = format!("base={base}\n");
    assert_eq!(fx.log().matches(&handed).count(), 3, "{}", fx.log());
    // its in-process claims calls are given it too: the carry and the known drifts
    let given = fx.answers.bases.take();
    assert_eq!(given, vec![base.clone(); 2]);
    git(&fx.root, &["reset", "-q", "--", "scripts/work.sh"]);
    std::fs::remove_file(fx.root.join("scripts/work.sh")).unwrap();
    let d = fx.root.join("specs/open/features/449-x");
    fx.land
        .cheap_refusals(&d, &tasks(&["T1"]), NOTE, &Pass::Landing, None)
        .unwrap();
    assert_eq!(fx.log().matches("base=\n").count(), 3, "{}", fx.log());
    assert_eq!(fx.answers.bases.take(), vec![String::new(); 2]);
}

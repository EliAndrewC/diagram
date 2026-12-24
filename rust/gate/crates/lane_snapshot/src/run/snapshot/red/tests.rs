// The snapshot batch's red helpers on a lane with no repository, its common directory and spec directories alone, so that a red's
// writers are read on what they write: a merge that took main found red, its repair's builder started or left to the session, the
// pool's line that cannot be written, the batch's own edges, and a preflight's red named. The deciders' own tests sit beside each
// (`onto`, `hunks`, `candidate::step`, `bisect::gate`); what only git shows is `e2e`'s.

use std::path::Path;

use serde_json::json;

use super::super::super::{Lane, Redden};
use super::*;
use crate::attribute::Verdict;
use crate::run::bare::{bare, sha, Bare, ID};

mod e2e;
mod ejection;
mod whole;

// The snapshot `d` of `b`'s batch.
const D: &str = "dddddddddddddddddddddddddddddddddddddddd";

fn snap(b: &Bare) -> Snap<'_> {
    Snap {
        id: ID,
        d: D,
        tree: &b.tree,
    }
}

fn hand_in(commit: &str) -> HandIn {
    HandIn {
        feature: "461".to_owned(),
        tasks: vec!["T01".to_owned()],
        commit: commit.to_owned(),
        at: String::new(),
        repair_of: None,
        build_half: false,
    }
}

// A red merge's [`Redden`] of `units`.
fn red_of(units: &[&str]) -> Redden {
    Redden {
        n: 1,
        attempt: "/a/lane-1-1.log".to_owned(),
        units: units.iter().map(|u| (*u).to_owned()).collect(),
        reds: Vec::new(),
        one_pass: Vec::new(),
        verdict: Verdict::Unplaced,
        review: Vec::new(),
        own: Vec::new(),
        stray: Verdict::Unplaced,
        lint: crate::run::fixup::head::Lint::default(),
    }
}

// A feature's directory is read from a tree's listing in either layout, by its number or whole name; none where two answer.
#[test]
fn a_feature_main_does_not_hold_is_named_as_the_candidate_names_it() {
    let dirs =
        "specs\nspecs/46-w\nspecs/461-x\nspecs/461-x/archive\nspecs/open/features/462-y\nlib/two\n";
    assert_eq!(named_in(dirs, "461").as_deref(), Some("461-x"));
    assert_eq!(named_in(dirs, "462-y").as_deref(), Some("462-y"));
    assert_eq!(named_in(dirs, "463"), None);
    assert_eq!(named_in(&format!("{dirs}specs/461-z\n"), "461"), None);
}

// The knob `lane-dispatch` set to `runner` in `b`'s clone.
fn runner_dispatches(b: &Bare) {
    use l7r_lane::tiers::{set, By, LANE_DISPATCH};
    let by = By {
        why: "the trial of 468 T144",
        who: "test",
        utc: "2026-12-04T00:00:00Z",
    };
    set(&b.clone, LANE_DISPATCH, "runner", by).unwrap();
}

#[test]
fn a_merge_that_took_main_found_red_files_one_integrate_entry() {
    let b = bare("lane-red-main");
    let l = b.lane();
    let h = hand_in(&sha("e"));
    let red = red_of(&["lib/two test"]);
    let said = main_red(&l, &snap(&b), &[&h], &sha("y"), &red).unwrap();
    assert!(said.contains("the merge that took main"), "{said}");
    let entry = &crate::repairs::read(&b.common)[0];
    assert_eq!(entry["why"], "main");
    assert_eq!(entry["batch"], format!("main-{}", sha("y")).as_str());
    // a second red merge while that repair is open is its duplicate - filed, mooted at once, said as owing nothing
    let again = main_red(&l, &snap(&b), &[&h], &sha("e"), &red).unwrap();
    assert!(again.contains(crate::moot::duplicate::SAID), "{again}");
    let pool = l7r_lane::lane_log::lines_of(&b.common.join(l7r_base::names::POOL_LOG));
    assert_eq!(pool.last().unwrap()["duplicate_of"], entry["repair"]);
}

#[test]
fn a_red_merge_s_repair_is_started_by_the_runner_and_its_batch_end_line_is_moved() {
    use crate::dispatch::builder::{tier::BRIEF, FIELD, SHELL};
    let b = bare("lane-red-main-runner");
    let pool = b.dir.path().join("pool-r1");
    std::fs::create_dir_all(&pool).unwrap();
    let asked = b.dir.path().join("asked");
    // the stand-ins of `make builder-brief` (a block naming the pool tree) and `claude` (one that ends at once)
    let sh = b.dir.path().join("shell");
    let body = format!("#!/bin/sh\nprintf '%s' \"$2\" > {}\nprintf 'BUILDER-BRIEF main r1 KIND=fix JOBS=1 TREE={}\\nSTOP POINT (fix): x\\n'\n", asked.display(), pool.display());
    l7r_gate_core::write_executable(&sh, &body);
    let claude = b.dir.path().join("claude");
    l7r_gate_core::write_executable(&claude, "#!/bin/sh\nexit 0\n");
    let (sh, claude) = (
        sh.to_string_lossy().into_owned(),
        claude.to_string_lossy().into_owned(),
    );
    let env = move |k: &str| match k {
        crate::dispatch::PROGRAM => Some(claude.clone()),
        SHELL => Some(sh.clone()),
        _ => None,
    };
    assert_eq!(env("OTHER"), None);
    let l = Lane {
        env: &env,
        ..b.lane()
    };
    let h = hand_in(&sha("e"));
    runner_dispatches(&b);
    let said = main_red(&l, &snap(&b), &[&h], &sha("y"), &red_of(&["lib/two test"])).unwrap();
    // the runner briefed the repair's builder through the tier's owe: its line moved, naming the tree and the brief
    let brief = std::fs::read_to_string(&asked).unwrap();
    assert!(brief.ends_with("REPAIR=r1"), "{brief}");
    let lines = b.lines();
    let owed = lines.iter().rev().find(|x| x["event"] == "owed").unwrap();
    assert_eq!(
        (&owed["repair"], &owed["moved"]),
        (&json!("r1"), &json!(true))
    );
    assert_eq!(owed[FIELD], pool.to_string_lossy().as_ref());
    assert_eq!(owed[BRIEF], brief.as_str());
    assert!(said.contains(STARTED), "{said}");
    // the batch's end line moved: the session is woken by neither
    super::super::super::landed::ended_batch(&l, ID, &[h.clone()], &[], Some(said), 1, None)
        .unwrap();
    let ended = b.lines().pop().unwrap();
    assert_eq!(
        (&ended["batch"], &ended["moved"]),
        (&json!(ID), &json!(true))
    );
    assert!(l7r_lane::lane_wake::take_unread(&b.common).is_empty());
    assert_eq!(
        l7r_queue::builder_queue::repairs::runner_owned(&b.common),
        ["r1"]
    );
    // its builder ended with nothing handed in: the sweep of ends wakes the session for it
    let stranded =
        || !crate::dispatch::builder::tier::stranded(&b.common, Path::new("/proc")).is_empty();
    assert!((0..250).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        stranded()
    }));
    let made = crate::moves::ended(
        &b.common,
        &|_| None,
        "2026-12-04T00:01:00Z",
        Path::new("/proc"),
    );
    let woke = made
        .iter()
        .any(|m| m["move"] == "woke" && m["repair"] == "r1");
    assert!(woke);
    assert!(l7r_queue::builder_queue::repairs::runner_owned(&b.common).is_empty());
}

#[test]
fn a_red_merge_s_builder_that_does_not_start_leaves_one_line_the_session_s() {
    let b = bare("lane-red-main-nostart");
    runner_dispatches(&b);
    let l = b.lane();
    let h = hand_in(&sha("e"));
    // no shell to brief with: the tier's owed line written unmoved, the session's; the end line owes nothing beside it
    let said = main_red(&l, &snap(&b), &[&h], &sha("y"), &red_of(&["lib/two test"])).unwrap();
    assert!(said.contains(APART), "{said}");
    super::super::super::landed::ended_batch(&l, ID, &[h.clone()], &[], Some(said), 1, None)
        .unwrap();
    let taken = l7r_lane::lane_wake::take_unread_split(&b.common);
    let owing: Vec<&String> = taken
        .iter()
        .filter(|(_, info)| !info)
        .map(|(t, _)| t)
        .collect();
    assert_eq!(owing.len(), 1, "{taken:?}");
    assert!(owing[0].contains("filed as integrate repair r1"));
}

// The pool's log a directory: its line cannot be written. (A tip that cannot be checked out is `onto`'s.)
#[test]
fn the_pool_s_line_that_cannot_be_written() {
    let b = bare("lane-red-pool");
    let log = b.common.join(l7r_base::names::POOL_LOG);
    std::fs::create_dir_all(&log).unwrap();
    assert!(pool_line(&b.common, &json!({}))
        .unwrap_err()
        .starts_with("lane: "));
}

#[test]
fn the_batch_s_own_edges_no_develop_a_main_not_taken_and_a_hold_with_no_command() {
    let b = bare("lane-red-batch-edges");
    let l = b.lane();
    let h = hand_in(&sha("e"));
    // no develop: no batch, and its decline said where a change waits
    let mut asked = crate::run::Asked {
        current: true,
        declined: None,
    };
    assert!(!super::super::no_tip(&[], &mut asked));
    assert_eq!(asked.declined, None);
    assert!(!super::super::no_tip(&[h.clone()], &mut asked));
    assert_eq!(
        asked.declined.as_deref(),
        Some("develop has no tip to snapshot (464 T01)")
    );
    // main taken into staging after a push: nothing owed; one that cannot be (no staging): its own owed line
    assert_eq!(super::super::owed_untaken(&l, ID, Ok(())), Ok(()));
    assert!(b.lines().is_empty());
    let untaken = Err("no staging".to_owned());
    assert_eq!(super::super::owed_untaken(&l, ID, untaken), Ok(()));
    let owed = b.lines().pop().unwrap();
    let said = owed["line"].as_str().unwrap();
    let untaken = said.contains("main could not be taken into staging: no staging");
    assert!(untaken, "{said}");
    // a hold whose rows name no command: its line names none
    let held = super::super::Held {
        rows: vec!["held by T09".to_owned()],
        commands: Vec::new(),
        changes: vec![h],
        attempt: "/a/lane-2-1.log".to_owned(),
    };
    assert_eq!(
        super::super::ended_by_hold(&l, "lane-2", D, &b.tree, &held, 1),
        Ok(())
    );
    let line = b.lines().pop().unwrap();
    let said = line["line"].as_str().unwrap();
    let named = said.contains("is held (held by T09) - the next snapshot forms");
    assert!(named, "{said}");
}

// A preflight's red as a batch's attempt log held it, its color kept: no unit is read from it.
const LANE_535: &str = "land: the green-gate stamp does not cover this content - make done\ncheck-process-idents: owed: BUILDER_PRE_REVIEW: its date trigger fell due on 2026-12-16 - measure it again\ncheck-process-idents: 109 ident(s), 638 citation(s) in 298 file(s); 2 owed\ncheck-procedures: docs/process/procedures/verdict-apply.md: `replaces: plan review`, and its `## Close-out` names no `make procedure-close`, which records it as the plan review's verdict is: name it, or write `replaces: nothing`\ncheck-procedures: 1 file(s) refused - each line above says the fix (485 T02, plan D2)\nmake[3]: *** [Makefile:1599: _quick] Error 1\nmake[2]: *** [Makefile:1583: quick] Error 2\npreflight: `make quick` failed - the gate stops here (feature 375 FR-004)\n\n\u{1b}[1mGATE FAILED: preflight\u{1b}[0m (fix it and re-run; nothing expensive has run)\nmake[1]: *** [Makefile:83: done] Error 1\nland: make done is red - nothing landed; fix it and run make land again\n";

// An ejection's line over a red no unit names reads the preflight's failing check and its first refusal from the attempt's output;
// without them the line would say `red in` and name nothing.
#[test]
fn a_preflight_red_with_no_unit_names_its_check_and_first_refusal() {
    let dir = l7r_base::tempdir::TempDir::new("t606-cause");
    let attempt = dir.join("lane-535-1.log");
    std::fs::write(&attempt, LANE_535).unwrap();
    let attempt = attempt.to_string_lossy().into_owned();
    assert_eq!(
        cause("red", &[], &attempt),
        "red in preflight check-procedures (docs/process/procedures/verdict-apply.md: `replaces: plan review`, and its `## Close-out` names no `make procedure-close`, which records it as the plan review's verdict is: name it, or write `replaces: nothing`)"
    );
    // units read are named, the attempt not read
    assert_eq!(
        cause("red", &["rust/a test".to_owned()], &attempt),
        "red in rust/a test"
    );
}

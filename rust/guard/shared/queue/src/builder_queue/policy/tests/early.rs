// A task whose run-list builder stopped before building, too early, is passed over by the ranking - what `make builder-next` and
// the runner's walk read - said with the report's reason and what lifts it, until then; the last move of a task stands, and a
// lane repair is never held so. Else the runner briefs the task again within minutes, each builder finding it too early.

use super::*;
use std::fmt::Write as _;

// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
#[test]
fn a_task_its_builder_found_too_early_is_passed_over_till_its_time() {
    let (_dir, clone) = world("early", "");
    answered(&clone);
    let before = names(&ranked(&clone, "").work);
    assert!(before.contains(&"462 T533".to_owned()), "{before:?}");
    let log = clone.join(".git/karo-lane/lane.jsonl");
    let mut text = std::fs::read_to_string(&log).unwrap();
    let mv = |utc: &str, until: &str| {
        format!("{{\"utc\": \"{utc}\", \"event\": \"move\", \"move\": \"{}\", \"task\": \"462 T533\", \"why\": \"too early\", \"until\": \"{until}\"}}\n", crate::builder_queue::policy::early::EARLY)
    };
    // an older move lifted long ago, the last one standing till 2999
    text.push_str(&mv("2026-12-20T00:00:00Z", "2026-12-20T01:00:00Z"));
    text.push_str(&mv("2026-12-21T00:00:00Z", "2999-01-01T00:00:00Z"));
    std::fs::write(&log, &text).unwrap();
    let r = ranked(&clone, "");
    assert!(!names(&r.work).contains(&"462 T533".to_owned()));
    let why = r
        .passed
        .iter()
        .find(|p| p.name == "462 T533")
        .map(|p| p.why.clone());
    assert_eq!(
        why.as_deref(),
        Some("its run-list builder stopped before building (too early): held off not before 2999-01-01T00:00:00Z")
    );
    let common = clone.join(".git");
    let held = crate::builder_queue::policy::early::standing(&common, &clone, karo_os::iso::now());
    assert_eq!(held.len(), 1);
    // its time come: offered again
    text.push_str(&mv("2026-12-21T01:00:00Z", "2026-12-21T02:00:00Z"));
    std::fs::write(&log, &text).unwrap();
    assert!(names(&ranked(&clone, "").work).contains(&"462 T533".to_owned()));
    let held = crate::builder_queue::policy::early::standing(&common, &clone, karo_os::iso::now());
    assert!(held.is_empty());
}

// A repair of a held task is still offered: the lane's own entry.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
#[test]
fn a_repair_of_a_task_held_off_is_still_offered() {
    let (_dir, clone) = world("early-repair", "");
    let log = clone.join(".git/karo-lane/lane.jsonl");
    let mut text = std::fs::read_to_string(&log).unwrap();
    let _ = writeln!(text, "{{\"utc\": \"2026-12-21T00:00:00Z\", \"event\": \"move\", \"move\": \"{}\", \"task\": \"462 T301\", \"after\": \"462 T9999\"}}", crate::builder_queue::policy::early::EARLY);
    std::fs::write(&log, &text).unwrap();
    let r = ranked(&clone, "");
    assert!(r
        .work
        .iter()
        .any(|w| matches!(w.work.source, Source::Repair(_))));
    assert!(r
        .passed
        .iter()
        .any(|p| p.name == "462 T301" && p.why.contains("until 462 T9999 lands")));
}

// A task waiting on a lane repair is held off while that repair is open, and offered once it is not.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
#[test]
fn a_task_waiting_on_a_repair_is_held_off_while_the_repair_is_open() {
    let (_dir, clone) = world("early-r", "");
    let log = clone.join(".git/karo-lane/lane.jsonl");
    let mut text = std::fs::read_to_string(&log).unwrap();
    let _ = writeln!(text, "{{\"utc\": \"2026-12-21T00:00:00Z\", \"event\": \"move\", \"move\": \"{}\", \"task\": \"462 T533\", \"why\": \"waits\", \"after\": \"r1\"}}", crate::builder_queue::policy::early::EARLY);
    std::fs::write(&log, &text).unwrap();
    // the world's r1 stands open
    let r = ranked(&clone, "");
    let why = r
        .passed
        .iter()
        .find(|p| p.name == "462 T533")
        .map(|p| p.why.clone());
    assert_eq!(
        why.as_deref(),
        Some("its run-list builder stopped before building (waits): held off until r1 lands")
    );
    // r1 answered: no repair open, the task offered
    answered(&clone);
    assert!(names(&ranked(&clone, "").work).contains(&"462 T533".to_owned()));
}

// A task held off as too early, by a move that kept how it read then, is offered again once its line or its own file's text changes; one
// that cannot be read stays held. Would catch: a task whose kind was mended minutes after its builder stopped waiting out four hours.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
#[test]
fn a_task_changed_since_its_builder_stopped_is_offered_again() {
    use crate::builder_queue::policy::early::{reads, standing};
    let (_dir, clone) = world("early-changed", "");
    answered(&clone);
    let common = clone.join(".git");
    let hold = |task: &str, was: &str| {
        let mv = serde_json::json!({"move": crate::builder_queue::policy::early::EARLY, "task": task, "why": "a light tree", "until": "2999-01-01T00:00:00Z", "reads": was});
        karo_lane::lane_log::write::append(&common, "2026-12-25T15:00:00Z", "move", &mv).unwrap();
    };
    let held = || standing(&common, &clone, karo_os::iso::now()).len();
    let offered = || names(&ranked(&clone, "").work).contains(&"462 T533".to_owned());
    hold("462 T533", &reads(&clone, "462 T533").unwrap());
    assert_eq!((held(), offered()), (1, false));
    let file = karo_os::testkit::tasks::path(
        &clone.join("specs/open/features/462-efficiency-backlog"),
        "T533",
        true,
    );
    let first = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, format!("{first}\nIts plan, now written.\n")).unwrap();
    assert_eq!((held(), offered()), (0, true));
    std::fs::write(&file, first.replace("disk", "the disk, a kind mended")).unwrap();
    assert_eq!((held(), offered()), (0, true));
    // as it read at the move: held still
    std::fs::write(&file, &first).unwrap();
    assert_eq!((held(), offered()), (1, false));
    // a note folded into it is no change: whoever filed it mended no reason (S2349, briefed 29 hours early)
    let note = "      folded in: a look's finding\n";
    let noted = karo_records::features::task_view::with_notes(&first, note).unwrap();
    assert!(noted.contains(note));
    std::fs::write(&file, noted).unwrap();
    assert_eq!((held(), offered()), (1, false));
    std::fs::write(&file, &first).unwrap();
    // not read now: no change is seen
    assert_eq!(reads(&clone, "462 T9999"), None);
    hold("462 T9999", "0");
    assert_eq!(held(), 2);
}

// `make pool-hold CLEAR=1` lifts the named holds, or every one, and names those it lifted; a move after the lift holds its task again.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
#[test]
fn a_hold_as_too_early_is_lifted_by_name_or_whole() {
    use crate::builder_queue::policy::early::{clear, standing};
    let (_dir, clone) = world("early-clear", "");
    answered(&clone);
    let common = clone.join(".git");
    let hold = |task: &str| {
        let mv = serde_json::json!({"move": crate::builder_queue::policy::early::EARLY, "task": task, "why": "early", "until": "2999-01-01T00:00:00Z"});
        karo_lane::lane_log::write::append(&common, "2026-12-25T15:00:00Z", "move", &mv).unwrap();
    };
    let lift = |names: &[&str]| {
        let names: Vec<String> = names.iter().map(|n| (*n).to_owned()).collect();
        clear(&common, &clone, &names, "2026-12-25T15:10:00Z")
    };
    hold("462 T533");
    hold("462 T550");
    assert!(lift(&["462 T301"]).is_empty());
    assert_eq!(lift(&["462 T533"]), ["462 T533"]);
    assert!(lift(&["462 T533"]).is_empty(), "lifted once");
    let r = names(&ranked(&clone, "").work);
    assert!(r.contains(&"462 T533".to_owned()) && !r.contains(&"462 T550".to_owned()));
    hold("462 T533");
    assert_eq!(lift(&[]).len(), 2);
    assert!(standing(&common, &clone, karo_os::iso::now()).is_empty());
}

// A later builder of a held-off task ends the hold, briefed by hand or by the runner. Would catch: S1572, held till 2026-12-27 by its
// first builder's stop, briefed again on the 26th and given to a Rust builder, and passed over still.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
#[test]
fn a_later_brief_of_a_task_ends_its_hold() {
    use crate::builder_queue::policy::early::standing;
    let (_dir, clone) = world("early-briefed", "");
    answered(&clone);
    let common = clone.join(".git");
    let hold = |utc: &str| {
        let mv = serde_json::json!({"move": crate::builder_queue::policy::early::EARLY, "task": "462 T533", "why": "early", "until": "2999-01-01T00:00:00Z"});
        karo_lane::lane_log::write::append(&common, utc, "move", &mv).unwrap();
    };
    let pool = common.join(karo_text::names::POOL_LOG);
    let before = std::fs::read_to_string(&pool).unwrap_or_default();
    let brief = |utc: &str, detail: &str, more: &str| {
        let line = format!("{{\"utc\": \"{utc}\", \"event\": \"brief\", \"tree\": \"/gone\", \"detail\": \"{detail}\", \"kind\": \"fix\"{more}}}\n");
        std::fs::write(&pool, format!("{before}{line}")).unwrap();
    };
    let held = || standing(&common, &clone, karo_os::iso::now()).len();
    let offered = || names(&ranked(&clone, "").work).contains(&"462 T533".to_owned());
    hold("2026-12-25T19:45:27Z");
    // the brief of the builder that stopped, another task's, and a repair's of this one
    brief("2026-12-25T19:44:22Z", "462 T533", "");
    assert_eq!((held(), offered()), (1, false));
    brief("2026-12-26T01:27:54Z", "462 T5331", "");
    assert_eq!(held(), 1);
    brief("2026-12-26T01:27:54Z", "T533", "");
    assert_eq!(held(), 1);
    brief("2026-12-26T01:27:54Z", "462 T533", ", \"repair\": \"r1\"");
    assert_eq!(held(), 1);
    brief("2026-12-26T01:33:56Z", "462 T533", "");
    assert_eq!((held(), offered()), (0, true));
    brief("2026-12-26T01:27:54Z", "462 T301,T533", ", \"hand\": true");
    assert_eq!(held(), 0);
    // that builder stopped too early as well: held again by its own move
    hold("2026-12-26T01:35:08Z");
    assert_eq!((held(), offered()), (1, false));
}

// A hold on a task or a lane repair stands while only `staging` has it, and ends once `develop` does. Would catch: S1956, held for tools
// built with S1924, briefed twice while S1924 was on `staging` alone; and 529 T03, whose tick waited for r735's commit on `develop`.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_hold_on_a_landing_stands_until_develop_holds_it() {
    use crate::builder_queue::policy::early::standing;
    use crate::testkit::git;
    let (_dir, clone) = world("early-develop", "");
    let common = clone.join(".git");
    let home = clone.join("specs/open/features/462-efficiency-backlog");
    let commit = |m: &str| {
        git(&clone, &["add", "-A"]);
        git(&clone, &["commit", "-q", "--allow-empty", "-m", m]);
        git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    };
    let promote = || {
        git(
            &clone,
            &["update-ref", "refs/heads/develop", "refs/heads/staging"],
        )
    };
    let hold = |after: &str| {
        let mv = serde_json::json!({"move": crate::builder_queue::policy::early::EARLY, "task": "462 T533", "why": "waits", "after": after});
        karo_lane::lane_log::write::append(&common, "2026-12-26T15:33:59Z", "move", &mv).unwrap();
    };
    let held = || !standing(&common, &clone, karo_os::iso::now()).is_empty();
    commit("the tasks filed");
    promote();
    hold("462 T550, 461 T09");
    assert!(held(), "T550 open");
    karo_os::testkit::tasks::put(
        &home,
        "- [ ] T533 disk\n- [ ] T301 disk\n- [x] T550 [perf] faster\n",
    );
    commit("462 T550: handed in");
    assert!(held(), "T550 on staging alone");
    promote();
    assert!(!held());
    // a repair: open, closed by a hand-in on staging, promoted
    hold("r1");
    assert!(held());
    answered(&clone);
    assert!(!held(), "closed with no commit, as a moot one is");
    commit("462 T301: r1 mended");
    let fix = git(&clone, &["rev-parse", "HEAD"]);
    let pool = common.join(karo_text::names::POOL_LOG);
    let done = serde_json::json!({"utc": "2026-12-26T15:44:10Z", "event": "done", "tree": "/gone", "detail": "462 T301", "commit": fix.trim(), "repair_of": "r1"});
    std::fs::write(&pool, format!("{done}\n")).unwrap();
    assert!(held(), "r1's commit on staging alone");
    promote();
    assert!(!held());
}

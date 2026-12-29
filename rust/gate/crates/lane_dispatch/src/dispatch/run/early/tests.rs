// The hold a report's STATE makes: its reason, its time and its task, and none where the task was built, now or already.

use serde_json::json;

use super::*;

fn state(s: &str) -> String {
    format!("STATE: {s}\nFOR THE SESSION: nothing owed\n")
}

// A STATE as a builder wrote it, with the time it gave only to the session put where the runner reads it.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_too_early_stop_names_its_reason_and_its_time() {
    let text = state("499 T63 (recount); stopped before building, second dispatch: too early - 8 of 40 code tasks, not before 2026-12-22 01:00Z; tree released");
    assert_eq!(
        of("499 T63", Some(&text)),
        Some(
            json!({"move": EARLY, "task": "499 T63", "why": "second dispatch: too early - 8 of 40 code tasks, not before 2026-12-22 01:00Z", "until": "2026-12-22T01:00:00Z"})
        )
    );
    let text = state("499 T65; stopped before building: its day has not passed, not before 2026-12-22T01:08Z, until 499 T56 lands.");
    let mv = of("499 T65", Some(&text)).unwrap();
    assert_eq!(
        (mv["until"].as_str(), mv["after"].as_str()),
        (Some("2026-12-22T01:08:00Z"), Some("499 T56"))
    );
}

// Naming neither, the move holds the reason alone; a time it cannot read is no time.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_stop_naming_neither_holds_its_reason_alone() {
    let mv = of(
        "499 T62",
        Some(&state("499 T62; Stopped before building; tree b2")),
    )
    .unwrap();
    assert_eq!(mv, json!({"move": EARLY, "task": "499 T62", "why": ""}));
    let mv = of("499 T62", Some(&state("499 T62; stopped before building: waits, not before tomorrow until rx lands, not before 2026-12-22 01:00"))).unwrap();
    assert!(mv.get("until").is_none() && mv.get("after").is_none());
}

// A wait on a lane repair names the repair.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_stop_waiting_on_a_repair_names_the_repair() {
    let text = state("499 T62; stopped before building: it waits on repair r673, until r673 lands");
    let mv = of("499 T62", Some(&text)).unwrap();
    assert_eq!(mv["after"], json!("r673"));
}

// No hold for a built task, one built already, a report with no STATE, or no report at all.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_built_or_already_built_task_is_not_held() {
    assert!(of("1 T1", Some(&state("1 T1; STOP POINT met; handed in: x"))).is_none());
    assert!(of(
        "1 T1",
        Some(&state("1 T1; stopped before building: already built (abc)"))
    )
    .is_none());
    assert!(of("1 T1", Some("FOR THE SESSION: nothing owed\n")).is_none());
    assert!(of("1 T1", None).is_none());
}

// The hold logged as a move of the lane's log; nothing logged where there is none.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn the_hold_is_logged_on_the_lane_s_log() {
    let (_t, common) = crate::dispatch::stand::repo("t73-held");
    assert!(!held(&common, "1 T1", None));
    let text = state("1 T1; stopped before building: too early, until 1 T2 lands");
    assert!(held(&common, "1 T1", Some(&text)));
    let lines = log::read(&common);
    let last = lines.last().unwrap();
    assert_eq!(
        (&last["move"], &last["task"], &last["after"]),
        (&json!(EARLY), &json!("1 T1"), &json!("1 T2"))
    );
}

// A task built and waiting on others is held till each has landed. Would catch S1518's second report (2026-12-25), its wait put in the
// form read, starting a third builder a minute on.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_built_task_that_waits_on_others_names_them_all() {
    let name = "standalone S1518";
    let text = state("standalone S1518 - the code is removed; STOP POINT NOT met: the 228 files still stand, until S128, 502 T26, T27, F499.T3 and r673 land; tree b9");
    assert_eq!(
        of(name, Some(&text)),
        Some(
            json!({"move": EARLY, "task": name, "built": true, "why": "the 228 files still stand, until S128, 502 T26, T27, F499.T3 and r673 land", "after": "standalone S128, 502 T26, 502 T27, 499 T3, r673"})
        )
    );
    let timed = state("S1; NOT met: the figure's day, not before 2026-12-22T01:00Z");
    let mv = of(name, Some(&timed)).unwrap();
    assert_eq!(
        (&mv["until"], &mv["built"]),
        (&json!("2026-12-22T01:00:00Z"), &json!(true))
    );
}

// A `T<n>` with no feature before it is the stopped task's own feature's, or that of the task named before it; of a standalone task it
// names none. Would catch 532 T44's stop of 2026-12-29, briefed again 11 minutes on with 532 T70 not on `develop`.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_bare_task_number_is_of_the_stopped_task_s_own_feature() {
    let after = |name: &str, wait: &str| {
        let text = state(&format!("{name}; NOT met: its trial, until {wait}"));
        of(name, Some(&text)).map(|mv| mv["after"].clone())
    };
    for (wait, read) in [
        ("T70 lands", "532 T70"),
        ("T22, T25 and T27 land", "532 T22, 532 T25, 532 T27"),
        ("S128 and T70 land", "standalone S128, 532 T70"),
        ("T70, 499 T3 and T4 land", "532 T70, 499 T3, 499 T4"),
        ("F499.T3 and T4 land", "499 T3, 499 T4"),
    ] {
        assert_eq!(after("532 T44", wait), Some(json!(read)), "{wait}");
    }
    assert_eq!(after("standalone S9", "T70 lands"), None);
}

// Would catch S2839's report of 2026-12-29, its `not handed in:` read as a hand-in: no hold was set, and its tree stood empty.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_builder_that_says_it_did_not_hand_in_is_held_till_the_landing_it_names() {
    let text = state("S2839, the runner is built and checked but not handed in: S2834 (`TOOLS_AT`), which it stands on, was reverted as red (4c1f4987c2); `NOT met: the hand-in`; its tree held; nothing staged or committed on a branch, until S2834 lands");
    let mv = of("standalone S2839", Some(&text)).unwrap();
    assert_eq!(
        (&mv["after"], &mv[BUILT]),
        (&json!("standalone S2834"), &json!(true))
    );
}

// The words a builder briefed again is told to report a wait in are words the runner reads.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn the_words_a_resume_line_gives_are_read_as_a_wait() {
    let said = crate::dispatch::run::resume::WAIT_WORDS;
    let told: Vec<&str> = said.split('`').skip(1).step_by(2).collect();
    let mv = of("1 T1", Some(&state(told[0]))).unwrap();
    assert_eq!(mv["after"], json!("standalone S128, 502 T26"));
    let timed = told[1].replace("<YYYY-MM-DDTHH:MMZ>", "2026-12-22T01:00Z");
    let mv = of("1 T1", Some(&state(&timed))).unwrap();
    assert_eq!(mv["until"], json!("2026-12-22T01:00:00Z"));
}

// An open end that names no wait, or one not read whole, is briefed again as any stop is; so is a lane repair, and a hand-in made or
// refused is no wait.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn an_open_end_with_no_wait_read_is_not_held() {
    for s in [
        "1 T1; NOT met: its context cap",
        "1 T1; NOT met: because S128 and S164 are still at work",
        "1 T1, a hold kept until 1 T2 lands; NOT met: red",
        "1 T1; NOT met: red, until 1 T2 is held by a builder or lands",
        "1 T1; NOT met: red, until Fx.y lands",
        "1 T1; NOT met: red, until lands",
        "1 T1; NOT met: red, until 1 T2",
        "1 T1; NOT met: held, until 1 T2 lands; refused: tick",
        "1 T1; NOT met: one test, until 1 T2 lands; handed in: x",
        "1 T1; a task stopped before building is offered again; STOP POINT met; handed in: x",
    ] {
        assert_eq!(of("1 T1", Some(&state(s))), None, "{s}");
    }
    let waits = state("1 T1; NOT met: red, until 1 T2 lands");
    assert!(of("1 T1", Some(&waits)).is_some());
    assert!(of("1 T1 (repair r9)", Some(&waits)).is_none());
}

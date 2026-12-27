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
    assert!(!held(&common, "2026-12-21T02:12:00Z", "1 T1", None));
    let text = state("1 T1; stopped before building: too early, until 1 T2 lands");
    assert!(held(&common, "2026-12-21T02:12:00Z", "1 T1", Some(&text)));
    let lines = log::read(&common);
    let last = lines.last().unwrap();
    assert_eq!(
        (&last["move"], &last["task"], &last["after"], &last["utc"]),
        (
            &json!(EARLY),
            &json!("1 T1"),
            &json!("1 T2"),
            &json!("2026-12-21T02:12:00Z")
        )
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
        "1 T1; NOT met: red, until T2 lands",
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

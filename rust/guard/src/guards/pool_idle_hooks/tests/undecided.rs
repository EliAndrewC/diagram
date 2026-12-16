// RED FIRST (470 T133; the GM 2026-12-05, his reading the session confirmed: the guard passes a DECISION and catches its absence): on
// 2026-12-05 from ~18:40Z the coordinator ended turns with `POOL_IDLE_OK: ... nothing else can be briefed` while the policy offered
// tasks builders had filed since (468 T209, T211, 470 T132), and they sat unbriefed until the GM asked. A pick that is briefed, or
// held by a recorded decision (its queue line's `waits=`, withdrawn, `make pool-hold`, a `SCHED_OK` naming why), passes; the
// coordinator's free-text `POOL_IDLE_OK` alone never clears a standing undecided pick.
// GUARD_EDIT_OK: feature 470 T133 - POOL_IDLE_OK is no decision over a standing pick: its tests

use serde_json::{json, Value};

use super::{put, stop, world};
use crate::guards::pool_idle_hooks::{judge, refusal, Said, GUARD};
use crate::protocol::{run, Event};

fn of(session: &str, message: &str) -> Value {
    let mut s = stop(message);
    s["session_id"] = json!(session);
    s
}

// Asserts POOL_TREES_KEPT_BUSY.idle_stop.
#[test]
fn a_pool_idle_ok_over_a_standing_undecided_pick_is_held_naming_it() {
    let (_dir, clone) = world("undecided", "T3 fix crates=rust/guard files=-\n");
    let said = judge(
        &stop("Waiting.\nPOOL_IDLE_OK: nothing else can be briefed"),
        Some(&clone),
        3,
    );
    let block = refusal(&said).unwrap_or_default();
    assert!(block.contains("451 T3"), "{said:?}");
    assert!(
        block.contains("make builder-brief T=T3 F=451 KIND=fix"),
        "{block}"
    );
    assert!(block.contains("POOL_IDLE_OK"), "{block}");
    assert!(block.contains("SCHED_OK: <N TN>"), "{block}");
}

// Asserts POOL_TREES_KEPT_BUSY.idle_stop.
#[test]
fn a_pool_idle_ok_given_once_does_not_stand_over_later_stops() {
    let (_dir, clone) = world("undecided-later", "T3 fix crates=rust/guard files=-\n");
    let at = |message: &str| judge(&of("s1", message), Some(&clone), 3);
    let _ = at("POOL_IDLE_OK: the GM's structural-first plan");
    assert!(refusal(&at("done")).is_some_and(|r| r.contains("451 T3")));
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_recorded_decision_passes_where_pool_idle_ok_alone_does_not() {
    let (_dir, clone) = world("decided", "T3 fix crates=rust/guard files=-\n");
    let at = |message: &str| judge(&stop(message), Some(&clone), 3);
    // the queue line's waits= (a task wait): nothing undecided, the escape passes and is recorded
    put(
        &clone.join("specs/451-x/queue.txt"),
        "T3 fix crates=rust/guard files=- waits=T9\n",
    );
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T9 open\n",
    );
    assert_eq!(
        at("POOL_IDLE_OK: the queue waits on T9"),
        Said::Escaped("the queue waits on T9".to_owned())
    );
    assert_eq!(at("done"), Said::Quiet);
    // withdrawn: its box ticked, no pick stands
    put(
        &clone.join("specs/451-x/queue.txt"),
        "T3 fix crates=rust/guard files=-\n",
    );
    put(&clone.join("specs/451-x/tasks.md"), "- [x] T3 Withdrawn\n");
    assert_eq!(
        at("POOL_IDLE_OK: the one task withdrawn"),
        Said::Escaped("the one task withdrawn".to_owned())
    );
    // a SCHED_OK naming the pick and why: passed over, nothing else to name
    put(&clone.join("specs/451-x/tasks.md"), "- [ ] T3 open\n");
    assert_eq!(at("SCHED_OK: 451 T3 waits on the GM's word"), Said::Quiet);
    // 470 T158: its pass stands at later Stops (the GM's amendment to 470 T133: "a SCHED_OK pass naming why" is a recorded
    // decision), so POOL_IDLE_OK over the same pick is no new decision held
    assert_eq!(
        at("POOL_IDLE_OK: T3 set aside above"),
        Said::Escaped("T3 set aside above".to_owned())
    );
    assert!(!clone.join(".git/pool-hold.json").exists());
}

// Asserts POOL_TREES_KEPT_BUSY.idle_stop.
#[test]
fn the_guard_blocks_a_pool_idle_ok_over_a_standing_pick() {
    crate::shared::log::quiet();
    let (_dir, clone) = world("undecided-run", "T3 fix crates=rust/guard files=-\n");
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    let mut event = Event {
        name: "Stop".to_owned(),
        input: of("s1", "POOL_IDLE_OK: nothing else can be briefed"),
    };
    let out = run(&mut event, &[GUARD]).stdout;
    crate::shared::env::unset("POOL_IDLE_ROOT");
    assert!(
        out.contains("\"decision\":\"block\"") && out.contains("451 T3"),
        "{out}"
    );
}

// GUARD_EDIT_OK: feature 468 T130 - a pick the session holds for the GM's go (make pool-hold) is passed over by the policy
// 468 T130: a pick the session holds for the GM's go (`make pool-hold`) is passed over, the next named in its place; with every pick
// held, nothing holds the stop - and no `POOL_IDLE_OK` is asked, turn after turn; the hold cleared, the pick is named again.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_pick_held_for_the_gm_s_go_is_passed_over_with_no_escape_said() {
    use crate::shared::pool_hold;
    let (_dir, clone) = world(
        "pool-hold",
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/gate files=-\n",
    );
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T4 open\n",
    );
    let common = clone.join(".git");
    let at = || judge(&of("s1", "done"), Some(&clone), 4);
    assert!(matches!(at(), Said::Held(i) if i.tasks == "451 T3"));
    let names = pool_hold::parse("451 T3").unwrap();
    pool_hold::set(
        &common,
        &names,
        "a round-two pick, the GM's go",
        "2026-12-03T11:10:00Z",
    )
    .unwrap();
    assert!(matches!(at(), Said::Held(i) if i.tasks == "451 T4"));
    pool_hold::set(
        &common,
        &pool_hold::parse("451 T4").unwrap(),
        "the GM's go too",
        "2026-12-03T11:11:00Z",
    )
    .unwrap();
    assert_eq!(at(), Said::Quiet);
    assert_eq!(at(), Said::Quiet);
    // GUARD_EDIT_OK: feature 470 T133 - a pick held by make pool-hold is decided: the escape passes over it
    let said = judge(
        &of("s1", "POOL_IDLE_OK: both picks held for the GM"),
        Some(&clone),
        4,
    );
    assert_eq!(said, Said::Escaped("both picks held for the GM".to_owned()));
    let _ = pool_hold::clear(&common, &[]);
    assert!(matches!(at(), Said::Held(i) if i.tasks == "451 T3"));
}

// An unlisted pick under a `POOL_IDLE_OK`: named by its task, with the `make queue-add` that records what it waits on.
// Asserts POOL_TREES_KEPT_BUSY.idle_stop.
#[test]
fn an_unlisted_pick_under_a_pool_idle_ok_is_named_with_its_queue_add() {
    let (_dir, clone) = world("undecided-unlisted", "T3 fix files=- waits=session\n");
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T6 [perf] the faster gate\n",
    );
    let said = judge(&stop("POOL_IDLE_OK: nothing to brief"), Some(&clone), 3);
    let block = refusal(&said).unwrap_or_default();
    assert!(
        block.starts_with(
            "pool-idle: POOL_IDLE_OK does not clear 451 T6 - only a recorded decision does"
        ),
        "{block}"
    );
    assert!(block.contains("  make queue-add T=T6 F=451 KIND=fix WAITS=\"<T<n>, GM:<f>#<row>, lane:<batch> or alone>\"\n"), "{block}");
}

// GUARD_EDIT_OK: feature 470 T139 - the queue-add route of an unlisted measurement pick carries its MEASURES=, as queue-add asks
// 470 T139 (lane-217's f267): an unlisted MEASUREMENT pick's `make queue-add` carries `MEASURES=` - its brief's own, since
// `queue-add` refuses a measurement without it ("a measurement names measures=...").
// Asserts POOL_TREES_KEPT_BUSY.idle_stop.
#[test]
fn an_unlisted_measurement_pick_s_queue_add_carries_its_measures() {
    let (_dir, clone) = world("undecided-measure", "T3 fix files=- waits=session\n");
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T6 [perf] [measure] time the gate's stages\n",
    );
    let said = judge(&stop("POOL_IDLE_OK: nothing to brief"), Some(&clone), 3);
    let block = refusal(&said).unwrap_or_default();
    let brief = block
        .lines()
        .find(|l| l.trim_start().starts_with("make builder-brief T=T6"))
        .unwrap_or_default();
    assert!(brief.contains("KIND=measurement MEASURES="), "{block}");
    let add = brief
        .trim()
        .replacen("make builder-brief", "make queue-add", 1);
    assert!(
        block.contains(&format!(
            "  {add} WAITS=\"<T<n>, GM:<f>#<row>, lane:<batch> or alone>\"\n"
        )),
        "{block}"
    );
}

// GUARD_EDIT_OK: feature 470 T133 - the escape's form, moved here from tests.rs (the file-scale bar)
// Asserts POOL_TREES_KEPT_BUSY.idle_stop.
#[test]
fn the_escape_is_a_line_of_the_final_message_with_a_reason() {
    // GUARD_EDIT_OK: feature 470 T133 - the escape passes where no pick stands (the one entry waits); over a pick it is held
    let (dir, clone) = world("escape", "T3 fix crates=rust/guard files=- waits=session\n");
    let escaped = judge(
        &stop("Stopping here.\n  POOL_IDLE_OK: the next entries wait on the GM\n"),
        Some(&clone),
        3,
    );
    assert_eq!(
        escaped,
        Said::Escaped("the next entries wait on the GM".to_owned())
    );
    assert_eq!(refusal(&escaped), None);
    let quoted = judge(
        &stop("POOL_IDLE_OK=\"held for a measurement\""),
        Some(&clone),
        3,
    );
    assert_eq!(quoted, Said::Escaped("held for a measurement".to_owned()));
    // no reason, or one word: held, with the form
    for bare in ["POOL_IDLE_OK:", "POOL_IDLE_OK: later"] {
        let said = judge(&stop(bare), Some(&clone), 3);
        assert_eq!(said, Said::NoReason);
        assert!(refusal(&said).unwrap().starts_with(
            "pool-idle: POOL_IDLE_OK with no reason. Start a line with: POOL_IDLE_OK: <why"
        ));
    }
    // over a pick no decision holds, the escape is held: the pick named, the pick's brief and the routes
    put(
        &clone.join("specs/451-x/queue.txt"),
        "T3 fix crates=rust/guard files=-\n",
    );
    let undecided = judge(
        &stop("POOL_IDLE_OK: nothing else can be briefed"),
        Some(&clone),
        3,
    );
    assert!(
        matches!(&undecided, Said::Undecided(i, why) if i.tasks == "451 T3" && why == "nothing else can be briefed")
    );
    let want = format!(
        "pool-idle: POOL_IDLE_OK does not clear 451 T3 - only a recorded decision does.\npool-idle: {} is free and 451 T3 is READY, overlapping no task in flight - the policy's pick (share). Hand it out before this turn ends:\n  make builder-brief T=T3 F=451 KIND=fix CRATE=\"rust/guard\" ENTRY=1\nOr, if the pick cannot be worked yet, start a final-message line with: SCHED_OK: <N TN> <why, two words or more> - the next the policy ranks is named in its place\n",
        dir.join("c-b1").display()
    );
    assert_eq!(refusal(&undecided), Some(want));
    // a mention in a sentence is no escape
    let mention = judge(
        &stop("I did not write POOL_IDLE_OK: the tree is simply free"),
        Some(&clone),
        3,
    );
    assert!(matches!(mention, Said::Held(_)));
    // the token starts its line: after a bullet or in backticks it is not taken, as the block says
    for marked in [
        "- POOL_IDLE_OK: the next entries wait on the GM",
        "`POOL_IDLE_OK: the next entries wait on the GM`",
    ] {
        let said = judge(&stop(marked), Some(&clone), 3);
        assert!(matches!(said, Said::Held(_)));
        assert!(refusal(&said)
            .unwrap()
            .contains("start a final-message line with: SCHED_OK: "));
    }
}

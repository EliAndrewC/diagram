// A queue line's `waits=` adds to its task line's own `(waits: ...)`, never replaces it: read alone, `waits=T22` would drop the line's
// own waits, and a feature's closing audit could be dispatched before the tasks it audits had landed.

use super::*;

fn board_of(clone: &Path) -> Board {
    let trees = l7r_base::builder_pool::read(&clone.join(".git"));
    board(
        clone,
        &clone.join(".git"),
        &clone.join("specs/451-x"),
        &trees,
    )
    .unwrap()
}

const TASKS: &str = "- [ ] T1 open\n- [ ] T2 (waits: T1 lands) bundled with T1\n- [ ] T3 (waits: T1-T2 land) the closing audit\n- [x] T4 landed\n- [ ] T6 [perf] (waits: T4 lands) its wait met\n- [ ] T7 comes after T1\n- [ ] T8 lands before T7\n- [ ] T10 (waits: a full day after T20-T21 land) no box in its range\n";

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_queue_line_s_waits_add_to_its_task_line_s_own() {
    let queue = "T3 fix files=a waits=T9\nT6 fix files=b\nT1,T2 fix files=c\nT7 fix files=d waits=T1\nT10 fix files=e\n";
    let (_d, clone) = world("lined", queue, POOL);
    put(&clone.join("specs/451-x/tasks.md"), TASKS);
    let b = board_of(&clone);
    // T3's `waits=T9` is met (archived), but its own line still waits on T1 and T2
    assert_eq!(b.states[0], State::Waiting("T1, T2".to_owned()));
    // the queue's line is written as it was: the line's waits are read, never written into it
    assert_eq!(b.entries[0].waits, ["T9"]);
    // a line's wait already met holds nothing
    assert_eq!(b.states[1], State::Ready);
    // a bundle's task waiting on a task of its own entry holds nothing: they go to one builder
    assert_eq!(b.states[2], State::Ready);
    // `after T1` and another's `lands before T7`, T1 named once though its queue line names it too
    assert_eq!(b.states[3], State::Waiting("T1, T8".to_owned()));
    // a range naming no box waits on nothing, as the set-down hook reads it
    assert_eq!(b.states[4], State::Ready);
    // T1, T2 and T8 landed: T3's and T7's own waits end
    let landed = ["T1", "T2", "T8"].iter().fold(TASKS.to_owned(), |t, id| {
        t.replace(&format!("- [ ] {id} "), &format!("- [x] {id} "))
    });
    put(&clone.join("specs/451-x/tasks.md"), &landed);
    let b = board_of(&clone);
    assert_eq!((&b.states[0], &b.states[3]), (&State::Ready, &State::Ready));
}

// A clause naming several tasks joins each of them to the entry's waits, the day form's too.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_clause_naming_several_tasks_joins_each_to_its_entry() {
    let (_d, clone) = world("lined-several", "T3 fix files=a\nT6 fix files=b\n", POOL);
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T1 one\n- [ ] T2 two\n- [ ] T3 (waits: T1, T2 land) both\n- [x] T4 landed\n- [ ] T6 (waits: a full day after T2, T4 land) the day\n",
    );
    let b = board_of(&clone);
    assert_eq!(b.states[0], State::Waiting("T1, T2".to_owned()));
    assert_eq!(b.states[1], State::Waiting("T2".to_owned()));
}

// A `(waits: a full day after ...)` clause holds its entry a day past its tasks' latest landing, as the set-down hook holds an unlisted
// task, not only until they land.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_day_after_clause_holds_its_entry_through_the_day() {
    let (_d, clone) = world("lined-day", "T11 fix files=f\n", POOL);
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T11 (waits: a full day after T12 lands) the measured day\n- [x] T12 landed\n",
    );
    let events = clone.join("events");
    put(
        &events.join("451-x.jsonl"),
        "{\"src\":\"land\",\"step\":\"end\",\"landed\":true,\"t1\":\"2026-11-21T08:00:00Z\",\"tasks\":[\"T12\"]}\n",
    );
    l7r_base::env::set("L7R_EVENTS_DIR", &events);
    l7r_base::env::set("L7R_WAITS_NOW", "2026-11-21T20:00:00Z");
    let held = "T11's own line (waits: a full day after T12 lands)";
    assert_eq!(board_of(&clone).states[0], State::Waiting(held.to_owned()));
    l7r_base::env::set("L7R_WAITS_NOW", "2026-11-22T08:00:00Z");
    assert_eq!(board_of(&clone).states[0], State::Ready);
    l7r_base::env::unset("L7R_WAITS_NOW");
    l7r_base::env::unset("L7R_EVENTS_DIR");
}

// A `(waits: <UTC time>)` clause holds its entry until the clock reaches it, and no longer.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_time_clause_holds_its_entry_until_the_time() {
    let (_d, clone) = world("lined-time", "T11 fix files=f\n", POOL);
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T11 [kind: speed/tooling] (waits: 2026-12-25T00:00Z) the cap\n",
    );
    l7r_base::env::set("L7R_WAITS_NOW", "2026-12-24T23:59:59Z");
    let held = "T11's own line (waits: 2026-12-25T00:00Z)";
    assert_eq!(board_of(&clone).states[0], State::Waiting(held.to_owned()));
    l7r_base::env::set("L7R_WAITS_NOW", "2026-12-25T00:00:00Z");
    assert_eq!(board_of(&clone).states[0], State::Ready);
    l7r_base::env::unset("L7R_WAITS_NOW");
}

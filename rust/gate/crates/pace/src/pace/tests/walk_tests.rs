// The walk of one task: three finished, the one in the middle by its minutes is walked, and what stands far above need is asked of the reader.

use super::*;
use crate::pace::{mends, walk};

const LIST: &str = "rust/gate/crates/checks/builder-steps.json";
const IDENTS: &str = "builder-checks: check process-idents";
const PICK: &str = "builder-checks:reach-pick";

// A step's line of the session `sid`, from `at` to `to` seconds after 07:10.
fn step(w: &World, task: &str, (make, step): (&str, &str), (at, to): (u32, u32), more: &Value) {
    let t = |s: u32| format!("2026-12-26T07:{:02}:{:02}.000Z", 10 + s / 60, s % 60);
    let mut v = json!({"ev": "Phase", "src": "check", "step": step, "make": make, "task": task, "sid": format!("sid-{task}"), "run": 1,
        "clone": "/x/.worktrees/b2", "code": 0, "t0": t(at), "t1": t(to), "t": t(to)});
    for (k, x) in more.as_object().unwrap() {
        v[k] = x.clone();
    }
    // a call that names no task is written to the log of the feature last at work
    let log = if v["task"].is_null() {
        "531-a-feature.jsonl"
    } else {
        "standalone-tasks.jsonl"
    };
    w.add(log, &v);
}

// A call of `make` by the task's builder that ended `at` seconds after 07:10 and took `secs`.
fn call(w: &World, task: &str, make: &str, (at, secs): (u32, u32), more: &Value) {
    let more_of = json!({"ev": "PostToolUse", "ms": secs * 1000, "id": format!("{make}-{at}"), "t0": null, "t1": null, "task": null});
    let mut all = more_of;
    for (k, x) in more.as_object().unwrap() {
        all[k] = x.clone();
    }
    step(w, task, (make, ""), (at, at), &all);
}

fn finished(w: &World, id: &str, mins: f64) {
    let parts = json!([{"type": "builder", "activity": {}}]);
    let by =
        json!({"builders: running a command (the model's turn)": 1.0, "git": 0.5, "tests": 2.0});
    w.add("usage/usage.jsonl", &json!({"utc": "2026-12-26T07:50:00Z", "feature": "standalone", "tasks": [id], "turns": 9, "parts": parts,
        "minutes": {"wall": mins, "by": by, "unattributed": 0.0}}));
}

fn list(w: &World, more: &Value) {
    let mut idents =
        json!({"step": IDENTS, "logged": ["builder-checks:check:process-idents"], "should": 0.4});
    for (k, x) in more.as_object().unwrap() {
        idents[k] = x.clone();
    }
    let rows = json!({"steps": [idents,
        {"step": "rows with no line", "logged": ["builder-checks:none"], "should": 1},
        {"step": "read: a page"},
        {"step": "tests", "logged": ["builder-checks:build", "builder-checks:test"], "should": 6},
        {"step": "make decide", "logged": ["make decide"], "task": more["decide"]}]});
    w.file(LIST, &rows.to_string());
    w.commit("the steps");
}

// The world: S2 stood between S1 and S3 by its minutes, ten of them.
fn world(tag: &str) -> World {
    let w = World::new(tag);
    list(&w, &json!({}));
    for (id, mins) in [("S1", 2.0), ("S2", 10.0), ("S3", 50.0), ("S4", 11.0)] {
        finished(&w, id, mins);
    }
    let none = json!({});
    for id in ["S1", "S3"] {
        step(&w, id, ("builder-checks", "check:md-size"), (0, 1), &none);
    }
    // S4 left no line, so it cannot be walked
    let ran = |name: &str, at, more: &Value| step(&w, "S2", ("builder-checks", name), at, more);
    ran("check:process-idents", (0, 20), &none);
    ran("check:process-idents", (30, 50), &json!({"run": 2}));
    ran("build", (50, 60), &json!({"cpu": 9.0}));
    ran("test", (60, 70), &json!({"cpu": 4.0}));
    ran("reach-pick", (70, 75), &none);
    ran("shared-build", (0, 170), &none);
    // after its hand-in, and in no time at all
    ran("late", (2500, 2501), &none);
    ran("late", (3, 4), &json!({"t1": "no time"}));
    call(&w, "S2", "builder-checks", (75, 75), &none);
    call(&w, "S2", "decide", (100, 20), &none);
    call(&w, "S2", "", (125, 10), &json!({"make": null}));
    // it began before the first step that has a line
    call(&w, "S2", "rust-test", (10, 15), &none);
    call(&w, "S2", "decide", (111, 1), &json!({"task": "S9"}));
    call(&w, "S2", "decide", (112, 1), &json!({"by": "a reviewer"}));
    call(&w, "S2", "find", (110, 5), &none);
    call(&w, "S2", "pace", (115, 1), &none);
    let ended = json!({"ev": "BgEnd", "id": "pace-115", "t0": "2026-12-26T07:12:00.000Z", "t": "2026-12-26T07:14:00.000Z"});
    call(&w, "S2", "pace", (240, 0), &ended);
    w
}

fn of<'a>(look: &'a Value, name: &str) -> &'a Value {
    let steps = look["walk"]["steps"].as_array().unwrap();
    steps.iter().find(|s| s["step"] == name).unwrap()
}

fn asked(look: &Value) -> Vec<&str> {
    walk::asked(look).collect()
}

// A step that costs far above need was found only where somebody thought to look at it.
// Asserts TARGET_TIME_RATCHETED.steps_walked
#[test]
fn the_median_task_s_every_step_is_set_beside_what_it_should_take() {
    let w = world("walk");
    let look = w.look(T0);
    assert_eq!(look["walk"]["task"], "standalone S2");
    // two runs of 0.4 for 40 seconds by the clock
    let idents = of(&look, IDENTS);
    assert_eq!(
        (&idents["runs"], &idents["clock"]),
        (&json!(2), &json!(40.0))
    );
    assert_eq!(idents["times"], json!(50.0));
    // the processor seconds are taken where the lines tell them, the parts of one run once
    let tests = of(&look, "tests");
    assert_eq!((&tests["runs"], &tests["cpu"]), (&json!(1), &json!(13.0)));
    assert_eq!(
        (&tests["times"], &tests["asks"]),
        (&json!(2.17), &json!(false))
    );
    assert_eq!(of(&look, "make decide")["clock"], json!(20.0));
    assert_eq!(of(&look, "make pace")["clock"], json!(120.0));
    // 600 s, less 60 of the model's, 70 + 20 + 5 + 5 + 120 of the steps', and none for the server that ran beside them
    assert_eq!(of(&look, walk::UNNAMED)["clock"], json!(320.0));
    assert_eq!(of(&look, "make rust-test")["clock"], json!(15.0));
    // a small command that no list names is the task's own; one that took a fifth of it is asked of
    assert_eq!(
        asked(&look),
        [walk::UNNAMED, "make pace", IDENTS, "make decide", PICK]
    );
    let page = w.page(T0);
    for says in [
        "standalone S2, the median task of these hours by its 10.0 minutes at work; 1.0 of them",
        "- builder-checks: check process-idents: 40.0 s by the clock in 2 runs, where 0.80 processor seconds would do, 50 times above - ASKED",
        "- tests: 13.0 processor seconds in 1 runs, where 6.00 processor seconds would do, 2 times above\n",
        "- make decide: 20.0 s by the clock in 1 runs, and its row says no `should` - ASKED",
        "- builder-checks:reach-pick: 5.0 s by the clock in 1 runs, and it has no row - ASKED",
        "- calls that run no make: 10.0 s by the clock in 1 runs, the builder's reading, edits and git\n",
        "- unnamed time: 320.0 s by the clock in 1 runs, in which no step ran that the logs name - ASKED",
    ] {
        assert!(page.contains(says), "{says}\n{page}");
    }
    let (report, _) = w.cli(&["report"]);
    let said = "steps-walked 9 of standalone S2  steps-asked 5  steps-asked-no-task 5  steps-no-should 1  look-processor-s ";
    assert!(report.contains(said), "{report}");
}

// A hand-in's every apply writes a record under the step's own name, and so nearly every hand-in seemed to carry.
// Asserts TARGET_TIME_RATCHETED.steps_walked
#[test]
fn the_record_of_an_apply_is_no_carry_of_the_task() {
    let w = world("walk-overlap");
    let carry = |at, src: &str, run: u32| {
        let more = json!({"src": src, "run": run});
        step(&w, "S2", ("builder-done", "carry"), at, &more);
    };
    carry((200, 207), "overlap", 5);
    carry((210, 212), "hand-in", 6);
    let look = w.look(T0);
    let carry = of(&look, "builder-done:carry");
    assert_eq!((&carry["runs"], &carry["clock"]), (&json!(1), &json!(2.0)));
}

// The two lines that `scripts/gates/last-run.sh` writes of a run of `make`, which name no run: its first second and its last.
fn run_of(w: &World, make: &str, (at, to): (u32, u32)) {
    for (name, span) in [("run-start", (at, at + 1)), ("run-keep", (to - 1, to))] {
        step(
            w,
            "S2",
            (make, name),
            span,
            &json!({"src": "gate", "run": null}),
        );
    }
}

// The five runs of builder-checks of S2388 were counted as one on 2026-12-28, so their steps stood 23 times above need where 4.5 was right.
// Asserts TARGET_TIME_RATCHETED.steps_walked
#[test]
fn runs_whose_lines_name_none_are_told_apart() {
    let w = world("walk-runs");
    let row = json!({"logged": ["builder-checks:run-start", "builder-checks:run-keep"]});
    list(&w, &row);
    for at in [300, 320, 340] {
        run_of(&w, "builder-checks", (at, at + 10));
    }
    let look = w.look(T0);
    // the two lines of one run are one run's
    let both = of(&look, IDENTS);
    assert_eq!((&both["runs"], &both["clock"]), (&json!(3), &json!(6.0)));
    assert_eq!(
        (&both["should"], &both["times"]),
        (&json!(1.2), &json!(5.0))
    );
}

// A call of 80 s that ran make decide for 19 of them and waited on another command for the rest was given to make decide whole (2026-12-28).
// Asserts TARGET_TIME_RATCHETED.steps_walked
#[test]
fn a_call_s_time_is_given_to_a_command_only_as_far_as_it_ran() {
    let w = world("walk-calls");
    let took = |look: &Value, name: &str| {
        let s = of(look, name);
        (s["runs"].as_u64().unwrap(), s["clock"].as_f64().unwrap())
    };
    // the run's own lines say 10 of the call's 60 seconds; the rest is no command's
    run_of(&w, "decide", (301, 311));
    call(&w, "S2", "decide", (360, 60), &json!({}));
    // one run followed over two calls, 40 of its 50 seconds within them
    run_of(&w, "guard-messages", (400, 450));
    call(&w, "S2", "guard-messages", (420, 21), &json!({}));
    call(&w, "S2", "guard-messages", (451, 21), &json!({}));
    // three commands in one call: what is left goes to the one that wrote nothing
    run_of(&w, "plan-delta", (505, 515));
    let more = json!({"src": "hand-in", "run": 9});
    step(&w, "S2", ("builder-done", "commit"), (520, 540), &more);
    let makes = json!({"makes": ["task-add", "plan-delta", "builder-done"]});
    call(&w, "S2", "task-add", (545, 45), &makes);
    let look = w.look(T0);
    // beside the twenty seconds of a call whose run wrote no line
    assert_eq!(took(&look, "make decide"), (2, 30.0));
    assert_eq!(took(&look, "make guard-messages"), (1, 40.0));
    assert_eq!(took(&look, "make plan-delta"), (1, 10.0));
    assert_eq!(took(&look, "make task-add"), (1, 15.0));
    assert_eq!(took(&look, "builder-done:commit"), (1, 20.0));
    // 320 before these, less the 95 seconds given above
    assert_eq!(of(&look, walk::UNNAMED)["clock"], json!(225.0));
}

// A reader was asked how long the compiler cache's server lived, and of a check whose seconds the step that ran it holds already.
// Asserts TARGET_TIME_RATCHETED.steps_walked
#[test]
fn the_server_and_what_runs_inside_another_step_are_no_steps() {
    let w = world("walk-inside");
    let done = |name: &str, at| step(&w, "S2", ("builder-done", name), at, &json!({"run": 7}));
    done("write:lists", (300, 315));
    done("check:process-idents", (301, 313));
    let look = w.look(T0);
    let steps = look["walk"]["steps"].as_array().unwrap();
    let named = |n: &str| steps.iter().any(|s| s["step"] == n);
    assert!(named("builder-done:write:lists"));
    assert!(!named("builder-done:check:process-idents") && !named("builder-checks:shared-build"));
    // the fifteen seconds of the step that ran the check, once
    assert_eq!(of(&look, walk::UNNAMED)["clock"], json!(305.0));
    let page = w.page(T0);
    assert!(!page.contains("shared-build") && !page.contains("builder-done:check:"));
}

// Asked again while its task is open, a step would be filed at every look.
// Asserts TARGET_TIME_RATCHETED.steps_walked
#[test]
fn a_step_whose_task_is_open_is_not_asked_of_and_one_unanswered_is_filed() {
    let w = world("walk-held");
    list(&w, &json!({"task": "S2288", "decide": "S2311"}));
    let look = w.look(T0);
    assert!(!asked(&look).contains(&IDENTS) && !asked(&look).contains(&"make decide"));
    assert!(w
        .page(T0)
        .contains("50 times above - S2288 goes on with it"));
    let log = w.t.path().join("reader.log");
    std::fs::write(
        &log,
        format!("{PICK}: NOTE S2286, a pick a run\nunnamed time: CHANCE the machine stood still\n"),
    )
    .unwrap();
    let (said, code) = w.cli(&["answered", T0, log.to_str().unwrap()]);
    assert_eq!(code, 0, "{said}");
    let filed = watch_filing::waiting(&w.place.common);
    let pace = filed
        .iter()
        .find(|f| f.mark.ends_with("the step make pace"));
    let title = &pace.unwrap().title;
    assert!(title.contains("make pace took standalone S2 120.0 s by the clock in 1 runs, and it has no row, and the look's reader gave no answer"), "{title}");
    // the row's task is closed since, and the answer's is open
    w.file("specs/closed/standalone-tasks/S2288.md", "done\n");
    w.commit("S2288 closed");
    let place = &w.place;
    let settings = Settings::Develop(&place.common);
    let limits = limits::read(settings).unwrap();
    let before = rows(&place.common);
    let hours = (time("2026-12-26T04:00:00Z"), time(T0));
    let (again, _) = crate::pace::look(place, (settings, &limits, &before), hours).unwrap();
    let now = asked(&again);
    assert!(
        now.contains(&IDENTS) && now.contains(&walk::UNNAMED) && !now.contains(&PICK),
        "{now:?}"
    );
}

// A list gone unread would end the walk with nobody told.
// Asserts TARGET_TIME_RATCHETED.steps_walked
#[test]
fn a_list_that_cannot_be_read_is_said_and_stops_no_look() {
    let w = world("walk-list");
    for text in ["no list", "{}"] {
        w.file(LIST, text);
        w.commit("a list of none");
        let look = w.look(T0);
        let lacks = look["lacks"].as_array().unwrap();
        assert!(lacks.contains(&json!(walk::LISTED)));
        std::fs::remove_file(w.place.common.join("karo-lane/pace.jsonl")).unwrap();
    }
    std::fs::remove_file(w.place.tree.join(LIST)).unwrap();
    w.commit("the list is gone");
    assert_eq!(w.look(T0)["walk"], Value::Null);
}

// A call of a builder's cut the look of 2026-12-28 short, and set it against its tree's old list, which said no `should`: what develop's rows
// answer was asked of the reader again.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_look_not_the_runner_s_keeps_nothing_and_a_kept_one_reads_develop() {
    let w = world("walk-kept");
    let old =
        json!({"steps": [{"step": IDENTS, "logged": ["builder-checks:check:process-idents"]}]});
    w.file(LIST, &old.to_string());
    w.file(".settings/pace.json", "[]");
    let last = json!({"utc": "2026-12-26T04:00:00Z"});
    crate::pace::keep(&w.place.common, &last).unwrap();
    let lane = w.place.common.join("karo-lane");
    let files = || std::fs::read_dir(&lane).unwrap().count();
    let had = files();
    for hours in [&["look"][..], &["look", "2026-12-26T04:00:00Z", T0]] {
        let (said, code) = w.cli(hours);
        // since the last look, by the tree's own list
        assert!(code == 0 && said.starts_with("2026-12-26T04:00:00Z to "));
        assert!(said.contains("its row says no `should`"), "{said}");
    }
    assert_eq!((rows(&w.place.common), files()), (vec![last], had));
    // hours gone by are never kept
    assert_eq!(w.cli(&["keep", "2026-12-26T04:00:00Z", T0]).1, 2);
    let look = w.look(T0);
    let steps = look["walk"]["steps"].as_array().unwrap();
    let idents = steps.iter().find(|s| s["step"] == IDENTS).unwrap();
    assert!(idents["should"].is_number(), "{idents}");
    // a limit of develop's, which the tree has none of
    let turns = |name: &str| look["past"][name].is_number();
    assert!(LIMITS.iter().any(|(n, _)| turns(n)), "{look}");
    assert_eq!(rows(&w.place.common).len(), 2);
}

// Would catch a refused step still run that no look names, one counted in the day after its verdict or once it is out, and a closed task taken for
// one that goes on.
// Asserts BUILDER_STEP_WEIGHED.refused_taken_out_next
#[test]
fn a_refused_step_still_run_is_counted_and_a_day_on_it_is_past_the_limit() {
    let w = World::new("pace-refused");
    let row = |step: &str, min: f64, on: &str, more: &Value| {
        let mut r =
            json!({"step": step, "minutes_day": min, "judged": {"verdict": "refuse", "on": on}});
        for (k, x) in more.as_object().unwrap() {
            r[k] = x.clone();
        }
        r
    };
    let rows = json!({"steps": [
        row("sweep", 5.0, "2026-12-25", &json!({"task": "S7"})),
        row("format", 19.0, "2026-12-24", &json!({"task": "S8"})),
        row("old", 1.0, "2026-12-24", &json!({})),
        row("gone", 90.0, "2026-12-01", &json!({"state": "out"})),
        {"step": "kept", "minutes_day": 70, "judged": {"verdict": "adopt", "on": "2026-12-01"}}]});
    w.file(LIST, &rows.to_string());
    w.file("specs/closed/standalone-tasks/S8.md", "done\n");
    w.commit("the verdicts");
    let look = w.look("2026-12-26T09:00:00Z");
    assert_eq!(look["past"], json!({refused::NAME: 0}));
    let said = line(&look);
    assert!(said.contains("steps-refused-a-day-on 2.0 (past its limit)"));
    assert!(said.contains("steps-refused 3 (25 min a day, the first since 2026-12-24)"));
    let page = w.page("2026-12-26T09:00:00Z");
    assert!(page.contains("- format: 19.0 min, refused 2026-12-24; S8, which is closed - OVER A DAY\n- sweep: 5.0 min, refused 2026-12-25; S7\n- old: 1.0 min, refused 2026-12-24; no task named - OVER A DAY\n"), "{page}");
    assert!(page.contains("A look: 2.0 now"), "{page}");
    // none refused, and no list at all
    w.file(LIST, "{\"steps\": []}");
    w.commit("all taken out");
    let look = w.look("2026-12-26T13:00:00Z");
    assert_eq!(look["past"], json!({}));
    assert!(line(&look).contains("steps-refused 0 (0 min a day)"));
    assert_eq!(refused::read(None, 0.0), Value::Null);
    let row = json!({"mends": {"S1": {"figure": refused::NAME, "before": 1.0, "after": 1.0}}});
    assert!(mends::said(&row, "S1").contains("a look"));
}

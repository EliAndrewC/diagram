// A task's `held` rows, on the agents the clock's tests build.

use super::super::tests::{agent, builder_of, ALL};
use super::super::{fields, Head};
use super::*;

// A step of `make <make>` over `span`, `cat` its category.
fn step(make: &str, name: &str, cat: Option<&'static str>, span: (f64, f64)) -> Phase {
    Phase {
        sid: "s".to_owned(),
        tree: "/t".into(),
        span,
        cat,
        step: name.into(),
        make: make.into(),
        run: None,
    }
}

fn rows(agents: &[Agent], phases: &[Phase]) -> Value {
    let row = fields(agents, ALL, phases, false).unwrap();
    // the first figures are the clock's, so they add up to the wall time less the idle
    let sum = |v: &Value, of: &dyn Fn(&Value) -> f64| -> f64 {
        v.as_object().unwrap().values().map(of).sum()
    };
    let held = sum(&row["held"], &|v| v[0].as_f64().unwrap());
    let clock = &row["minutes"];
    let idle = clock["by"]["idle: between two builders"]
        .as_f64()
        .unwrap_or(0.0)
        + clock["unattributed"].as_f64().unwrap();
    let wall = clock["wall"].as_f64().unwrap();
    assert!((held + idle - wall).abs() < 0.05, "{row:?}");
    row["held"].clone()
}

fn fix() -> Agent {
    builder_of("494-x", "T1", "fix")
}

// Catches a review that ran while its builder worked told as time the task waited, and a wait told by the command that waits.
// Asserts GATE_TIME_ATTRIBUTED.blocking_told_apart.
#[test]
fn a_review_holds_its_task_up_only_while_its_builder_waits_for_it() {
    let wait = "timeout 170 make wait-reply FORM=plan-review OUTPUT=/o REPLY=/r";
    let agents = [
        fix()
            .did((0.0, 60.0), ("Agent", ""), 72.0)
            .did((72.0, 180.0), ("Edit", "/t/a.rs"), 192.0)
            .did((192.0, 240.0), ("Bash", wait), 372.0)
            .did((372.0, 384.0), ("", ""), 0.0),
        // at work for 270 s, 120 of which its builder waited, which then waited 12 s more
        agent(Head::Other, "spec-fidelity").did((90.0, 360.0), ("", ""), 0.0),
    ];
    assert_eq!(
        rows(&agents, &[]),
        json!({
            "the builder's own turns (the model at work)": [3.8, 0.0],
            "reading and editing files, other tools": [0.2, 0.0],
            "waiting for an agent to start or answer": [0.2, 0.0],
            "waiting for the plan review": [2.2, 2.5],
        })
    );
}

// Catches a check told as one lump, or a step no log names left out of it.
// Asserts GATE_TIME_ATTRIBUTED.blocking_told_apart.
#[test]
fn a_check_is_told_by_its_steps_and_what_no_step_holds() {
    let make = "builder-checks";
    let agents = [fix().did((0.0, 60.0), ("Bash", "make builder-checks CRATE=x"), 300.0)];
    let steps = [
        step(make, "check:process-idents", None, (72.0, 132.0)),
        step(make, "build", Some("compile"), (132.0, 192.0)),
        // two at once: the shorter takes the second, and the longer ran beside it
        step(make, "test", Some("tests"), (192.0, 252.0)),
        step(make, "format", None, (198.0, 210.0)),
        step(
            make,
            "slot-wait",
            Some("waiting on a build slot"),
            (252.0, 264.0),
        ),
        // another session's
        Phase {
            sid: "z".to_owned(),
            ..step(make, "test", Some("tests"), (264.0, 300.0))
        },
    ];
    assert_eq!(
        rows(&agents, &steps),
        json!({
            "the builder's own turns (the model at work)": [1.0, 0.0],
            "checks: process-idents": [1.0, 0.0],
            "compiling": [1.0, 0.0],
            "running tests": [0.8, 0.2],
            "checks: format": [0.2, 0.0],
            "waiting on a build slot": [0.2, 0.0],
            "make builder-checks: no step recorded": [0.8, 0.0],
        })
    );
}

// Catches a check of an earlier call told as what a later command waited for.
// Asserts GATE_TIME_ATTRIBUTED.blocking_told_apart.
#[test]
fn a_check_that_outlived_its_call_holds_the_task_up_only_where_it_is_waited_for() {
    let make = "builder-checks";
    let steps = [step(make, "test", Some("tests"), (60.0, 300.0))];
    let after = |command: &str| {
        let first = fix().did((0.0, 60.0), ("Bash", "make builder-checks"), 120.0);
        let agents = [first.did((120.0, 180.0), ("Bash", command), 240.0)];
        rows(&agents, &steps)["running tests"].clone()
    };
    assert_eq!(after("git status"), json!([1.0, 2.0]));
    for waits in ["timeout 170 make builder-checks", "sleep 60"] {
        assert_eq!(after(waits), json!([2.0, 1.0]), "{waits}");
    }
}

// Catches a plan review's command and a check in one call booked to one of them.
// Asserts GATE_TIME_ATTRIBUTED.blocking_told_apart.
#[test]
fn a_call_of_several_targets_is_cut_where_their_steps_begin_and_end() {
    let told = |command: &str, steps: &[Phase]| {
        let agents = [fix().did((0.0, 60.0), ("Bash", command), 300.0)];
        let mut got = rows(&agents, steps);
        got.as_object_mut().unwrap().remove(TURNS);
        got
    };
    let checks = [
        step("builder-checks", "base", None, (120.0, 126.0)),
        step("builder-checks", "test", Some("tests"), (180.0, 240.0)),
    ];
    let own = "make builder-checks: no step recorded";
    let tests = "running tests";
    // the check's own last minute, or that of the target after it
    let both = json!({"plan review: commands": [1.0, 0.0], "checks: base": [0.1, 0.0], own: [1.9, 0.0], tests: [1.0, 0.0]});
    assert_eq!(
        told("make decide T=T1 && make builder-checks", &checks),
        both
    );
    assert_eq!(
        told(
            "make decide && make plan-delta && make builder-checks",
            &checks
        ),
        both
    );
    assert_eq!(
        told("make builder-checks && make builder-done", &checks),
        json!({"checks: base": [0.1, 0.0], own: [1.9, 0.0], tests: [1.0, 0.0], "make builder-done": [1.0, 0.0]})
    );
    // no step says where one ended and the other began
    assert_eq!(
        told("make decide && make builder-done", &[]),
        json!({"plan review: commands + make builder-done": [4.0, 0.0]})
    );
}

// Asserts GATE_TIME_ATTRIBUTED.blocking_told_apart.
#[test]
fn a_row_is_named_by_what_was_done_or_waited_for() {
    let call = |command: &str| Call {
        tool: "Bash".to_owned(),
        command: command.to_owned(),
        t0: 0.0,
        t1: Some(1.0),
        handed_in: false,
        ..Default::default()
    };
    let row = |command: &str| {
        let call = call(command);
        told_apart(&Shell::of(&call), &[]).remove(0).1
    };
    for (command, want) in [
        ("make pace", "make pace"),
        ("make rust-test CRATE=x", "make rust-test: no step recorded"),
        (
            "make wait-reply FORM='process-format' OUTPUT=o",
            "waiting for the process-format",
        ),
        ("make wait-reply", "waiting for the reply"),
        ("git log", "git"),
    ] {
        assert_eq!(row(command), want, "{command}");
    }
    for (cat, want) in [
        ("arbiter: agents", "waiting for the arbiter"),
        (
            "other agents (Explore)",
            "waiting for the other agents (Explore)",
        ),
        ("close-out: agents (x)", "close-out: agents (x)"),
    ] {
        assert_eq!(agent_row(cat), want);
    }
    let docs = step("m", "end", Some("docs"), (0.0, 1.0));
    assert_eq!(step_row(&docs), "record builds and docs");
}

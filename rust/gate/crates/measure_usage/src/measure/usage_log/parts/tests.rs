// A task's parts, activity and clock, on agents built by hand.

use super::super::super::shared::program::{OWN_SCRIPT, WAIT};
use super::super::read::Turn;
use super::*;
use karo_lane_facts::builder_brief::Marker;

pub(super) fn builder_of(feature: &str, task: &str, kind: &str) -> Agent {
    let marker = Marker {
        feature: feature.to_owned(),
        task: task.to_owned(),
        kind: kind.to_owned(),
        jobs: 1,
        tree: "/t".into(),
    };
    agent(Head::Builder(marker), "builder")
}

pub(super) fn agent(head: Head, kind: &str) -> Agent {
    Agent {
        head,
        kind: kind.to_owned(),
        sid: "s".to_owned(),
        turns: Vec::new(),
        calls: Vec::new(),
    }
}

impl Agent {
    // With a turn over `span` that made one call, its result at `end`; an empty tool is none.
    pub(super) fn did(
        mut self,
        (from, to): (f64, f64),
        (tool, said): (&str, &str),
        end: f64,
    ) -> Self {
        let uses = [(tool.to_owned(), said.to_owned())];
        self.turns.push(Turn {
            from,
            at: to,
            to,
            model: "opus".to_owned(),
            tok: Tok {
                fresh: 1,
                cache_write: 2,
                cache_read: 3,
                output: 4,
            },
            uses: uses.into_iter().filter(|(t, _)| !t.is_empty()).collect(),
            ..Turn::default()
        });
        if !tool.is_empty() {
            self.calls.push(Call {
                tool: tool.to_owned(),
                command: said.to_owned(),
                t0: to,
                t1: Some(end),
                handed_in: false,
                ..Default::default()
            });
        }
        self
    }
}

fn ran(sid: &str, tree: &str, span: (f64, f64), cat: &'static str) -> Phase {
    Phase {
        sid: sid.to_owned(),
        tree: tree.into(),
        span,
        cat: Some(cat),
        step: "s".into(),
        make: Word::default(),
        run: None,
    }
}

pub(super) const ALL: (f64, f64) = (f64::MIN, f64::INFINITY);

// A builder that read, checked, asked its plan review and handed in, and a repair three minutes later.
fn task() -> Vec<Agent> {
    vec![
        builder_of("494-x", "T1", "fix")
            .did((0.0, 60.0), ("Read", "/t/a.rs"), 66.0)
            .did(
                (66.0, 120.0),
                ("Bash", "make builder-checks CRATE=x"),
                300.0,
            )
            .did((300.0, 330.0), ("Agent", ""), 630.0)
            .did(
                (630.0, 660.0),
                ("Bash", "make builder-done T=T1 F=494"),
                720.0,
            ),
        agent(Head::Other, "spec-fidelity").did((340.0, 600.0), ("", ""), 0.0),
        builder_of("main", "r5", "fix").did((900.0, 960.0), ("", ""), 0.0),
    ]
}

// Asserts TASK_USAGE_LOGGED.spend_by_rule.
#[test]
fn a_task_s_clock_is_booked_once_and_sums_to_its_wall_time() {
    let phases = [
        ran("s", "/t", (130.0, 190.0), "compile"),
        ran("s", "/t", (190.0, 280.0), "tests"),
        // another session's, another tree's, and one outside every run of the builder's
        ran("z", "/t", (130.0, 190.0), "compile"),
        ran("s", "/u", (130.0, 190.0), "compile"),
        ran("s", "/t", (10.0, 20.0), "compile"),
    ];
    let row = fields(&task(), ALL, &phases, false).unwrap();
    assert_eq!(
        row["minutes"],
        json!({"wall": 16.0, "unattributed": 0.0, "by": {
            // the three minutes from its end to the repair's start
            "idle: between two builders": 3.0,
            "builders: reading code": 1.1,
            "builders: running a command (the model's turn)": 1.4,
            // its wait on the review, less the review's own time
            "builders: dispatching an agent": 1.17,
            "compile": 1.0,
            "tests": 1.5,
            // what of the check's run no step held
            "checks: no step recorded": 0.5,
            "plan review: agents": 4.33,
            // `make builder-done`, as that report books it
            "Makefile targets the guard's table does not book": 1.0,
            "builders: writing its reply": 1.0,
        }})
    );
    assert_eq!(row["builds"], 1);
}

// Catches a check's rest told as tests, or by the words of the script that started it, and one that takes another target's time.
// Asserts TASK_USAGE_LOGGED.spend_by_rule.
#[test]
fn a_check_is_told_by_its_steps_and_its_rest_has_its_own_name() {
    let step = |cat: Option<&'static str>, span, run| Phase {
        cat,
        make: "builder-checks".into(),
        run,
        ..ran("s", "/t", span, "tests")
    };
    let phases = [
        step(None, (72.0, 84.0), Some(1)),
        step(Some("tests"), (120.0, 180.0), Some(1)),
        step(None, (240.0, 252.0), Some(1)),
        // one that names no run is a step all the same
        step(None, (276.0, 282.0), None),
    ];
    let by = |command: &str| {
        let agent = builder_of("494-x", "T1", "fix").did((0.0, 60.0), ("Bash", command), 300.0);
        let row = fields(&[agent], ALL, &phases, false).unwrap();
        let mut by = row["minutes"]["by"].clone();
        by.as_object_mut()
            .unwrap()
            .remove("builders: running a command (the model's turn)");
        by
    };
    // of 4.0 minutes
    let own = json!({"tests": 1.0, STEPS: 0.5, NO_STEP: 2.5});
    assert_eq!(by("timeout 170 make builder-checks CRATE=x"), own);
    // before its first step and after its last a script's time is its own
    let script = json!({"tests": 1.0, STEPS: 0.5, NO_STEP: 1.6, OWN_SCRIPT: 0.9});
    assert_eq!(by("bash /tmp/standalone-s1-run.sh"), script);
    // a wait on the check holds what no step of it does
    let wait = json!({"tests": 1.0, STEPS: 0.5, NO_STEP: 1.6, WAIT: 0.9});
    assert_eq!(by("timeout 170 tail --pid=12 -f /dev/null"), wait);
    // a plan review beside the check keeps its time, less the tests as before
    let review = json!({"tests": 1.0, "plan review: commands": 3.0});
    assert_eq!(by("make decide T=S1"), review);
    assert_eq!(by("make rust-test CRATE=x")[NO_STEP], 2.5);
}

// Catches a builder's own sleep, or the wait for its reviewer, told as time between two builders.
// Asserts TASK_USAGE_LOGGED.spend_by_rule.
#[test]
fn time_idle_is_between_two_builders_only_where_none_is_under_way() {
    let first = || builder_of("494-x", "T1", "fix").did((0.0, 60.0), ("", ""), 0.0);
    let idle = |agents: &[Agent]| {
        let m = fields(agents, ALL, &[], false).unwrap()["minutes"].clone();
        (
            m["by"]["idle: between two builders"].as_f64(),
            m["unattributed"].as_f64(),
        )
    };
    let woken = first().did((180.0, 240.0), ("", ""), 0.0);
    let second = builder_of("494-x", "T1", "fix").did((360.0, 420.0), ("", ""), 0.0);
    assert_eq!(idle(&[woken.clone()]), (None, Some(2.0)));
    assert_eq!(idle(&[woken, second]), (Some(2.0), Some(2.0)));
    // a reviewer at work after its builder ended is no second builder
    let review = agent(Head::Other, "spec-fidelity").did((180.0, 240.0), ("", ""), 0.0);
    assert_eq!(idle(&[first(), review]), (None, Some(2.0)));
}

// Asserts TASK_USAGE_LOGGED.spend_by_rule.
#[test]
fn each_agent_is_a_part_and_the_activity_sums_to_the_totals() {
    let mut agents = task();
    agents.push(builder_of("494", "T2", "fixup").did((970.0, 980.0), ("", ""), 0.0));
    let step = Head::CloseOut(
        "494".to_owned(),
        "T1".to_owned(),
        "IDENT the checks".to_owned(),
    );
    agents.push(agent(step, "close-out-runner").did((990.0, 996.0), ("", ""), 0.0));
    agents.push(agent(Head::Other, "message-check").did((1000.0, 1006.0), ("", ""), 0.0));
    agents.push(agent(Head::Other, "Explore").did((1010.0, 1016.0), ("", ""), 0.0));
    // one that never answered is no part
    agents.push(agent(Head::Other, "Explore"));
    let row = fields(&agents, ALL, &[], false).unwrap();
    let parts = row["parts"].as_array().unwrap();
    let named: Vec<&str> = parts.iter().filter_map(|p| p["agent"].as_str()).collect();
    assert_eq!(
        named,
        [
            "builder",
            "plan review",
            "repair",
            "fix-up",
            "close-out",
            "message-check",
            "Explore"
        ]
    );
    let four = json!({"fresh": 4, "cache_write": 8, "cache_read": 12, "output": 16, "total": 40});
    assert_eq!(
        parts[0],
        json!({"agent": "builder", "type": "builder", "kind": "fix", "model": "opus", "minutes": 12.0, "turns": 4, "tokens": four,
            "activity": {"reading": 1, "builds and tests": 1, "review": 1, "hand-in": 1}})
    );
    assert_eq!(parts[4]["step"], "IDENT the checks");
    let activity = row["activity"].as_object().unwrap();
    let sum = |f: &dyn Fn(&Value) -> &Value| -> i64 {
        activity.values().filter_map(|v| f(v).as_i64()).sum()
    };
    assert_eq!((sum(&|v| &v["turns"]), &row["turns"]), (10, &json!(10)));
    assert_eq!(sum(&|v| &v["tokens"]["total"]), 100);
    assert_eq!(row["tokens"]["total"], 100);
    assert_eq!(activity["hand-in"]["turns"], 1);
    let by = row["minutes"]["by"].as_object().unwrap();
    for cat in [
        "close-out: agents (close-out-runner)",
        "other agents (Explore)",
    ] {
        assert_eq!(by[cat], 0.1, "{by:?}");
    }
    // the builders a close-out sent
    let row = fields(&agents[..1], ALL, &[], true).unwrap();
    assert_eq!(row["parts"][0]["agent"], "fix round");
}

// Asserts TASK_USAGE_LOGGED.spend_by_rule.
#[test]
fn a_range_takes_the_turns_and_the_clock_inside_it_alone() {
    let mut agents = task();
    // past its start, up to its end
    let row = fields(&agents, (120.0, 330.0), &[], false).unwrap();
    assert_eq!(
        (&row["turns"], &row["minutes"]["wall"]),
        (&json!(1), &json!(3.5))
    );
    assert!(fields(&agents, (960.0, 2000.0), &[], false).is_none());
    // a call with no result yet runs to the line's time; in a transcript that ended, no further than its last turn
    agents.truncate(1);
    agents[0].calls[3].t1 = None;
    let wall = |hi| fields(&agents, (f64::MIN, hi), &[], false).unwrap()["minutes"]["wall"].clone();
    assert_eq!(wall(780.0), 13.0);
    assert_eq!(wall(f64::INFINITY), 11.0);
}

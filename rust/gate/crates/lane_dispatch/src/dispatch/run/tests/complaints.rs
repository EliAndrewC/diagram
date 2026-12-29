// The GM's complaints are carried on by the runner: an hourly tick, and the agent whose step it is, one at a time.

use karo_lane::tiers::{set, RUN_DISPATCH};
use serde_json::{json, Value};

use super::super::complaints::{in_flight, sweep, ASKED, COUNT, READ, TICKED};
use super::super::restart::At;
use super::{moves_named, repo, stand, Stand, BY};
use crate::dispatch::builder::SHELL;
use crate::dispatch::reap::REAP;
use crate::dispatch::PROGRAM;
use crate::log;

struct World {
    t: Stand,
    common: std::path::PathBuf,
}

const SINCE: &str = "2026-12-26T01:00:00Z";
const DONE: &str = "#!/bin/sh\necho 'Its step is done.'\n";

impl World {
    // A clone whose complaints stand in `states`; the agents run `script`.
    fn new(tag: &str, knob: Option<&str>, states: &[&str], script: &str) -> Self {
        let (t, common) = repo(tag);
        if let Some(knob) = knob {
            set(t.path(), RUN_DISPATCH, knob, BY).unwrap();
        }
        stand::script(&t.path().join("stub"), script);
        let shell = format!(
            "#!/bin/sh\necho \"$2\" >> '{}'\n",
            t.path().join("ran").display()
        );
        stand::script(&t.path().join("shell"), &shell);
        let w = Self { t, common };
        w.stand(states, SINCE);
        w
    }

    fn stand(&self, states: &[&str], since: &str) {
        let rows: Vec<String> = states
            .iter()
            .map(|s| json!({"state": s, "since": since}).to_string())
            .collect();
        std::fs::write(self.common.join("karo-complaints.jsonl"), rows.join("\n")).unwrap();
    }

    // The moves the sweep at `now` made, by name.
    fn at(&self, now: &str) -> Vec<Value> {
        let of = |name: &str| Some(self.t.path().join(name).to_string_lossy().into_owned());
        let env = |k: &str| match k {
            PROGRAM => of("stub"),
            SHELL => of("shell"),
            _ => None,
        };
        let at = At {
            common: &self.common,
            env: &env,
            now,
        };
        sweep(at, &self.t.proc())
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.t.path().join(name)).unwrap_or_default()
    }

    fn living(&self) -> bool {
        in_flight(&log::read(&self.common), &self.t.proc())
    }
}

fn names(made: &[Value]) -> Vec<&str> {
    made.iter().filter_map(|m| m["move"].as_str()).collect()
}

// Would catch a step given to the wrong agent, one started again at each poll, a tick at each poll, and a new state left to wait for the old
// one's hours.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn each_state_starts_its_own_agent_and_the_hour_ticks() {
    let w = World::new(
        "complaints-steps",
        Some("runner"),
        &["closed", "fixing", "open"],
        DONE,
    );
    let made = w.at("2026-12-26T02:00:00Z");
    assert_eq!(names(&made), [TICKED, ASKED]);
    assert_eq!(
        (&made[1]["id"], &made[1]["marker"]),
        (&json!(3), &json!(COUNT))
    );
    assert_eq!(w.read("ran"), "make complaint-tick\n");
    assert!(w.at("2026-12-26T02:10:00Z").is_empty());
    assert_eq!(names(&w.at("2026-12-26T03:00:00Z")), [TICKED]);
    assert_eq!(names(&w.at("2026-12-26T08:00:00Z")), [TICKED, ASKED]);
    for (state, agent, now) in [
        ("numbered", READ, "2026-12-26T08:10:00Z"),
        ("tried", COUNT, "2026-12-26T08:20:00Z"),
        ("proving", READ, "2026-12-26T08:30:00Z"),
    ] {
        w.stand(&[state], now);
        let made = w.at(now);
        assert_eq!(
            (names(&made), &made[0]["marker"]),
            (vec![ASKED], &json!(agent))
        );
    }
    w.stand(&["dropped"], SINCE);
    assert!(w.at("2026-12-27T08:00:00Z").is_empty());
}

// Would catch two agents at once, and one that hangs holding up every complaint.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn one_agent_at_a_time_and_none_for_ever() {
    let w = World::new(
        "complaints-hang",
        Some("runner"),
        &["open", "open"],
        "#!/bin/sh\nsleep 300\n",
    );
    w.at("2030-12-26T02:00:00Z");
    assert!(w.living());
    assert!(w.at("2030-12-26T02:29:00Z").is_empty());
    assert_eq!(names(&w.at("2030-12-26T02:31:00Z")), [REAP]);
    assert!(!w.living());
    let made = w.at("2030-12-26T02:32:00Z");
    assert_eq!(made[0]["id"], 2);
    assert_eq!(moves_named(&w.common, ASKED).len(), 2);
    w.at("2030-12-26T03:20:00Z");
}

// Would catch the tick held with the agents, so that a complaint no agent can be started for is never said.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_tick_runs_where_no_agent_can() {
    let w = World::new("complaints-knob", None, &["open"], DONE);
    assert_eq!(names(&w.at("2026-12-26T02:00:00Z")), [TICKED]);
    let w = World::new("complaints-start", Some("runner"), &["open"], DONE);
    std::fs::remove_file(w.t.path().join("stub")).unwrap();
    let made = w.at("2026-12-26T02:00:00Z");
    assert!(made[1]["refused"].is_string(), "{made:?}");
    assert!(!w.living());
}

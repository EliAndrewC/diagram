// The look at finished tasks is started every four hours, one reader is given what it found past a limit, and its answers are taken.

use karo_lane::tiers::{set, RUN_DISPATCH};
use karo_lane_facts::watch_filing::waiting;
use serde_json::{json, Value};

use super::super::pace::{in_flight, sweep, ASKED, CLOSED, LOOKED};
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

impl World {
    fn new(tag: &str, script: &str) -> Self {
        let (t, common) = repo(tag);
        stand::script(&t.path().join("stub"), script);
        let ran = t.path().join("ran");
        let shell = format!("#!/bin/sh\necho \"$2\" >> '{}'\n", ran.display());
        stand::script(&t.path().join("shell"), &shell);
        let w = Self { t, common };
        w.promoted();
        w
    }

    // A promotion in the lane's log, which a look needs before it.
    fn promoted(&self) {
        let id = json!({"id": "check-1"});
        log::append(&self.common, "2026-12-26T00:30:00Z", "promoted", &id).unwrap();
    }

    fn at(&self, now: &str) -> Vec<Value> {
        let of = |name: &str| Some(self.t.path().join(name).to_string_lossy().into_owned());
        let env = |k: &str| match k {
            PROGRAM => of("stub"),
            SHELL => of("shell"),
            _ => None,
        };
        let common = &self.common;
        let env = &env;
        sweep(At { common, env, now }, &self.t.proc())
    }

    // The look of `utc`, `past` its figures past a limit.
    fn look(&self, utc: &str, past: &Value) {
        let row = json!({"utc": utc, "past": past}).to_string();
        let lane = self.common.join("karo-lane");
        std::fs::create_dir_all(&lane).unwrap();
        std::fs::write(lane.join("pace.jsonl"), row).unwrap();
    }

    fn ran(&self) -> String {
        std::fs::read_to_string(self.t.path().join("ran")).unwrap_or_default()
    }

    fn living(&self) -> bool {
        in_flight(&log::read(&self.common), &self.t.proc())
    }
}

const SAYS: &str = "#!/bin/sh\necho 'moved-s: NOTE S1'\n";

// Catches a look started before its hours are up, a reader started with nothing past, two readers of one look, and answers never taken.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at, POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_look_is_started_every_four_hours_and_one_reader_answers_what_is_past() {
    let w = World::new("pace-due", SAYS);
    set(w.t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    let env = |_: &str| None;
    let none = At {
        common: &w.common,
        env: &env,
        now: "2026-12-26T01:00:00Z",
    };
    // a harness that names no shell is no runner
    assert!(sweep(none, &w.t.proc()).is_empty());
    assert_eq!(w.at("2026-12-26T01:00:00Z")[0]["move"], LOOKED);
    assert!(w
        .ran()
        .starts_with("setsid -f nice -n 10 make -s pace KEEP=1 > "));
    w.look("2026-12-26T01:00:05Z", &json!({}));
    assert!(w.at("2026-12-26T01:10:00Z").is_empty());
    assert_eq!(w.at("2026-12-26T05:00:00Z")[0]["move"], LOOKED);
    w.look("2026-12-26T05:00:05Z", &json!({"moved-s": 3}));
    let made = w.at("2026-12-26T05:01:00Z");
    assert_eq!(
        (&made[0]["move"], &made[0]["look"]),
        (&json!(ASKED), &json!("2026-12-26T05:00:05Z"))
    );
    assert!(!w.living());
    assert_eq!(w.at("2026-12-26T05:02:00Z")[0]["move"], CLOSED);
    let asked = w.ran();
    let took = "make pace-answered LOOK='2026-12-26T05:00:05Z' LOG='/";
    assert!(asked.contains(took), "{asked}");
    assert!(w.at("2026-12-26T05:03:00Z").is_empty());
    assert_eq!(moves_named(&w.common, ASKED).len(), 1);
    assert_eq!(w.at("2026-12-26T09:00:00Z")[0]["move"], LOOKED);
}

// Catches a reader that hangs left to run.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at, POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_reader_that_hangs_is_ended_and_its_look_closed() {
    let w = World::new("pace-hang", "#!/bin/sh\nsleep 300\n");
    set(w.t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    w.look("2030-12-26T01:59:00Z", &json!({"moved-s": 3}));
    w.at("2030-12-26T02:00:00Z");
    assert!(w.living() && w.at("2030-12-26T02:29:00Z").is_empty());
    assert_eq!(w.at("2030-12-26T02:31:00Z")[0]["move"], REAP);
    assert!(!w.living());
    assert_eq!(w.at("2030-12-26T02:32:00Z")[0]["move"], CLOSED);
}

// Catches what a look found lost where no reader can be started.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at, POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_look_no_reader_could_be_started_on_is_closed_when_the_next_is_due() {
    let w = World::new("pace-knob", SAYS);
    w.at("2026-12-26T01:00:00Z");
    w.look("2026-12-26T01:00:05Z", &json!({"moved-s": 3}));
    assert!(w.at("2026-12-26T04:59:00Z").is_empty());
    let made = w.at("2026-12-26T05:00:00Z");
    let failed = made[0]["failed"].as_str().unwrap();
    assert!(failed.contains("could start no reader"), "{failed}");
    assert!(w.ran().contains("LOOK='2026-12-26T01:00:05Z' LOG=''"));
    // the look that was due follows at once
    assert_eq!(w.at("2026-12-26T05:01:00Z")[0]["move"], LOOKED);
    set(w.t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    std::fs::remove_file(w.t.path().join("stub")).unwrap();
    w.look("2026-12-26T05:01:05Z", &json!({"moved-s": 3}));
    let made = w.at("2026-12-26T09:02:00Z");
    let failed = made[0]["failed"].as_str().unwrap();
    assert!(failed.starts_with("its reader did not start: "), "{failed}");
}

// Catches looks that fail for good and are never noticed, and one filed while they still come.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at, POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn looks_that_long_leave_no_row_are_filed() {
    let w = World::new("pace-late", SAYS);
    for h in ["01", "05", "09", "13"] {
        w.at(&format!("2026-12-26T{h}:00:00Z"));
        assert!(waiting(&w.common).is_empty());
    }
    let made = w.at("2026-12-26T17:00:00Z");
    assert!(made[0]["unfiled"].is_null());
    let title = waiting(&w.common)[0].title.clone();
    assert!(
        title.contains("no row since 2026-12-26T01:00:00Z"),
        "{title}"
    );
}

// Catches a look started where no task was ever finished, which every clone and every test's world is.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at, POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn no_look_is_started_before_anything_was_promoted() {
    let w = World::new("pace-none", SAYS);
    std::fs::remove_dir_all(w.common.join("karo-lane")).unwrap();
    assert!(w.at("2026-12-26T01:00:00Z").is_empty() && w.ran().is_empty());
    w.promoted();
    assert_eq!(w.at("2026-12-26T01:01:00Z")[0]["move"], LOOKED);
}

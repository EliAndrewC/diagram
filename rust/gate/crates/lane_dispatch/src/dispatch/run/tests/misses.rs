// The GM's corrections that stand open go to one helper a day, and its day is closed once it has ended; a row two days old closes a day
// with no helper too.

use std::path::Path;

use karo_lane::tiers::{set, RUN_DISPATCH};
use serde_json::{json, Value};

use super::super::misses::{in_flight, sweep, ASKED, CLOSED};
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
    // A clone at the knob `knob` with a row in each state of `rows`, by when it was opened; the helper runs `script`.
    fn new(tag: &str, knob: &str, rows: &[(&str, &str)], script: &str) -> Self {
        let (t, common) = repo(tag);
        // `session` is where the knob stands unset
        if knob != "session" {
            set(t.path(), RUN_DISPATCH, knob, BY).unwrap();
        }
        let rows: Vec<String> = rows
            .iter()
            .map(|(utc, state)| json!({"utc": utc, "state": state}).to_string())
            .collect();
        std::fs::write(common.join("karo-question-misses.jsonl"), rows.join("\n")).unwrap();
        stand::script(&t.path().join("stub"), script);
        let shell = format!(
            "#!/bin/sh\necho \"$2\" >> '{}'\n",
            t.path().join("ran").display()
        );
        stand::script(&t.path().join("shell"), &shell);
        Self { t, common }
    }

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

    // The commands the coordinator's shell was given.
    fn ran(&self) -> String {
        std::fs::read_to_string(self.t.path().join("ran")).unwrap_or_default()
    }

    fn living(&self) -> bool {
        in_flight(&log::read(&self.common), &self.t.proc())
    }
}

fn count(common: &Path, m: &str) -> usize {
    moves_named(common, m).len()
}

const NEW: &[(&str, &str)] = &[("2026-12-26T01:00:00Z", "open")];
const DONE: &str = "#!/bin/sh\necho 'All answered.'\n";

// Catches a second helper within the day, one started with no row open, and a day never closed or closed for the wrong time.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn one_helper_a_day_answers_what_stands_open() {
    let w = World::new("misses-day", "runner", NEW, DONE);
    let made = w.at("2026-12-26T02:00:00Z");
    assert_eq!(made[0]["move"], ASKED);
    assert!(!w.living());
    assert_eq!(w.ran(), "");
    let made = w.at("2026-12-26T02:10:00Z");
    assert_eq!(
        (&made[0]["move"], &made[0]["refused"]),
        (&json!(CLOSED), &Value::Null)
    );
    assert_eq!(
        w.ran(),
        "make question-day SINCE=2026-12-26T02:00:00Z FAILED=''\n"
    );
    assert!(w.at("2026-12-27T02:09:00Z").is_empty());
    assert_eq!(w.at("2026-12-27T02:10:00Z").len(), 1);
    assert_eq!(count(&w.common, ASKED), 2);
    let none = [("2026-12-20T01:00:00Z", "named")];
    let w = World::new("misses-none", "runner", &none, DONE);
    assert!(w.at("2026-12-26T02:00:00Z").is_empty());
}

// Catches a helper that hangs left to run, and a day whose helper failed closed as if it had answered.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_helper_that_hangs_is_ended_and_its_day_closed() {
    let w = World::new("misses-hang", "runner", NEW, "#!/bin/sh\nsleep 300\n");
    w.at("2030-12-26T02:00:00Z");
    assert!(w.living());
    assert!(w.at("2030-12-26T02:29:00Z").is_empty());
    let made = w.at("2030-12-26T02:31:00Z");
    assert_eq!(made[0]["move"], REAP);
    assert!(!w.living());
    w.at("2030-12-26T02:32:00Z");
    let closed = moves_named(&w.common, CLOSED);
    assert_eq!(closed[0]["failed"], "it ended with no final message");
}

// Catches a row left for good where no helper can be started, one closed for before its two days, and a close made again at each poll.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_row_two_days_old_is_filed_with_no_helper() {
    let w = World::new("misses-knob", "session", NEW, DONE);
    assert!(w.at("2026-12-28T00:59:00Z").is_empty());
    let made = w.at("2026-12-28T01:01:00Z");
    assert_eq!(made[0]["move"], CLOSED);
    let failed = made[0]["failed"].as_str().unwrap();
    assert!(failed.contains("could start no agent"), "{failed}");
    assert!(w.at("2026-12-28T01:02:00Z").is_empty());
    assert_eq!(count(&w.common, ASKED), 0);
    let w = World::new("misses-start", "runner", NEW, DONE);
    std::fs::remove_file(w.t.path().join("stub")).unwrap();
    let made = w.at("2026-12-28T01:01:00Z");
    let failed = made[0]["failed"].as_str().unwrap();
    assert!(failed.starts_with("it did not start: "), "{failed}");
}

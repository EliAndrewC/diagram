// A setting's trial is looked at once its hours have passed, a look that leaves no line is started again, and what it found is told once.

use karo_lane_facts::watch_filing::waiting;
use serde_json::{json, Value};

use super::super::restart::At;
use super::super::trials::{sweep, LOOKED, TOLD};
use super::{moves_named, repo, stand, Stand};
use crate::dispatch::builder::SHELL;
use crate::log;

struct World {
    t: Stand,
    common: std::path::PathBuf,
}

impl World {
    // A clone whose trial of `builders` is to be looked at at 16:00.
    fn new(tag: &str) -> Self {
        let (t, common) = repo(tag);
        let ran = t.path().join("ran");
        let shell = format!("#!/bin/sh\necho \"$2\" >> '{}'\n", ran.display());
        stand::script(&t.path().join("shell"), &shell);
        Self { t, common }
    }

    fn at(&self, now: &str) -> Vec<Value> {
        let shell = self.t.path().join("shell").to_string_lossy().into_owned();
        let env = |k: &str| (k == SHELL).then(|| shell.clone());
        sweep(At {
            common: &self.common,
            env: &env,
            now,
        })
    }

    fn rows(&self, rows: &[Value]) {
        let lane = self.common.join("karo-lane");
        std::fs::create_dir_all(&lane).unwrap();
        let text: String = rows.iter().map(|r| format!("{r}\n")).collect();
        std::fs::write(lane.join("trials.jsonl"), text).unwrap();
    }
}

fn set() -> Value {
    json!({"event": "set", "trial": "builders@a", "setting": "builders", "look_at": "2026-12-26T16:00:00Z"})
}

// Catches a look started early or at every sweep, one that failed never started again, and a trial with no look that nobody hears of.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at, POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_look_that_leaves_no_line_is_started_again_and_then_filed() {
    let w = World::new("trials-again");
    assert!(w.at("2026-12-26T16:00:00Z").is_empty());
    w.rows(&[set()]);
    assert!(w.at("2026-12-26T15:59:00Z").is_empty());
    let made = w.at("2026-12-26T16:00:10Z");
    assert_eq!(
        (&made[0]["move"], &made[0]["refused"]),
        (&json!(LOOKED), &Value::Null)
    );
    let ran = std::fs::read_to_string(w.t.path().join("ran")).unwrap();
    assert!(ran.contains("make -s trial-look"));
    assert!(w.at("2026-12-26T16:30:00Z").is_empty());
    assert_eq!(w.at("2026-12-26T17:01:00Z").len(), 1);
    assert!(waiting(&w.common).is_empty());
    assert_eq!(w.at("2026-12-26T20:10:00Z")[0]["late"], true);
    let filed = waiting(&w.common);
    assert_eq!(filed[0].key, "setting-trials-late");
    filed[0].done(&w.common);
    // it is tried on, and not filed again
    assert_eq!(w.at("2026-12-26T21:11:00Z")[0]["late"], false);
    assert!(waiting(&w.common).is_empty());
}

// Catches a loss nobody hears of, one told at every sweep, and a harness taken for the runner.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at, SETTING_CHANGED_WITHOUT_TASK.result_stands_while_near.
#[test]
fn what_a_look_found_is_told_once_and_a_quiet_look_is_not_told() {
    let w = World::new("trials-told");
    let look = json!({"event": "look", "trial": "builders@a", "tell": "the trial of builders 8 to 12: WORSE"});
    let quiet = json!({"event": "look", "trial": "places@a", "tell": null});
    let moved = json!({"event": "moved", "trial": "answers@a", "tell": "answers no longer hold"});
    w.rows(&[set(), look, quiet, moved]);
    let no = |_: &str| None;
    assert!(sweep(At {
        common: &w.common,
        env: &no,
        now: "2026-12-26T17:00:00Z"
    })
    .is_empty());
    assert_eq!(w.at("2026-12-26T17:00:00Z").len(), 2);
    assert!(w.at("2026-12-26T17:01:00Z").is_empty());
    let lines = log::read(&w.common);
    assert_eq!(moves_named(&w.common, TOLD).len(), 2);
    let owed: Vec<&Value> = lines.iter().filter(|l| l["event"] == "owed").collect();
    assert_eq!(owed.len(), 2);
    assert_eq!(owed[0]["line"], "the trial of builders 8 to 12: WORSE");
    assert_eq!(owed[1]["line"], "answers no longer hold");
}

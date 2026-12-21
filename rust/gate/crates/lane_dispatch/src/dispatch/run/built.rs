// A RUN-LIST TASK PASSED OVER AS BUILT, SAID ONCE (497 T04): the runner's walk passes over a listed task whose line names its
// standing evidence of being built - a repair a done commit on a branch answers, a guard message key recorded PASS - as `make
// builder-brief` refuses it (477 T159, `crate::offer`'s `walked`). On 2026-12-19 it passed 495 T29 over so in silence, its line
// naming repair r643 (on `staging`) as the incident behind it, and gave a tree to 497 T02 below it; T29 held trial 7 and was found
// only by a hand brief. So each open listed task the brief would refuse as built is said once under its run list, in one `owed`
// line that WAKES, naming the task, the evidence and the two ways on: withdraw it, or brief it by hand on `BUILT_OK` (the runner
// never briefs past the evidence itself). Read beside the sweep's briefs ([`super::handouts`]).

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{json, Value};

use super::WHY;
use crate::{log, moves};

// The move a listed task passed over as built logs, once a task a run list.
pub const BUILT: &str = "run-built";

// The line and move of each open task of the standing run list that `make builder-brief` refuses as built already and no
// [`BUILT`] move under this list has said, at `now`; the lines written. A lane repair's id is never asked: the brief takes it.
#[must_use]
pub fn said(common: &Path, now: &str) -> Vec<Value> {
    let Some(run) = l7r_lane::pool_hold::run::read(common) else {
        return Vec::new();
    };
    let lines = log::read(common);
    let told = |name: &str| {
        lines.iter().any(|l| {
            l["event"] == moves::MOVE
                && l["move"] == BUILT
                && l["run"] == run.utc.as_str()
                && l["task"] == name
        })
    };
    let tree = crate::git::pool_tree(common);
    let staged = l7r_lane::tiers::hand_in_base(common) == Ok(l7r_base::builder_pool::Base::Staged);
    let mut specs = BTreeMap::new();
    let mut made = Vec::new();
    for name in &run.tasks {
        let Some((key, task)) = name.split_once(' ') else {
            continue;
        };
        if told(name) {
            continue;
        }
        let tasks = [task.to_owned()];
        let built = l7r_gate_task_brief::builder_brief::offered::built(
            &tree, common, key, &tasks, staged, &mut specs,
        );
        let Some(why) = built.filter(|_| l7r_queue::builder_queue::policy::run::open(&tree, name))
        else {
            continue;
        };
        let line = format!(
            "lane: the runner passes over the run list's {name} and briefs the next - {why}"
        );
        let owed = json!({"why": WHY, "task": name, "line": line});
        let mv = json!({"move": BUILT, "task": name, "run": run.utc});
        made.extend(super::said(common, now, &owed, &mv));
    }
    made
}

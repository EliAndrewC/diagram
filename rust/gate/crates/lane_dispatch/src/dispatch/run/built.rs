// PROCESS: `POOL_TREES_KEPT_BUSY.oversized_set_aside`
// A LISTED OR DESIGNATED TASK PASSED OVER AS BUILT, SAID ONCE. The runner's walk passes over a task whose line names standing evidence
// that it is built - a repair that a done commit on a branch answers, a guard message key recorded PASS - as `make builder-brief`
// refuses it (`walked` in `crate::offer`). The evidence can be wrong: a line may name a repair only as the incident behind the
// task, and such a task passed over in silence would wait until someone missed it. So each open task of the run list, and each the
// ranking offers of the designated work (`make designate`), that the brief would refuse as built is said once under that list or
// designation, in one `owed` line that wakes, naming the task, the evidence and the two ways on: withdraw it, or brief it by hand on
// `BUILT_OK`. The runner itself never briefs past the evidence. Read beside the sweep's briefs ([`super::handouts`]).

use std::collections::BTreeMap;
use std::path::Path;

use l7r_lane::pool_hold::run::Run;
use l7r_queue::builder_queue::policy::{run::open, Source};
use serde_json::{json, Value};

use super::{said_once, WHY};

// The move a task passed over as built logs, once a task a run list or designation.
pub const BUILT: &str = "run-built";

// The tasks of `run` to ask of: the list's, or the designated ones the ranking offers, a last one only once its turn has come. A lane
// repair's id is never among them: the brief takes it.
fn asked(common: &Path, clone: &Path, run: &Run, moved: bool) -> Vec<(String, String)> {
    if run.designated.is_none() {
        let names = run.tasks.iter().filter_map(|n| n.split_once(' '));
        return names.map(|(k, t)| (k.to_owned(), t.to_owned())).collect();
    }
    let mut out = Vec::new();
    let ranking = said_once::ranking(common, clone, moved);
    for w in ranking.into_iter().flat_map(|r| r.work).map(|r| r.work) {
        if matches!(w.source, Source::Unlisted(_)) {
            out.extend(w.tasks.into_iter().map(|t| (w.key.clone(), t)));
        }
    }
    out
}

// The line and move of each open task of the standing run list or designated work that `make builder-brief` refuses as built already and
// no [`BUILT`] move under it has said, at `now`; the lines written. Under designated work the ranking is read only where the sweep `moved`
// or a tree stands free.
#[must_use]
pub fn said(common: &Path, now: &str, moved: bool) -> Vec<Value> {
    let Some(run) = l7r_lane::pool_hold::run::read(common) else {
        return Vec::new();
    };
    let told = said_once::told(common, &run, BUILT);
    let tree = crate::git::pool_tree(common);
    let staged =
        l7r_lane_facts::knobs::hand_in_base(common) == Ok(l7r_text::builder_pool::Base::Staged);
    let whose = match run.designated {
        Some(_) => "the designated",
        None => "the run list's",
    };
    let mut specs = BTreeMap::new();
    let mut made = Vec::new();
    for (key, task) in asked(common, &tree, &run, moved) {
        let name = format!("{key} {task}");
        if told.contains(&name) {
            continue;
        }
        let built = l7r_gate_task_brief::builder_brief::offered::built(
            &tree,
            common,
            &key,
            &[task],
            staged,
            &mut specs,
        );
        let Some(why) = built.filter(|_| open(&tree, &name)) else {
            continue;
        };
        let line =
            format!("lane: the runner passes over {whose} {name} and briefs the next - {why}");
        let owed = json!({"why": WHY, "task": name, "line": line});
        let mv = json!({"move": BUILT, "task": name, "run": said_once::key(&run)});
        made.extend(super::said(common, now, &owed, &mv));
    }
    made
}

// A TASK WHOSE BUILD HALF IS HANDED IN IS OFFERED AS ITS CLOSING HALF, from the pool's log: that a half is in is status, and git
// keeps none. The pool's log is
// read here, whatever the refs say: passed over for its hand-in's ref alone ([`super::Ground::uncarried`]), a task whose ref is
// lost would have its build half briefed a second time.

use std::collections::{BTreeMap, BTreeSet};

use karo_lane::lane_log::HandIn;
use karo_text::names::own;

// The tasks, as (feature, task), whose last hand-in of `all` is a build half's, each with that hand-in's commit.
pub(super) fn open(all: &[HandIn]) -> BTreeMap<(&str, &str), &str> {
    let mut out = BTreeMap::new();
    for h in all {
        for t in &h.tasks {
            let task = own(&h.feature, t);
            if h.build_half {
                out.insert(task, h.commit.as_str());
            } else {
                out.remove(&task);
            }
        }
    }
    out
}

// The names `<feature>-<task>` the hand-in refs of the tasks [`open`] finds stand under. Left among the refs that quiet a task
// ([`super::Ground::uncarried`]), each would pass its own closing half over for as long as its commit waits on that half.
pub(super) fn kept(all: &[HandIn]) -> BTreeSet<String> {
    let tasks = open(all).into_keys();
    tasks.map(|(key, id)| format!("{key}-{id}")).collect()
}

// The command that hands out the closing half of the task `id` of the feature keyed `key`.
pub(super) fn command(key: &str, id: &str) -> String {
    format!("make builder-brief T={id} F={key} KIND=closing-half")
}

// PROCESS: BUILDER_SCHEDULING_POLICY.closing_half_ahead
// Whether the work `w` is a closing half ([`command`]). A task the priority or the run list names has its closing half started ahead of
// the listed tasks not begun ([`super::run::prioritized`], [`super::run::order`]): it was put first, half of it has landed, and tasks put
// first since would hold the rest of it back for as long as they came.
pub(super) fn closes(w: &super::Work) -> bool {
    w.command.contains("KIND=closing-half")
}

// What the reason of a rank says of a closing half.
pub(super) const AHEAD: &str = ", its closing half: ahead of the listed tasks not begun";

// A TASK WHOSE BUILD HALF IS HANDED IN WAITS ON ITS CLOSING HALF (494 T81): the session briefs that, or queues its line. An
// unlisted task was passed over for its hand-in's ref alone ([`super::Ground::uncarried`]), so when 494 T49's ref was lost
// (2026-12-19) the runner briefed its build half a second time, 80 s after the first handed in. The pool's log is read here,
// whatever the refs say.
// GUARD_EDIT_OK: feature 494 T81 - adding an operation, the ranking passing over a task whose build half is handed in

use std::collections::BTreeMap;

use l7r_base::names::own;
use l7r_lane::lane_log::HandIn;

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

// Why the task `id` of the feature keyed `key` is passed over, its build half handed in at `commit`.
pub(super) fn why(key: &str, id: &str, commit: &str) -> String {
    let short = commit.get(..10).unwrap_or(commit);
    format!("its build half is handed in ({short}) and waits on its closing half: make builder-brief T={id} F={key} KIND=closing-half")
}

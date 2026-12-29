// A build half's commit that no ref keeps is kept again.
//
// A build half's commit kept off `staging` (`base` `start`, an older hand-in's) waits on its task branch alone. Should that branch be lost, a handout of its tasks would make
// a new one at its base and the work would be done over, though the pool's log still names the commit. So before a handout builds
// on its tasks' done commits ([`super::build_on::build_on`]), it reads the last hand-in of any of them there; where that is a build
// half's whose branch is gone, the branch is put back at the commit, for the handout to build on as usual.

use std::collections::BTreeSet;

use karo_lane::lane_log::{self, HandIn};
use karo_text::names::branch_of;

use super::{git, held_by, name_now};
use crate::builder_tree::Pool;

// The last hand-in of any of `feature`'s `tasks`, where it is a build half's: no closing half has handed in after it.
fn half(p: &Pool, tasks: &[String], feature: &str) -> Option<HandIn> {
    let name = |f: &str, t: &String| name_now(&p.clone, f, t);
    let ours: BTreeSet<String> = tasks.iter().map(|t| name(feature, t)).collect();
    let pool = lane_log::kept::hand_in_lines(&p.common);
    lane_log::hand_ins(&pool)
        .into_iter()
        .rfind(|h| h.tasks.iter().any(|t| ours.contains(&name(&h.feature, t))))
        .filter(|h| h.build_half)
}

// Puts the build half's commit that `tasks` of `feature` wait on back on its task branch, where no hand-in ref keeps it and the
// clone's HEAD and `staging` do not hold it. Returns what was said, empty where nothing was lost. `update-ref` is given an empty old commit, so
// a branch that stands is never moved. A commit the object store no longer holds is said, with nothing left to build on.
pub(super) fn kept_again(p: &Pool, tasks: &[String], feature: &str) -> String {
    let Some(h) = half(p, tasks, feature) else {
        return String::new();
    };
    let names: Vec<&str> = h.tasks.iter().map(String::as_str).collect();
    let branch = format!("refs/heads/{}", branch_of(&h.feature, &names));
    let done = lane_log::ref_name(&h.feature, names[0]);
    let stands = |r: &str| git(&p.clone, &["rev-parse", "-q", "--verify", r]).0;
    if stands(&branch)
        || stands(&format!("{}{done}", super::REFS))
        || ["HEAD", super::whole::STAGING]
            .iter()
            .any(|rev| held_by(&p.clone, rev, std::slice::from_ref(&h.commit)).contains(&h.commit))
    {
        return String::new();
    }
    let short = h.commit.get(..10).unwrap_or(&h.commit);
    if git(&p.clone, &["update-ref", &branch, &h.commit, ""]).0 {
        format!("builder-tree: the build half's {short} was on no ref: kept again at {branch} (494 T81)\n")
    } else {
        format!("builder-tree: the build half's {short}, handed in at {}, is on no ref and could NOT be put back at {branch}: this handout starts without its work (494 T81)\n", h.at)
    }
}

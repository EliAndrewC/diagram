// A BUILD HALF'S COMMIT NO REF KEEPS IS KEPT AGAIN (494 T81): a build half's commit waits off `staging` on its task branch alone,
// so a handout of its tasks that found no branch made one anew at its base, and the work was redone (494 T49, 2026-12-19:
// fcf29caeea, its branch deleted by another hand-in, `kept_in`'s spent refs). The pool's log still names the commit. So before a
// handout builds on its tasks' done commits ([`super::build_on::build_on`]), the last hand-in of any of them is read there, and
// where it is a build half's whose branch is gone, the branch is put back at it, for the handout to build on as ever.

use std::collections::BTreeSet;

use l7r_base::names::{branch_of, own};
use l7r_lane::lane_log::{self, HandIn};

use super::{git, held_by};
use crate::builder_tree::Pool;

// The last hand-in of any of `feature`'s `tasks`, where it is a build half's: no closing half has handed in after it.
fn half(p: &Pool, tasks: &[String], feature: &str) -> Option<HandIn> {
    let ours: BTreeSet<(&str, &str)> = tasks.iter().map(|t| own(feature, t)).collect();
    let pool = lane_log::lines_of(&p.common.join(l7r_base::names::POOL_LOG));
    lane_log::hand_ins(&pool)
        .into_iter()
        .rfind(|h| h.tasks.iter().any(|t| ours.contains(&own(&h.feature, t))))
        .filter(|h| h.build_half)
}

// The build half's commit `tasks` of `feature` wait on put back on its task branch where no hand-in ref keeps it and the clone's
// HEAD does not hold it: what was said, "" where nothing was lost. A branch that stands is never moved (`update-ref` given the
// empty old commit), and a commit the object store no longer holds is said, with nothing left to build on.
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
        || held_by(&p.clone, "HEAD", std::slice::from_ref(&h.commit)).contains(&h.commit)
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

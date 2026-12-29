// PROCESS: `POOL_TREES_KEPT_BUSY.designated_only`
// THE TREES LEFT BY WORK OUTSIDE THE DESIGNATED SET (`builder_queue::policy::designated`): held, with no builder in them, no lane
// repair's, and every task that holds them outside. Nobody starts such a task again while the designation stands, so its tree would keep a
// member of the same crate waiting, and enough of them would keep every member from starting. While it stands such a tree is no clash and
// counts against no builder count; its work stays in it, and no member is given the tree.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use karo_text::builder_pool::Tree;
use karo_text::layout::Layout;

use super::stopped::{briefs_of, empty, Stopped};
use super::PROC;
use crate::builder_queue::memo;
use crate::builder_queue::policy::designated::{self, Set};
use crate::builder_queue::policy::{kept, Ground};

// How long a ranking made while such a tree may yet come free of its builder is kept, in seconds: a builder's end moves no file the
// kept ranking's print holds. A GUESS, the runner's own bound.
// PROCESS: GUESS
const AGAIN_S: u64 = kept::HELD_SECS;

// The trees left under the git common directory `common`, by the processes under `proc` (`/proc`); none where nothing is designated.
#[must_use]
pub fn trees(common: &Path, proc: &Path) -> Vec<PathBuf> {
    left(common, proc, designated_over(common).as_ref())
}

// The set over the coordinator's clone of `common`; none where nothing is designated.
fn designated_over(common: &Path) -> Option<Set> {
    karo_lane::pool_hold::designated::read(common)?;
    designated::standing(&Layout::from_common(common).coordinator())
}

// [`trees`] for the ranking over the ground `g`, whose set is `all`.
#[must_use]
pub fn vacant(g: &Ground, all: Option<&Set>) -> Vec<PathBuf> {
    if all.is_none() {
        return Vec::new();
    }
    let now = u64::try_from(crate::builder_queue::readings::now()).unwrap_or_default();
    kept::lapses_at(now + AGAIN_S);
    left(
        &crate::builder_queue::common_of(g.clone),
        Path::new(PROC),
        all,
    )
}

// The trees left, the set being `all`, read once a command.
fn left(common: &Path, proc: &Path, all: Option<&Set>) -> Vec<PathBuf> {
    let Some(all) = all else { return Vec::new() };
    memo::kept("left outside", common, || {
        empty(common, proc, SystemTime::now())
            .into_iter()
            .filter(|s| is(all, s))
            .map(|s| s.tree.tree)
            .collect()
    })
}

// Whether the empty tree `s` is held for work outside `all` alone. A lane repair's is the lane's own work, always in.
fn is(all: &Set, s: &Stopped) -> bool {
    s.brief["repair"].is_null() && all.outside(&s.tree)
}

// Whether the tree `t` (its feature and tasks) under `common` was briefed for work outside the set, so that its stopped builder is not
// started again while the designation stands.
#[must_use]
pub fn left_aside(common: &Path, (feature, tasks): (&str, &[String]), repair: bool) -> bool {
    let t = Tree {
        tree: PathBuf::new(),
        feature: feature.to_owned(),
        tasks: tasks.to_vec(),
        since: String::new(),
    };
    !repair && designated_over(common).is_some_and(|all| all.outside(&t))
}

// Whether the pool tree at `root` is held for a lane repair or a batch's fix-up, by its hold's last brief: what is filed from it is come
// of a repair.
#[must_use]
pub fn of_repair(common: &Path, root: &Path) -> bool {
    let pool = karo_lane::lane_log::kept::pool_lines(common, &["\"brief\""]);
    let same =
        |t: &Path| t == root || std::fs::canonicalize(t).ok() == std::fs::canonicalize(root).ok();
    karo_text::builder_pool::read(common)
        .iter()
        .filter(|t| !t.free() && same(&t.tree))
        .any(|t| {
            briefs_of(t, &pool)
                .last()
                .is_some_and(|b| b["repair"].is_string())
        })
}

// `out` less the trees whose task is not started again while the designation stands.
pub fn kept_in(common: &Path, out: &mut Vec<Stopped>) {
    if let Some(all) = designated_over(common) {
        out.retain(|s| !is(&all, s));
    }
}

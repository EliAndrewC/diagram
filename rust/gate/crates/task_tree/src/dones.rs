// The done commits the clone keeps and which of them wait on their carry, read by a handout (`build_on`), the trees' listing and
// the hand-in above it (497 T92: out of `builder_done.rs`, so the trees do not build on the hand-in).

use std::collections::BTreeSet;
use std::path::Path;

use l7r_gate_task_base::held::{git, held_by, keys_since, REFS};

use crate::builder_tree::Pool;

// The pool log's event for a done commit a handout applied onto its tree uncommitted (461 T09).
const BUILDS_ON: &str = "builds-on";

// A done commit kept under a ref: the done-ref name `<feature>-<task>` it stands for, the ref's full name (a done ref, or a task
// branch kept for each of its tasks, 463 T151), the commit, and what a carry keeps of it - its author's time and its subject.
pub struct Done {
    pub name: String,
    pub refname: String,
    pub sha: String,
    pub key: String,
}

impl Done {
    #[must_use]
    pub fn subject(&self) -> &str {
        self.key.split_once('\t').map_or("", |(_, s)| s)
    }
}

// Every done commit the clone keeps a hand-in ref for - a done ref, or a task branch (463 T151) - one [`Done`] a name it stands
// for, or why they could not be read ([`dones_of`]). One `for-each-ref` over T148's two prefixes, each ref read back by its
// reader's [`task_refs::names`]: a carry's key (time and subject) is asked in the same read, which `task_refs::read` does not give.
pub fn dones(clone: &Path) -> Result<Vec<Done>, String> {
    // 463 T161: the worktree a task branch is checked out in, passed over (`task_refs::checked_out`)
    let format =
        "--format=%(refname)%09%(objectname)%09%(worktreepath)%09%(authordate:unix)%09%(subject)";
    dones_of(
        crate::git_out(
            clone,
            &[
                "for-each-ref",
                format,
                REFS,
                l7r_lane::task_refs::TASK_BRANCHES,
            ],
        ),
        clone,
    )
}

// [`dones`]' answer from its `git for-each-ref` run in `clone`: a git that did not start (its tries spent, `l7r_base::spawn`) is
// said, never read as no done commit - 462 T650: it read as none, so a handout went ahead without a waiting commit's work.
pub fn dones_of(
    read: std::io::Result<std::process::Output>,
    clone: &Path,
) -> Result<Vec<Done>, String> {
    let o = read.map_err(|e| {
        format!(
            "the done commits ({REFS}, {}) could not be read in {}: git did not start ({e}) - run it again",
            l7r_lane::task_refs::TASK_BRANCHES,
            clone.display()
        )
    })?;
    Ok(String::from_utf8_lossy(&o.stdout)
        .lines()
        .filter_map(|l| {
            let mut parts = l.splitn(4, '\t');
            let (refname, sha, at) = (parts.next()?, parts.next()?, parts.next()?);
            (!l7r_lane::task_refs::checked_out(at)).then_some((refname, sha, parts.next()?))
        })
        .flat_map(|(refname, sha, key)| {
            l7r_lane::task_refs::names(refname)
                .into_iter()
                .map(|name| Done {
                    name,
                    refname: refname.to_owned(),
                    sha: sha.to_owned(),
                    key: key.to_owned(),
                })
        })
        .collect())
}

// Those of `dones` the clone's HEAD does not hold (the module's doc: by the author's time and the subject, which a cherry-pick
// keeps): one read of the clone's history since the oldest of them.
#[must_use]
pub fn uncarried<'a>(clone: &Path, dones: &'a [Done]) -> Vec<&'a Done> {
    uncarried_by(clone, "HEAD", dones)
}

// Those of `dones` that `rev`'s history does not hold, [`uncarried`]'s rule asked of any revision.
#[must_use]
pub fn uncarried_by<'a>(clone: &Path, rev: &str, dones: &'a [Done]) -> Vec<&'a Done> {
    let time = |d: &Done| d.key.split('\t').next().and_then(|t| t.parse::<u64>().ok());
    let Some(oldest) = dones.iter().filter_map(time).min() else {
        return Vec::new();
    };
    let held = keys_since(clone, rev, oldest);
    // EJECTED BEFORE LANDED (461 T136, plan D21's table): a done commit reverted on a shared branch is held by its history and
    // still waits - `lane_log::held_and_not_ejected` over the lane's log of the clone's git common directory, the layout
    // resolver's (463 T064: from the files, in either shape; no repository above is no lane log, never a path relative to the cwd)
    let lane = l7r_base::layout::common_dir(clone)
        .map(|c| l7r_lane::lane_log::lines_of(&l7r_lane::lane_log::write::path(&c)))
        .unwrap_or_default();
    not_held(dones, &held, &lane)
}

// [`uncarried_by`]'s rule: those of `dones` whose key is not among a history's (`held`), or that the lane's log (`lane`) ejected.
fn not_held<'a>(
    dones: &'a [Done],
    held: &BTreeSet<String>,
    lane: &[serde_json::Value],
) -> Vec<&'a Done> {
    dones
        .iter()
        .filter(|d| {
            let on = held.contains(d.key.as_str());
            !l7r_lane::lane_log::held_and_not_ejected(&d.sha, on, lane)
        })
        .collect()
}

pub mod build_on;
pub mod listing;
mod lost;
pub mod pool_log;
pub mod rest;
pub mod whole;

pub use build_on::{apply_one, build_on, builds_on, handout_waits, to_carry, waits};
pub use listing::listed;
pub use pool_log::{briefs, built_on, carry_command, entry_of, kind_of, unbriefed};
pub use whole::off_staging;

#[cfg(test)]
mod tests;

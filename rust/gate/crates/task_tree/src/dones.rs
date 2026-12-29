// The done commits the clone keeps, and which of them still wait to be carried. A handout (`build_on`), the trees' listing and the
// hand-in read it; it is apart from the hand-in so that the trees do not build on that.

use std::collections::BTreeSet;
use std::path::Path;

use karo_gate_task_base::held::{git, held_by, keys_since, REFS};
use karo_records::features::moved::resolve_name;

use crate::builder_tree::{feature_key, Pool};

// The pool log's event for a done commit that a handout applied onto its tree uncommitted.
const BUILDS_ON: &str = "builds-on";

// A done commit kept under a ref: the name `<feature>-<task>` it stands for, the ref's full name (a done ref, or a task branch,
// which is kept for each of its tasks), the commit, and what a carry keeps of it, its author's time and its subject.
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

// Every done commit the clone keeps a done ref or a task branch for, one [`Done`] for each name the ref stands for, or why they
// could not be read ([`dones_of`]). It asks git itself rather than through `task_refs::read`, which does not give the author's time
// and subject, so that one `for-each-ref` answers all of it. A moved task's old name is read as the one it has now, as there.
pub fn dones(clone: &Path) -> Result<Vec<Done>, String> {
    // the worktree a task branch is checked out in, for `task_refs::checked_out`: such a branch is passed over
    let format =
        "--format=%(refname)%09%(objectname)%09%(worktreepath)%09%(authordate:unix)%09%(subject)";
    dones_of(
        crate::git_out(
            clone,
            &[
                "for-each-ref",
                format,
                REFS,
                karo_lane_facts::ref_names::TASK_BRANCHES,
            ],
        ),
        clone,
    )
}

// [`dones`]' answer from its `git for-each-ref` run in `clone`. A git that did not start is an error and never an empty list: read
// as no done commit, it would let a handout go ahead without the work of a commit that waits.
pub fn dones_of(
    read: std::io::Result<std::process::Output>,
    clone: &Path,
) -> Result<Vec<Done>, String> {
    let o = read.map_err(|e| {
        format!(
            "the done commits ({REFS}, {}) could not be read in {}: git did not start ({e}) - run it again",
            karo_lane_facts::ref_names::TASK_BRANCHES,
            clone.display()
        )
    })?;
    Ok(String::from_utf8_lossy(&o.stdout)
        .lines()
        .filter_map(|l| {
            let mut parts = l.splitn(4, '\t');
            let (refname, sha, at) = (parts.next()?, parts.next()?, parts.next()?);
            (!karo_lane::task_refs::checked_out(at)).then_some((refname, sha, parts.next()?))
        })
        .flat_map(|(refname, sha, key)| {
            karo_lane_facts::ref_names::names(refname)
                .into_iter()
                .map(|name| Done {
                    name: resolve_name(clone, &name),
                    refname: refname.to_owned(),
                    sha: sha.to_owned(),
                    key: key.to_owned(),
                })
        })
        .collect())
}

// The name a [`Done`] of `task` of `feature` has: the task's own feature and id, where it stands now by the task map under `clone`. Whoever
// compares a task with a `Done` asks this, since the task may be asked, held or logged under the name it had before a move.
#[must_use]
pub fn name_now(clone: &Path, feature: &str, task: &str) -> String {
    let written = karo_lane::lane_log::ref_name(&feature_key(feature), task);
    resolve_name(clone, &written)
}

// Those of `dones` the clone's HEAD does not hold, compared by the author's time and the subject, which a cherry-pick keeps: one
// read of the clone's history since the oldest of them.
#[must_use]
pub fn uncarried<'a>(clone: &Path, dones: &'a [Done]) -> Vec<&'a Done> {
    uncarried_by(clone, "HEAD", dones)
}

// The least a line of the lane's log names a commit by (`lane_log::names`).
// PROCESS: NONE
const NAMED_BY: usize = 7;

// Those of `dones` that `rev`'s history does not hold, [`uncarried`]'s rule asked of any revision.
#[must_use]
pub fn uncarried_by<'a>(clone: &Path, rev: &str, dones: &'a [Done]) -> Vec<&'a Done> {
    let time = |d: &Done| d.key.split('\t').next().and_then(|t| t.parse::<u64>().ok());
    let Some(oldest) = dones.iter().filter_map(time).min() else {
        return Vec::new();
    };
    let held = keys_since(clone, rev, oldest);
    // a done commit that was reverted on a shared branch is still in its history and yet waits, so the lane's log is asked which
    // were ejected. The log is found from the clone's git common directory; where there is none, it is read as empty and never
    // looked for relative to the working directory
    //
    // of the log, megabytes long, only the lines that name a commit the history holds are parsed, by the start a line may cut it to
    let on = dones.iter().filter(|d| held.contains(d.key.as_str()));
    let named: Vec<&str> = on.filter_map(|d| d.sha.get(..NAMED_BY)).collect();
    let lane = karo_text::layout::common_dir(clone)
        .filter(|_| !named.is_empty())
        .map(|c| karo_lane::lane_log::lines_with(&karo_lane::lane_log::write::path(&c), &named))
        .unwrap_or_default();
    not_held(dones, &held, &lane)
}

// [`uncarried_by`]'s rule: those of `dones` whose key is not in a history (`held`), or that the lane's log (`lane`) says were
// ejected.
fn not_held<'a>(
    dones: &'a [Done],
    held: &BTreeSet<String>,
    lane: &[serde_json::Value],
) -> Vec<&'a Done> {
    dones
        .iter()
        .filter(|d| {
            let on = held.contains(d.key.as_str());
            !karo_lane::lane_log::held_and_not_ejected(&d.sha, on, lane)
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
pub use pool_log::{briefs, built_on, carry_command, kind_of, unbriefed};
pub use whole::off_staging;

#[cfg(test)]
mod tests;

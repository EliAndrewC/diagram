//! What `make builder-trees` says of the done commits not yet carried (split out of `builder_done.rs` at the 1,000-line bar, 2026-11-29).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use l7r_shared::builder_queue::task_refs::TASK_BRANCHES;

use super::{carry_command, dones, uncarried_by, Done, REFS};
use crate::builder_tree::{Env, Pool};

/// What `make builder-trees` says after the trees: each commit done and not yet carried, the tasks it is kept for and its carry. From
/// phase 2's base (`env.origin`, 461 T22, plan D8) "carried" is asked of `origin/main`, where the lane lands, not of the clone's
/// HEAD: the list is what waits on the lane, and `make lane` says where each stands (no `make carry`: the lane carries).
/// Then the done commits `staging` lacks (465 T12, [`super::off_staging`]).
pub(crate) fn listed(p: &Pool, env: &Env) -> String {
    waiting(p, env) + &super::off_staging(&p.clone)
}

/// [`listed`]'s first part: what waits on its carry, or on the lane.
fn waiting(p: &Pool, env: &Env) -> String {
    let dones = match dones(&p.clone) {
        Ok(d) => d,
        Err(why) => return format!("builder-trees: {why}\n"),
    };
    let mut open: BTreeMap<&str, Vec<&Done>> = BTreeMap::new();
    let rev = if env.origin { "origin/main" } else { "HEAD" };
    for d in uncarried_by(&p.clone, rev, &dones) {
        open.entry(d.sha.as_str()).or_default().push(d);
    }
    if env.origin {
        return lane_listed(&open);
    }
    if open.is_empty() {
        return "builder-trees: no done commit waits on its carry\n".to_owned();
    }
    let mut out = format!(
        "builder-trees: commits done and not yet carried into {} (make builder-done kept each under {REFS} or {TASK_BRANCHES}): {}\n",
        p.clone.display(),
        open.len()
    );
    for (sha, kept) in open {
        let names = names_of(&kept);
        let _ = writeln!(
            out,
            "  {}  {}  {}\n    {}",
            sha.get(..10).unwrap_or(sha),
            names.join(", "),
            kept[0].subject(),
            carry_command(p, sha)
        );
    }
    out
}

/// [`listed`] from phase 2's base: the done commits `origin/main` does not hold yet, which wait on the lane.
fn lane_listed(open: &BTreeMap<&str, Vec<&Done>>) -> String {
    if open.is_empty() {
        return "builder-trees: no done commit waits on the lane (origin/main holds every one)\n"
            .to_owned();
    }
    let mut out = format!(
        "builder-trees: commits done and not yet on origin/main, waiting on the lane (make builder-done kept each under {REFS} or {TASK_BRANCHES}; make lane for where each stands): {}\n",
        open.len()
    );
    for (sha, kept) in open {
        let names = names_of(&kept);
        let _ = writeln!(
            out,
            "  {}  {}  {}",
            sha.get(..10).unwrap_or(sha),
            names.join(", "),
            kept[0].subject()
        );
    }
    out
}

/// The done-ref names a commit is kept for, each once in their order: a done ref and a task branch may both stand for a task
/// (463 T151).
fn names_of(kept: &[&Done]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for d in kept {
        if !names.contains(&d.name) {
            names.push(d.name.clone());
        }
    }
    names
}

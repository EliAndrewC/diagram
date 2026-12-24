// What `make builder-trees` says of the done commits not yet carried.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use l7r_lane_facts::ref_names::TASK_BRANCHES;

use super::{carry_command, dones, uncarried_by, Done, REFS};
use crate::builder_tree::{Env, Pool};

// What `make builder-trees` says after the trees: each commit done and not yet carried, the tasks it is kept for and its carry.
// Where the lane lands the hand-ins (`env.origin`: `hand-in-base` is `origin` or `staged`), "carried" is asked of `develop` (`l7r_base::work_base`) and
// not of the clone's HEAD, and no carry is named, because the lane carries; `make lane` says where each stands. Then the done
// commits `staging` lacks ([`super::off_staging`]).
#[must_use]
pub fn listed(p: &Pool, env: &Env) -> String {
    waiting(p, env) + &super::off_staging(&p.clone)
}

// [`listed`]'s first part: what waits on its carry, or on the lane.
fn waiting(p: &Pool, env: &Env) -> String {
    let dones = match dones(&p.clone) {
        Ok(d) => d,
        Err(why) => return format!("builder-trees: {why}\n"),
    };
    let mut open: BTreeMap<&str, Vec<&Done>> = BTreeMap::new();
    let landed = l7r_base::work_base::of(&p.clone);
    let rev = if env.origin { landed } else { "HEAD" };
    for d in uncarried_by(&p.clone, rev, &dones) {
        open.entry(d.sha.as_str()).or_default().push(d);
    }
    if env.origin {
        return lane_listed(&open, l7r_base::work_base::word(landed));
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

// [`waiting`] where the lane lands the hand-ins: the done commits `on` does not hold yet, which wait on the lane.
fn lane_listed(open: &BTreeMap<&str, Vec<&Done>>, on: &str) -> String {
    if open.is_empty() {
        return format!("builder-trees: no done commit waits on the lane ({on} holds every one)\n");
    }
    let mut out = format!(
        "builder-trees: commits done and not yet on {on}, waiting on the lane (make builder-done kept each under {REFS} or {TASK_BRANCHES}; make lane for where each stands): {}\n",
        open.len()
    );
    for (sha, kept) in open {
        let names = names_of(kept);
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

// The names a commit is kept for, each once in their order: a done ref and a task branch may both stand for one task.
fn names_of(kept: &[&Done]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for d in kept {
        if !names.contains(&d.name) {
            names.push(d.name.clone());
        }
    }
    names
}

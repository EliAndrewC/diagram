//! THE SWITCH (feature 464 T05, moved from 461 T142; 461 plan D24, FR-012): the two bases set together, one command each way.
//!
//! `make tiers-staged REASON=` (`l7r-gate lane tiers staged --why <reason>`, [`staged`]) sets `hand-in-base` to `staged` and
//! `start-base` to `develop`, in that order (the set refuses `start-base` develop beside `hand-in-base` origin,
//! `l7r_shared::tiers`'s `clash`), and `make tiers-staged` commits the record once: one commit of the switch record. It is
//! REFUSED, nothing written, unless every ground of D24 stands, and every ground that does not is named at once, each with its
//! fix ([`blockers`]): both branches exist and hold `origin/main` as the clone last fetched it (`make tiers-init` makes them; the
//! correctness tier takes main into `staging` and moves `develop` on green), the tier's tree is in the pool, and both runners
//! can start - the lane's tree in the pool with its launcher, and no hold standing (`make lane-hold` refuses the lane's start).
//! Whether the runner's PROGRAM builds is not asked: that is a build of the lane's tree, minutes where it is cold, and the start
//! the switch names says it where it fails.
//!
//! `make tiers-origin REASON=` ([`origin`]) sets `start-base` to `origin`, then `hand-in-base` to `origin`; it refuses nothing of
//! the branches or the runners (D24: "refuses nothing"). What `staging` and `develop` hold still reaches main, but not through the
//! develop-to-main snapshot: at `origin` the lane batches every hand-in still waiting by its done ref, a staged one the correctness
//! tier has not yet run among them, and the correctness tier then takes main into `staging` and moves `develop` until all three
//! hold the same hand-ins (`runner/run/tests/switch.rs`, the way back end to end).
//!
//! A RECORD ALREADY PART-WAY is met as it stands: a knob that already has its value is left alone and said to be, and only the
//! other is set (the live clone's record read `hand-in-base` staged, set by hand 2026-11-28, while `start-base` was still `origin`).
//! A record with both already set is refused: nothing to write, and nothing for `make` to commit.
//!
//! Exit 0, every knob that needed it set and logged; 1 where something was written and something else was not (a later set, or a
//! `knob` line of the lane's log) - the record as it then stands is said, and committed; 2 where nothing was written (a first set
//! that failed among them, so `make` has nothing to commit).

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_shared::builder_pool;
use l7r_shared::layout::Layout;
use l7r_shared::tiers::{self, By, HAND_IN_BASE, START_BASE};

use super::{changed, in_clone, logged, reply, user};
use crate::lane::git;
use crate::runner;

/// `staging`, as a line names it.
const STAGING: &str = "staging";
/// `develop`, as a line names it.
const DEVELOP: &str = "develop";
/// Main as the clone last fetched it.
const MAIN: &str = "origin/main";

/// The commit `name` names in the repository of `common`, none where it names nothing.
fn tip(common: &Path, name: &str) -> Option<String> {
    git(
        common,
        &["rev-parse", "-q", "--verify", &format!("{name}^{{commit}}")],
    )
    .map(|s| s.trim().to_owned())
}

/// A sha's first ten characters.
fn short(sha: &str) -> &str {
    sha.get(..10).unwrap_or(sha)
}

/// EVERY GROUND OF D24 THAT DOES NOT STAND under `common`, one line each with its fix; empty where the staged switch may run.
#[must_use]
pub fn blockers(common: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let main = tip(common, MAIN);
    if main.is_none() {
        out.push(format!(
            "{MAIN} names no commit - git fetch origin in the coordinator's tree, {}",
            Layout::from_common(common).coordinator().display()
        ));
    }
    for name in [STAGING, DEVELOP] {
        let Some(at) = tip(common, &format!("refs/heads/{name}")) else {
            out.push(format!("there is no {name} branch - make tiers-init"));
            continue;
        };
        let Some(main) = &main else { continue };
        if git(common, &["merge-base", "--is-ancestor", main, &at]).is_none() {
            let fix = if name == STAGING {
                "the correctness tier takes main into staging at its next poll (make lane-start)"
            } else {
                "develop moves when the correctness tier runs staging green (make lane-start; make lane shows it)"
            };
            out.push(format!(
                "{name} at {} does not hold {MAIN} {} - {fix}, then this again",
                short(&at),
                short(main)
            ));
        }
    }
    let trees = builder_pool::read_all(common);
    // where each tool's tree is made: the layout resolver's word (463 T053), `<clone>-check` and `<clone>-land` today
    let layout = Layout::from_common(common);
    if !trees.iter().any(|t| t.check() && t.tree.is_dir()) {
        out.push(format!("the correctness tier's tree is not in the pool - scripts/gates/l7r-gate.sh builder-tree check, in the coordinator's tree, {}, makes it at {} (its build cache cold that first time)", layout.coordinator().display(), layout.role_tree(builder_pool::CHECK).display()));
    }
    let launcher = format!("scripts/gates/{}", runner::LAUNCHER);
    if !trees
        .iter()
        .any(|t| t.lane() && t.tree.join(&launcher).is_file())
    {
        out.push(format!("the lane's tree is not in the pool with its launcher, so its runner cannot start - make builder-tree-adopt TREE={}", layout.role_tree("land").display()));
    }
    if let Some(h) = crate::hold::standing(common) {
        out.push(format!(
            "a hold stands on the lane ({}), so its runner cannot start - make lane-release once the hand landing is done",
            h.said(crate::hold::now())
        ));
    }
    out
}

/// `make tiers-staged REASON=` from `cwd` at `now` (the module's doc).
#[must_use]
pub fn staged(common: &Path, cwd: &Path, why: &str, now: &str) -> Reply {
    switch(
        common,
        cwd,
        why,
        now,
        &[(HAND_IN_BASE, "staged"), (START_BASE, DEVELOP)],
    )
}

/// `make tiers-origin REASON=` from `cwd` at `now` (the module's doc).
#[must_use]
pub fn origin(common: &Path, cwd: &Path, why: &str, now: &str) -> Reply {
    switch(
        common,
        cwd,
        why,
        now,
        &[(START_BASE, "origin"), (HAND_IN_BASE, "origin")],
    )
}

fn refused(why: &str) -> Reply {
    reply(
        String::new(),
        format!("tiers: refused - nothing written: {why}\n"),
        2,
    )
}

/// The two knobs set to `to`, in its order; the staged direction asks [`blockers`] first.
fn switch(common: &Path, cwd: &Path, why: &str, now: &str, to: &[(&str, &str)]) -> Reply {
    let clone = match in_clone(common, cwd) {
        Ok(clone) => clone,
        Err(why) => return refused(&why),
    };
    if why.trim().is_empty() {
        return refused(
            "a reason is required (REASON=...) - a reason someone will READ is a decision you have to defend",
        );
    }
    let toward = if to[0].1 == "staged" {
        "staged"
    } else {
        "origin"
    };
    if toward == "staged" {
        let blocked = blockers(common);
        if !blocked.is_empty() {
            let mut said = format!(
                "tiers: refused - nothing written: the switch to staged waits on {} ground{} (461 plan D24):\n",
                blocked.len(),
                if blocked.len() == 1 { "" } else { "s" }
            );
            for b in &blocked {
                let _ = writeln!(said, "  - {b}");
            }
            return reply(String::new(), said, 2);
        }
    }
    let mut out = String::new();
    let mut owed = Vec::new();
    for &(knob, value) in to {
        match tiers::value(&clone, knob) {
            Ok(stands) if stands == value => {
                let _ = writeln!(out, "tiers: {knob} is {value} already - left as it is");
            }
            Ok(_) => owed.push((knob, value)),
            Err(e) => return refused(&e),
        }
    }
    if owed.is_empty() {
        return refused(&format!(
            "both bases are {toward} already ({}, {})",
            to[0].0, to[1].0
        ));
    }
    let user_name = user(cwd);
    let by = By {
        why,
        who: &user_name,
        utc: now,
    };
    let mut err = String::new();
    let mut wrote = 0;
    for (knob, value) in owed {
        match tiers::set(&clone, knob, value, by) {
            Ok(done) => {
                wrote += 1;
                out.push_str(&changed(&done));
                if let Err(e) = logged(common, now, &done, by) {
                    err.push_str(&e);
                }
            }
            Err(e) => {
                let _ = writeln!(err, "tiers: {knob} was not set to {value}: {e}");
                break;
            }
        }
    }
    let _ = writeln!(out, "{}", tiers::describe(&clone));
    out.push_str(&after(common, toward));
    let code = match (wrote, err.is_empty()) {
        (0, _) => 2,
        (_, true) => 0,
        _ => 1,
    };
    reply(out, err, code)
}

/// What the switch leaves to run, said after it: the runners to start, and on the way back what drains.
fn after(common: &Path, toward: &str) -> String {
    let mut out = String::new();
    if toward == "origin" {
        out.push_str("tiers: staging and develop stand; both tiers keep running until staging, develop and main hold the same hand-ins, and new handouts start at origin/main\n");
    }
    let down: Vec<&str> = [
        ("the lane's", runner::holder(common)),
        ("the correctness tier's", runner::check::holder(common)),
    ]
    .iter()
    .filter(|(_, pid)| pid.is_none())
    .map(|(name, _)| *name)
    .collect();
    if !down.is_empty() {
        let _ = writeln!(
            out,
            "tiers: {} runner{} not running - make lane-start",
            down.join(" and "),
            if down.len() == 1 { " is" } else { "s are" }
        );
    }
    out
}

#[cfg(test)]
mod tests;

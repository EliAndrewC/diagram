//! A BUILD HALF'S HAND-IN NEVER WAITS SILENTLY (feature 465 T12). A build half's commit is kept off `staging` at its done ref until
//! its closing half hands in (461 T133, the land crate's `hand_in/staged.rs`); on 2026-11-30/12-01 461 T236 (1a0adc863f) and T248
//! (ef56e44934) were briefed `build-half`, reported the whole task built ("no closing half needed"), and were told `handed in to the
//! lane` - so no closing half was briefed, and neither commit reached `staging`, `develop` or main while 461 stayed open. Three rules:
//!
//! 1. [`kind`]: a build half whose message says it completes its task - a `Completes:` line, or the words "no closing half" - is a
//!    FIX's hand-in: its base `staging`'s tip, `staging` moved to it, its `done` line's base `staged`. Taken over refusing the claim
//!    (the coordinator's other road, 2026-12-01): the builder that built the whole task has the context to stand by it, and the
//!    tier review reads its Decisions list as it reads a fix's; a refusal would send a fresh closing half to re-read work already
//!    done. A measurement's `Completes:` line is its own rule (464 T69) and keeps its kind.
//! 2. [`lane_line`]: any other build half is told, where a hand-in's `handed in to the lane` stood, that its commit is NOT on
//!    `staging` and waits on its closing half, with that brief's command.
//! 3. [`off_staging`]: THE CHECK - every done ref whose commit neither `staging` nor `origin/main` holds (by the carried rule,
//!    `held_by`), each named with what it waits on: a build half's closing half; a lane fix-up or repair (its `done` line's
//!    `repair_of`, its base not `staged`) its batch, which carries it onto `staging` at its end (the lane's `fixup` `ended`); for any
//!    other, LOST WORK and the carry that puts it on `staging`. Said by every `make builder-done` and by `make builder-trees`; nothing
//!    where `staging` does not exist (the `origin` setting, where the lane lands from the done refs themselves). WHY the repair's own
//!    line (465 T16, lane-53's finding f90): r88's fix-up 05e00b3437 stood on neither branch while lane-50 ran (05:23-05:53Z
//!    2026-12-01), and LOST WORK would have ordered a carry duplicating the lane's own; a repair handed in to `staging` (`base`
//!    `staged`) that `staging` lacks is still lost work.

use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

use super::{dones, held_by};

/// The branch a staged hand-in moves (the land crate's `branches::STAGING`, which this crate cannot name: land builds on it).
const STAGING: &str = "refs/heads/staging";
/// The kind a build half's brief names.
const BUILD_HALF: &str = "build-half";

/// Whether MSG's `body` says the hand-in completes its task (rule 1).
fn whole(body: &str) -> bool {
    body.lines()
        .any(|l| l.trim_start().starts_with("Completes:"))
        || body.to_lowercase().contains("no closing half")
}

/// The kind a hand-in is read as (rule 1): the brief's, but a build half claiming its whole task a fix.
pub(super) fn kind(kind: Option<String>, body: &str) -> Option<String> {
    match kind {
        Some(k) if k == BUILD_HALF && whole(body) => Some("fix".to_owned()),
        k => k,
    }
}

/// The closing half's brief for `feature`'s `tasks`.
fn closing(feature: &str, tasks: &str) -> String {
    format!("make builder-brief T={tasks} F={feature} KIND=closing-half")
}

/// The line where `handed in to the lane` stands (rule 2): a build half's (`base` `start`) says it waits off `staging`.
pub(super) fn lane_line(base: Option<&str>, feature: &str, tasks: &[String]) -> String {
    if base == Some("start") {
        return format!("NOT on {STAGING}: a build half's commit waits on its closing half - {} - nothing reaches the lane until that hand-in; a build half that built the whole task says so in MSG (a Completes: line) and hands in again\n", closing(feature, &tasks.join(",")));
    }
    "handed in to the lane (make lane for its place)\n".to_owned()
}

/// Each done commit's `done` lines on the pool's log, under the git common directory the layout resolver reads from `clone`'s files
/// (463 T064: in either shape; none where no repository stands above it).
fn done_lines(clone: &Path) -> Vec<Value> {
    let log = l7r_shared::layout::common_dir(clone).map(|c| c.join(l7r_shared::builder_queue::LOG));
    log.map(|l| l7r_shared::lane_log::lines_of(&l))
        .unwrap_or_default()
        .into_iter()
        .filter(|l: &Value| l["event"] == "done")
        .collect()
}

/// THE CHECK (rule 3): the done refs whose commit `staging` and `origin/main` both lack, one line each; "" where none, or where
/// `staging` does not exist.
#[must_use]
pub fn off_staging(clone: &Path) -> String {
    let at = super::git(clone, &["rev-parse", "-q", "--verify", STAGING]).1;
    if at.trim().is_empty() {
        return String::new();
    }
    let all = dones(clone);
    let shas: Vec<String> = all.iter().map(|d| d.sha.clone()).collect();
    let mut held = held_by(clone, STAGING, &shas);
    held.extend(held_by(clone, "origin/main", &shas));
    let off: Vec<_> = all.iter().filter(|d| !held.contains(&d.sha)).collect();
    if off.is_empty() {
        return String::new();
    }
    let lines = done_lines(clone);
    let mut out = format!(
        "builder-done: {} done commit(s) {STAGING} does not hold:\n",
        off.len()
    );
    for d in off {
        let last = lines.iter().rev().find(|l| l["commit"] == d.sha.as_str());
        let field = |k: &str| last.and_then(|l| l[k].as_str());
        let base = field("base");
        let (feature, task) = d.name.rsplit_once('-').unwrap_or((&d.name, ""));
        let short = d.sha.get(..10).unwrap_or(&d.sha);
        let _ = if base == Some("start") {
            writeln!(
                out,
                "  refs/l7r/done/{} {short} (a build half) - waits on its closing half: {}",
                d.name,
                closing(feature, task)
            )
        } else if let Some(r) = field("repair_of").filter(|_| base != Some("staged")) {
            writeln!(
                out,
                "  refs/l7r/done/{} {short} (the lane's repair {r}) - waits on its batch, which carries it: make lane",
                d.name
            )
        } else {
            writeln!(out, "  refs/l7r/done/{} {short} - NEVER REACHED STAGING (lost work): make carry COMMIT={} in a tree at staging, then make file-staged", d.name, d.sha)
        };
    }
    out
}

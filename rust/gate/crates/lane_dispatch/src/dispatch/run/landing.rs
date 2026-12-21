// THE RUN LIST LANDED (the parent module's doc, `super`): each run list seen, its landing said once a branch - moved out of
// `run.rs` at the 1,000-line bar (499 T40), as it stood.

use std::path::Path;

use l7r_lane::lane_wake::INFO;
use l7r_lane::pool_hold::run::Run;
use serde_json::{json, Value};

use super::{said, BRANCHES, LANDED, LISTED, WHY};
use crate::{log, moves};

// The names of `run`: its listed tasks, then the follow-ups joined.
fn names(run: &Run) -> Vec<String> {
    run.tasks.iter().chain(&run.joined).cloned().collect()
}

// The listed tasks `names` (follow-ups joined included) by feature: `477 T416` read as (`477`, `T416`); a repair's id skipped.
fn by_feature(names: &[String]) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let tasks = names
        .iter()
        .filter_map(|n| n.split_once(' '))
        .filter(|(_, t)| t.starts_with('T') && !t.contains(' '));
    for (f, t) in tasks {
        match out.iter_mut().find(|(k, _)| k == f) {
            Some((_, ts)) if !ts.iter().any(|x| x == t) => ts.push(t.to_owned()),
            Some(_) => {}
            None => out.push((f.to_owned(), vec![t.to_owned()])),
        }
    }
    out
}

// The ids ticked in feature `feature`'s `specs/<feature>-*` files (its tasks.md, its parts and its archive) on `branch` under
// `common`: one `git grep`, as `l7r_lane::wait_for` reads a line there; none where git cannot run.
fn ticked_ids(common: &Path, branch: &str, feature: &str) -> Vec<String> {
    // either layout (498 T03)
    let specs = l7r_gate_core::spec_dir::pathspecs_of(feature);
    let out = std::process::Command::new("git")
        .arg("--git-dir")
        .arg(common)
        .args([
            "grep",
            "-h",
            "-o",
            "-E",
            r"^- \[[xX]\] T[^ ]+",
            branch,
            "--",
        ])
        .args(&specs)
        .output();
    let Ok(out) = out else { return Vec::new() };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.split_once(']').map(|(_, id)| id.trim().to_owned()))
        .collect()
}

// Whether every task of `tasks` of feature `feature` has its box ticked on `branch` under `common` ([`ticked_ids`]).
#[must_use]
pub fn ticked_on(common: &Path, branch: &str, feature: &str, tasks: &[String]) -> bool {
    let ids = ticked_ids(common, branch, feature);
    tasks.iter().all(|t| ids.contains(t))
}

// EVERY RUN LIST SEEN (477 T468): each run list's names by its `utc`, in the order first seen - each [`LISTED`] move of the
// lane's `lines`, its last names standing for its list - and `standing`'s own names over them.
#[must_use]
pub fn lists(lines: &[Value], standing: Option<&Run>) -> Vec<(String, Vec<String>)> {
    let recorded = lines
        .iter()
        .filter(|l| l["event"] == moves::MOVE && l["move"] == LISTED)
        .map(|l| {
            let words = l["tasks"].as_array().into_iter().flatten();
            let names = words.filter_map(|t| t.as_str().map(str::to_owned));
            (
                l["run"].as_str().unwrap_or_default().to_owned(),
                names.collect(),
            )
        });
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for (utc, names) in recorded.chain(standing.map(|r| (r.utc.clone(), names(r)))) {
        match out.iter_mut().find(|(u, _)| *u == utc) {
            Some(slot) => slot.1 = names,
            None => out.push((utc, names)),
        }
    }
    out
}

// THE RUN LIST LANDED (the module's doc): once a branch of [`BRANCHES`] and a run list (its `utc`), where every listed task is
// ticked there, one `owed` line - waking only for the standing list on `develop`, else written `info` (477 T546) - and a
// [`LANDED`] move at `now`; the lines written. EVERY LIST SEEN IS OWED ITS LANDING (477 T468): the standing list's names are recorded, a [`LISTED`] move, where the lane's log does not hold them as they stand,
// and each list so recorded ([`lists`]) is said as it lands, set again or cleared since or not - each feature's ticks read once
// a branch ([`ticked_ids`]), however many lists wait. WHY: `landed` read the standing list alone, so the list of
// 2026-12-13T04:52:52Z (19 tasks), set again at 09:02:53Z with 17 settled, never had its `run-landed` line (477 T459's record).
#[must_use]
pub fn landed(common: &Path, now: &str) -> Vec<Value> {
    let standing = l7r_lane::pool_hold::run::read(common);
    let lines = log::read(common);
    if let Some(r) = &standing {
        let held = lists(&lines, None).contains(&(r.utc.clone(), names(r)));
        let mv = json!({"move": LISTED, "run": r.utc, "tasks": names(r)});
        let _ = held || log::append(common, now, moves::MOVE, &mv).is_ok();
    }
    let mut ticks: Vec<((&str, String), Vec<String>)> = Vec::new();
    let mut made = Vec::new();
    for (utc, names) in lists(&lines, standing.as_ref()) {
        let groups = by_feature(&names);
        for branch in BRANCHES {
            let said_before = lines.iter().any(|l| {
                l["event"] == moves::MOVE
                    && l["move"] == LANDED
                    && l["run"] == utc.as_str()
                    && l["on"] == branch
            });
            if groups.is_empty() || said_before {
                continue;
            }
            let settled = groups.iter().all(|(f, ts)| {
                let key = (branch, f.clone());
                let at = ticks.iter().position(|(k, _)| *k == key);
                let at = at.unwrap_or_else(|| {
                    ticks.push((key, ticked_ids(common, branch, f)));
                    ticks.len() - 1
                });
                ts.iter().all(|t| ticks[at].1.contains(t))
            });
            if !settled {
                continue;
            }
            let n: usize = groups.iter().map(|(_, ts)| ts.len()).sum();
            let line = if standing.as_ref().is_some_and(|r| r.utc == utc) {
                format!("lane: the run list set {utc} is ticked whole on {branch} ({n} tasks) - make pool-run lists it; a new list, CLEAR=1 or make pool-resume ends it")
            } else {
                format!("lane: the run list set {utc} (set again since) is ticked whole on {branch} ({n} tasks)")
            };
            let mut owed = json!({"why": WHY, "line": line, "on": branch});
            // 477 T546: only the standing list's first landing (develop, `BRANCHES[0]`) asks the session for its next list; a list
            // set again since, or its landing again on `origin/main`, asks nothing - written `info`, no wake
            if !(standing.as_ref().is_some_and(|r| r.utc == utc) && branch == BRANCHES[0]) {
                owed[INFO] = json!(true);
            }
            let mv = json!({"move": LANDED, "run": utc, "on": branch, "tasks": n});
            made.extend(said(common, now, &owed, &mv));
        }
    }
    made
}

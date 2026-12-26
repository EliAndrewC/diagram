// THE RUN LIST LANDED: for each run list a sweep has seen, the line that says all its tasks are ticked, once a branch.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use l7r_lane::lane_wake::INFO;
use l7r_lane::pool_hold::run::Run;
use l7r_records::features::{lookup, task_view};
use serde_json::{json, Value};

use super::{said, BRANCHES, LANDED, LISTED, WHY};
use crate::{log, moves};

// The names of `run`: its listed tasks, then the follow-ups that joined it.
fn names(run: &Run) -> Vec<String> {
    run.tasks.iter().chain(&run.joined).cloned().collect()
}

// The listed tasks `names` (joined follow-ups included) by feature: `477 T416` is read as (`477`, `T416`). A repair's id is
// skipped, since it has no box to tick.
fn by_feature(names: &[String]) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let tasks = names
        .iter()
        .filter_map(|n| n.split_once(' '))
        .filter(|(_, t)| t.starts_with(['T', 'S']) && !t.contains(' '));
    for (f, t) in tasks {
        match out.iter_mut().find(|(k, _)| k == f) {
            Some((_, ts)) if !ts.iter().any(|x| x == t) => ts.push(t.to_owned()),
            Some(_) => {}
            None => out.push((f.to_owned(), vec![t.to_owned()])),
        }
    }
    out
}

// The ids ticked in feature `feature`'s `specs/open/features/<feature>-*` files (its tasks.md, its parts and its archive) on `branch` under
// `common`, by one `git grep`, and those of its finished tasks with a file of their own ([`filed`]); none where git cannot run.
fn ticked_ids(common: &Path, branch: &str, feature: &str) -> Vec<String> {
    // the feature's directory in either layout of `specs/`
    let specs = l7r_gate_core::spec_dir::pathspecs_of(feature);
    let mut ask = std::process::Command::new("git");
    ask.arg("--git-dir").arg(common);
    ask.args(["grep", "-h", "-o", "-E", r"^- \[[xX]\] T[^ ]+"]);
    ask.args([branch, "--"]).args(&specs);
    let out = l7r_gate_core::spawn::output(&mut ask);
    let Ok(out) = out else { return Vec::new() };
    let mut ids = filed(common, branch, feature);
    let lines = String::from_utf8_lossy(&out.stdout);
    let boxes = lines.lines().filter_map(|l| l.split_once(']'));
    ids.extend(boxes.map(|(_, id)| id.trim().to_owned()));
    ids
}

// The ids of the finished tasks of feature `feature` that have a file of their own on `branch`; the standalone ones, for their key.
fn filed(common: &Path, branch: &str, feature: &str) -> Vec<String> {
    let Ok(home) = lookup::feature(lookup::At::Rev(common, branch), feature) else {
        return Vec::new();
    };
    let files = task_view::of_named(common, branch, &home.name);
    let done = files.iter().filter(|f| !f.open);
    done.map(|f| task_view::own_id(f).to_owned()).collect()
}

// The ids ticked ([`ticked_ids`]) by branch and feature, as the branches stood at `tips`: kept from one sweep to the next, since lists set
// again before they landed are asked of at every one, and read again once either branch moves.
#[derive(Default)]
struct Ticks {
    tips: String,
    read: BTreeMap<(&'static str, String), Vec<String>>,
}

thread_local! {
    // The last sweep's ticks on this thread.
    // PROCESS: NONE - a cache, no process decision behind it
    static KEPT: RefCell<Ticks> = RefCell::default();
}

impl Ticks {
    // The kept ticks where [`BRANCHES`] under `common` stand as they did, else none read yet. A branch made later moves the
    // tips, as one that moves does.
    fn take(common: &Path) -> Self {
        let mut ask = std::process::Command::new("git");
        ask.arg("--git-dir").arg(common);
        ask.args(["for-each-ref", "--format=%(refname) %(objectname)"]);
        ask.args(["refs/heads/develop", "refs/remotes/origin/main"]);
        let out = l7r_gate_core::spawn::output(&mut ask);
        let refs = out.map(|o| o.stdout).unwrap_or_default();
        let tips = format!("{} {}", common.display(), String::from_utf8_lossy(&refs));
        let mut kept = KEPT.take();
        if kept.tips == tips {
            // none ticked may be a read that failed: it is asked again
            kept.read.retain(|_, ids| !ids.is_empty());
            return kept;
        }
        Self {
            tips,
            ..Self::default()
        }
    }

    fn of(&mut self, common: &Path, branch: &'static str, feature: &str) -> &[String] {
        self.read
            .entry((branch, feature.to_owned()))
            .or_insert_with(|| ticked_ids(common, branch, feature))
    }
}

// Whether every task of `tasks` of feature `feature` has its box ticked on `branch` under `common` ([`ticked_ids`]).
#[must_use]
pub fn ticked_on(common: &Path, branch: &str, feature: &str, tasks: &[String]) -> bool {
    let ids = ticked_ids(common, branch, feature);
    tasks.iter().all(|t| ids.contains(t))
}

// Every run list seen: its names by its `utc`, in the order first seen. They come from the [`LISTED`] moves of the lane's
// `lines`, a list's last such move standing for it, and then from `standing`, whose own names replace what was recorded.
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

// For each run list seen and each branch of [`BRANCHES`], where every listed task is ticked there: one `owed` line and one
// [`LANDED`] move, written at `now` and never again for that list and branch. Only the standing list's landing on `develop` wakes
// the session. The lines written are returned.
//
// A list set again before its last task lands would lose its landing if the standing list alone were read. So the standing list's
// names are recorded in a [`LISTED`] move whenever the lane's log does not hold them as they stand, and every list so recorded
// ([`lists`]) is said as it lands, even if it was set again or cleared since. Each feature's ticks are read once a branch
// ([`ticked_ids`]), however many lists wait on them.
#[must_use]
pub fn landed(common: &Path, now: &str) -> Vec<Value> {
    let standing = l7r_lane::pool_hold::run::read(common);
    let lines = log::read(common);
    if let Some(r) = &standing {
        let held = lists(&lines, None).contains(&(r.utc.clone(), names(r)));
        let mv = json!({"move": LISTED, "run": r.utc, "tasks": names(r)});
        let _ = held || log::append(common, now, moves::MOVE, &mv).is_ok();
    }
    let said_before: HashSet<(&str, &str)> = lines
        .iter()
        .filter(|l| l["event"] == moves::MOVE && l["move"] == LANDED)
        .filter_map(|l| Some((l["run"].as_str()?, l["on"].as_str()?)))
        .collect();
    let mut ticks = Ticks::take(common);
    let mut made = Vec::new();
    for (utc, names) in lists(&lines, standing.as_ref()) {
        let groups = by_feature(&names);
        for branch in BRANCHES {
            if groups.is_empty() || said_before.contains(&(utc.as_str(), branch)) {
                continue;
            }
            let settled = groups.iter().all(|(f, ts)| {
                let ids = ticks.of(common, branch, f);
                ts.iter().all(|t| ids.contains(t))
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
            // only the standing list's first landing (develop, `BRANCHES[0]`) asks the session for its next list; the others ask
            // nothing, so they are written `info` and wake no one
            if !(standing.as_ref().is_some_and(|r| r.utc == utc) && branch == BRANCHES[0]) {
                owed[INFO] = json!(true);
            }
            let mv = json!({"move": LANDED, "run": utc, "on": branch, "tasks": n});
            made.extend(said(common, now, &owed, &mv));
        }
    }
    KEPT.set(ticks);
    made
}

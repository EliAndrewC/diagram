// THE PRIORITY'S NAMES KEPT TRUE. The priority's list and the GM's marks name their tasks, and a name outlives its task's box: a task
// moves to another id, or a filing is dropped with the tree that held it. Nothing can start such a name, and it fills one of the first
// places. So each [`EVERY_S`] every name the ranking offers no work of is looked up ([`fate`]), whatever reason the ranking gives: a hold
// or a note can go on naming a task that has moved. One that moved takes its new id, one that is closed comes off, and one found nowhere
// at two looks running comes off. Each change is told in a line that wakes no one.
//
// A MARK FOUND NOWHERE is the GM's order with its work lost, so the session is told of it ([`GONE`]), and the mark stays on until the
// watchdog's log holds that wake.
//
// Two looks, since a task just filed is on its way from its tree to a branch. A read that fails is no proof of anything: the name stays.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use karo_lane::pool_hold::{named, run};
use karo_queue::builder_queue::policy::{self, run::left_out};
use karo_records::features::lookup::{self, At, Missed};
use karo_text::names::{key_of, STAGING, STANDALONE};
use serde_json::{json, Value};

use crate::watchdog::{stall::said, Finding};

// How long between two looks (GUESS, a knob): long enough for a filing's hand-in, and short beside the hour a priority may stand.
// PROCESS: COORDINATOR_KEPT_AWAKE.watchdog_idle_wake
pub const EVERY_S: f64 = 600.0;

// The finding's kind, in the watchdog's log.
pub const GONE: &str = "priority-gone";

// What the last look left ([`Look`]), in the lane's directory.
pub const FILE: &str = "priority-gone.json";

// The refs a box may stand on before `staging` has it: the task branches, the hand-ins waiting, and the work kept from a freed tree.
const REFS: [&str; 4] = [
    "refs/heads/task",
    "refs/karo/hand-in",
    "refs/karo/hand-in-work",
    "refs/karo/keep",
];

// What became of a listed name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fate {
    // Its box is open under this name, or nothing is known.
    Stands,
    // It is open under another name now.
    Moved(String),
    Closed,
    Nowhere,
}

// What the last look left: when it was, the names it found nowhere, and the marks found so at two looks.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Look {
    at: Option<f64>,
    nowhere: Vec<String>,
    lost: BTreeSet<String>,
}

// The list and the marks under `common` kept true at `now` (`utc` its stamp): the lines that tell what changed, where a look was due, and a
// finding for each mark whose task is lost that no wake of the watchdog's log `log` has told. A list that cannot be written is left for
// the next look.
pub fn swept(common: &Path, log: &[Value], now: f64, utc: &str) -> (Vec<String>, Vec<Finding>) {
    let file = karo_text::names::lane_dir(common).join(FILE);
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let mut look: Look = serde_json::from_str(&text).unwrap_or_default();
    let due = look
        .at
        .is_none_or(|at| !(0.0..EVERY_S).contains(&(now - at)));
    let lines = if due {
        looked(common, &mut look, now, utc)
    } else {
        Vec::new()
    };
    let lost = lost(common, &mut look, log);
    // a look that is not kept is made again at the next check, and takes nothing off too early
    let kept = serde_json::to_string(&look).unwrap_or_default();
    if kept != text {
        let _ = std::fs::write(&file, kept);
    }
    (lines, lost)
}

// One look at `now`: each name looked up and turned, `look` carried on; a line for each change.
fn looked(common: &Path, look: &mut Look, now: f64, utc: &str) -> Vec<String> {
    let missed = std::mem::take(&mut look.nowhere);
    look.at = Some(now);
    let marks: BTreeSet<String> = named::read(common).into_iter().map(|m| m.name).collect();
    let mut turns: BTreeMap<String, Option<String>> = BTreeMap::new();
    let listed = listed(common);
    let mut told = Vec::new();
    let mut closed = BTreeSet::new();
    look.lost.clear();
    for name in unoffered(common, listed.iter().chain(&marks)) {
        let (to, why) = match fate(common, &name) {
            Fate::Stands => continue,
            Fate::Moved(to) => {
                let why = format!("is {to} now, and is a priority under that name");
                (Some(to), why)
            }
            // its mark stays: the watchdog still asks whether its work reaches `develop`, and reads it no more after
            Fate::Closed if !listed.contains(&name) => continue,
            Fate::Closed => {
                closed.insert(name.clone());
                (
                    None,
                    "is off the priority's list: its box is closed".to_owned(),
                )
            }
            Fate::Nowhere => {
                look.nowhere.push(name.clone());
                if !missed.contains(&name) {
                    continue;
                }
                if marks.contains(&name) {
                    look.lost.insert(name.clone());
                }
                let why = "is off the priority's list: its box is on no branch and in no tree";
                (None, why.to_owned())
            }
        };
        // a mark lost tells itself ([`lost`])
        if !look.lost.contains(&name) {
            told.push(format!("lane: {name} {why}"));
        }
        turns.insert(name, to);
    }
    let turn = |n: &str| {
        turns
            .get(n)
            .map_or_else(|| Some(n.to_owned()), Clone::clone)
    };
    let mark = |n: &str| {
        if look.lost.contains(n) || closed.contains(n) {
            return Some(n.to_owned());
        }
        turn(n)
    };
    let put = run::turned(common, &turn, utc).and_then(|_| named::turned(common, &mark));
    if put.is_err() {
        return Vec::new();
    }
    told
}

// A finding for each mark of `look` whose task is lost; one that the watchdog's log `log` holds a wake of is taken off instead.
fn lost(common: &Path, look: &mut Look, log: &[Value]) -> Vec<Finding> {
    let marks = named::read(common);
    look.lost.retain(|n| marks.iter().any(|m| m.name == *n));
    let mut out = Vec::new();
    for m in marks.iter().filter(|m| look.lost.contains(&m.name)) {
        // the mark's own time, so that a task marked again is told again
        let key = format!("{}@{}", m.name, m.utc);
        if said(log, GONE, &key) {
            let _ = named::clear(common, &m.name);
            continue;
        }
        let line = format!(
            "watchdog: {}, a priority of the GM's (\"{}\"), has a box on no branch and in no tree: its filing was lost or dropped - file it \
             again (make task-add PRIORITY=first), or tell the GM what became of it",
            m.name, m.words
        );
        out.push(Finding {
            kind: GONE,
            line,
            evidence: json!({"task": m.name, "key": key}),
        });
    }
    out
}

// The names on the priority's list under `common`: the run list's own where one stands.
fn listed(common: &Path) -> Vec<String> {
    run::read(common).map_or_else(|| run::standing_priority(common), |r| r.priority)
}

// Those of `names` that the ranking offers no work of: one it offers has its box.
fn unoffered<'a>(common: &Path, names: impl Iterator<Item = &'a String>) -> BTreeSet<String> {
    // a lane repair's id is no task
    let mut names: BTreeSet<String> = names.filter(|n| n.contains(' ')).cloned().collect();
    if !names.is_empty() {
        let ranking = policy::kept::ranked(
            &crate::git::pool_tree(common),
            &karo_lane::lane_wake::Reading::new(common.to_path_buf()),
        );
        names.retain(|n| left_out(&ranking, n).is_some());
    }
    names
}

// What became of `name` (`519 T05`, `standalone S1273`) under `common`. `staging` first, whose task map says where it moved; then every
// worktree, then [`REFS`], then `staging` again: a box goes from a tree to a ref to `staging`, so asked in that order none is missed on its way.
#[must_use]
pub fn fate(common: &Path, name: &str) -> Fate {
    let clone = crate::git::pool_tree(common);
    let (key, id) = name.split_once(' ').unwrap_or_default();
    let word = if key == STANDALONE { id } else { name };
    let staged = || on_staging(&clone, name, word);
    if let Some(found) = staged() {
        return found;
    }
    let Some(trees) = git(&clone, &["worktree", "list", "--porcelain"]) else {
        return Fate::Stands;
    };
    let in_tree = trees
        .lines()
        .filter_map(|l| l.strip_prefix("worktree ").map(Path::new))
        // a worktree whose directory is gone holds nothing
        .filter(|t| t.is_dir())
        .any(|t| !matches!(lookup::task(At::Tree(t), word), Err(Missed::Nowhere(_))));
    if in_tree || on_refs(&clone, key, id) {
        return Fate::Stands;
    }
    staged().unwrap_or(Fate::Nowhere)
}

// What `staging` says of `name`, looked up as `word`; none where it holds no box of it.
fn on_staging(clone: &Path, name: &str, word: &str) -> Option<Fate> {
    match lookup::task(At::Rev(clone, STAGING), word) {
        Ok(t) if !t.open => Some(Fate::Closed),
        Ok(t) => {
            let key = t
                .feature
                .map_or_else(|| STANDALONE.to_owned(), |f| key_of(&f.name));
            let now = format!("{key} {}", t.id);
            Some(if now == name {
                Fate::Stands
            } else {
                Fate::Moved(now)
            })
        }
        Err(Missed::Nowhere(_)) => None,
        Err(_) => Some(Fate::Stands),
    }
}

// Whether a ref of [`REFS`] holds a box of the task `id` of feature `key`, as a line of its lists or a file of its own; so taken too
// where git cannot say.
fn on_refs(clone: &Path, key: &str, id: &str) -> bool {
    let mut list = vec!["for-each-ref", "--format=%(refname)"];
    list.extend(REFS);
    let Some(refs) = git(clone, &list) else {
        return true;
    };
    if refs.trim().is_empty() {
        return false;
    }
    let (box_of, paths) = if key == STANDALONE {
        (
            format!("^id: {id}$"),
            format!("specs/*{STANDALONE}-*/{id}.md"),
        )
    } else {
        (
            format!("^(- \\[.\\] {id} |id: (F{key}\\.)?{id}$)"),
            format!("specs/*{key}-*"),
        )
    };
    let mut args = vec!["grep", "-q", "-E", "-e", box_of.as_str()];
    args.extend(refs.lines());
    args.extend(["--", paths.as_str()]);
    // 0 found, 1 not found, anything else a failure
    code(clone, &args) != Some(1)
}

// git's exit code over `args` in `clone`; none where it did not run.
fn code(clone: &Path, args: &[&str]) -> Option<i32> {
    let mut git = std::process::Command::new("git");
    git.arg("-C").arg(clone).args(args);
    karo_os::spawn::output(&mut git).ok()?.status.code()
}

// What git prints over `args` in `clone`; none where it fails.
fn git(clone: &Path, args: &[&str]) -> Option<String> {
    let mut git = std::process::Command::new("git");
    git.arg("-C").arg(clone).args(args);
    let out = karo_os::spawn::output(&mut git).ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(test)]
mod tests;

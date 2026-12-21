// THE POOL'S LOG AS A HAND-IN READS IT (moved out of `builder_done.rs` by feature 463 T101, which brought that file past its scale
// bar): the tree a done commit was made in, and what the lines since a tree's take say of its hold - its briefs, the entry and kind
// they name, the done commits its handout built on.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{Pool, BUILDS_ON};

// The tree the pool's log says a done commit was made in; the clone where it names none (every worktree shares its objects, so
// the carry finds the commit from any of them).
fn tree_of(p: &Pool, sha: &str) -> PathBuf {
    let log = std::fs::read_to_string(p.common.join("builder-pool.log")).unwrap_or_default();
    log.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|e| e["event"] == "done" && e["commit"] == sha)
        .filter_map(|e| e["tree"].as_str().map(PathBuf::from))
        .next_back()
        .unwrap_or_else(|| p.clone.clone())
}

// The `event` lines the pool's log holds for `tree` since the tree was last taken, made or adopted, oldest first, whatever their
// detail.
fn since_taken(p: &Pool, tree: &Path, event: &str) -> Vec<Value> {
    since(p, tree, event, false)
}

// [`since_taken`], but where `past_grown` a take a repair's grow wrote (`"grown": true`, `builder_tree/grow.rs`) ends no hold:
// a grow keeps the hold it extends (468 T211).
fn since(p: &Pool, tree: &Path, event: &str, past_grown: bool) -> Vec<Value> {
    let log = std::fs::read_to_string(p.common.join("builder-pool.log")).unwrap_or_default();
    let ours: Vec<Value> = log
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|e| e["tree"].as_str() == Some(&*tree.to_string_lossy()))
        .collect();
    let held = |e: &&Value| {
        matches!(e["event"].as_str(), Some("take" | "make" | "adopt"))
            && !(past_grown && e["grown"] == true)
    };
    let from = ours.iter().rposition(|e| held(&e)).unwrap_or(0);
    ours[from..]
        .iter()
        .filter(|e| e["event"] == event)
        .cloned()
        .collect()
}

// The `event` lines the pool's log holds for `tree` and `holder` since the tree was last taken, made or adopted, oldest first.
fn since_held(p: &Pool, tree: &Path, holder: &str, event: &str) -> Vec<Value> {
    let mut lines = since_taken(p, tree, event);
    lines.retain(|e| e["detail"] == holder);
    lines
}

// THE TASKS ALREADY HANDED IN FROM `tree`'s HOLD (468 T202): those its `done` lines since the take name (a done line's detail,
// `<feature> <task>[,<task>...]`). A repair's builder hands in a subset of its tasks and keeps the tree for the rest, so a hold
// can outlive a done line; every other done releases its tree, the next take starting the count again. A grow's take (468 T211) is
// no new hold: the count reads past it, so a task handed in before the grow stays handed in.
#[must_use]
pub fn handed(p: &Pool, tree: &Path) -> Vec<String> {
    since(p, tree, "done", true)
        .iter()
        .filter_map(|e| {
            e["detail"]
                .as_str()?
                .split_once(' ')
                .map(|(_, t)| t.to_owned())
        })
        .flat_map(|t| t.split(',').map(str::to_owned).collect::<Vec<_>>())
        .collect()
}

// The `brief` lines of `tree`'s hold by `holder` ([`since_held`]).
#[must_use]
pub fn briefs(p: &Pool, tree: &Path, holder: &str) -> Vec<Value> {
    since_held(p, tree, holder, "brief")
}

// The done commits `tree`'s handout to `holder` applied onto its base uncommitted (461 T09, a `builds-on` line each): the work
// this hold's commit holds, so its done supersedes their refs.
#[must_use]
pub fn built_on(p: &Pool, tree: &Path, holder: &str) -> Vec<String> {
    since_held(p, tree, holder, BUILDS_ON)
        .iter()
        .filter_map(|e| e["commit"].as_str().map(str::to_owned))
        .collect()
}

// THE QUEUE ENTRY THE TREE'S BUILDER SERVED (451 T313's review, round 1): the last [`briefs`] line naming an entry. A successor
// briefed on the tree it already held writes a `brief` line and no take, so it inherits the entry its tree was briefed for; a tree
// briefed for none names none, and the queue counts its done line as before.
#[must_use]
pub fn entry_of(p: &Pool, tree: &Path, holder: &str) -> Option<u64> {
    briefs(p, tree, holder)
        .iter()
        .filter_map(|e| e["entry"].as_u64())
        .next_back()
}

// THE KIND THE TREE'S BUILDER WAS BRIEFED AS (461 T44): the last [`briefs`] line's `kind` - `make builder-brief` writes it, the
// builder never names it, so no builder can choose the hand-in's milder mode for itself. None for a tree briefed by no command.
#[must_use]
pub fn kind_of(p: &Pool, tree: &Path, holder: &str) -> Option<String> {
    briefs(p, tree, holder)
        .iter()
        .filter_map(|e| e["kind"].as_str().map(str::to_owned))
        .next_back()
}

#[must_use]
pub fn carry_command(p: &Pool, sha: &str) -> String {
    format!("make carry FROM={} COMMIT={sha}", tree_of(p, sha).display())
}

// WHAT A HAND-IN WAS BUILT ON (470 T36): the commits of the first-parent chain of `tree`'s start base (the registry's `base`,
// 461 T134) that `origin/main` lacks, merges left out, oldest first - written on the hand-in's `done` line as `built_on`, which
// the correctness tier reads to hold the hand-in while a change its base held is ejected and unrepaired (the lane's
// `snapshot/waits.rs`). Read here because the base's ref goes at the release. `origin/main`, not `develop`: a change the
// develop-to-main batch ejects was already on `develop`. Empty where the registry records no start, or the chain cannot be read.
pub fn base_held(p: &Pool, tree: &Path) -> Vec<String> {
    let Some(at) = l7r_base::builder_pool::started(&p.common, tree) else {
        return Vec::new();
    };
    let range = format!("refs/remotes/origin/main..{}", at.base);
    let (ok, out, _) = super::git(
        &p.clone,
        &[
            "rev-list",
            "--first-parent",
            "--no-merges",
            "--reverse",
            &range,
        ],
    );
    if !ok {
        return Vec::new();
    }
    out.lines().map(str::to_owned).collect()
}

// A HOLD NO BUILDER WAS BRIEFED IN (500 T16): the pool's log shows `tree`'s last take, make or adoption (a grow's take read past, 468
// T211) naming `holder`, and no `brief` line of any detail after it - a tree the session took to keep it from a handout (a
// close-out's tree, 500 T06's practice), never `make builder-brief`'s. False where the log shows no such start: a hold it cannot
// read is no unbriefed one.
#[must_use]
pub fn unbriefed(p: &Pool, tree: &Path, holder: &str) -> bool {
    let log = std::fs::read_to_string(p.common.join("builder-pool.log")).unwrap_or_default();
    let ours: Vec<Value> = log
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|e| e["tree"].as_str() == Some(&*tree.to_string_lossy()))
        .collect();
    let start = |e: &Value| {
        matches!(e["event"].as_str(), Some("take" | "make" | "adopt")) && e["grown"] != true
    };
    ours.iter().rposition(start).is_some_and(|from| {
        ours[from]["detail"] == holder && !ours[from..].iter().any(|e| e["event"] == "brief")
    })
}

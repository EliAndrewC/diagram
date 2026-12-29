// What the watchdog does with a held tree that has no live builder ([`super::orphan`]). Many such trees need no one: their
// builder has ended and left nothing behind, or has already told the session what it owes, and a wake would cost the session a
// turn to find that out. So the lane's log is read for the run-list builder that the runner started in the tree (a `run-dispatch`
// move) and for its end since the hold began (`run-ended`):
//
// - Freed, waking no one ([`Heal::Release`]), where that builder ended with its report written and the tree is clean ([`clean`]),
//   so that no builder's work is ever released.
// - Left alone ([`Heal::Said`]) where its end owed the session something. That end's own `owed` line has named the tree and woken
//   the session, and the runner may brief the task into the tree again by itself.
// - Said as an orphan ([`Heal::Wake`]) in every other case.
//
// A tree held for a repair is also freed where the repair has been closed ([`repair_closed`]) and the tree is clean, however its
// builder ended. `make repair-moot` frees it as it closes the repair ([`free_closed`]), and the watchdog frees one that was
// missed: a tree left held keeps waiting work out of the pool.

use std::fmt::Write as _;
use std::path::Path;

use karo_text::builder_pool::Tree;
use serde_json::Value;

use crate::dispatch::builder::FIELD;
use crate::dispatch::run::{DISPATCHED, ENDED};

// The event of the watchdog's log for a tree it freed.
pub const EVENT: &str = "release";

// What the watchdog does with an orphaned tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heal {
    // Free it, no wake.
    Release,
    // Its builder's end has said it; no wake.
    Said,
    // The orphan finding.
    Wake,
}

// Whether the lane's line `l` is the move `m`.
pub(super) fn is(l: &Value, m: &str) -> bool {
    l["event"] == crate::moves::MOVE && l["move"] == m
}

// When the lane's line `l` was written, in epoch seconds.
pub(super) fn at(l: &Value) -> Option<f64> {
    l["utc"].as_str().and_then(karo_os::iso::parse)
}

// Whether the lane's line `d` sent a run-list builder into `t` for the task it is held by.
pub(super) fn sent(d: &Value, t: &Tree) -> bool {
    let holder = t.holder();
    // a repair's dispatch names its task `<holder> (repair <id>)`
    let named = d["task"].as_str().is_some_and(|x| {
        x == holder
            || x.strip_prefix(holder.as_str())
                .is_some_and(|r| r.starts_with(" (repair "))
    });
    is(d, DISPATCHED) && named && d[FIELD] == t.tree.display().to_string().as_str()
}

// The end of the run-list builder in `t` at or after its hold's `since`, from the lane's log `lines`: its dispatch's time, its
// report's path and whether the end owed the session. The last one where there are several.
#[must_use]
pub fn ended_in(lines: &[Value], t: &Tree) -> Option<(f64, String, bool)> {
    let since = karo_os::iso::parse(&t.since)?;
    lines
        .iter()
        .filter(|d| sent(d, t))
        .filter_map(|d| {
            let end = lines
                .iter()
                .find(|e| is(e, ENDED) && e["agent_log"] == d["agent_log"])?;
            (at(end)? >= since).then(|| {
                (
                    at(d).unwrap_or(since),
                    d["report"].as_str().unwrap_or_default().to_owned(),
                    end["owes"].as_bool().unwrap_or(true),
                )
            })
        })
        .next_back()
}

// The repair that the hold `t` was briefed for, from the pool's log `pool`: the one named by the last `brief` line of its tree
// and holder at or after its `since`. None for a task's hold or a `since` that does not parse.
#[must_use]
pub fn repair_of(pool: &[Value], t: &Tree) -> Option<String> {
    let since = karo_os::iso::parse(&t.since)?;
    let (holder, tree) = (t.holder(), t.tree.display().to_string());
    pool.iter()
        .filter(|l| l["event"] == "brief" && l["tree"] == tree.as_str())
        .filter(|l| l["detail"] == holder.as_str())
        .filter(|l| {
            l["utc"]
                .as_str()
                .and_then(karo_os::iso::parse)
                .is_some_and(|u| u >= since)
        })
        .filter_map(|l| l["repair"].as_str().map(str::to_owned))
        .next_back()
}

// Whether the pool's log `pool` shows the repair that the hold `t` was briefed for as closed: a `done` or `moot` line answers it
// (`repair_of`), which is how the queue reads it too.
#[must_use]
pub fn repair_closed(pool: &[Value], t: &Tree) -> bool {
    repair_of(pool, t).is_some_and(|r| {
        pool.iter().any(|l| {
            (l["event"] == "done" || l["event"] == karo_lane::lane_log::MOOT)
                && l["repair_of"] == r.as_str()
        })
    })
}

// What to do with the orphaned tree `t`, by the lane's log `lines` and the pool's log `pool`. `clean` says whether a tree carries
// no work, and `written` gives a file's last write, none where there is no such file.
// PROCESS: BUILDER_TREES_FROM_POOL.ended_builders_tree_freed
#[must_use]
pub fn heal(
    (lines, pool): (&[Value], &[Value]),
    t: &Tree,
    clean: &dyn Fn(&Path) -> bool,
    written: &dyn Fn(&str) -> Option<f64>,
) -> Heal {
    let ended = ended_in(lines, t);
    let reported = ended.as_ref().is_some_and(|(sent, report, _)| {
        written(report).is_some_and(|w| crate::dispatch::reap::not_before(w, *sent))
    });
    if (reported || repair_closed(pool, t)) && clean(&t.tree) {
        return Heal::Release;
    }
    match ended {
        Some((.., true)) => Heal::Said,
        Some(_) | None => Heal::Wake,
    }
}

// Frees the tree of a repair that `make repair-moot` has just closed, `closed` being that command's reply. Each pool tree under
// `common` whose hold was briefed for `repair` ([`repair_of`]) and that is `clean` is freed by `release`, which refuses a tree
// whose builder seems to be at work. What each release said is added to the reply. A tree that carries work is kept and named,
// and a refused close frees nothing.
// PROCESS: BUILDER_TREES_FROM_POOL.ended_builders_tree_freed
#[must_use]
pub fn free_closed(
    common: &Path,
    repair: &str,
    mut closed: karo_gate_core::Reply,
    clean: &dyn Fn(&Path) -> bool,
    release: &dyn Fn(&Path, &Tree) -> karo_gate_core::Reply,
) -> karo_gate_core::Reply {
    if closed.code != 0 {
        return closed;
    }
    let pool = crate::log::pool(common);
    for t in karo_text::builder_pool::read(common) {
        if t.free() || repair_of(&pool, &t).as_deref() != Some(repair) {
            continue;
        }
        if !clean(&t.tree) {
            let _ = writeln!(
                closed.stdout,
                "repair-moot: {} (held by {}) carries work - kept; free it by hand once its work is saved",
                t.tree.display(),
                t.holder()
            );
            continue;
        }
        let r = release(common, &t);
        closed.stdout.push_str(&r.stdout);
        closed.stderr.push_str(&r.stderr);
    }
    closed
}

// Whether the tree at `tree` carries no work: `git status --porcelain` lists nothing, untracked files included, or all it holds
// is a fix-up's stopped merge into `staging`, which its release puts back. A tree git cannot read counts as carrying work.
#[must_use]
pub fn clean(tree: &Path) -> bool {
    if karo_gate_task_tree::builder_tree::stopped_merge::stands(tree) {
        return true;
    }
    crate::git::git(tree, &["status", "--porcelain"]).is_some_and(|s| s.trim().is_empty())
}

#[cfg(test)]
mod tests;

// A HELD TREE THE WATCHDOG MENDS ITSELF (477 T547): a builder tree [`super::orphan`] finds held with no live builder is read
// against the lane's log for the run-list builder the runner started in it (`crate::dispatch::run`'s `run-dispatch` move naming
// its task and tree) and that builder's end (`run-ended`, at or after the hold's `since`):
//
// - ENDED, ITS REPORT WRITTEN, THE TREE CLEAN ([`Heal::Release`]): nothing stands in the tree to keep - the watchdog frees it as
//   `make builder-tree-release` does, one `release` line of its log, and goes on watching, waking no one;
// - ENDED OWING, THE TREE CARRYING WORK ([`Heal::Said`]): the end's `owed` line named the tree and woke the session already, and
//   477 T522's resume briefs it again there; no second wake;
// - anything else ([`Heal::Wake`]): the orphan finding as before, its line naming the command.
//
// WHY: on 2026-12-14/15 the watchdog woke the session 44 times, 13 of them naming 17 orphan holds, each wake a read and a restart;
// 9 of those holds had a run-list builder ended in them since the hold, every end owing and its `owed` line naming the tree 25 s
// to 14 minutes before the orphan line said it again (`l7r-lane/watchdog.jsonl` against the lane log's `run-*` moves, 2026-12-15).
// The GM's ask (477 T547): the watchdog releases such a tree itself, stays running, and wakes the session only for what no
// automation can do. LABEL: the rule's three cases are a decision (unmeasured beyond the count above); a clean tree is one `git
// status --porcelain` lists nothing in, untracked files included, so no builder's work is ever released by it.
//
// A REPAIR'S TREE (477 T582): a run-list repair's dispatch names its task `<holder> (repair <id>)` (`runner_name`), so its end is
// read under the hold's holder too ([`ended_in`]); and a tree whose hold was briefed for a repair now CLOSED - a `done` or `moot`
// line of the pool's log answering it ([`repair_closed`]) - is freed clean whatever its builder's end, as `make repair-moot`
// frees it at the close ([`free_closed`]). WHY: b2 stayed held by `main r521` from 2026-12-14T18:32:51Z to 2026-12-15T16:18:45Z,
// over 21 hours, clean with no process, after `make repair-moot` closed r521 at 20:31:24Z: no close released it, and the mend
// read its builder's `run-dispatch` (`main r521 (repair r521)`) as no end of the holder `main r521`; meanwhile 477 T579, the
// arbiter fix blocking every 477 tick, waited for a tree under a builder cap of 2.

use std::fmt::Write as _;
use std::path::Path;

use l7r_base::builder_pool::Tree;
use serde_json::Value;

use crate::dispatch::builder::FIELD;
use crate::dispatch::run::{DISPATCHED, ENDED};

// The watchdog's log event of a tree it freed.
pub const EVENT: &str = "release";

// What the watchdog does with an orphaned tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heal {
    // Free it, no wake.
    Release,
    // Its builder's end said it; no wake.
    Said,
    // The orphan finding.
    Wake,
}

// The run-list builder's end in `t` at or after its hold's `since`, from the lane's log `lines`: its dispatch's time, its report
// path and whether the end owed the session; the last such where there are several.
#[must_use]
pub fn ended_in(lines: &[Value], t: &Tree) -> Option<(f64, String, bool)> {
    let since = l7r_base::iso::parse(&t.since)?;
    let (holder, tree) = (t.holder(), t.tree.display().to_string());
    let is = |l: &Value, m: &str| l["event"] == crate::moves::MOVE && l["move"] == m;
    let at = |l: &Value| l["utc"].as_str().and_then(l7r_base::iso::parse);
    // a repair's dispatch names `<holder> (repair <id>)` (477 T582)
    let named = |d: &Value| {
        d["task"].as_str().is_some_and(|x| {
            x == holder
                || x.strip_prefix(holder.as_str())
                    .is_some_and(|r| r.starts_with(" (repair "))
        })
    };
    lines
        .iter()
        .filter(|d| is(d, DISPATCHED) && named(d) && d[FIELD] == tree.as_str())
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

// The repair the hold `t` was briefed for, from the pool's log `pool` (477 T582): the last `brief` line of its tree and holder at
// or after its `since` that names a `repair`; none for a task's hold or a `since` that does not parse.
#[must_use]
pub fn repair_of(pool: &[Value], t: &Tree) -> Option<String> {
    let since = l7r_base::iso::parse(&t.since)?;
    let (holder, tree) = (t.holder(), t.tree.display().to_string());
    pool.iter()
        .filter(|l| l["event"] == "brief" && l["tree"] == tree.as_str())
        .filter(|l| l["detail"] == holder.as_str())
        .filter(|l| {
            l["utc"]
                .as_str()
                .and_then(l7r_base::iso::parse)
                .is_some_and(|u| u >= since)
        })
        .filter_map(|l| l["repair"].as_str().map(str::to_owned))
        .next_back()
}

// Whether the hold `t` was briefed for a repair the pool's log `pool` reads closed (477 T582): a `done` or `moot` line answering
// it (`repair_of`), as the queue reads an entry answered.
#[must_use]
pub fn repair_closed(pool: &[Value], t: &Tree) -> bool {
    repair_of(pool, t).is_some_and(|r| {
        pool.iter().any(|l| {
            (l["event"] == "done" || l["event"] == l7r_lane::lane_log::MOOT)
                && l["repair_of"] == r.as_str()
        })
    })
}

// [`Heal`] of the orphaned tree `t` by the lane's log `lines` and the pool's log `pool`: `clean` whether a tree carries no work,
// `written` a file's last write (none where it stands not). A clean tree whose repair is closed is freed whatever its end
// (477 T582).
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

// THE CLOSE FREES ITS TREE (477 T582): after `make repair-moot` closed `repair` (its reply `closed`, exit 0), each pool tree under
// `common` whose hold was briefed for it ([`repair_of`]) and `clean` is freed by `release` (`make builder-tree-release`'s own
// call, which refuses a tree whose builder reads as at work), what each said added to the reply; a tree carrying work is named,
// kept. A refused close frees nothing.
#[must_use]
pub fn free_closed(
    common: &Path,
    repair: &str,
    mut closed: l7r_gate_core::Reply,
    clean: &dyn Fn(&Path) -> bool,
    release: &dyn Fn(&Path, &Tree) -> l7r_gate_core::Reply,
) -> l7r_gate_core::Reply {
    if closed.code != 0 {
        return closed;
    }
    let pool = crate::log::pool(common);
    for t in l7r_base::builder_pool::read(common) {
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

// Whether the tree at `tree` carries no work: `git status --porcelain` lists nothing, untracked files included, or all it holds is a
// fix-up's stopped merge into `staging`, which its release puts back (497 T48); a tree git cannot read carries work.
#[must_use]
pub fn clean(tree: &Path) -> bool {
    if l7r_gate_task_tree::builder_tree::stopped_merge::stands(tree) {
        return true;
    }
    crate::git::git(tree, &["status", "--porcelain"]).is_some_and(|s| s.trim().is_empty())
}

#[cfg(test)]
mod tests;

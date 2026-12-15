//! A HELD TREE THE WATCHDOG MENDS ITSELF (477 T547): a builder tree [`super::orphan`] finds held with no live builder is read
//! against the lane's log for the run-list builder the runner started in it (`crate::dispatch::run`'s `run-dispatch` move naming
//! its task and tree) and that builder's end (`run-ended`, at or after the hold's `since`):
//!
//! - ENDED, ITS REPORT WRITTEN, THE TREE CLEAN ([`Heal::Release`]): nothing stands in the tree to keep - the watchdog frees it as
//!   `make builder-tree-release` does, one `release` line of its log, and goes on watching, waking no one;
//! - ENDED OWING, THE TREE CARRYING WORK ([`Heal::Said`]): the end's `owed` line named the tree and woke the session already, and
//!   477 T522's resume briefs it again there; no second wake;
//! - anything else ([`Heal::Wake`]): the orphan finding as before, its line naming the command.
//!
//! WHY: on 2026-12-14/15 the watchdog woke the session 44 times, 13 of them naming 17 orphan holds, each wake a read and a restart;
//! 9 of those holds had a run-list builder ended in them since the hold, every end owing and its `owed` line naming the tree 25 s
//! to 14 minutes before the orphan line said it again (`l7r-lane/watchdog.jsonl` against the lane log's `run-*` moves, 2026-12-15).
//! The GM's ask (477 T547): the watchdog releases such a tree itself, stays running, and wakes the session only for what no
//! automation can do. LABEL: the rule's three cases are a decision (unmeasured beyond the count above); a clean tree is one `git
//! status --porcelain` lists nothing in, untracked files included, so no builder's work is ever released by it.

use std::path::Path;

use l7r_shared::builder_pool::Tree;
use serde_json::Value;

use crate::dispatch::builder::FIELD;
use crate::dispatch::run::{DISPATCHED, ENDED};

/// The watchdog's log event of a tree it freed.
pub const EVENT: &str = "release";

/// What the watchdog does with an orphaned tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heal {
    /// Free it, no wake.
    Release,
    /// Its builder's end said it; no wake.
    Said,
    /// The orphan finding.
    Wake,
}

/// The run-list builder's end in `t` at or after its hold's `since`, from the lane's log `lines`: its dispatch's time, its report
/// path and whether the end owed the session; the last such where there are several.
#[must_use]
pub fn ended_in(lines: &[Value], t: &Tree) -> Option<(f64, String, bool)> {
    let since = l7r_shared::iso::parse(&t.since)?;
    let (holder, tree) = (t.holder(), t.tree.display().to_string());
    let is = |l: &Value, m: &str| l["event"] == crate::moves::MOVE && l["move"] == m;
    let at = |l: &Value| l["utc"].as_str().and_then(l7r_shared::iso::parse);
    lines
        .iter()
        .filter(|d| is(d, DISPATCHED) && d["task"] == holder.as_str() && d[FIELD] == tree.as_str())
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
        .last()
}

/// [`Heal`] of the orphaned tree `t` by the lane's log `lines`: `clean` whether a tree carries no work, `written` a file's last
/// write (none where it stands not).
#[must_use]
pub fn heal(
    lines: &[Value],
    t: &Tree,
    clean: &dyn Fn(&Path) -> bool,
    written: &dyn Fn(&str) -> Option<f64>,
) -> Heal {
    match ended_in(lines, t) {
        None => Heal::Wake,
        Some((sent, report, _))
            if written(&report).is_some_and(|w| w >= sent) && clean(&t.tree) =>
        {
            Heal::Release
        }
        Some((.., true)) => Heal::Said,
        Some(_) => Heal::Wake,
    }
}

/// Whether the tree at `tree` carries no work: `git status --porcelain` lists nothing, untracked files included; a tree git cannot
/// read carries work.
#[must_use]
pub fn clean(tree: &Path) -> bool {
    crate::lane::git(tree, &["status", "--porcelain"]).is_some_and(|s| s.trim().is_empty())
}

#[cfg(test)]
mod tests;

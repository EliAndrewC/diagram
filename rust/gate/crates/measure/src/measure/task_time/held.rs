//! WHO HELD A POOL TREE, AND WHEN, read from the pool's log (`builder-pool.log` in a clone's git directory, `make builder-tree`'s
//! record) - and a pool tree's `Phase` lines given their holder's task at READ time (feature 451 T391).
//!
//! WHY. Until 451 T332 a tool's own line written from a pool tree took the task of the tree's last `make task-start`, which no
//! handout moves: 3,255 of the 3,883 `Phase` lines pool trees wrote into the 451 log name a task other than the first task of the
//! tree's holder at their start, 385 minutes of spans, measured 2026-11-27 (T332's plan section: each line's task against the
//! detail of the tree's last take at or before its `t0`). The lines are not rewritten; every reader that books a `Phase` line by
//! its task - `make task-time`, `make task-progress`, `make where-time` and through it `make feature-report` - re-tasks them here,
//! before its runs are read, with this one function.
//!
//! WHAT THE TASK DECIDES. A `Phase` line is tied to ONE Bash run of its session (`where_time::columns`' `tie`): among the runs whose
//! span holds it, one whose make target is the line's and whose task is the line's before one that shares the target alone, the
//! latest started breaking a tie. A session's builders share its id, so two builders each inside a `make builder-checks` at one
//! moment are told apart by the task alone; a stale task hands the first builder's build and test seconds to the second's run.
//!
//! THE RULE. A line whose `clone` is a tree the log names, begun while a holder held it for the line's feature, takes the holder's
//! FIRST task - unless its own task is one of the holder's (a bundle's second member, named by a builder's own later start, stands:
//! T332's rule at the writer). A line from a tree the log does not know, from a time nobody held it, or filed under a feature the
//! holder was not held for keeps its own task. A held line also carries `held_for`, the holder's tasks, and is tied only to a run of
//! one of them (451 T522 (d): two builders' runs of one target, one holding the other's lines, `where_time::columns::ran::tie`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use l7r_shared::guards::event_log_hooks::common_git_dir;
use serde_json::Value;

use super::super::events::{is, or_s, ts, Event};
use super::tiers::dir_name;

/// One tree held: from a `take` (or a tree's `make` for a task, or an `adopt` of a held tree) to the tree's next `release` or
/// handout.
#[derive(Debug, Clone, PartialEq)]
pub struct Hold {
    /// When it was handed out.
    pub from: f64,
    /// When it was released or handed on; infinite while it is held.
    pub until: f64,
    /// The tree's directory name.
    pub tree: String,
    /// The holder's feature number (`451`).
    pub feature: String,
    /// The holder's tasks, a bundle's in its order.
    pub tasks: Vec<String>,
}

/// A holder's detail read (`451 T324,T345`): its feature number and its tasks, split on spaces AND commas (451 T393: a bundle is
/// written with commas, and a reader splitting on spaces alone took `T324,T345` for one task's name).
#[must_use]
pub fn holder(detail: &str) -> (String, Vec<String>) {
    let mut words = detail
        .split([' ', ','])
        .filter(|w| !w.is_empty())
        .map(str::to_owned);
    (words.next().unwrap_or_default(), words.collect())
}

/// Whether a row of the pool's log hands its tree to a holder: a `take`, a tree's `make` for a task (a tree's first holder is
/// written so, never as a `take`), or an `adopt` of a tree that was held - one adopted `free` names no task.
#[must_use]
pub fn opens(event: &str, tasks: &[String]) -> bool {
    ["take", "adopt", "make"].contains(&event) && !tasks.is_empty()
}

/// A holder's detail as a `Blocks:` clue reads it: its feature and its FIRST task (`451 T324`).
#[must_use]
pub fn first(detail: &str) -> String {
    let (feature, tasks) = holder(detail);
    format!("{feature} {}", tasks.first().map_or("", String::as_str))
        .trim_end()
        .to_owned()
}

/// The pool logs of `bases`, each file read once (by its real path), in the order `bases` first reaches it: one read a report
/// hands to [`holds_in`], [`super::tiers::takes_in`] and [`super::cross::dones_in`], where each read every log again (462 T559).
#[must_use]
pub fn logs(bases: &[PathBuf]) -> Vec<String> {
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut out = Vec::new();
    for base in bases {
        let log = common_git_dir(base).join("builder-pool.log");
        let path = std::fs::canonicalize(&log).unwrap_or(log);
        if !seen.contains(&path) {
            out.push(std::fs::read_to_string(&path).unwrap_or_default());
            seen.push(path);
        }
    }
    out
}

/// Every hold the pool logs of `bases` record, each log read once, in the order written.
#[must_use]
pub fn holds(bases: &[PathBuf]) -> Vec<Hold> {
    holds_in(&logs(bases))
}

/// Every hold the pool logs `texts` ([`logs`]) record, in the order written.
#[must_use]
pub fn holds_in(texts: &[String]) -> Vec<Hold> {
    let mut out: Vec<Hold> = Vec::new();
    for text in texts {
        let from = out.len();
        for v in text
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        {
            let field = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
            let (event, tree) = (field("event"), dir_name(&field("tree")));
            let (feature, tasks) = holder(&field("detail"));
            let opens = opens(&event, &tasks);
            if !opens && event != "release" {
                continue;
            }
            let Ok(at) = ts(&field("utc")) else {
                continue;
            };
            // the tree's hold still open ends here: at its release, or at the handout that follows with none
            for h in out[from..]
                .iter_mut()
                .filter(|h| h.tree == tree && h.until.is_infinite())
            {
                h.until = at;
            }
            if opens {
                out.push(Hold {
                    from: at,
                    until: f64::INFINITY,
                    tree,
                    feature,
                    tasks,
                });
            }
        }
    }
    out
}

/// The log of the lines the writer filed under no feature (`event_log_hooks::log_path_in`).
const UNFILED: &str = "_unassigned";

/// Each `Phase` line of a pool tree given the task its tree's holder had when the phase began (the module's doc). `home` is the
/// feature of a line that carries none (one feature's log read untagged).
pub fn retask(aside: &mut [Event], holds: &[Hold], home: &str) {
    // each tree's holds, in the order written, read once (472 T29): a scan of every hold for each line, with a `format!` a hold of
    // the line's tree, was 2.90 G of make task-time's 38.06 G instructions under callgrind on 2026-12-02 (472 T26's profile)
    let mut by_tree: HashMap<&str, Vec<&Hold>> = HashMap::new();
    for h in holds {
        by_tree.entry(h.tree.as_str()).or_default().push(h);
    }
    for e in aside.iter_mut() {
        let (tagged, written) = (or_s(e, "feature"), or_s(e, "task"));
        let feature = if tagged.is_empty() { home } else { &tagged };
        let own = plain(&written, feature).to_owned();
        if own != written {
            e.insert("task".to_owned(), Value::String(own.clone()));
        }
        if !is(e, "ev", "Phase") {
            continue;
        }
        let (tree, t0) = (
            dir_name(&or_s(e, "clone")),
            ts(&or_s(e, "t0")).unwrap_or(0.0),
        );
        let held = by_tree.get(tree.as_str()).and_then(|hs| {
            hs.iter().rfind(|h| {
                h.from <= t0
                    && t0 < h.until
                    // a line the writer filed under no feature is the holder's (451 T522 (d): 647 of b1's lines on 2026-11-27, T529)
                    && (feature == UNFILED
                        || feature
                            .strip_prefix(h.feature.as_str())
                            .is_some_and(|rest| rest.is_empty() || rest.starts_with('-')))
            })
        });
        let Some(h) = held else {
            continue;
        };
        // the holder's tasks, so the tie gives the line to no other builder's run of the same target (451 T522 (d), `ran::tie`)
        // the holder's tasks read as plain ids of its own number (471 T22, [`plain`]), so its own `T18` is one of `464:T18`'s
        let tasks: Vec<String> = h
            .tasks
            .iter()
            .map(|t| plain(t, &h.feature).to_owned())
            .collect();
        if !tasks.contains(&own) {
            e.insert("task".to_owned(), Value::String(tasks[0].clone()));
        }
        let tasks = tasks.into_iter().map(Value::String).collect();
        e.insert("held_for".to_owned(), Value::Array(tasks));
    }
}

/// A task written `<number>:T<n>` under its own feature's number - `feature` a log's name (`464-develop-to-main-tier`) or a
/// holder's number (`464`) - read as its plain `T<n>` (471 T22), any other kept as written. WHY: a fix-up batch's tree is held as
/// `464 464:T48,...,461:T189` (`make builder-tree`'s detail), so its tools' lines, and the writer's lines given the holder's first
/// task (`event_log_hooks::filed`'s `pool_task`), carry `464:T48`, a key no landed task has (a landing's own `<number>:T<n>` is
/// split by `own_key`): 2,715 of the 3,938 lines `make events-refile DRY=1` left on 2026-12-02 were such, in seven logs (464 1,164
/// of its 1,623, 473 933, 467 463, 472 285, 463 159, 358 116, 468 45), their minutes in no task's breakdown. Another number's
/// (`461:T189` in 464's log) is the batch's other feature's task, kept as written.
#[must_use]
pub fn plain<'a>(task: &'a str, feature: &str) -> &'a str {
    match super::book::tier::split_own(task) {
        Some((number, id)) if feature.split('-').next() == Some(number) => id,
        _ => task,
    }
}

/// [`holds`] of the trees a report reads, for [`retask`].
#[must_use]
pub fn of(root: &Path, clones: &Path) -> Vec<Hold> {
    holds(&super::bases(root, clones))
}

#[cfg(test)]
#[path = "held_tests.rs"]
mod tests;

// Who held a pool tree, and when, read from the pool's log (`builder-pool.log` in a clone's git directory, `make
// builder-tree`'s record); and a pool tree's `Phase` lines given their holder's task as they are read.
//
// A line can name another task than its tree's holder's. A tool's own line can carry the task of the tree's last `make
// task-start`, which no handout moves, and lines are never rewritten. So every reader that books a `Phase` line by its task -
// `make task-time`, `make task-progress`, `make where-time` and through it `make feature-report` - gives the lines their task
// here, before the runs are read.
//
// What the task decides: a `Phase` line is tied to one Bash run of its session (`where_time::columns`' `tie`). Among the runs
// whose span holds it, one with the line's make target and task comes before one that shares the target alone, the latest
// started breaking a tie. A session's builders share its id, so two builders each inside a `make builder-checks` at one moment
// are told apart by the task alone, and a stale task hands the first one's build and test seconds to the second's run.
//
// The rule: a line whose `clone` is a tree the log names, begun while a holder held it for the line's feature, takes the
// holder's FIRST task - unless its own task is one of the holder's, since a bundle's second member can be named by its
// builder's own later start. A line from a tree the log does not know, from a time nobody held it, or filed under a feature the
// holder was not held for keeps its own task. A held line also carries `held_for`, the holder's tasks, and is tied only to a
// run of one of them (`where_time::columns::ran::tie`).

use std::collections::HashMap;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};

use karo_text::layout::common_git_dir;
use serde_json::Value;

use super::dir_name;
use crate::measure::events::{is, or_s, ts, Event};

// One tree held: from the row that hands it out ([`opens`]) to the tree's next `release` or handout.
#[derive(Debug, Clone, PartialEq)]
pub struct Hold {
    pub from: f64,
    // When it was released or handed on; infinite while it is held.
    pub until: f64,
    // The tree's directory name.
    pub tree: String,
    // The holder's feature number (`451`).
    pub feature: String,
    // The holder's tasks, a bundle's in its order.
    pub tasks: Vec<String>,
}

// A holder's detail read (`451 T324,T345`): its feature number and its tasks. It is split on spaces and commas, since a bundle
// is written with commas; split on spaces alone, `T324,T345` would be one task's name.
#[must_use]
pub fn holder(detail: &str) -> (String, Vec<String>) {
    let mut words = detail
        .split([' ', ','])
        .filter(|w| !w.is_empty())
        .map(str::to_owned);
    (words.next().unwrap_or_default(), words.collect())
}

// Whether a row of the pool's log hands its tree to a holder: a `take`; a tree's `make` for a task, which is how a new tree's
// first holder is written; an `adopt` of a tree that was held (one adopted `free` names no task); or a `rehold`, a tree freed by
// hand and put back with its work, whose release is logged before it.
#[must_use]
pub fn opens(event: &str, tasks: &[String]) -> bool {
    ["take", "adopt", "make", "rehold"].contains(&event) && !tasks.is_empty()
}

// A holder's detail as a `Blocks:` clue reads it: its feature and its FIRST task (`451 T324`).
#[must_use]
pub fn first(detail: &str) -> String {
    let (feature, tasks) = holder(detail);
    format!("{feature} {}", tasks.first().map_or("", String::as_str))
        .trim_end()
        .to_owned()
}

// The pool logs of `bases`, each file read once (by its real path), in the order `bases` first reaches it. A report hands this
// one read to [`holds_in`], the task times' `tiers::takes_in` and `cross::dones_in`, so that none of them reads the logs
// again.
#[must_use]
pub fn logs(bases: &[PathBuf]) -> Vec<String> {
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut out = Vec::new();
    for base in bases {
        let log = common_git_dir(base).join("builder-pool.log");
        let path = std::fs::canonicalize(&log).unwrap_or(log);
        if !seen.contains(&path) {
            out.push(log_text(&path));
            seen.push(path);
        }
    }
    out
}

// A field no report of the times reads: the commits a hand-in was built on. It was 46 MB of the pool log's 50 (2026-12-25).
// PROCESS: NONE
const UNREAD: &str = "built_on";

// The text of the pool log at `path`, read a line at a time, each line without its [`UNREAD`]; empty where it cannot be read.
#[must_use]
pub fn log_text(path: &Path) -> String {
    let Ok(mut file) = std::fs::File::open(path).map(BufReader::new) else {
        return String::new();
    };
    let (mut out, mut line) = (String::new(), Vec::new());
    while file.read_until(b'\n', &mut line).unwrap_or(0) > 0 {
        let text = String::from_utf8_lossy(&line);
        match serde_json::from_str::<Value>(&text) {
            Ok(Value::Object(mut row)) if row.contains_key(UNREAD) => {
                row.shift_remove(UNREAD);
                out.push_str(&Value::Object(row).to_string());
                out.push('\n');
            }
            _ => out.push_str(&text),
        }
        line.clear();
    }
    out
}

// Every hold the pool logs of `bases` record, in the order written.
#[must_use]
pub fn holds(bases: &[PathBuf]) -> Vec<Hold> {
    holds_in(&logs(bases))
}

// Every hold the pool logs `texts` ([`logs`]) record, in the order written.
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

// The log of the lines the writer filed under no feature (`event_log_hooks::log_path_in`).
const UNFILED: &str = "_unassigned";

// Each `Phase` line of a pool tree given the task its tree's holder had when the phase began. `home` is the feature of a line
// that carries none (one feature's log read untagged). Every line's own task is read as a plain id first ([`plain`]).
pub fn retask(aside: &mut [Event], holds: &[Hold], home: &str) {
    // each tree's holds, in the order written, read once: a scan of every hold for each line took over a twentieth of `make
    // task-time`'s instructions
    let mut by_tree: HashMap<&str, Vec<&Hold>> = HashMap::new();
    for h in holds {
        by_tree.entry(h.tree.as_str()).or_default().push(h);
    }
    for e in aside.iter_mut() {
        let (tagged, written) = (or_s(e, "feature"), or_s(e, "task"));
        let feature = if tagged.is_empty() { home } else { &tagged };
        let own = plain(&written, feature).to_owned();
        if own != written {
            e.insert("task", &Value::String(own.clone()));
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
                    // a line the writer filed under no feature is the holder's
                    && (feature == UNFILED
                        || feature
                            .strip_prefix(h.feature.as_str())
                            .is_some_and(|rest| rest.is_empty() || rest.starts_with('-')))
            })
        });
        let Some(h) = held else {
            continue;
        };
        // the holder's tasks go on the line, so that the tie gives it to no other builder's run of the same target
        // (`ran::tie`); they are read as plain ids of its own number ([`plain`]), so that its own `T18` is one of `464:T18`'s
        let tasks: Vec<String> = h
            .tasks
            .iter()
            .map(|t| plain(t, &h.feature).to_owned())
            .collect();
        if !tasks.contains(&own) {
            e.insert("task", &Value::String(tasks[0].clone()));
        }
        let tasks = tasks.into_iter().map(Value::String).collect();
        e.insert("held_for", &Value::Array(tasks));
    }
}

// A task written `<number>:T<n>` under its own feature's number, read as its plain `T<n>`; any other is kept as written.
// `feature` is a log's name (`464-develop-to-main-tier`) or a holder's number (`464`).
//
// A fix-up batch's tree is held as `464 464:T48,...,461:T189` (`make builder-tree`'s detail), so its lines carry `464:T48`. No
// landed task has that key, and the lines' minutes would be in no task's breakdown. A task under another number (`461:T189` in
// 464's log) is another feature's in the same batch, and stays as written.
#[must_use]
pub fn plain<'a>(task: &'a str, feature: &str) -> &'a str {
    match super::split_own(task) {
        Some((number, id)) if feature.split('-').next() == Some(number) => id,
        _ => task,
    }
}

// [`holds`] of the trees a report reads, for [`retask`].
#[must_use]
pub fn of(root: &Path) -> Vec<Hold> {
    holds(&super::bases(root))
}

#[cfg(test)]
#[path = "held_tests.rs"]
mod tests;

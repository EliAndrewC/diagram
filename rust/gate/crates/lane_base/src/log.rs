// The lane's log and its computed states. The log is `karo-lane/lane.jsonl` of the git common directory, one JSON line a
// transition, shared by every tree of the clone. The states of a hand-in and of a batch are computed from it, the pool log's
// `done` lines, the done refs and `origin/main`, and are never typed into a file: a state file rewritten in place is lost or
// stale after a crash, where a log can be replayed, so a runner that dies is restarted with nothing to repair.
//
// The states are read in `karo_lane::lane_log` and re-exported here. The Stop rule (`karo_lane::lane_wake::holds`) reads the same
// functions and can reach no gate crate, so they stand where both can, and a change to a state moves both. That module holds the
// states' rules and labels. The log's writer stands there too, because the land crate's taking of main also writes the log and
// cannot build on this crate.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

pub use karo_lane::lane_log::{
    batches, hand_ins, lines_of, names, on_lane, state, state_of, states, superseded, Batch,
    BatchState, HandIn, HandInState, Mentions, World,
};
use serde_json::Value;

// The lane's directory, in the git common directory. The name is the one the prompt hook and `make lane-wait` read the log by.
pub const DIR: &str = karo_text::names::LANE_DIR;
// The log's file, in [`DIR`].
pub const FILE: &str = karo_text::names::LANE_LOG;
pub use karo_lane::lane_log::write::{append, path, EVENTS};

// [`append`], and the line it wrote: never read back as the log's last, which another thread or program may have written since.
#[must_use]
pub fn written(common: &Path, now: &str, event: &str, fields: &Value) -> Option<Value> {
    append(common, now, event, fields).ok()?;
    let mut line = serde_json::json!({"utc": now, "event": event});
    for (k, v) in fields.as_object().into_iter().flatten() {
        line[k] = v.clone();
    }
    Some(line)
}

// The lane's log under `common`, read, and seen as a slice of its lines. In the runner, which reads it at every poll, its rows
// are kept and shared, not parsed again (`karo_lane::lane_log::tail`).
#[must_use]
pub fn read(common: &Path) -> std::sync::Arc<karo_lane::lane_log::tail::Rows> {
    karo_lane::lane_log::tail::rows(&path(common))
}

// The pool's log under `common`, read as [`read`] reads the lane's.
#[must_use]
pub fn pool(common: &Path) -> std::sync::Arc<karo_lane::lane_log::tail::Rows> {
    karo_lane::lane_log::tail::rows(&common.join(karo_text::names::POOL_LOG))
}

// Each object of the log `file` whose line holds one of `tokens`, in order, handed to `each`. The file is read a step at a time and no other
// line parsed, so a reader holds only what it keeps: a check of a long-lived process, asked once a minute, that parses a whole log for a
// few of its lines makes and frees over 90 MB each time.
pub fn each(file: &Path, tokens: &[&str], each: &mut dyn FnMut(Value)) {
    use karo_lane::lane_log::{follow::Mark, tail::exact};
    let mut take = |line: &str| {
        let held = tokens.iter().any(|t| line.contains(t));
        let v = held.then(|| serde_json::from_str::<Value>(line).ok());
        if let Some(v) = v.flatten().filter(Value::is_object) {
            each(exact(v));
        }
    };
    let last = Mark::default().follow(file, &mut |l| take(l.unwrap_or_default()));
    take(&last.unwrap_or_default());
}

// The objects [`each`] gives, together.
#[must_use]
pub fn holding(file: &Path, tokens: &[&str]) -> Vec<Value> {
    let mut out = Vec::new();
    each(file, tokens, &mut |v| out.push(v));
    out
}

// [`holding`] over the pool's log under `common`, each line kept without its `built_on`: for a reader that never asks what a hand-in was
// built on. Those lists of commits are most of the log's bytes, so with them a reading held over 130 MB (2026-12-24).
#[must_use]
pub fn pool_holding(common: &Path, tokens: &[&str]) -> Vec<Value> {
    let mut out = Vec::new();
    let file = common.join(karo_text::names::POOL_LOG);
    each(&file, tokens, &mut |mut v| {
        if let Some(o) = v.as_object_mut() {
            o.shift_remove("built_on");
        }
        out.push(v);
    });
    out
}

// [`pool_holding`] of every line.
#[must_use]
pub fn pool_lean(common: &Path) -> Vec<Value> {
    pool_holding(common, &[""])
}

// The commits of `hand_ins` that have landed on `rev`: those `rev` holds, and those whose every task `rev` ticks, whether it
// carries their commit or not. The second kind is a task that landed from another commit. Read as waiting, it would be batched: its
// carry onto a tree that has the work already may stop in conflict, for which the lane ejects it and files a repair with nothing to
// repair. The landing does not stop that: it drops a ticked task from its tasks (`rust/gate/crates/land_run/src/ticked.rs`), but
// only after the carry.
//
// Those the lane's log (`log`) reads as ejected are left out: a change reverted on a shared branch is still in its history, and
// must neither read as landed nor have its done ref deleted.
#[must_use]
pub fn landed_on(dir: &Path, rev: &str, hand_ins: &[HandIn], log: &[Value]) -> BTreeSet<String> {
    let commits: Vec<String> = hand_ins.iter().map(|h| h.commit.clone()).collect();
    let held = karo_gate_task_base::held::held_by(dir, rev, &commits);
    let mut texts = karo_records::features::tasks::TextsAt::new(dir, rev);
    landed_given(&held, &mut texts, hand_ins, log)
}

// [`landed_on`] over what the caller has already read: `held`, the commits `rev` holds of at least those of `hand_ins`, and
// `texts`, `rev`'s tasks, read once a feature. `make lane` asks git once for every commit it reads and shares the answer. The
// features of the hand-ins not held are read together, in one round of git calls.
pub fn landed_given(
    held: &BTreeSet<String>,
    texts: &mut karo_records::features::tasks::TextsAt,
    hand_ins: &[HandIn],
    log: &[Value],
) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = hand_ins
        .iter()
        .filter(|h| held.contains(&h.commit))
        .map(|h| h.commit.clone())
        .collect();
    // a hand-in already held is not asked its ticks: a feature's tasks are read only for one that may need them
    let asked: Vec<&HandIn> = hand_ins
        .iter()
        .filter(|h| !h.tasks.is_empty() && !out.contains(&h.commit))
        .collect();
    let owned: Vec<Vec<(String, String)>> = asked.iter().map(|h| h.owned()).collect();
    let keys: Vec<&str> = owned.iter().flatten().map(|(f, _)| f.as_str()).collect();
    texts.prefetch(&keys);
    for (h, owned) in asked.into_iter().zip(owned) {
        // each task in its own feature's tasks.md: a repair spanning features names another's as `<feature>:<task>`
        let all = owned
            .iter()
            .all(|(f, t)| karo_records::features::tasks::archived(texts.get(f), t));
        if all {
            out.insert(h.commit.clone());
        }
    }
    karo_lane::lane_log::less_ejected(out, log)
}

// The ejected hand-ins of a list whose repair has landed, each with that repair's id: the last `eject` line of the hand-in names
// a repair, and a `done` line of the pool's log answers it (`repair_of`) with a commit the rev holds. It does not matter whether
// the repair went on top of the change or replaced it. `make lane` reads such a hand-in as landed; without this it would read
// `ejected -> repair <r>` for good.
//
// It is read in two steps, so that `make lane` asks git once for these and its hand-ins together: first, from the logs alone, the
// ejected hand-ins and the commits that answer their repairs; then, given the commits a rev holds ([`Repaired::on`]), those
// answered there.
pub struct Repaired<'a> {
    ejected: Vec<(&'a HandIn, &'a str)>,
    answers: Vec<(&'a str, String)>,
}

impl<'a> Repaired<'a> {
    // The ejected of `hand_ins` by `log` (the lane's) and the `done` lines of `pool` answering their repairs.
    #[must_use]
    pub fn of(hand_ins: &'a [HandIn], log: &'a [Value], pool: &'a [Value]) -> Self {
        // one index of the log, not a scan of it a hand-in: with a thousand hand-ins the scans took half a second of `make lane`
        let index = Mentions::new(log);
        let ejected: Vec<(&HandIn, &str)> = hand_ins
            .iter()
            .filter(|h| index.ejected(&h.commit, log))
            .filter_map(|h| {
                let eject = index.lines(&h.commit, log).rev().find(|l| {
                    l["event"] == "eject"
                        && l["change"].as_str().is_some_and(|c| names(&h.commit, c))
                })?;
                Some((h, eject["repair"].as_str().filter(|r| !r.is_empty())?))
            })
            .collect();
        let answers: Vec<(&str, String)> = pool
            .iter()
            .filter(|x| x["event"] == "done")
            .filter_map(|x| Some((x["repair_of"].as_str()?, x["commit"].as_str()?.to_owned())))
            .filter(|(r, _)| ejected.iter().any(|(_, e)| e == r))
            .collect();
        Self { ejected, answers }
    }

    // The answering commits, the ones to ask a rev for.
    #[must_use]
    pub fn commits(&self) -> Vec<String> {
        self.answers.iter().map(|(_, c)| c.clone()).collect()
    }

    // Each ejected hand-in whose repair an answer of `held` (the commits the rev holds) answered, with that repair's id.
    #[must_use]
    pub fn on(self, held: &BTreeSet<String>) -> BTreeMap<String, String> {
        let answers = self.answers;
        self.ejected
            .into_iter()
            .filter(|(_, r)| answers.iter().any(|(a, c)| a == r && held.contains(c)))
            .map(|(h, r)| (h.commit.clone(), r.to_owned()))
            .collect()
    }
}

// The `flaky` lines of a batch (`lines`, from its `batch` line on), so that a suite filed as flaky is seen without opening the
// log. One indented row each for `make lane`: its attempt, the suites green alone, whether the set ran again, the kept logs.
#[must_use]
pub fn flaky_rows(lines: &[Value]) -> String {
    let strs = |l: &Value, k: &str| -> Vec<String> {
        l[k].as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    };
    let mut out = String::new();
    for l in lines.iter().filter(|l| l["event"] == "flaky") {
        let again = if l["again"] == true {
            ", the set run again"
        } else {
            ""
        };
        let logs = strs(l, "logs");
        let kept = if logs.is_empty() {
            "no kept log".to_owned()
        } else {
            format!("kept: {}", logs.join(", "))
        };
        let _ = writeln!(
            out,
            "  flaky at attempt {}: {} green alone{again} ({kept})",
            l["n"],
            strs(l, "suites").join(", ")
        );
    }
    out
}

// The clause a batch's ending `owed` line ends with: the suites its `flaky` lines filed, each once, counted and named. Empty
// where it filed none.
pub fn flaky_said(lines: &[Value]) -> String {
    let mut suites: Vec<&str> = Vec::new();
    for s in lines
        .iter()
        .filter(|l| l["event"] == "flaky")
        .flat_map(|l| l["suites"].as_array().into_iter().flatten())
        .filter_map(Value::as_str)
    {
        if !suites.contains(&s) {
            suites.push(s);
        }
    }
    if suites.is_empty() {
        return String::new();
    }
    format!(
        "; {} suite(s) flaky, green alone: {} (make lane names the kept logs)",
        suites.len(),
        suites.join(", ")
    )
}

// The repair entries open under the git common directory `common`, by id, in the order filed. It asks the queue's own reader, so
// that `make lane` names the same repairs `make builder-next` offers.
#[must_use]
pub fn repairs_open(common: &Path) -> Vec<String> {
    karo_queue::builder_queue::repairs::open(common)
        .into_iter()
        .map(|r| r.id)
        .collect()
}

#[cfg(test)]
mod tests;

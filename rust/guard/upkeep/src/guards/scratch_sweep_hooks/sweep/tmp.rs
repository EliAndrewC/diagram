// `/tmp`'s share of the sweep and the task outputs' (feature 451 T158, the host's measurement of 2026-11-22 ~19:45Z at the GM's
// request): 2,081 `/tmp/t<N>` scratch entries at 63 GB (27 GB idle over a day) and ~5,200 `/tmp/tmp.*` at 4.2 GB, which nothing
// removed, and 17 GB of task outputs under `/tmp/claude-<uid>`, all of the last day, which the day's sweep kept because their sessions
// were live.
//
// - A builder's scratch, `/tmp/t<N>...` (its task's number: `t33`, `t216r`, `t02-base.log`), and a `mktemp -d`'s `/tmp/tmp.*`, this
//   uid's own, go once nothing in them changed in the scratch threshold (`SCRATCH_SWEEP_TMP_HOURS`); and a task's own go when its
//   task lands (`landed`, `make land`'s last step), unless another feature started a task of the same number within the day (449's
//   T158 and 451's share `/tmp/t158`), which leaves them to the age rule. One naming its feature, `/tmp/<F>-t<N>...` (497 T81: the
//   place `make builder-brief` names), goes when that feature's task lands, whatever another started, and until then by the age rule
//   of the next line.
// - Every other top-level entry of this uid's, a name no rule reads (462 T301 part 3, T374: 5,246 entries and 2.96 GB idle past three
//   days that nothing removed, measured 2026-11-27), goes once nothing in it changed in the sessions' threshold (`SCRATCH_SWEEP_DAYS`),
//   but the session root, the directories a later step reads (`READ_LATER`) and an entry holding a socket or a pipe.
// - Either is kept while it holds a registered worktree's tree (a clean idle one goes first, `sweep/trees.rs`, and this entry with it; any other `make land` names) or a
//   live process holds a path under it (the sweep's filter).
// - A task's output (`<root>/<slug>/<session>/tasks/*.output`), a live session's too, goes once idle past the outputs threshold
//   (`SCRATCH_SWEEP_OUTPUT_HOURS`); a running task's is held open by the shell writing it, so the filter keeps it.

use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::leftovers::feature_named;
use super::{children, idle, worktrees, Config};

// How long another feature's start of a task of the same number holds the landing's removal (a day: `/tmp/t<N>` names a number,
// not a feature).
// PROCESS: DISK_SWEPT_BY_AGE.landed_scratch
const SAME_NUMBER: Duration = Duration::from_secs(86_400);

// The task number a `/tmp` entry's name gives (`t216r` -> Some(Some(216)), `t02-base.log` -> Some(Some(2))), a `mktemp -d`'s
// `tmp.*` (Some(None)); None for any other name.
#[expect(
    clippy::option_option,
    reason = "three cases: not scratch, a mktemp's (no task), a task's number"
)]
fn scratch_name(name: &str) -> Option<Option<u64>> {
    if name.starts_with("tmp.") {
        return Some(None);
    }
    let digits: String = name
        .strip_prefix('t')?
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok().map(Some)
}

// THE TOP-LEVEL `/tmp` ENTRIES A LATER STEP READS, never swept whole (462 T301 part 3, T374; each named by its readers, observed
// 2026-11-27, method: every fixed `/tmp/` literal outside the tests of `rust/`, `scripts/`, the Makefile and `.claude/agents/`, and every
// `session_file` default): the gate's bundles and verdicts (`l7r-check`: `core/src/record/bundle.rs`, `plan/src/plan.rs`,
// `record/src/record/sources.rs`, the review ledger's rows, seven agent files), the research-pass agent's scratch and downloads
// (`l7r-pass`, `l7r-dl`, `.claude/agents/research-pass.md`), and the guards' state across a session's turns (`l7r-archive-first`,
// `l7r-guard-default`, `claude-measure`, `claude-batching`), a quiet session's state lost to the age rule costing it a re-ask.
// PROCESS: DISK_SWEPT_BY_AGE.scratch_by_age
const READ_LATER: [&str; 7] = [
    "l7r-check",
    "l7r-pass",
    "l7r-dl",
    "l7r-archive-first",
    "l7r-guard-default",
    "claude-measure",
    "claude-batching",
];

// This uid's top-level entries of `/tmp`, each with its task number where it is a builder's scratch or a `mktemp -d`'s (Some, as
// `scratch_name` reads it) or None for any other name; none holding a registered worktree's tree, none the session root, none a later
// step reads (`READ_LATER`).
#[expect(
    clippy::option_option,
    reason = "three cases: a hand-named entry, a mktemp's (no task), a task's number"
)]
fn scratch(c: &Config) -> Vec<(PathBuf, Option<Option<u64>>)> {
    let trees: Vec<PathBuf> = worktrees(c).into_iter().map(|w| w.tree).collect();
    let root = std::fs::canonicalize(&c.root).unwrap_or_else(|_| c.root.clone());
    children(&c.tmp)
        .into_iter()
        .filter(|(p, name, m)| {
            m.uid() == c.uid && *p != c.root && *p != root && !READ_LATER.contains(&name.as_str())
        })
        .map(|(p, name, _)| (p, scratch_name(&name)))
        .filter(|(p, _)| !trees.iter().any(|t| t.starts_with(p)))
        .collect()
}

// A socket or a pipe at or under `path`: a server's meeting point (`tmux-<uid>/default`), which no `/proc` link names while it
// listens (an fd reads `socket:[n]`) and whose time does not move while it is used; an entry that cannot be walked counts as one.
// PROCESS: DISK_SWEPT_BY_AGE.scratch_by_age
fn rendezvous(path: &Path) -> bool {
    !super::walk(path, |m| {
        let t = m.file_type();
        !(t.is_socket() || t.is_fifo())
    })
}

// The scratch entries idle: a builder's or a `mktemp -d`'s since `cutoff` (the scratch threshold), and since 462 T301 part 3 and T374
// every other name of this uid's since `wide` (the sessions' threshold, `SCRATCH_SWEEP_DAYS`: a hand-named entry is a session's or a
// builder's scratch under a name the rule cannot read - `s453`, `probe309`, `rh`, the 1,196 `l7r-*` of the checks' tests before
// 449 T101, 828 `guardlog-fixtures*`, the deleted Python's `tmp*`, `rollchild*` and `pymp-*`, `plan-verdict-*.json` - so it goes when
// a finished session's own would; 2.96 GB of 5.13 GB outside `claude-<uid>` idle past three days, measured 2026-11-27 by `du -sk` and
// the newest mtime of each top-level entry; the threshold a GUESS), but none holding a socket or a pipe.
// PROCESS: DISK_SWEPT_BY_AGE.scratch_by_age
pub(super) fn idle_scratch(
    c: &Config,
    cutoff: SystemTime,
    wide: SystemTime,
) -> Vec<(PathBuf, &'static str)> {
    scratch(c)
        .into_iter()
        .filter_map(|(p, n)| match n {
            Some(_) if idle(&p, cutoff) => Some((p, "/tmp scratch, nothing inside changed")),
            None if idle(&p, wide) && !rendezvous(&p) => Some((
                p,
                "/tmp, a name no rule reads, nothing inside changed for the sessions' threshold",
            )),
            _ => None,
        })
        .collect()
}

// Every task output idle since `cutoff`, under every session of every slug of the root.
// PROCESS: DISK_SWEPT_BY_AGE.scratch_by_age
pub(super) fn outputs(root: &Path, cutoff: SystemTime) -> Vec<(PathBuf, &'static str)> {
    let mut out = Vec::new();
    for (slug, name, meta) in children(root) {
        if !(name.starts_with('-') && meta.is_dir()) {
            continue;
        }
        for (session, _, _) in children(&slug) {
            for (file, name, _) in children(&session.join("tasks")) {
                if name.ends_with(".output") && idle(&file, cutoff) {
                    out.push((file, "a finished task's output, idle"));
                }
            }
        }
    }
    out
}

// The landed tasks' own scratch (`numbers`), but a number another feature than `feature` started within the day, from the clone's
// `task-starts.jsonl` (`starts`): the entries to remove, and the numbers left to the age rule. An entry that names its feature
// (`497-t81-x`, 497 T81) is judged by that name alone, as the scratchpad's is ([`super::leftovers::scratchpad`]).
// GUARD_EDIT_OK: 497 T81 - a landed builder's own /tmp scratch swept with its task
// PROCESS: DISK_SWEPT_BY_AGE.landed_scratch
pub(super) fn landed(
    c: &Config,
    feature: &str,
    numbers: &[u64],
    starts: &Path,
    now: SystemTime,
) -> (Vec<(PathBuf, &'static str)>, Vec<u64>) {
    // a start and its `make task-unstart` read as no start (451 T359)
    let text = l7r_records::features::marks::live_starts(
        &std::fs::read_to_string(starts).unwrap_or_default(),
    );
    let since = now
        .checked_sub(SAME_NUMBER)
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map_or(0.0, |d| d.as_secs_f64());
    let shared: Vec<u64> = numbers
        .iter()
        .copied()
        .filter(|n| {
            text.lines().any(|l| {
                let v: serde_json::Value = serde_json::from_str(l).unwrap_or_default();
                let task = v["task"].as_str().unwrap_or("");
                // `make land F=451` names the number, the record the directory (`451-time-retro-and-efficiency`)
                let other = v["feature"]
                    .as_str()
                    .is_some_and(|f| f != feature && !f.starts_with(&format!("{feature}-")));
                let recent = l7r_base::iso::parse(v["utc"].as_str().unwrap_or(""))
                    .is_some_and(|t| t >= since);
                other && recent && task.strip_prefix('T').and_then(|d| d.parse().ok()) == Some(*n)
            })
        })
        .collect();
    let id = feature.split('-').next().unwrap_or_default();
    let ours = |p: &Path| {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        feature_named(&name).is_some_and(|(f, n)| f == id && numbers.contains(&n))
    };
    let gone = scratch(c)
        .into_iter()
        .filter(|(p, n)| {
            n.flatten()
                .is_some_and(|n| numbers.contains(&n) && !shared.contains(&n))
                || ours(p)
        })
        .map(|(p, _)| (p, "its task landed"))
        .collect();
    (gone, shared)
}

#[cfg(test)]
mod tests;

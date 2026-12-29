// `/tmp`'s share of the sweep, and the task outputs':
//
// - A builder's scratch, `/tmp/t<N>...` (its task's number: `t33`, `t216r`, `t02-base.log`), and a `mktemp -d`'s `/tmp/tmp.*`, this
//   uid's own, go once nothing in them changed in the scratch threshold (`SCRATCH_SWEEP_TMP_HOURS`). A task's own go when its task
//   lands (`landed`, `make land`'s last step), unless another feature started a task of the same number within the day, which leaves
//   them to the age rule. One naming its feature, `/tmp/<F>-t<N>...`, or a standalone task's `/tmp/standalone-s<N>...` (the place
//   `make builder-brief` names), goes when that feature's
//   task lands, whatever another started, and until then by the age rule of the next line.
// - Every other top-level entry of this uid's, a name no rule reads, goes once nothing in it changed in the sessions' threshold
//   (`SCRATCH_SWEEP_DAYS`), but not the session root or the directories a later step reads (`READ_LATER`).
// - No age takes an entry holding a socket or a pipe (`unused`), whatever its name.
// - Either is kept while it holds a registered worktree's tree or a live process holds a path under it (the sweep's filter). A clean
//   idle worktree goes first (`sweep/trees.rs`), and this entry with it; `make land` names any other worktree it leaves.
// - A task's output (`<root>/<slug>/<session>/tasks/*.output`), a live session's too, goes once idle past the outputs threshold
//   (`SCRATCH_SWEEP_OUTPUT_HOURS`); a running task's is held open by the shell writing it, so the filter keeps it.

use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use karo_lane_facts::builder_brief::large_scratch_homes;
use karo_text::names::STANDALONE;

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

// The top-level `/tmp` entries a later step reads, never swept whole: the gate's bundles and verdicts (`karo-check`), the research-pass
// agent's scratch and downloads (`karo-pass` and `karo-dl`, `.claude/agents/research-pass.md`), and the guards' state across a session's
// turns (`karo-archive-first`, `karo-guard-default`, `claude-measure`, `claude-batching`), which a quiet session would otherwise lose to
// the age rule and be asked again; and what the hourly sweep has set aside of the first two and not yet copied whole (`homed.rs`).
// PROCESS: DISK_SWEPT_BY_AGE.scratch_by_age
const READ_LATER: [&str; 9] = [
    "karo-check",
    "karo-check-moving",
    "karo-pass",
    "karo-pass-moving",
    "karo-dl",
    "karo-archive-first",
    "karo-guard-default",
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
pub(super) fn scratch(c: &Config) -> Vec<(PathBuf, Option<Option<u64>>)> {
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
    !super::walk(path, |_, m| {
        let t = m.file_type();
        !(t.is_socket() || t.is_fifo())
    })
}

// Whether the age rule may take `path`: nothing in it changed since `cutoff`, and it holds no socket or pipe. Every scratch entry a
// process could have bound a socket in is asked this one question, whichever step lists it.
// PROCESS: DISK_SWEPT_BY_AGE.scratch_by_age
pub(super) fn unused(path: &Path, cutoff: SystemTime) -> bool {
    idle(path, cutoff) && !rendezvous(path)
}

// The scratch entries idle: a builder's or a `mktemp -d`'s since `cutoff` (the scratch threshold), and every other name of this uid's
// since `wide` (the sessions' threshold, `SCRATCH_SWEEP_DAYS`), but none of those holding a socket or a pipe. A hand-named entry is a
// session's or a builder's scratch under a name the rule cannot read, so it goes when a finished session's own would; the threshold is
// a guess.
// PROCESS: DISK_SWEPT_BY_AGE.scratch_by_age
pub(super) fn idle_scratch(
    c: &Config,
    cutoff: SystemTime,
    wide: SystemTime,
) -> Vec<(PathBuf, &'static str)> {
    scratch(c)
        .into_iter()
        .filter_map(|(p, n)| match n {
            Some(_) if unused(&p, cutoff) => Some((p, "/tmp scratch, nothing inside changed")),
            None if unused(&p, wide) => Some((
                p,
                "/tmp, a name no rule reads, nothing inside changed for the sessions' threshold",
            )),
            _ => None,
        })
        .collect()
}

// Every task output idle since `cutoff`, under every session of every slug of the root, a running session's too: a running task's is
// held open by the shell writing it, so the sweep's filter keeps it.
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

// The landed tasks' own scratch (`numbers`), but for a number another feature than `feature` started within the day, from the clone's
// `task-starts.jsonl` (`starts`): the entries to remove, and the numbers left to the age rule. An entry that names its feature
// (`497-t81-x`) is judged by that name alone, as the scratchpad's is ([`super::leftovers::scratchpad`]). A standalone
// task's (`feature` [`STANDALONE`]) are those alone: a bare `t2` is a feature's T2, never S2's. Their large scratch, whose names all say
// the feature, goes with them, from each folder it may stand in, a copy there that is a registered worktree too.
// PROCESS: DISK_SWEPT_BY_AGE.landed_scratch
pub(super) fn landed(
    c: &Config,
    feature: &str,
    numbers: &[u64],
    starts: &Path,
    now: SystemTime,
) -> (Vec<(PathBuf, &'static str)>, Vec<u64>) {
    // a start and its `make task-unstart` read as no start
    let text = karo_records::features::marks::live_starts(
        &std::fs::read_to_string(starts).unwrap_or_default(),
    );
    let since = now
        .checked_sub(SAME_NUMBER)
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map_or(0.0, |d| d.as_secs_f64());
    let bare: &[u64] = if feature == STANDALONE { &[] } else { numbers };
    let shared: Vec<u64> = bare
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
                let recent = karo_os::iso::parse(v["utc"].as_str().unwrap_or(""))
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
    let homes = large_scratch_homes(starts.parent().unwrap_or(Path::new("")));
    let large = homes.iter().flat_map(|h| children(h)).map(|(p, _, _)| p);
    let gone = scratch(c)
        .into_iter()
        .filter(|(p, n)| {
            n.flatten()
                .is_some_and(|n| bare.contains(&n) && !shared.contains(&n))
                || ours(p)
        })
        .map(|(p, _)| p)
        .chain(large.filter(|p| ours(p)))
        .map(|p| (p, "its task landed"))
        .collect();
    (gone, shared)
}

#[cfg(test)]
mod tests;

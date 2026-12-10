//! WHICH STARTED TASKS' FILES A DELTA TOUCHES (feature 451 T101's rule, moved here by T254 so the push's hold and `make land`'s
//! ready ruling ask one reader): a delta file - but the feature's sectioned files ([`SECTIONED`]) and the review ledger, which every
//! task writes - holds a task's edit when the feature's event log names a task-tagged write of it made after the file last landed
//! and before the delta's last commit of it. An edit line names its tree's absolute path; it is read against EVERY tree of the
//! clone ([`prefixes`]: the worktrees git lists, the trees the marks and starts name, the clone itself), not the clone's alone -
//! T101's one prefix passed over every edit a worktree's builder made (T254, the parallel trials of 2026-11-25).
//!
//! BY ITS LINES WHERE THE EDIT LINE NAMES THEM (468 T02): an Edit's line names the digests of the full lines it added and cut
//! (`adds`, `cuts`, [`edit_lines_of`]), and such an edit holds a delta file only where the delta's diff of it adds one of those lines
//! or cuts one ([`Delta::lines`]). WHY: by path and time alone, 449 T244's landing (2026-11-22) was refused "Makefile in the delta
//! holds T158's edit" when its commit carried only 451 T141's three help-line hunks, T158's hunks staged apart and left in the clone;
//! the session took the Makefile out of the delta to land. An edit line naming no lines - written before the field, a Write, a shell
//! write, an Edit whose text was not found once in its file - holds the file by time alone, as before: the rule only releases a file
//! whose diff carries none of the other task's changed lines, and never holds one the time rule did not.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

/// The feature's files a landing commits by section (`scoped.rs`): each holds every open task's section, line or verdict.
pub const SECTIONED: [&str; 3] = ["plan.md", "tasks.md", "plan-review.json"];
/// How far back a file's last landed change is read; an edit older than this, or than its file's last landed change, is landed.
pub const LANDED_SINCE: &str = "--since=7.days";

/// A delta as the rule reads it: the files judged, each file's last landed change and its delta's last commit (epoch seconds).
#[derive(Debug, Default)]
pub struct Delta {
    pub judged: BTreeSet<String>,
    pub landed: BTreeMap<String, u32>,
    pub committed: BTreeMap<String, u32>,
    /// Each judged file's diff on the delta: the digests of the full lines it adds and cuts ([`diff_lines`], 468 T02).
    pub lines: BTreeMap<String, Lines>,
}

/// One diff's or one edit's changed lines, each by its [`line_digest`]; a line of whitespace alone is never named.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Lines {
    pub adds: BTreeSet<String>,
    pub cuts: BTreeSet<String>,
}

/// The digest a changed line is named by: its text's sha1, the first 12 hex digits (as the event log's `old` and `new` are).
#[must_use]
pub fn line_digest(line: &str) -> String {
    crate::sha1::hex(line.as_bytes())[..12].to_owned()
}

/// What an Edit changed, as full lines, from its file AFTER the edit (`after`) and its `old` and `new` strings: the text around `new`
/// on its first and last line is the same before the edit and after, so `prefix + old + suffix` are the full lines it cut and
/// `prefix + new + suffix` those it put. None where `new` is empty or not found exactly once in `after`: its place is not known, and
/// a wrong place would name lines the edit never changed.
#[must_use]
pub fn edit_lines_of(after: &str, old: &str, new: &str) -> Option<Lines> {
    if new.is_empty() {
        return None;
    }
    let at = after.find(new)?;
    if after[at + 1..].contains(new) {
        return None;
    }
    let start = after[..at].rfind('\n').map_or(0, |i| i + 1);
    let end = at + new.len();
    let stop = after[end..].find('\n').map_or(after.len(), |i| end + i);
    let (prefix, suffix) = (&after[start..at], &after[end..stop]);
    let put = format!("{prefix}{new}{suffix}");
    let cut = format!("{prefix}{old}{suffix}");
    let named = |text: &str, other: &str| -> BTreeSet<String> {
        let other: BTreeSet<&str> = other.split('\n').collect();
        text.split('\n')
            .filter(|l| !l.trim().is_empty() && !other.contains(l))
            .map(line_digest)
            .collect()
    };
    Some(Lines {
        adds: named(&put, &cut),
        cuts: named(&cut, &put),
    })
}

/// `git diff -U0` read per file (its `+++ b/` path, a deleted file's `--- a/`): the digests of the lines each adds and cuts.
#[must_use]
pub fn diff_lines(diff: &str) -> BTreeMap<String, Lines> {
    let mut out: BTreeMap<String, Lines> = BTreeMap::new();
    let (mut file, mut hunk) = (String::new(), false);
    for line in diff.lines() {
        if line.starts_with("diff --git ") {
            (file, hunk) = (String::new(), false);
        } else if !hunk {
            if let Some(p) = line
                .strip_prefix("--- a/")
                .or_else(|| line.strip_prefix("+++ b/"))
            {
                p.clone_into(&mut file);
            } else if line.starts_with("@@") {
                hunk = true;
            }
        } else if let Some(text) = line.strip_prefix('+') {
            if !text.trim().is_empty() {
                out.entry(file.clone())
                    .or_default()
                    .adds
                    .insert(line_digest(text));
            }
        } else if let Some(text) = line.strip_prefix('-') {
            if !text.trim().is_empty() {
                out.entry(file.clone())
                    .or_default()
                    .cuts
                    .insert(line_digest(text));
            }
        }
    }
    out
}

/// The `git` arguments of the diff [`diff_lines`] reads: from `base` to HEAD, no context, over `files`.
#[must_use]
pub fn diff_args<'a>(base: &'a str, files: &'a BTreeSet<String>) -> Vec<&'a str> {
    let mut args = vec![
        "-c",
        "core.quotePath=false",
        "diff",
        "-U0",
        "--no-color",
        "--no-ext-diff",
        base,
        "HEAD",
        "--",
    ];
    args.extend(files.iter().map(String::as_str));
    args
}

/// The delta's files `names` but the feature's sectioned ones (the feature at `rel`; its plan's and tasks.md's rolled-over parts too,
/// 477 T329, T330) and
/// the ledger.
#[must_use]
pub fn judged(names: Vec<String>, rel: &str) -> BTreeSet<String> {
    let parts = format!("{rel}/{}/", super::archive::plan_parts::DIR);
    // GUARD_EDIT_OK: 477 T330 a rolled-over tasks.md's parts are sectioned as tasks.md is
    let boxes = format!("{rel}/{}/", super::archive::tasks_parts::DIR);
    names
        .into_iter()
        // GUARD_EDIT_OK: 477 T329 fix-up r441 clippy nonminimal_bool, the same filter as one negation
        .filter(|n| {
            !(crate::ledger::folder::is_ledger(n)
                || SECTIONED.iter().any(|f| *n == format!("{rel}/{f}"))
                || (n.starts_with(&parts) && super::archive::plan_parts::is_part(n))
                || (n.starts_with(&boxes) && super::archive::tasks_parts::is_part(n)))
        })
        .collect()
}

/// `git log --format=@%ct --name-only`: each file's newest commit time (its first appearance, the log newest first).
#[must_use]
pub fn last_changes(log: &str) -> BTreeMap<String, u32> {
    let mut at = 0;
    let mut out = BTreeMap::new();
    for line in log.lines() {
        if let Some(t) = line.strip_prefix('@') {
            at = t.trim().parse().unwrap_or(0);
        } else if !line.is_empty() {
            out.entry(line.to_owned()).or_insert(at);
        }
    }
    out
}

/// The oldest landed time read ([`LANDED_SINCE`]): an edit before it is taken as landed. A file changed in the window has its own.
fn landed_floor() -> f64 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    now - 7.0 * 86_400.0
}

/// `git <args>` in `dir`: its output, or None where it failed.
fn git(dir: &Path, args: &[&str]) -> Option<String> {
    // its start retried (462 T647)
    let out = crate::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args),
    )
    .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The delta of the tree holding `d` (`origin/main...HEAD`), the feature at `rel`; none where git cannot say (no `origin/main`).
#[must_use]
pub fn delta_of(d: &Path, rel: &str) -> Option<Delta> {
    let names = git(d, &["diff", "--name-only", "origin/main...HEAD"])?;
    let judged = judged(names.lines().map(str::to_owned).collect(), rel);
    if judged.is_empty() {
        return Some(Delta::default());
    }
    let base = git(d, &["merge-base", "origin/main", "HEAD"])?;
    let base = base.trim();
    let landed = last_changes(&git(
        d,
        &["log", "--format=@%ct", "--name-only", LANDED_SINCE, base],
    )?);
    let committed = last_changes(&git(
        d,
        &[
            "log",
            "--format=@%ct",
            "--name-only",
            &format!("{base}..HEAD"),
        ],
    )?);
    let lines = diff_lines(&git(d, &diff_args(base, &judged))?);
    Some(Delta {
        judged,
        landed,
        committed,
        lines,
    })
}

/// Each tree an edit line may name, as a `<top>/` prefix: the worktrees `git worktree list` names from `d`, the trees `marks`
/// and `starts` name (a worktree removed after its builder's work was carried over), and the clone, `common`'s parent; the longest
/// first.
#[must_use]
pub fn prefixes(d: &Path, common: &Path, named: &[Value]) -> Vec<String> {
    let listed = git(d, &["worktree", "list", "--porcelain"]).unwrap_or_default();
    let mut trees: Vec<PathBuf> = listed
        .lines()
        .filter_map(|l| l.strip_prefix("worktree "))
        .map(PathBuf::from)
        .collect();
    trees.extend(
        named
            .iter()
            .filter_map(|v| v["tree"].as_str())
            .map(PathBuf::from),
    );
    trees.push(super::marks::main_top(common));
    let mut out: Vec<String> = Vec::new();
    for t in trees {
        let p = format!("{}/", t.to_string_lossy().trim_end_matches('/'));
        if !out.contains(&p) {
            out.push(p);
        }
    }
    // the longest first: a worktree inside another tree is read as its own, not as a directory of the outer one
    out.sort_by_key(|p| std::cmp::Reverse(p.len()));
    out
}

/// Each delta file that holds an edit of a task `wanted` takes: `{file: (task, its time as written)}`, the first such task's.
#[must_use]
pub fn touched(
    events: &Path,
    feature: &str,
    prefixes: &[String],
    delta: &Delta,
    wanted: &dyn Fn(&str) -> bool,
) -> BTreeMap<String, (String, String)> {
    let mut found = BTreeMap::new();
    if delta.judged.is_empty() {
        return found;
    }
    for (task, at, path, named) in edits(events, feature) {
        let Some(file) = prefixes.iter().find_map(|p| path.strip_prefix(p.as_str())) else {
            continue;
        };
        if !wanted(&task) || !delta.judged.contains(file) {
            continue;
        }
        // an edit naming its lines holds the file only where the delta's diff adds or cuts one of them (468 T02); a file the diff
        // read names no line of (a binary, a path git quoted) is held by time alone, as before
        if let (Some(named), Some(diff)) = (named, delta.lines.get(file)) {
            if named.adds.is_disjoint(&diff.adds) && named.cuts.is_disjoint(&diff.cuts) {
                continue;
            }
        }
        let after = delta
            .landed
            .get(file)
            .copied()
            .map_or_else(landed_floor, f64::from);
        let before = delta
            .committed
            .get(file)
            .copied()
            .map_or(f64::MIN, |c| f64::from(c) + 1.0);
        if after < at.0 && at.0 < before {
            found.entry(file.to_owned()).or_insert((task, at.1));
        }
    }
    found
}

/// Every task-tagged write the feature's event logs name: (task, (epoch seconds, its time as written), the path) - an Edit or Write's
/// `path`, a Bash call's `writes` (451 T93); a fallback line's task is a guess and is passed over, as the landing alone passes it.
#[must_use]
pub fn edit_lines(events: &Path, feature: &str) -> Vec<(String, (f64, String), String)> {
    edits(events, feature)
        .into_iter()
        .map(|(task, at, path, _)| (task, at, path))
        .collect()
}

/// An edit line's task, time and path, with the lines it names (an Edit's `adds` and `cuts`; None where it names none, 468 T02).
type Edit = (String, (f64, String), String, Option<Lines>);

/// [`edit_lines`], each with the lines its Edit named.
fn edits(events: &Path, feature: &str) -> Vec<Edit> {
    let mut logs: Vec<PathBuf> = std::fs::read_dir(events)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let stem = p.file_stem().unwrap_or_default().to_string_lossy();
            p.extension().is_some_and(|x| x == "jsonl")
                && (stem == feature || stem.starts_with(&format!("{feature}-")))
        })
        .collect();
    logs.sort();
    let mut out = Vec::new();
    for log in logs {
        let text = String::from_utf8_lossy(&std::fs::read(&log).unwrap_or_default()).into_owned();
        for line in text.lines() {
            if !line.contains("\"PostToolUse\"")
                || !(line.contains("\"cat\":\"edit\"") || line.contains("\"writes\""))
            {
                continue;
            }
            let Ok(v) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let task = v["task"].as_str().unwrap_or_default().to_owned();
            let when = v["t"].as_str().unwrap_or_default().to_owned();
            let Some(secs) = crate::iso::parse(&when.replace('Z', "+00:00")) else {
                continue;
            };
            if task.is_empty() || v["fallback"].as_bool() == Some(true) {
                continue;
            }
            let mut paths: Vec<String> = v["writes"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|w| w.as_str().map(str::to_owned))
                .collect();
            if v["cat"].as_str() == Some("edit") {
                paths.extend(v["path"].as_str().map(str::to_owned));
            }
            let named = named_lines(&v);
            for path in paths {
                out.push((task.clone(), (secs, when.clone()), path, named.clone()));
            }
        }
    }
    out
}

/// The lines an edit line names: an Edit's `adds` and `cuts`, both lists, not both empty; None otherwise - a shell write's line, which
/// names files and no lines, and any line written before the field.
fn named_lines(v: &Value) -> Option<Lines> {
    if v["writes"].is_array() {
        return None;
    }
    let set = |k: &str| -> Option<BTreeSet<String>> {
        v[k].as_array().map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_owned))
                .collect()
        })
    };
    let lines = Lines {
        adds: set("adds")?,
        cuts: set("cuts")?,
    };
    (!lines.adds.is_empty() || !lines.cuts.is_empty()).then_some(lines)
}

#[cfg(test)]
mod tests;

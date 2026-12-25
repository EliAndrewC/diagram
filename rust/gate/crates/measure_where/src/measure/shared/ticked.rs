// A TASK TICKED BY ANOTHER ROUTE THAN `make land` IS A LANDING TOO: the task times' `landed` reads only `make land`'s `end` line with `landed`,
// and a task's box is also ticked by the lane for a hand-in that reached main by another route, by the direct route to main, or by hand.
// Read from `make land` alone, a window full of landed tasks can show none.
//
// So each commit on the FIRST PARENT of a branch inside the window (one `git log`, its diff against that parent, so a merge or a
// fast-forward counts once) is read for its ticks: a task whose open box (`- [ ] T<n> `) left a feature's `tasks.md`, or a part it rolled
// over into, in a commit that adds no open box of that id back (an amendment rewrites its line), while a ticked box of that id (`- [x]
// T<n> `) was added under the same feature's directory by ANY commit of the window - the tick's move to `tasks-done.md` or an archive
// part, or a tick in place. Any commit, not the same one: the done line can be committed later than the open box is removed, and pairing
// within a commit would miss those ticks. A withdrawal (`Withdrawn`) is no landing, and an archive move (a done line moved, no open box
// left) is no tick. Its time is the committer time of the commit where the open box left, which can be earlier than its arrival on the
// branch: git keeps no record of when a fast-forward brought it there.
//
// A TICK ON DEVELOP IS THE LANDING: a box ticks when its work reaches `develop`, and the lane batch that later lands it on main ticks
// nothing, though its `make land` end line still names it. So `develop`'s first parent is read beside HEAD's (the root's checkout, on
// main), each task at its EARLIEST tick of either, from the read-back's start, so a task ticked before the window is known as such. A
// task is landed at its earliest tick where one was read - inside the window, never at a later `make land` end line, and not landed in
// the window where that tick came before it; a task `make land` landed in the window with no tick read keeps that landing's time.
// PROCESS: TASK_TICK_BRANCH.done_on_develop

use std::collections::BTreeSet;
use std::path::Path;

use super::super::events::{git, Raised};
use super::{iso_of, Key};

// The marker of a commit's line in the log read here.
const MARK: &str = "@@commit ";

// The id of a box line `line` opening with `boxed` (`- [ ] ` or `- [x] `): `T<n>`, followed by a space or the line's end.
fn id_of<'a>(line: &'a str, boxed: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(boxed)?;
    let id = rest.split(' ').next()?;
    (id.len() > 1 && id.starts_with('T') && id[1..].chars().all(|c| c.is_ascii_digit()))
        .then_some(id)
}

// The feature directory of a path inside a feature, in either layout of `specs/`, and whether it is that feature's `tasks.md` or a part
// it rolled over into, where a box is ticked as in `tasks.md`.
fn feature_of(path: &str) -> Option<(&str, bool)> {
    let read = l7r_records::features::lookup::read(path)?;
    let (feature, file) = match read.unit {
        l7r_records::features::lookup::Unit::Feature(f) if !read.file.is_empty() => (f, read.file),
        _ => return None,
    };
    Some((
        feature,
        file == "tasks.md" || l7r_records::features::archive::tasks_parts::is_part(path),
    ))
}

// One commit's diff `lines` (`-U0`, `specs/` only): the open boxes that left a `tasks.md` and were not added back open, in order,
// and the ticked boxes it added (no withdrawal).
fn boxes_of(lines: &[&str]) -> (Vec<Key>, BTreeSet<Key>) {
    let (mut left, mut open, mut ticked) = (Vec::new(), BTreeSet::new(), BTreeSet::new());
    let mut file: Option<(String, bool)> = None;
    for line in lines {
        // a file's diff opens `diff --git a/<path> b/<path>` (no renames read); its `---`/`+++` header lines are no box
        if let Some(paths) = line.strip_prefix("diff --git ") {
            let path = paths.rsplit(" b/").next().unwrap_or_default();
            file = feature_of(path).map(|(f, t)| (f.to_owned(), t));
        } else if let Some((feature, tasks)) = &file {
            let key = |id: &str| (feature.clone(), id.to_owned());
            if let Some(id) = line.strip_prefix('-').and_then(|l| id_of(l, "- [ ] ")) {
                if *tasks {
                    left.push(key(id));
                }
            } else if let Some(body) = line.strip_prefix('+') {
                if let Some(id) = id_of(body, "- [ ] ") {
                    open.insert(key(id));
                } else if let Some(id) =
                    id_of(body, "- [x] ").filter(|_| !body.contains("Withdrawn"))
                {
                    ticked.insert(key(id));
                }
            }
        }
    }
    left.retain(|k| !open.contains(k));
    (left, ticked)
}

// The branches whose first parent is read for ticks: `develop`, where a box ticks when its work reaches it, and the root's HEAD (main).
const REVS: [&str; 2] = ["develop", "HEAD"];

// (when, key) of each task ticked on `develop` or `root`'s HEAD inside `window` (the module's doc), each once at its earliest tick
// of either, oldest first, `only` holding to a feature as the task times' `landed` does. A missing `develop` reads none.
//
// # Errors
//
// git's output that is not UTF-8.
pub fn ticks(root: &Path, window: (f64, f64), only: &str) -> Result<Vec<(f64, Key)>, Raised> {
    let mut out: Vec<(f64, Key)> = Vec::new();
    for rev in REVS {
        for (t, k) in on_rev(root, rev, window, only)? {
            match out.iter_mut().find(|(_, x)| *x == k) {
                Some(seen) => seen.0 = seen.0.min(t),
                None => out.push((t, k)),
            }
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok(out)
}

// [`ticks`] on `develop` alone: the tasks done there, for the usage log's report.
//
// # Errors
//
// git's output that is not UTF-8.
pub fn on_develop(root: &Path, window: (f64, f64)) -> Result<Vec<(f64, Key)>, Raised> {
    on_rev(root, REVS[0], window, "")
}

// [`ticks`] on the one branch `rev`.
fn on_rev(
    root: &Path,
    rev: &str,
    (lo, hi): (f64, f64),
    only: &str,
) -> Result<Vec<(f64, Key)>, Raised> {
    let (since, until) = (
        format!("--since={}", iso_of(lo)),
        format!("--until={}", iso_of(hi)),
    );
    let format = format!("--format={MARK}%ct");
    let log = git(
        root,
        &[
            "log",
            rev,
            "--first-parent",
            "--diff-merges=first-parent",
            "-p",
            "-U0",
            "--no-color",
            "--no-renames",
            &since,
            &until,
            &format,
            "--",
            "specs/",
        ],
    )?;
    // a task that is a file of its own is ticked by its file's move, read as its line's
    let log = l7r_records::features::task_diff::as_lines(&log);
    // each commit's (time, open boxes left), oldest first, and every ticked box the window added
    let (mut commits, mut ticked): (Vec<(f64, Vec<Key>)>, BTreeSet<Key>) =
        (Vec::new(), BTreeSet::new());
    let mut each = |at: Option<f64>, lines: &[&str]| {
        let Some(t) = at.filter(|t| *t >= lo && *t <= hi) else {
            return;
        };
        let (left, added) = boxes_of(lines);
        ticked.extend(added);
        commits.insert(0, (t, left));
    };
    let (mut at, mut lines): (Option<f64>, Vec<&str>) = (None, Vec::new());
    for line in log.lines() {
        if let Some(ct) = line.strip_prefix(MARK) {
            each(at, &lines);
            at = ct.trim().parse::<f64>().ok();
            lines.clear();
        } else {
            lines.push(line);
        }
    }
    each(at, &lines);
    let mut out: Vec<(f64, Key)> = Vec::new();
    for (t, k) in commits
        .into_iter()
        .flat_map(|(t, left)| left.into_iter().map(move |k| (t, k)))
    {
        let number = k.0.split('-').next().unwrap_or_default();
        let kept = only.is_empty() || number == only || k.0 == only;
        if kept && ticked.contains(&k) && !out.iter().any(|(_, x)| *x == k) {
            out.push((t, k));
        }
    }
    Ok(out)
}

// The tasks landed in the window from `lo` (the module's doc): each of `landed` (`make land`'s) at its earliest tick of `ticked`
// ([`ticks`], read from before `lo`) where one was read - left out where that tick came before `lo` - else at its own time; then
// each task of `ticked` from `lo` on that `landed` does not hold.
#[must_use]
pub fn with(landed: Vec<(f64, Key)>, ticked: &[(f64, Key)], lo: f64) -> Vec<(f64, Key)> {
    let tick = |k: &Key| ticked.iter().find(|(_, x)| x == k).map(|(t, _)| *t);
    let mut out: Vec<(f64, Key)> = landed
        .into_iter()
        .filter_map(|(t, k)| match tick(&k) {
            Some(at) => (at >= lo).then_some((at, k)),
            None => Some((t, k)),
        })
        .collect();
    for (t, k) in ticked.iter().filter(|(t, _)| *t >= lo) {
        if !out.iter().any(|(_, x)| x == k) {
            out.push((*t, k.clone()));
        }
    }
    out
}

// Catches a standalone task's file read as a feature's tasks: it names no feature, so its boxes are no feature's ticks on develop.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[cfg(test)]
#[test]
fn a_standalone_task_s_file_is_no_feature_s() {
    assert_eq!(feature_of("specs/open/standalone-tasks/S118.md"), None);
    assert_eq!(feature_of("specs/470-x/tasks.md"), Some(("470-x", true)));
}

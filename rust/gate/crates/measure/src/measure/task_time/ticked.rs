//! A TASK TICKED ON MAIN BY ANOTHER ROUTE IS A LANDING (461 T245, T246 its duplicate): [`super::landed`] reads only `make land`'s
//! `end` line with `landed`, but under the staged tiers a task reaches main by the lane's tick of a hand-in main holds by another
//! route (461 T235), the correctness tier's direct route (T233), the GM's direct route or a tick by hand - so over
//! 2026-11-29T19:26Z-2026-11-30T03:26Z the report read 0 tasks landed while 82 boxes were ticked on main, and over 2026-11-30
//! 04:43Z-11:43Z 0 against 69, its per-task tables, sizes and tokens empty.
//!
//! So each commit of the root's HEAD on its FIRST PARENT inside the window (one `git log`, its diff against that parent, so a merge
//! or a fast-forward of develop counts once) is read for its ticks: a task whose open box (`- [ ] T<n> `) left a feature's
//! `specs/<feature>/tasks.md` in a commit that adds no open box of that id back (an amendment rewrites its line), while a ticked box
//! of that id (`- [x] T<n> `) was added under the same feature's directory by ANY commit of the window - the tick's move to
//! `tasks-done.md` or an archive part, or the older tick in place. Any commit, not the same one: on 2026-11-29 the tick's archive
//! parts were written untracked and committed later (c5e9c576da removed 26 open boxes, 14bc6f7ee7 added their done lines), and
//! pairing within a commit found 42 of the 82 of 461 T245's window, pairing across it 78 (2026-11-30, over develop's first parent).
//! A withdrawal (`Withdrawn`) is no landing, and an archive move (a done line moved, no open box left) is no tick. Its time is the
//! commit's committer time where the open box left: when a fast-forward brought it to main is in no record git keeps, a labeled
//! deviation. A task `make land` landed in the window keeps that landing's time.

use std::collections::BTreeSet;
use std::path::Path;

use super::super::events::{git, Raised};
use super::book::Key;
use super::iso_of;

/// The marker of a commit's line in the log read here.
const MARK: &str = "@@commit ";

/// The id of a box line `line` opening with `boxed` (`- [ ] ` or `- [x] `): `T<n>`, followed by a space or the line's end.
fn id_of<'a>(line: &'a str, boxed: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(boxed)?;
    let id = rest.split(' ').next()?;
    (id.len() > 1 && id.starts_with('T') && id[1..].chars().all(|c| c.is_ascii_digit()))
        .then_some(id)
}

/// The feature directory of a `specs/<feature>/...` path, and whether it is that feature's `tasks.md`.
fn feature_of(path: &str) -> Option<(&str, bool)> {
    let rest = path.strip_prefix("specs/")?;
    let (feature, file) = rest.split_once('/')?;
    Some((feature, file == "tasks.md"))
}

/// One commit's diff `lines` (`-U0`, `specs/` only): the open boxes that left a `tasks.md` and were not added back open, in order,
/// and the ticked boxes it added (no withdrawal).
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

/// (when, key) of each task ticked on `root`'s HEAD inside the window (the module's doc), each once, oldest first, `only` holding
/// to a feature as [`super::landed`] does.
///
/// # Errors
///
/// git's output that is not UTF-8.
pub fn on_main(root: &Path, (lo, hi): (f64, f64), only: &str) -> Result<Vec<(f64, Key)>, Raised> {
    let (since, until) = (
        format!("--since={}", iso_of(lo)),
        format!("--until={}", iso_of(hi)),
    );
    let format = format!("--format={MARK}%ct");
    let log = git(
        root,
        &[
            "log",
            "HEAD",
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

/// `landed` (`make land`'s) with each task of `ticked` it does not hold, after it.
#[must_use]
pub fn with(mut landed: Vec<(f64, Key)>, ticked: Vec<(f64, Key)>) -> Vec<(f64, Key)> {
    for (t, k) in ticked {
        if !landed.iter().any(|(_, x)| *x == k) {
            landed.push((t, k));
        }
    }
    landed
}

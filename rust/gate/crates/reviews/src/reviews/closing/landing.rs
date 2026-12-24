// The state of a round-arbiter tooling fix, read from its tracked rows in the tree judged.
//
// The state is a row of the `arbiter.jsonl` of the feature the ruling stands in, written by the commit that carries or pends the fix.
// `make builder-done ... ARBITER_FIX=` commits the done row `{fix_of, status: done, note, test, task, utc}` with the work.
// `make arbiter-fix-done ... LANDING=<task>` files a pending row of the same fields onto `staging`, its `task` the one whose hand-in
// carries the fix (`<feature number> <task>`, as `486 T11`). Every reader takes the rows of the tree it judges, so a fix is done where
// its hand-in is and open where it is not. State kept outside the branches could not say that: a fix would read open on a branch that
// holds its hand-in, and done after the hand-in was ejected.
//
// - A done row closes the fix (`open_fixes_in`). A pending row leaves it open until its task is ticked in the same tree
//   ([`ticked_by_task`]), which [`super::open_fixes`] reads as done, because a box is ticked inside the hand-in that carries its work.
// - The hold on a tick ([`fix_hold_landing`]) lets pass a fix pending on one of the tasks being ticked, whichever feature's, and says of
//   one pending on another task that it is made, asking nothing. A fix whose task is being worked holds only the ruling's task, the
//   fix's own and the feature's closing (`l7r_lane::fix_task`). Where no open task cites the ruling, the refusal names the citation.
// - No landing, promotion or hand tick writes a row. An eject's revert takes the ejected hand-in's own row out with its work, so the
//   fix reads open again.

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use l7r_gate_core::spec_dir;
use l7r_lane::fix_task::{self, Fix};
use l7r_records::features::marks::same_tree;
use serde_json::Value;

use super::super::gm_review::name;
use l7r_check_rounds::checks::arbiter::spec_dirs;

use super::{hold_made, open_fixes, open_fixes_in};

fn text(e: &Value, k: &str) -> String {
    e.get(k).and_then(Value::as_str).unwrap_or("").to_owned()
}

// One task a landing ticks: its feature's directory name and its plain id.
pub type Ticked = (String, String);

// `tasks` of the feature whose directory is `d`, each qualified by the directory's name.
#[must_use]
pub fn of(d: &Path, tasks: &[String]) -> Vec<Ticked> {
    let feature = name(d);
    tasks.iter().map(|t| (feature.clone(), t.clone())).collect()
}

// The last `pending` row of each fix in `rows` (an `arbiter.jsonl`'s text) still open there, in the order the fixes opened.
#[must_use]
pub fn pending_in(rows: &str) -> Vec<Value> {
    let parsed: Vec<Value> = rows
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect();
    open_fixes_in(rows)
        .into_iter()
        .filter_map(|(t, _)| {
            parsed
                .iter()
                .rev()
                .find(|r| text(r, "status") == "pending" && text(r, "fix_of") == t)
                .cloned()
        })
        .collect()
}

// [`pending_in`] of the log of the feature directory `d`.
#[must_use]
pub fn pending(d: &Path) -> Vec<Value> {
    pending_in(&std::fs::read_to_string(d.join("arbiter.jsonl")).unwrap_or_default())
}

// The task a fix's row names (`<feature number> <task>`), as `root`'s tree holds it: the one directory of that number (or that whole
// name) under its `specs/`, and the id. None where there is not exactly one.
#[must_use]
pub fn task_of(row: &Value, root: &Path) -> Option<Ticked> {
    let named = text(row, "task");
    let (feature, id) = named.split_once(' ')?;
    // a task moved to another feature is read where it stands now
    if let Some((f, t)) = l7r_records::features::moved::moved_to(root, feature, id) {
        return match spec_dirs(root, &format!("{f}-")).as_slice() {
            [one] => Some((name(one), t)),
            _ => None,
        };
    }
    if spec_dir::dir(root, feature).is_dir() {
        return Some((feature.to_owned(), id.to_owned()));
    }
    match spec_dirs(root, &format!("{feature}-")).as_slice() {
        [one] => Some((name(one), id.to_owned())),
        _ => None,
    }
}

// Is the task `t` ticked in `root`'s tree, by its feature's tasks and their archive?
fn ticked_in(t: &Ticked, root: &Path) -> bool {
    use l7r_records::features::tasks::{all_text, archived};
    all_text(&spec_dir::dir(root, &t.0)).is_ok_and(|text| archived(&text, &t.1))
}

// The tree a feature directory `d`, open or archived, stands in; none where `d` is no feature's directory.
fn root_of(d: &Path) -> Option<PathBuf> {
    let (tree, rel) = l7r_records::features::lookup::place_of(d);
    spec_dir::feature_of(&rel).map(|_| tree)
}

// The triggers of `d`'s fixes pending on a task ticked in `d`'s own tree. They are done there, as the hand-in that ticked the task
// carries the fix, so [`super::open_fixes`] leaves them out.
#[must_use]
pub fn ticked_by_task(d: &Path) -> Vec<String> {
    let Some(root) = root_of(d) else {
        return Vec::new();
    };
    pending(d)
        .iter()
        .filter(|r| task_of(r, &root).is_some_and(|t| ticked_in(&t, &root)))
        .map(|r| text(r, "fix_of"))
        .collect()
}

// The feature directories that stand in the coordinator's tree and not in `root`'s; none where `root` is that tree. A feature that `make
// file-staged` held back is only there, so a pool or lane tree lacks it. The arbiter's `fix_home` looks here after the tree's own
// directories, to refuse a hand-in's fix whose ruling stands there.
#[must_use]
pub fn held_homes(root: &Path) -> Vec<PathBuf> {
    let clone = l7r_base::layout::Layout::of(root)
        .map(|l| l.coordinator())
        .filter(|c| !same_tree(c, root));
    // `all` gives both the open features and the archived ones
    let mut out: Vec<PathBuf> = clone
        .map(|c| spec_dir::all(&c))
        .unwrap_or_default()
        .into_iter()
        .filter(|d| !spec_dir::dir(root, &name(d)).exists())
        .collect();
    out.sort_by_key(|d| name(d));
    out
}

// The open fixes of `d` that a landing rooted at `root` and ticking `tasks` (of every feature) does not carry, none of them pending on
// one of `tasks`; and `d`'s pending rows. `ticks` are the tasks of `d` asked about: a fix whose task is being worked is left out where
// none of them has a part in it. An empty `ticks` asks for `d`'s closing, which every open fix holds.
fn uncarried(
    d: &Path,
    root: &Path,
    tasks: &[Ticked],
    ticks: &[String],
) -> (Vec<(String, String)>, Vec<Value>) {
    let rows = pending(d);
    let carried: Vec<String> = rows
        .iter()
        .filter(|r| task_of(r, root).is_some_and(|t| tasks.contains(&t)))
        .map(|r| text(r, "fix_of"))
        .collect();
    let fixes = open_fixes(d)
        .into_iter()
        .filter(|(t, _)| !carried.contains(t))
        .filter(|(t, _)| ticks.is_empty() || !spared(d, root, t, &rows, ticks))
        .collect();
    (fixes, rows)
}

// Calls `ask` with the fix of `trigger`, open in `d`, and the task its row in `pending` names.
fn with_fix<T>(
    d: &Path,
    root: &Path,
    trigger: &str,
    pending: &[Value],
    ask: impl Fn(Fix, Option<&Ticked>) -> T,
) -> T {
    let rows = std::fs::read_to_string(d.join("arbiter.jsonl")).unwrap_or_default();
    let home = name(d);
    let fix = Fix {
        root,
        home: home.split('-').next().unwrap_or_default(),
        rows: &rows,
        trigger,
    };
    let on = pending
        .iter()
        .find(|r| text(r, "fix_of") == trigger)
        .and_then(|r| task_of(r, root));
    ask(fix, on.as_ref())
}

// Whether the fix of `trigger`, open in `d`, holds none of `ticks`: its task is being worked, and none of them is the ruling's or the
// fix's own.
fn spared(d: &Path, root: &Path, trigger: &str, pending: &[Value], ticks: &[String]) -> bool {
    let common = l7r_check_rounds::checks::common_dir(root);
    with_fix(d, root, trigger, pending, |fix, on| {
        fix_task::worked(fix, &common, on) && !fix_task::concerns(fix, ticks)
    })
}

// What a tick of `ticks` is told of a fix that no open task cites: the citation that would let it through. None where it would not: for
// the closing (no `ticks`) and for the ruling's own task, which the fix holds all the same.
fn uncited(
    d: &Path,
    root: &Path,
    trigger: &str,
    pending: &[Value],
    ticks: &[String],
) -> Option<String> {
    let citation = with_fix(d, root, trigger, pending, |fix, on| {
        fix_task::uncited(fix, on).filter(|_| !ticks.is_empty() && !fix_task::concerns(fix, ticks))
    })?;
    Some(format!("no open task cites this ruling, so it holds every tick of the feature: add {citation} to the line of the open task that builds the fix, on staging - this tick then passes while a builder holds that task or make prioritize names it"))
}

// [`super::fix_hold`] of `d` for a tick of `tasks` (the landing's or the hand-in's, of every feature) in the tree `root`. A fix pending
// on one of them is left out, since that tick is of the hand-in that carries it. A fix made and pending on another task is named with
// that task, and no one is asked to make it again. Under one that no open task cites stands the citation to add. `ticks` are the tasks of `d` asked about, none for its closing ([`uncarried`]).
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held
#[must_use]
pub fn fix_hold_landing(d: &Path, root: &Path, tasks: &[Ticked], ticks: &[String]) -> String {
    let (fixes, rows) = uncarried(d, root, tasks, ticks);
    let made = |t: &str| {
        rows.iter().find(|r| text(r, "fix_of") == t).map(|r| {
            format!("made, pending on {}: done where that task's hand-in ticks it - this tick waits for it", text(r, "task"))
        })
    };
    hold_made(&fixes, &made, &|t| uncited(d, root, t, &rows, ticks))
}

// The pending rows a tick waits on: each fix open in `d` that a tick of `tasks` in `root` does not carry, made and pending on another
// task. `d`'s ticks would be refused ([`fix_hold_landing`]) until that task's hand-in carries it, so the lane's snapshot batch holds
// such a feature's changes out before it runs its gate for nothing. A fix open and not yet made is none of these. `ticks` as
// [`fix_hold_landing`] takes them.
#[must_use]
pub fn waiting(d: &Path, root: &Path, tasks: &[Ticked], ticks: &[String]) -> Vec<Value> {
    let (fixes, rows) = uncarried(d, root, tasks, ticks);
    fixes
        .iter()
        .filter_map(|(t, _)| rows.iter().find(|r| text(r, "fix_of") == *t).cloned())
        .collect()
}

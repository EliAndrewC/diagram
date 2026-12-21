// A round-arbiter tooling fix's state, READ FROM ITS TRACKED ROWS in the tree judged (486 T16, plan D8; spec US2 scenario 5,
// FR-011, FR-004).
//
// A fix's state is a row of its home's `arbiter.jsonl`, written by the commit that carries or pends it (486 T11, the arbiter's
// `pend_fix`): `make builder-done ... ARBITER_FIX=` commits the DONE row `{fix_of, status: done, note, test, task, utc}` with the
// work, and `make arbiter-fix-done ... LANDING=<task>` a PENDING row `{fix_of, status: pending, note, test, task, utc}`, filed onto
// `staging`, its `task` the one whose hand-in carries the fix (`<feature number> <task>`, `486 T11`). So every reader reads the
// rows of the tree it judges - a pool tree at `staging`, the lane's candidate at `develop`'s snapshot, the clone - and a fix is done
// where its hand-in is and open where it is not:
//
// - a DONE row closes the fix (`open_fixes_in`); a PENDING row leaves it open until its task is ticked in the same tree
//   ([`ticked_by_task`]: since 486 T05 a box ticks inside the hand-in that carries its work, so the tick is that hand-in), which
//   [`super::open_fixes`] reads as done;
// - the first pass's hold ([`fix_hold_landing`]) carries a fix pending on one of the tasks it ticks, of any feature (468 T167: a fix
//   made in one feature's task for another's ruling), and names one pending on another task made, asking nothing made; one whose
//   task is being worked holds the ruling's task, the fix's own and the feature's closing alone (494 T75, `l7r_lane::fix_task`);
// - nothing is SETTLED at a landing, a promotion or a hand tick: no row is written there (the old `settle_landing` and
//   `settle_ticked`, 451 T182, 477 T204, T518, are gone), and an eject's revert takes the ejected hand-in's own row out with its
//   work (`land`'s `eject_revert/untick.rs`), so the fix reads open again.
//
// WHY: the pending entry of the clone's git directory (`arbiter-fix-landing.json`, 451 T182 to 477 T518) was state a branch's work
// depended on that no branch carried - a landing settled it in a tick commit of its own on main, so a fix read open on `develop`
// though its hand-in stood there, and a done row stood on main after its hand-in was ejected (486's request).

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

// One task a landing ticks: its feature's directory name and its plain id (468 T167).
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

// The task a fix's row names (`<feature number> <task>`, 486 T11) as one `root`'s tree holds it: the one directory under its
// `specs/` of that number (or that whole name) and the id; none where there is not exactly one.
#[must_use]
pub fn task_of(row: &Value, root: &Path) -> Option<Ticked> {
    let named = text(row, "task");
    let (feature, id) = named.split_once(' ')?;
    // a task the map moved is read where it stands now (489 T27, plan D10 (b))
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

// Is the task `t` ticked in `root`'s tree - archived in its feature's tasks as they stand (tasks.md and its archive, 477 T204)?
fn ticked_in(t: &Ticked, root: &Path) -> bool {
    use l7r_records::features::tasks::{all_text, archived};
    all_text(&spec_dir::dir(root, &t.0)).is_ok_and(|text| archived(&text, &t.1))
}

// The tree a feature directory `d` stands in, either layout (498 T03); none where `d` is no feature's directory.
fn root_of(d: &Path) -> Option<PathBuf> {
    let (tree, rel) = l7r_records::features::lookup::place_of(d);
    spec_dir::feature_of(&rel).map(|_| tree)
}

// The triggers of `d`'s fixes PENDING on a task ticked in `d`'s own tree: done there, as the hand-in that ticked the task carries
// the fix (486 T16, plan D8). [`super::open_fixes`] leaves them out.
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

// THE CLONE'S FEATURE DIRECTORIES `root`'s TREE LACKS (477 T254): a feature `make file-staged` held back stands in the clone (the
// coordinator's tree) alone, so a pool or lane tree at `staging`'s tip has none of it - none where `root` is the clone. Its reader:
// the arbiter's `fix_home`, after the tree's own directories, which refuses a hand-in's fix whose ruling stands there (486 T11).
#[must_use]
pub fn held_homes(root: &Path) -> Vec<PathBuf> {
    let clone = l7r_base::layout::Layout::of(root)
        .map(|l| l.coordinator())
        .filter(|c| !same_tree(c, root));
    // either layout (498 T03)
    let mut out: Vec<PathBuf> = clone
        .map(|c| spec_dir::all(&c))
        .unwrap_or_default()
        .into_iter()
        .filter(|d| !spec_dir::dir(root, &name(d)).exists())
        .collect();
    out.sort_by_key(|d| name(d));
    out
}

// The open fixes of `d` (read in its own tree, [`super::open_fixes`]) a landing rooted at `root` ticking `tasks` (of every
// feature) does not carry - none pending on one of `tasks` - and `d`'s pending rows. Of those, one whose task is being worked is
// left out where `ticks`, the tasks of `d` asked about, have no part in it (494 T75); no `ticks` asks for `d`'s closing, which
// every open fix holds.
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

// Whether the fix of `trigger`, open in `d`, holds none of `ticks`: its task is being worked, and none of them is the ruling's or
// the fix's own (494 T75).
fn spared(d: &Path, root: &Path, trigger: &str, pending: &[Value], ticks: &[String]) -> bool {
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
    let common = l7r_check_rounds::checks::common_dir(root);
    fix_task::worked(fix, &common, on.as_ref()) && !fix_task::concerns(fix, ticks)
}

// [`super::fix_hold`] of `d` for a tick of `tasks` (the landing's or the hand-in's, of every feature) in the tree `root`: a fix
// pending on one of them is carried by it, its tick the hand-in that carries the fix (486 T16), and left out. A FIX MADE AND
// PENDING ON ANOTHER TASK (477 T196) is named with that task and asked made by no one: lane-327 refused 484's ticks with "make it"
// for a fix 477 T187 had made. `ticks` are the tasks of `d` asked about, none for its closing ([`uncarried`]).
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held
#[must_use]
pub fn fix_hold_landing(d: &Path, root: &Path, tasks: &[Ticked], ticks: &[String]) -> String {
    let (fixes, rows) = uncarried(d, root, tasks, ticks);
    let made = |t: &str| {
        rows.iter().find(|r| text(r, "fix_of") == t).map(|r| {
            format!("made, pending on {}: done where that task's hand-in ticks it - this tick waits for it", text(r, "task"))
        })
    };
    hold_made(&fixes, &made)
}

// THE PENDING ROWS A TICK WAITS ON (477 T196): each fix open in `d` that a tick of `tasks` in `root` does not carry, made and pending
// on another task - so `d`'s ticks would be refused ([`fix_hold_landing`]) until that task's hand-in carries it. The lane's
// snapshot batch holds such a feature's changes out before its gate (lane-327, 2026-12-08: 3.5 minutes run to refuse 484 T25-T27
// and T29). A fix open and not yet made is none of these. `ticks` as [`fix_hold_landing`] takes them.
#[must_use]
pub fn waiting(d: &Path, root: &Path, tasks: &[Ticked], ticks: &[String]) -> Vec<Value> {
    let (fixes, rows) = uncarried(d, root, tasks, ticks);
    fixes
        .iter()
        .filter_map(|(t, _)| rows.iter().find(|r| text(r, "fix_of") == *t).cloned())
        .collect()
}

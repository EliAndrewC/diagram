//! A LANE REPAIR THE SESSION CANNOT WORK, PASSED OVER (468 T163; the GM 2026-12-05: "I keep seeing this stop hook error over and over
//! again, which looks like it is costing us a lot of extra turns and tokens"): [`super::offer`] passes over an open entry
//! - HELD by `make pool-hold TASKS=r<n>` (`crate::pool_hold`), until `make pool-hold CLEAR=1` or a tree taken for it - or SET ASIDE by
//!   a `SCHED_OK` that named it at a Stop, kept with its line while the entry reads the same ([`Reader::state`]: its command, its
//!   ejected changes and its feature's open tooling fixes) in `crate::sched_pass`'s own record, never the hold (470 T158);
//! - WAITING ON A ROUND-ARBITER TOOLING FIX open on `origin/main` in its own feature's `arbiter.jsonl` (`checks::arbiter::
//!   open_fixes_in`) - made and pending on another task's hand-in (the fix's last `pending` row, `make arbiter-fix-done LANDING=`'s,
//!   in that `arbiter.jsonl` on `staging`, else `develop`: 486 T11, T22), or not made yet - since its builder's hand-in would be
//!   refused at its tick the same way, until that fix's done row is on main. An entry of the task the fix is pending on carries it,
//!   and an arbiter's own entry, a fix-up and a `main` entry are never held so.
//!   So does an entry of the task a done row on `develop` or `staging` names (its note's `(landed with <feature> <task>)`, 477 T352,
//!   or its `task`, `<number> <task>`, a hand-in's done row since 486 T11): its
//!   landing ticked it and settled the fix there, the pending entry forgotten as it pushed, and the lane then ejected it - the
//!   repair IS the fix. WHY: on 2026-12-10 `make builder-next` passed over 477 T151's repair r443 as waiting on
//!   `ask:t151-hold-three-occurrences` (open, not yet made), the fix T151 built, and it was briefed by hand with a `SCHED_OK`.
//!
//! WHY: from ~04:10Z on 2026-12-05 r224 (463 T151), rehanding a change ejected because 468 T156's fix for
//! `ask:tier-463-T149-T153-T155-stuck` was not yet on main, was the pool-idle Stop's pick at every turn (a `SCHED_OK` satisfied one
//! Stop only), and the memory line's yield to an owed repair (470 T28) and the count's pass (470 T66), which read this offer, held
//! room for it that refused every other tree. Passed over, it is said once, by `make builder-next`'s passed list, with its reason.
// GUARD_EDIT_OK: feature 468 T163 - adding an operation, the lane repairs passed over as held, set aside or waiting on a tooling fix
// GUARD_EDIT_OK: feature 477 T352 - the module's account of a repair that carries its fix through a done row on develop or staging

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::{staged, Repair, FIXUP};
// GUARD_EDIT_OK: feature 477 T352 - the branches a fix's done row is read on before it reaches main
use crate::builder_queue::policy::on_main::{DEVELOP, STAGING};
use crate::pool_hold::{self, Held};
// GUARD_EDIT_OK: feature 470 T158 - a repair set aside by a SCHED_OK while its state reads the same, read from sched-pass.json
use crate::sched_pass::{self, Pass};

// GUARD_EDIT_OK: feature 486 T22 - a fix's pending task read from its tracked rows on staging and develop, the git-directory entry
// arbiter-fix-landing.json (no writer since 486 T11) no longer read
/// The readings one offer shares: the hold, and each feature's open fixes on `origin/main` and its `arbiter.jsonl` on `staging` and
/// `develop`, read once asked.
pub(in crate::builder_queue) struct Reader<'a> {
    common: &'a Path,
    hold: Vec<Held>,
    passes: Vec<Pass>,
    open: BTreeMap<String, Vec<(String, String)>>,
    // GUARD_EDIT_OK: feature 477 T352 - each feature's fix carriers on develop and staging, read once asked
    landed: BTreeMap<String, Vec<(String, String)>>,
    pending: BTreeMap<String, Vec<(String, String)>>,
}

impl<'a> Reader<'a> {
    pub(in crate::builder_queue) fn new(common: &'a Path) -> Self {
        Self {
            common,
            hold: pool_hold::read(common),
            passes: sched_pass::read(common),
            open: BTreeMap::new(),
            // GUARD_EDIT_OK: feature 477 T352 - the carriers' cache
            landed: BTreeMap::new(),
            pending: BTreeMap::new(),
        }
    }

    // GUARD_EDIT_OK: feature 470 T158 - a repair's remembered state carries its feature's open tooling fixes (tier finding f238)
    /// `r`'s state as a remembered `SCHED_OK` stands over it (468 T173, tier finding f238 on T163): [`Repair::state`], then the
    /// triggers of its feature's tooling fixes open on `origin/main` - so the pass ends when such a fix lands, which the entry alone
    /// never showed.
    pub(in crate::builder_queue) fn state(&mut self, r: &Repair) -> String {
        let fixes: Vec<String> = self
            .open_on_main(&r.key)
            .into_iter()
            .map(|(t, _)| t)
            .collect();
        if fixes.is_empty() {
            r.state()
        } else {
            format!("{} fixes: {}", r.state(), fixes.join(" "))
        }
    }

    // GUARD_EDIT_OK: feature 470 T158 - a repair held by make pool-hold, or set aside by a SCHED_OK's pass while its state stands
    /// Why `r` is passed over as held, set aside or waiting on a tooling fix; none where it is not.
    pub(super) fn why(&mut self, r: &Repair) -> Option<String> {
        if let Some(h) = pool_hold::holding(&self.hold, &r.id) {
            return Some(format!(
                "held, make pool-hold ({}; make pool-hold CLEAR=1 TASKS=\"{}\" lifts it)",
                h.reason, r.id
            ));
        }
        // GUARD_EDIT_OK: feature 477 T493 - a run list passes over no lane repair: 477 T344 offered only a listed one, and the
        // lane's fix-up r499 (lane-447, its tasks unlisted) was neither the runner's pick nor the count's owed pass for 4 h
        if self.passes.iter().any(|p| p.name == r.id) {
            let state = self.state(r);
            if let Some(p) = sched_pass::standing(&self.passes, &r.id, &state) {
                return Some(p.said());
            }
        }
        if r.why == "arbiter" || r.kind == FIXUP || r.key == staged::MAIN_KEY {
            return None;
        }
        let fixes = self.open_on_main(&r.key);
        // GUARD_EDIT_OK: feature 477 T352 - the done rows on develop and staging read only where a fix is open on main
        if fixes.is_empty() {
            return None;
        }
        // GUARD_EDIT_OK: feature 486 T22 - the task a fix is pending on, read from its tracked pending row
        let pending = self.pending(&r.key);
        let landed = self.landed(&r.key);
        fixes.iter().find_map(|(trigger, _)| {
            let made = pending
                .iter()
                .find(|(t, _)| t == trigger)
                .and_then(|(_, named)| named.split_once(' '))
                .map(|(k, t)| (k.to_owned(), t.to_owned()));
            // the repair of the task the fix is pending on carries it
            if made.as_ref().is_some_and(|(k, t)| *k == r.key && r.tasks.contains(t)) {
                return None;
            }
            // GUARD_EDIT_OK: feature 477 T352 - the repair of the task a done row on develop or staging names carries the fix
            if landed.iter().any(|(t, task)| t == trigger && r.tasks.contains(task)) {
                return None;
            }
            let state = made.map_or_else(
                || "open, not yet made".to_owned(),
                |(k, t)| format!("made, pending on {k} {t}: done where that task's hand-in lands"),
            );
            Some(format!("waits on the round arbiter's tooling fix {trigger} ({state}): its hand-in's ticks would be refused the same way until that fix lands"))
        })
    }

    // GUARD_EDIT_OK: feature 486 T22 - the pending rows on staging and develop in place of the retired git-directory entry
    /// Each (trigger, task) a `pending` row of feature `key`'s `arbiter.jsonl` names (`make arbiter-fix-done LANDING=`'s, its task
    /// `<number> <task>`, 486 T11), the last row first, `staging`'s before `develop`'s - read in the coordinator's tree.
    fn pending(&mut self, key: &str) -> Vec<(String, String)> {
        let common = self.common;
        self.pending
            .entry(key.to_owned())
            .or_insert_with(|| {
                [STAGING, DEVELOP]
                    .iter()
                    .filter_map(|at| rows_at(common, key, at))
                    .flat_map(|(_, rows)| {
                        let mut on: Vec<(String, String)> = rows
                            .lines()
                            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                            .filter(|r| r["status"] == "pending")
                            .filter_map(|r| {
                                Some((
                                    r["fix_of"].as_str()?.to_owned(),
                                    r["task"].as_str()?.to_owned(),
                                ))
                            })
                            .collect();
                        on.reverse();
                        on
                    })
                    .collect()
            })
            .clone()
    }

    /// Feature `key`'s open tooling fixes as `origin/main` holds its `arbiter.jsonl`, read in the coordinator's tree; none where it
    /// cannot be read.
    fn open_on_main(&mut self, key: &str) -> Vec<(String, String)> {
        let common = self.common;
        self.open
            .entry(key.to_owned())
            .or_insert_with(|| {
                rows_at(common, key, "origin/main")
                    .map(|(_, rows)| crate::checks::arbiter::open_fixes_in(&rows))
                    .unwrap_or_default()
            })
            .clone()
    }

    // GUARD_EDIT_OK: feature 477 T352 - the tasks the done rows on develop and staging name as having landed each fix
    /// Each (trigger, task) a done row of feature `key`'s `arbiter.jsonl` on `develop` or `staging` names as its fix's carrier -
    /// its `task` (`<number> <task>`, a hand-in's done row, 486 T11) or else its note ending `(<how> with <feature> <task>)`, the
    /// form the landing's `row_of` wrote before it - read in the coordinator's tree.
    fn landed(&mut self, key: &str) -> Vec<(String, String)> {
        let common = self.common;
        self.landed
            .entry(key.to_owned())
            .or_insert_with(|| {
                [DEVELOP, STAGING]
                    .iter()
                    .filter_map(|at| rows_at(common, key, at))
                    .flat_map(|(dir, rows)| carriers(&dir, &rows))
                    .collect()
            })
            .clone()
    }
}

// GUARD_EDIT_OK: feature 477 T352 - one reading of a feature's arbiter.jsonl at a ref, shared by origin/main's and develop's
/// Feature `key`'s directory and its `arbiter.jsonl` at `at`, read in the coordinator's tree; none where either cannot be read.
fn rows_at(common: &Path, key: &str, at: &str) -> Option<(String, String)> {
    let tree = crate::layout::Layout::from_common(common).coordinator();
    let dir = std::fs::read_dir(tree.join("specs"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|d| d.file_name().to_string_lossy().into_owned())
        .find(|n| n == key || n.starts_with(&format!("{key}-")))?;
    let out = crate::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&tree)
            .args(["show", &format!("{at}:specs/{dir}/arbiter.jsonl")]),
    )
    .ok()
    .filter(|o| o.status.success())?;
    let rows = String::from_utf8_lossy(&out.stdout).into_owned();
    Some((dir, rows))
}

/// The (trigger, task) of each done row in `rows` whose `task` is `<dir's number> <task>` (486 T11), or with no `task`, whose note
/// ends `(<how> with <dir> <task>)`: the task of feature `dir` it landed with.
fn carriers(dir: &str, rows: &str) -> Vec<(String, String)> {
    rows.lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|r| r["status"] == "done")
        .filter_map(|r| {
            // GUARD_EDIT_OK: feature 486 T22 - a hand-in's done row (486 T11) names its task `<number> <task>`, its note no carrier
            let number = dir.split('-').next().unwrap_or(dir);
            if let Some((n, task)) = r["task"].as_str().and_then(|t| t.split_once(' ')) {
                let trigger = r["fix_of"].as_str()?.to_owned();
                return (n == number).then(|| (trigger, task.to_owned()));
            }
            let note = r["note"].as_str()?.strip_suffix(')')?;
            let words: Vec<&str> = note.rsplit_once('(')?.1.split_whitespace().collect();
            let [_, "with", feature, task] = words[..] else {
                return None;
            };
            let trigger = r["fix_of"].as_str()?.to_owned();
            (feature == dir).then(|| (trigger, task.to_owned()))
        })
        .collect()
}

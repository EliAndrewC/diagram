//! A LANE REPAIR THE SESSION CANNOT WORK, PASSED OVER (468 T163; the GM 2026-12-05: "I keep seeing this stop hook error over and over
//! again, which looks like it is costing us a lot of extra turns and tokens"): [`super::offer`] passes over an open entry
//! - HELD by `make pool-hold TASKS=r<n>` (`crate::pool_hold`), until `make pool-hold CLEAR=1` or a tree taken for it - or SET ASIDE by
//!   a `SCHED_OK` that named it at a Stop, kept with its line while the entry reads the same ([`Reader::state`]: its command, its
//!   ejected changes and its feature's open tooling fixes) in `crate::sched_pass`'s own record, never the hold (470 T158);
//! - WAITING ON A ROUND-ARBITER TOOLING FIX open on `origin/main` in its own feature's `arbiter.jsonl` (`checks::arbiter::
//!   open_fixes_in`) - made and pending on another task's landing (`arbiter-fix-landing.json` of the git common directory), or not
//!   made yet - since its builder's hand-in would be refused at its tick the same way, until that fix's done row is on main. An entry
//!   of the task the fix is pending on carries it, and an arbiter's own entry, a fix-up and a `main` entry are never held so.
//!
//! WHY: from ~04:10Z on 2026-12-05 r224 (463 T151), rehanding a change ejected because 468 T156's fix for
//! `ask:tier-463-T149-T153-T155-stuck` was not yet on main, was the pool-idle Stop's pick at every turn (a `SCHED_OK` satisfied one
//! Stop only), and the memory line's yield to an owed repair (470 T28) and the count's pass (470 T66), which read this offer, held
//! room for it that refused every other tree. Passed over, it is said once, by `make builder-next`'s passed list, with its reason.
// GUARD_EDIT_OK: feature 468 T163 - adding an operation, the lane repairs passed over as held, set aside or waiting on a tooling fix

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::{staged, Repair, FIXUP};
use crate::pool_hold::{self, Held};
// GUARD_EDIT_OK: feature 470 T158 - a repair set aside by a SCHED_OK while its state reads the same, read from sched-pass.json
use crate::sched_pass::{self, Pass};

/// The pending fixes' file of the git common directory (the gate's `reviews::closing::landing::PENDING`: a copy, since this crate
/// cannot build on the gate's).
const PENDING: &str = "arbiter-fix-landing.json";

/// The readings one offer shares: the hold, the pending fixes, and each feature's open fixes on `origin/main`, read once asked.
pub(in crate::builder_queue) struct Reader<'a> {
    common: &'a Path,
    hold: Vec<Held>,
    passes: Vec<Pass>,
    // GUARD_EDIT_OK: feature 477 T344 - the run list, which passes over every repair not of its own tasks
    run: Option<crate::pool_hold::run::Run>,
    pending: Option<Vec<Value>>,
    open: BTreeMap<String, Vec<(String, String)>>,
}

impl<'a> Reader<'a> {
    pub(in crate::builder_queue) fn new(common: &'a Path) -> Self {
        Self {
            common,
            hold: pool_hold::read(common),
            passes: sched_pass::read(common),
            // GUARD_EDIT_OK: feature 477 T344 - the run list read once an offer
            run: crate::pool_hold::run::read(common),
            pending: None,
            open: BTreeMap::new(),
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
        // GUARD_EDIT_OK: feature 477 T344 - under a run list only a repair listed by its id, or of a listed task, is offered, so the
        // handout's yield and the memory line's room are never kept for one the run does not work
        if let Some(run) = &self.run {
            let listed = run.place(&r.id).is_some()
                || r.tasks
                    .iter()
                    .any(|t| run.place(&format!("{} {t}", r.key)).is_some());
            if !listed {
                return Some(crate::builder_queue::policy::run::OFF.to_owned());
            }
        }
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
        let pending = self.pending();
        fixes.iter().find_map(|(trigger, _)| {
            let on = pending.iter().find(|p| p["trigger"] == trigger.as_str());
            let made = on.map(|p| {
                let key: String = p["feature"]
                    .as_str()
                    .unwrap_or_default()
                    .chars()
                    .take_while(char::is_ascii_digit)
                    .collect();
                (key, p["task"].as_str().unwrap_or_default().to_owned())
            });
            // the repair of the task the fix is pending on carries it
            if made.as_ref().is_some_and(|(k, t)| *k == r.key && r.tasks.contains(t)) {
                return None;
            }
            let state = made.map_or_else(
                || "open, not yet made".to_owned(),
                |(k, t)| format!("made under {k} {t}, settling on its landing"),
            );
            Some(format!("waits on the round arbiter's tooling fix {trigger} ({state}): its hand-in's ticks would be refused the same way until that fix lands"))
        })
    }

    fn pending(&mut self) -> Vec<Value> {
        self.pending
            .get_or_insert_with(|| {
                let text = std::fs::read_to_string(self.common.join(PENDING)).unwrap_or_default();
                serde_json::from_str::<Vec<Value>>(&text).unwrap_or_default()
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
                let tree = crate::layout::Layout::from_common(common).coordinator();
                let dir = std::fs::read_dir(tree.join("specs"))
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|d| d.file_name().to_string_lossy().into_owned())
                    .find(|n| n == key || n.starts_with(&format!("{key}-")));
                let Some(dir) = dir else {
                    return Vec::new();
                };
                let rows = crate::spawn::output(
                    std::process::Command::new("git")
                        .arg("-C")
                        .arg(&tree)
                        .args(["show", &format!("origin/main:specs/{dir}/arbiter.jsonl")]),
                )
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
                .unwrap_or_default();
                crate::checks::arbiter::open_fixes_in(&rows)
            })
            .clone()
    }
}

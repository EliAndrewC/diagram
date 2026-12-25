// A LANE REPAIR THE SESSION CANNOT WORK, PASSED OVER. Offered all the same, such an entry would be the pool-idle Stop's pick at
// every turn, and the memory line's yield to an owed repair and the count's pass, which read this offer, would hold room for it and
// refuse every other tree. Passed over, it is said once, by `make builder-next`'s passed list, with its reason. [`super::offer`]
// passes over an open entry
// - HELD by `make pool-hold TASKS=r<n>` (`l7r_lane::pool_hold`), until `make pool-hold CLEAR=1` or a tree taken for it; or
// - SET ASIDE by a `SCHED_OK` that named it, kept with its line while the entry reads the same ([`Reader::state`]: its command, its
//   ejected changes and its feature's open tooling fixes) in `crate::sched_pass`'s own record, never the hold; or
// - WAITING ON A ROUND-ARBITER TOOLING FIX open on `staging` in its own feature's `arbiter.jsonl`
//   (`checks::arbiter::open_fixes_in`), whether made and pending on another task's hand-in or not made yet, since its builder's
//   hand-in would be refused at its tick the same way until that fix's done row is on `staging`.
//
// The task a fix is pending on is named by the fix's last `pending` row (`make arbiter-fix-done LANDING=`'s) in that
// `arbiter.jsonl` on `staging`, else `develop`. These carry the fix themselves and are not held for it:
// - an entry of the task the fix is pending on;
// - one whose task's line cites the fix's `ask:` trigger: its builder builds the fix;
// - an arbiter's entry answering that very ruling - one answering ANOTHER ruling is held like any;
// - an entry of the task a done row on `develop` or `staging` names (its `task`, `<number> <task>`, or its note's `(landed with
//   <feature> <task>)`): its landing ticked it and settled the fix there, and the lane then ejected it, so the repair IS the fix;
//
// Nor is an entry held while the fix's own task is being worked, unless one of its tasks is the ruling's own ([`Reader::spared`]).
// A fix-up and a `main` entry are never held for a fix.
//
// The same wait passes over a task of the feature (`policy::fix_wait`), and the fix's own task passes the builder count as a repair
// does (`handout::refusal_in`).

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::{staged, Repair, FIXUP};
use crate::builder_queue::branches::DEVELOP;
use l7r_base::names::STAGING;
use l7r_lane::fix_task::{self, Fix};
use l7r_lane::pool_hold::{self, Held};
// PROCESS: BUILDER_SCHEDULING_POLICY.pass_kept
use crate::sched_pass::{self, Pass};

// The readings one offer shares: the holds and passes, and for each feature, read once asked, its open fixes and its rows on
// `staging`, its pending and done rows on `staging` and `develop`, its tasks' lines and whether a fix's task is being worked.
pub(in crate::builder_queue) struct Reader<'a> {
    common: &'a Path,
    hold: Vec<Held>,
    passes: Vec<Pass>,
    open: BTreeMap<String, Vec<(String, String)>>,
    rows: BTreeMap<String, String>,
    worked: BTreeMap<(String, String), bool>,
    landed: BTreeMap<String, Vec<(String, String)>>,
    pending: BTreeMap<String, Vec<(String, String)>>,
    lines: BTreeMap<String, String>,
}

impl<'a> Reader<'a> {
    pub(in crate::builder_queue) fn new(common: &'a Path) -> Self {
        Self {
            common,
            hold: crate::builder_queue::policy::passed::holds(
                common.parent().unwrap_or(common),
                common,
            ),
            passes: sched_pass::read(common),
            open: BTreeMap::new(),
            rows: BTreeMap::new(),
            worked: BTreeMap::new(),
            landed: BTreeMap::new(),
            pending: BTreeMap::new(),
            lines: BTreeMap::new(),
        }
    }

    // `r`'s state as a remembered `SCHED_OK` stands over it: [`Repair::state`], then the triggers of its feature's tooling fixes
    // open on `staging` - so the pass ends when such a fix lands, which the entry alone would not show.
    pub(in crate::builder_queue) fn state(&mut self, r: &Repair) -> String {
        let fixes: Vec<String> = self
            .open_fixes(&r.key)
            .into_iter()
            .map(|(t, _)| t)
            .collect();
        if fixes.is_empty() {
            r.state()
        } else {
            format!("{} fixes: {}", r.state(), fixes.join(" "))
        }
    }

    // Why `r` is passed over as held, set aside or waiting on a tooling fix; none where it is not.
    pub(super) fn why(&mut self, r: &Repair) -> Option<String> {
        if let Some(h) = pool_hold::holding(&self.hold, &r.id) {
            return Some(h.said("held", &format!(" TASKS=\"{}\"", r.id)));
        }
        // a run list is not asked here: a lane repair it does not list is still the lane's owed work, and passed over it would
        // stand with nobody sent to it
        if self.passes.iter().any(|p| p.name == r.id) {
            let state = self.state(r);
            if let Some(p) = sched_pass::standing(&self.passes, &r.id, &state) {
                return Some(p.said());
            }
        }
        if r.kind == FIXUP || r.key == staged::MAIN_KEY {
            return None;
        }
        let ruled = (r.why == "arbiter").then_some(r.attempt.as_str());
        self.waits(&r.key, &r.tasks, ruled, false)
    }

    // Why work of `tasks` of feature `key` waits on a round-arbiter tooling fix open on `staging` (the module's doc): its
    // hand-in would be refused at its tick for it. None where no fix is open, or each open one is the work's own - `ruled` (an
    // arbiter's entry's trigger) is it, a task's line cites it, it is made and pending on one of `tasks`, a done row names one of
    // them - or its task is being worked and none of `tasks` is the ruling's own ([`Self::spared`]). `staged` (a task's handout,
    // applied onto `staging`'s tip, whose `arbiter.jsonl` its tick reads) asks only the fixes `staging` holds open too: one a
    // hand-in settled there refuses no tick.
    // PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.work_a_fix_refuses_waits
    pub(in crate::builder_queue) fn waits(
        &mut self,
        key: &str,
        tasks: &[String],
        ruled: Option<&str>,
        staged: bool,
    ) -> Option<String> {
        let (trigger, made) = self.gates(key, tasks, ruled, staged).into_iter().next()?;
        let state = made.map_or_else(
            || "open, not yet made".to_owned(),
            |(k, t)| format!("made, pending on {k} {t}: done where that task's hand-in lands"),
        );
        Some(format!("waits on the round arbiter's tooling fix {trigger} ({state}): its hand-in's ticks would be refused the same way until that fix lands"))
    }

    // Each open tooling fix [`Self::waits`] holds that work for, by its trigger, with the task it is made and pending on (its
    // feature's key and its id), none where it is not yet made. The status line counts by it.
    pub(in crate::builder_queue) fn gates(
        &mut self,
        key: &str,
        tasks: &[String],
        ruled: Option<&str>,
        staged: bool,
    ) -> Vec<(String, Option<(String, String)>)> {
        let mut fixes = self.open_fixes(key);
        if staged && !fixes.is_empty() {
            if let Some((_, rows)) = rows_at(self.common, key, STAGING) {
                let there = l7r_check_rounds::checks::arbiter::open_fixes_in(&rows);
                fixes.retain(|(t, _)| there.iter().any(|(x, _)| x == t));
            }
        }
        // no fix open: the done rows on develop and staging are not read
        if fixes.is_empty() {
            return Vec::new();
        }
        let pending = self.pending(key);
        let landed = self.landed(key);
        let cited = self.cited(key, tasks);
        let gate = |(trigger, _): (String, String)| {
            // the fix's own work: its ruling's repair, or a task whose line cites it
            if ruled == Some(trigger.as_str()) || cited.contains(&trigger) {
                return None;
            }
            let made = pending
                .iter()
                .find(|(t, _)| *t == trigger)
                .and_then(|(_, named)| named.split_once(' '))
                .map(|(k, t)| (k.to_owned(), t.to_owned()));
            // the repair of the task the fix is pending on carries it
            if made
                .as_ref()
                .is_some_and(|(k, t)| k == key && tasks.contains(t))
            {
                return None;
            }
            // the repair of the task a done row on develop or staging names carries the fix
            if landed
                .iter()
                .any(|(t, task)| *t == trigger && tasks.contains(task))
            {
                return None;
            }
            Some((trigger, made))
        };
        let mut gates: Vec<_> = fixes.into_iter().filter_map(gate).collect();
        gates.retain(|(trigger, made)| !self.spared(key, trigger, made.as_ref(), tasks));
        gates
    }

    // Whether the fix of `trigger` refuses no tick of `tasks`: its task is being worked - a builder's tree holds it, or it is
    // prioritized - and none of them is the ruling's own ([`l7r_lane::fix_task`], the tick's own reading).
    // PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held
    fn spared(
        &mut self,
        key: &str,
        trigger: &str,
        made: Option<&(String, String)>,
        tasks: &[String],
    ) -> bool {
        let common = self.common;
        let root = l7r_base::layout::Layout::from_common(common).coordinator();
        let fix = Fix {
            root: &root,
            home: key,
            rows: self.rows.get(key).map_or("", String::as_str),
            trigger,
        };
        let worked = *self
            .worked
            .entry((key.to_owned(), trigger.to_owned()))
            .or_insert_with(|| fix_task::worked(fix, common, made));
        worked && !fix_task::concerns(fix, tasks)
    }

    // Whether one of `tasks` of feature `key` builds a tooling fix open on `staging` - its line cites the fix's trigger - so
    // its handout passes the builder count (`handout::refusal_in`): other tasks' hand-ins wait on it ([`Self::waits`]).
    pub(in crate::builder_queue) fn builds_fix(&mut self, key: &str, tasks: &[String]) -> bool {
        let fixes = self.open_fixes(key);
        if fixes.is_empty() {
            return false;
        }
        let cited = self.cited(key, tasks);
        fixes.iter().any(|(t, _)| cited.contains(t))
    }

    // Every `ask:` trigger the lines of `tasks` of feature `key` cite, open or archived, as the coordinator's tree holds them; none
    // where its spec directory cannot be read.
    fn cited(&mut self, key: &str, tasks: &[String]) -> Vec<String> {
        let common = self.common;
        let text = self.lines.entry(key.to_owned()).or_insert_with(|| {
            let tree = l7r_base::layout::Layout::from_common(common).coordinator();
            l7r_records::features::spec_dir::matching(&tree, key)
                .first()
                .and_then(|d| l7r_records::features::tasks::all_text(d).ok())
                .unwrap_or_default()
        });
        let ids: Vec<String> = tasks
            .iter()
            .map(|t| l7r_records::features::tasks::id_key(t))
            .collect();
        text.lines()
            .filter(|l| {
                l7r_records::features::tasks::line_id(l)
                    .is_some_and(|id| ids.contains(&l7r_records::features::tasks::id_key(id)))
            })
            .flat_map(l7r_check_rounds::checks::arbiter::cited)
            .collect()
    }

    // Each (trigger, task) a `pending` row of feature `key`'s `arbiter.jsonl` names (`make arbiter-fix-done LANDING=`'s, its task
    // `<number> <task>`), the last row first, `staging`'s before `develop`'s - read in the coordinator's tree.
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

    // Feature `key`'s open tooling fixes as `staging` (`l7r_base::work_base::handed_in`) holds its `arbiter.jsonl`, read in the coordinator's tree; none where it
    // cannot be read. A hand-in's tick reads it there, and an ejection reopens a fix there that `develop` may still hold settled.
    fn open_fixes(&mut self, key: &str) -> Vec<(String, String)> {
        if let Some(read) = self.open.get(key) {
            return read.clone();
        }
        let rows = rows_at(
            self.common,
            key,
            l7r_base::work_base::handed_in(self.common),
        )
        .map_or_else(String::new, |(_, r)| r);
        let open = l7r_check_rounds::checks::arbiter::open_fixes_in(&rows);
        self.rows.insert(key.to_owned(), rows);
        self.open.insert(key.to_owned(), open.clone());
        open
    }

    // Each (trigger, task) a done row of feature `key`'s `arbiter.jsonl` on `develop` or `staging` names as its fix's carrier
    // ([`carriers`]), read in the coordinator's tree.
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

// Feature `key`'s directory and its `arbiter.jsonl` at `at`, read in the coordinator's tree; none where either cannot be read.
fn rows_at(common: &Path, key: &str, at: &str) -> Option<(String, String)> {
    let tree = l7r_base::layout::Layout::from_common(common).coordinator();
    let dir = l7r_records::features::spec_dir::name(
        l7r_records::features::spec_dir::matching(&tree, key).first()?,
    );
    let read = l7r_records::features::spec_dir::blobs(&tree, at, &[format!("{dir}/arbiter.jsonl")]);
    let rows = read.into_values().find_map(|t| t)?;
    Some((dir, rows))
}

// The (trigger, task) of each done row in `rows`, the task of feature `dir` its fix landed with: from its `task`, `<dir's number>
// <task>`, or where it has no such `task` from a note ending `(<how> with <dir> <task>)`, a form that older rows hold.
fn carriers(dir: &str, rows: &str) -> Vec<(String, String)> {
    rows.lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|r| r["status"] == "done")
        .filter_map(|r| {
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

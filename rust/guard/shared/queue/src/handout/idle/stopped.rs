// A TASK WHOSE BUILDER STOPPED IS BRIEFED AGAIN FIRST (501 T68): a held tree with no builder at work in it ([`super::at_work`]) whose
// task is unfinished goes to a fresh builder ahead of any new pick - by `make builder-next`, whose first lines name it, and by the
// lane's runner (the lane crate's `dispatch::run::stopped`). WHY: on 2026-12-22 491 T35, T36, T44 and T58 stopped at their context cap at
// 03:18, 03:31, 03:36 and 03:52Z, their handoffs written, and their trees stood empty until the coordinator briefed each by hand at
// 03:58Z; from 06:08Z to 06:50Z six more did, a batch's fix-up holding main 17 minutes among them.
//
// WHOSE: every brief but the runner's own run-list ones, which it briefs again itself (the lane crate's `dispatch::run::resume`): a hand
// or stand-in brief (`hand`) and the runner's of a repair or fix-up (`runner`), as the pool's log names them. NOT YET where the last
// brief is under [`GRACE_S`] old with no end recorded since: its builder is being started. NEVER where the builder's report says its
// hand-in was refused (the session's, as `resume` leaves it) or the task is held (`make pool-hold`).
//
// THE LIMIT is the restart review's (489 T98): after [`RESUMES`] briefs again in one hold no more is offered - it is said as the
// session's ([`Stopped::over`]); one the runner took meanwhile goes on to its reviewer, these briefs counted.
// GUARD_EDIT_OK: feature 501 T68 - adding an operation: the stopped tasks a brief again is owed

use std::path::Path;
use std::time::SystemTime;

use l7r_base::builder_pool::Tree;
use serde_json::Value;

use super::{at_work, held_idle_in};

// How many times a stopped task is briefed again in its held tree before its restart is judged, the lane's `dispatch::run::RESUMES`:
// two, since 486 T09 and T16 each needed one fresh builder (2026-12-14).
// PROCESS: GUESS
pub const RESUMES: usize = 2;

// GUESS knob: how old, in seconds, the last brief must be for a tree with no builder and no recorded end to read as stopped - five
// minutes: the stand-in and the runner start theirs in seconds, a session's dispatch follows its brief in a turn (unmeasured).
// PROCESS: GUESS
pub const GRACE_S: f64 = 300.0;

// A held tree whose builder stopped.
#[derive(Debug, Clone, PartialEq)]
pub struct Stopped {
    pub tree: Tree,
    // Its hold's last brief, the pool's log's line.
    pub brief: Value,
    // How many briefs the hold has had, that one among them.
    pub briefs: usize,
    // When its builder's end was recorded; none for one that died without a stop.
    pub ended: Option<String>,
}

impl Stopped {
    // Whether it was briefed again [`RESUMES`] times already.
    #[must_use]
    pub fn over(&self) -> bool {
        self.briefs > RESUMES
    }

    // Its name as the runner briefs it: `491 T36`, a repair's `491 T19 (repair r692)`.
    #[must_use]
    pub fn name(&self) -> String {
        let holder = self.tree.holder();
        match self.brief["repair"].as_str() {
            Some(r) => format!("{holder} (repair {r})"),
            None => holder,
        }
    }

    // [`Stopped::name`] short enough for a line: a fix-up names every task of its batch, so a repair is named by its id alone.
    #[must_use]
    pub fn short(&self) -> String {
        let repair = self.brief["repair"].as_str();
        repair.map_or_else(|| self.tree.holder(), |r| format!("repair {r}"))
    }

    // The command that briefs it again, as it was briefed (its `args`, kept on the brief's line; a line from before them has its kind
    // alone).
    #[must_use]
    pub fn command(&self) -> String {
        let word = |k: &str| self.brief[k].as_str().unwrap_or_default();
        let (tasks, feature) = (self.tree.tasks.join(","), &self.tree.feature);
        let mut out = format!(
            "make builder-brief T={tasks} F={feature} KIND={}",
            word("kind")
        );
        for (var, k) in [(" REPAIR=", "repair"), (" ", "args")] {
            if !word(k).is_empty() {
                out.push_str(var);
                out.push_str(word(k));
            }
        }
        if let Some(entry) = self.brief["entry"].as_u64() {
            out.push_str(&format!(" ENTRY={entry}"));
        }
        out
    }

    // How `make builder-next` names it: first of all, or past the limit as the session's.
    #[must_use]
    pub fn said(&self, verb: &str) -> String {
        let tree = self.tree.tree.file_name().unwrap_or_default();
        let ended = self.ended.as_ref().map_or_else(
            || "its builder died without a stop".to_owned(),
            |at| format!("its builder ended {at}"),
        );
        let what = format!(
            "{} holds {} with no builder in it ({ended})",
            self.short(),
            tree.to_string_lossy()
        );
        if self.over() {
            return format!("{verb}: {what}, briefed again {RESUMES} times already, so it is yours to judge: read its handoffs and reports; still moving, brief it by hand; too big, split it; else free its tree (make builder-tree-release)\n");
        }
        format!("{verb}: FIRST, ahead of any new pick - {what}: brief it again there (resume {} of {RESUMES})\n  {}\n", self.briefs, self.command())
    }
}

// The held trees under `common` whose builder stopped, oldest hold first (the module's doc), read at `now` with `proc` (`/proc`).
#[must_use]
pub fn stopped(common: &Path, proc: &Path, now: SystemTime) -> Vec<Stopped> {
    let mut held = l7r_base::builder_pool::read(common);
    held.retain(|t| !t.free() && !t.reserved());
    if held.is_empty() {
        return Vec::new();
    }
    let ends: Vec<_> = held_idle_in(common, proc, &held)
        .into_iter()
        .map(|(t, at)| (t.tree.clone(), at))
        .collect();
    let ended: Vec<_> = ends.iter().map(|(t, _)| t.clone()).collect();
    let working = at_work::at_work(common, (&at_work::dirs(proc), now), &held, &ended);
    let log = common.join(l7r_base::names::POOL_LOG);
    let pool = l7r_lane::lane_log::lines_with(&log, &["\"brief\""]);
    let secs = now.duration_since(SystemTime::UNIX_EPOCH);
    let secs = secs.unwrap_or_default().as_secs_f64();
    let on_hold = l7r_lane::pool_hold::read(common);
    let mut out: Vec<Stopped> = held
        .iter()
        .filter(|t| !working.contains(t))
        .filter_map(|t| {
            let ended = ends.iter().find(|(e, _)| *e == t.tree);
            of(t, &pool, ended.map(|(_, at)| at.clone()), secs)
        })
        .filter(|s| !refused(common, s) && !kept_back(&on_hold, s))
        .collect();
    out.sort_by(|a, b| a.tree.since.cmp(&b.tree.since));
    out
}

// The hold `t` as a stopped one by the pool's log's brief lines `pool`, at `now`; none where the brief is the runner's of a run-list
// task, or one just made.
fn of(t: &Tree, pool: &[Value], ended: Option<String>, now: f64) -> Option<Stopped> {
    let since = l7r_base::iso::parse(&t.since)?;
    let tree = t.tree.display().to_string();
    let at = |l: &Value| l["utc"].as_str().and_then(l7r_base::iso::parse);
    let briefs: Vec<&Value> = pool
        .iter()
        .filter(|l| l["event"] == "brief" && l["tree"] == tree.as_str())
        .filter(|l| at(l).is_some_and(|b| b >= since))
        .collect();
    let last = *briefs.last()?;
    let ours = last["hand"] == true || last["runner"] == true;
    let old = at(last).is_some_and(|b| now - b >= GRACE_S);
    (ours && (ended.is_some() || old)).then(|| Stopped {
        tree: t.clone(),
        brief: last.clone(),
        briefs: briefs.len(),
        ended,
    })
}

// Whether the report `s`'s last builder wrote says its hand-in was refused.
fn refused(common: &Path, s: &Stopped) -> bool {
    let first = s.tree.tasks.first().map_or("", String::as_str);
    let repair = s.brief["repair"].as_str().unwrap_or_default();
    let name = report_name(&s.tree.feature, first, repair);
    let file = common.join("l7r-reports").join(format!("{name}.md"));
    let briefed = s.brief["utc"].as_str().and_then(l7r_base::iso::parse);
    let written = super::hand::moved(&file).filter(|m| Some(*m) >= briefed);
    let text = written.and_then(|_| std::fs::read_to_string(&file).ok());
    text.unwrap_or_default()
        .lines()
        .find_map(|l| l.trim().strip_prefix("STATE:"))
        .is_some_and(|state| state.contains("refused"))
}

// Whether the session holds `s` (`make pool-hold`): its repair by its id, else one of its tasks.
fn kept_back(on_hold: &[l7r_lane::pool_hold::Held], s: &Stopped) -> bool {
    let names: Vec<String> = match s.brief["repair"].as_str() {
        Some(r) => vec![r.to_owned()],
        None => {
            let named = |t: &String| format!("{} {t}", s.tree.feature);
            s.tree.tasks.iter().map(named).collect()
        }
    };
    names
        .iter()
        .any(|n| l7r_lane::pool_hold::holding(on_hold, n).is_some())
}

// The report file's name (`.md` left off) of a brief of feature `key` whose first task is `first`, serving lane repair `repair`
// (empty for none): `<key>-<first>`, a repair's id after it where its task is not that id (`486-T12-r526`). WHY (477 T543): r525
// and r526 were both 486 T12's and named one `486-T12.md`, so the runner read r525's `handed in, nothing owed` there as each of
// r526's three empty ends.
#[must_use]
pub fn report_name(key: &str, first: &str, repair: &str) -> String {
    if repair.is_empty() || repair == first {
        format!("{key}-{first}")
    } else {
        format!("{key}-{first}-{repair}")
    }
}

#[cfg(test)]
mod tests;

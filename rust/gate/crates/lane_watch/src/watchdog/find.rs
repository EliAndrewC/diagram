// WHAT THE COORDINATOR WATCHDOG LOOKS FOR (477 T398): the conditions the coordinator's Stop hooks hold a stop over, each asked of
// the reader those hooks (or `make lane-wait`) already ask, never a second copy - an owed item come due by its date or its condition (`l7r_lane::owed_due::held_open`, 489 T54), a
// free tree with work offered (`lane_dispatch::offer::free_pick`, the pool-idle Stop's walk), which the lane's runner has not filled
// within its bound where it hands the work out (497 T16, `super::pick`), a tier review or fix-up check the lane owes a
// dispatch no event log holds (`lane_wake::owed`), a builder tree held past a ceiling with no live builder (477 T487, `super::orphan`; no Stop hook asks it), and open owed items with no builder, agent or background task running (477 T385's unwoken rule).
// What `make lane-wait` writes and wakes on - the lane's `owed` lines past the read mark, a dead runner, the heartbeat's stall - is
// no finding here since 477 T548: the watch steps the wait itself (`crate::wake::step`), its lines a wake of kind [`LANE`].
// A session's command that stands still (489 T78, `super::still`) is asked too, a lane hold standing or not.
// A condition 477 T397's `make wait-for` adds to the owed list's due rule is asked here with it. And (477 T617, [`super::stall`])
// the stalls the lane's records show past their bounds - the correctness tier red with nothing ejected or filed, a hand-in waiting
// an hour, validation queued with no batch open and `origin/main` unmoved - once and then hourly.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

// The kind of a wake on the wait's own step's lines (477 T494, T548, `super::watch`).
pub const LANE: &str = "lane-owed";

// One condition that holds: its kind, the line said, and what the report reads later to judge the wake (`judge.rs`).
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub kind: &'static str,
    pub line: String,
    pub evidence: Value,
}

// The readers [`find`] asks, each a seam a test drives.
pub struct Readers<'a> {
    // The owed list's open items due now: id and line.
    pub due: &'a dyn Fn() -> Vec<(usize, String)>,
    // The free tree whose offered work is owed the session now ([`super::pick`], 497 T16).
    pub free_pick: &'a dyn Fn() -> Option<Finding>,
    // The dispatch the lane owes and nothing has made: its `owed` line and bundle.
    pub dispatch: &'a dyn Fn() -> Option<(String, String)>,
    // The owed list's open items, due or not.
    pub open: &'a dyn Fn() -> Vec<usize>,
    // Whether anything runs that will wake the session: a builder's tree held, or an agent or task of the session's own.
    pub busy: &'a dyn Fn() -> bool,
    // The held trees whose builder is gone past the ceiling, not said before (477 T487, [`super::orphan`]).
    pub orphans: &'a dyn Fn() -> Vec<l7r_base::builder_pool::Tree>,
    // The STATE line of the report an orphan's hold left, if any (501 T34, [`super::orphan::state`]).
    pub state: &'a dyn Fn(&l7r_base::builder_pool::Tree) -> Option<String>,
    // The sessions' commands that stand still past their bound, not said this hour (489 T78, [`super::still`]).
    pub still: &'a dyn Fn() -> Vec<Finding>,
    // The lane's stalls past their bounds, not said this hour (477 T617, [`super::stall`]).
    pub stalls: &'a dyn Fn() -> Vec<Finding>,
    // 477 T750: whether a deliberate stop stands - a recorded lane hold, `l7r_lane::deliberate::held`.
    // PROCESS: `COORDINATOR_KEPT_AWAKE.deliberate_stop`
    // Under it the lane resting is the hold working: no stall is a finding; what the hold did not stop (an owed dispatch, open
    // owed items, a pick, an orphan) still is. A pool pause stops none of the lane, so it is not read here.
    pub held: &'a dyn Fn() -> bool,
}

// Every condition that holds, in the order above; open owed items count only with nothing running. Under a recorded lane hold
// (477 T750) the lane's stalls are not asked: they are the hold working.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub fn find(r: &Readers) -> Vec<Finding> {
    let mut out = Vec::new();
    let due = (r.due)();
    if !due.is_empty() {
        let lines: Vec<&str> = due.iter().map(|(_, l)| l.as_str()).collect();
        out.push(Finding {
            kind: "owed-due",
            line: format!(
                "watchdog: owed item(s) due - {} (make owed names them)",
                lines.join("; ")
            ),
            evidence: json!({"owed": due.iter().map(|(i, _)| i).collect::<Vec<_>>()}),
        });
    }
    out.extend((r.free_pick)());
    if let Some((line, bundle)) = (r.dispatch)() {
        out.push(Finding {
            kind: "dispatch",
            line: format!("watchdog: the lane owes a dispatch no log holds - {line}"),
            evidence: json!({"bundle": bundle}),
        });
    }
    let gone = (r.orphans)();
    if !gone.is_empty() {
        let named: Vec<String> = gone
            .iter()
            .map(|t| {
                let report =
                    (r.state)(t).map_or_else(String::new, |s| format!("; its report: {s}"));
                format!(
                    "{} (held by {} since {}{report})",
                    t.tree.display(),
                    t.holder(),
                    t.since
                )
            })
            .collect();
        let trees: Vec<Value> = gone
            .iter()
            .map(|t| {
                let mut v = json!({"tree": t.tree.display().to_string(), "since": t.since, "holder": t.holder()});
                if let Some(s) = (r.state)(t) {
                    v["state"] = json!(s);
                }
                v
            })
            .collect();
        out.push(Finding {
            kind: super::orphan::KIND,
            line: format!(
                "watchdog: held tree(s) with no live builder - {} - no process stands in it and no running agent's brief names it; \
                 brief its task or repair into it again, or free it (make builder-tree-release T=<task> F=<feature>)",
                named.join("; ")
            ),
            evidence: json!({"trees": trees}),
        });
    }
    out.extend(standing(r));
    let open = (r.open)();
    if !open.is_empty() && !(r.busy)() {
        let ids: Vec<String> = open.iter().map(|i| format!("#{i}")).collect();
        out.push(Finding {
            kind: "unwoken",
            line: format!(
                "watchdog: owed item(s) {} stand open and no builder, agent or task runs - act on them, or say why they wait (make watchdog-stop REASON=)",
                ids.join(", ")
            ),
            evidence: json!({"owed": open}),
        });
    }
    out
}

// What stands past its bound, each said once and then hourly: a command that stands still, and the lane's stalls and progress where
// no lane hold stands. All that the stand-in of a watchdog that is down asks (502 T36): the rest repeats at each check until the
// session acts, and the session's own prompts and Stops say it.
#[must_use]
pub fn standing(r: &Readers) -> Vec<Finding> {
    let mut out = (r.still)();
    if !(r.held)() {
        out.extend((r.stalls)());
    }
    out
}

// The session's transcript: `<home>/.claude/projects/<any>/<sid>.jsonl`; none where either is unknown or no such file stands.
#[must_use]
pub fn transcript(home: Option<&str>, sid: Option<&str>) -> Option<PathBuf> {
    let (home, sid) = (home?, sid.filter(|s| !s.is_empty())?);
    let projects = Path::new(home).join(".claude/projects");
    let name = format!("{sid}.jsonl");
    std::fs::read_dir(projects)
        .ok()?
        .flatten()
        .map(|d| d.path().join(&name))
        .find(|p| p.is_file())
}

// The session's last activity, epoch seconds: its transcript's last write; none with no transcript.
#[must_use]
pub fn last_write(transcript: Option<&Path>) -> Option<f64> {
    let modified = std::fs::metadata(transcript?).ok()?.modified().ok()?;
    let since = modified.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some(since.as_secs_f64())
}

// The production readers' answers under the git common directory `common` at `now`, the session's `transcript` where found.
pub struct Live<'a> {
    pub common: &'a Path,
    // The clone's event logs' directory ([`super::events_dir`]).
    pub events: &'a Path,
    pub transcript: Option<&'a Path>,
}

impl Live<'_> {
    // The owed list's open items due now, by date or by a condition that holds (489 T54: an item waiting on a landing).
    #[must_use]
    pub fn due(&self, now: f64) -> Vec<(usize, String)> {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "epoch seconds"
        )]
        l7r_lane::owed_due::held_open(self.common, now as u64)
    }

    // The finding of the work `picks` a free tree is offered at `now` ([`super::pick::finding`], 497 T16), the runner given `bound`
    // seconds where it hands the work out: each pick's tree the one longest free of its own set (a light task's a light one, 497
    // T07), one whose `since` does not parse free from the start; its refusals those of the task or of a repair of it, which the
    // picks name bare (`offer::named`).
    #[must_use]
    pub fn pick(&self, picks: &[String], now: f64, bound: f64) -> Option<Finding> {
        use super::pick::{finding, Runner, Stood};
        use crate::dispatch::run::refused;
        let Some(run) = refused::hands_out(self.common).filter(|_| !picks.is_empty()) else {
            return finding(picks, None);
        };
        let lines = crate::log::read(self.common);
        let trees = l7r_base::builder_pool::read(self.common);
        let tree = crate::git::pool_tree(self.common);
        let count = l7r_base::builder_pool::lights();
        let lights = l7r_queue::builder_queue::light::Lights::at(&tree, self.common, count);
        let stood = |p: &str| {
            let (key, ids) = p.split_once(' ').unwrap_or((p, ""));
            let ids: Vec<String> = ids.split(',').map(str::to_owned).collect();
            let light = lights.takes(key, &ids);
            let ours = |n: &str| n.split(" (repair ").next() == Some(p);
            Stood {
                tree: trees
                    .iter()
                    .filter(|t| t.free() && t.light() == light && t.tree.is_dir())
                    .map(|t| {
                        let since = l7r_base::iso::parse(&t.since).unwrap_or(0.0);
                        (t.tree.display().to_string(), since)
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1)),
                refused: refused::standing(&lines, &run.utc, &ours),
            }
        };
        finding(
            picks,
            Some(&Runner {
                stood: &stood,
                briefing: &|| refused::briefing(self.common, now, bound),
                now,
                bound,
                log: &super::lines(self.common),
            }),
        )
    }

    // The dispatch owed that neither the clone's event logs nor the session's transcript holds.
    #[must_use]
    pub fn dispatch(&self) -> Option<(String, String)> {
        let o = l7r_lane::lane_wake::owed::dispatch_owed(self.common)?;
        let made = l7r_lane::lane_wake::owed::logged(self.events, &o.bundle, &o.since)
            || self
                .transcript
                .is_some_and(|t| l7r_lane::lane_wake::owed::dispatched(t, &o.bundle, &o.since));
        (!made).then_some((o.line, o.bundle))
    }

    // A builder's tree held, or an agent or background task of the session's own other than a watchdog running.
    #[must_use]
    pub fn busy(&self) -> bool {
        let held = l7r_base::builder_pool::read(self.common)
            .iter()
            .any(|t| !t.free());
        let own = || {
            self.transcript.is_some_and(|t| {
                l7r_set_down::guards::set_down_hooks::running_briefs(t)
                    .is_ok_and(|b| b.iter().any(|x| !x.contains("watchdog")))
            })
        };
        held || own()
    }

    // The builder trees held `ceiling` seconds or more at `now` whose builder is gone - no process under `proc` stands in it, no
    // agent the session's transcript reads as running names it - and not said before by a wake line ([`super::orphan`], 477 T487),
    // nor by its run-list builder's own end ([`super::heal::Heal::Said`], 477 T547). None with no transcript: a builder the session
    // briefed could not be told from a gone one.
    #[must_use]
    pub fn orphans(
        &self,
        now: f64,
        ceiling: f64,
        proc: &Path,
    ) -> Vec<l7r_base::builder_pool::Tree> {
        let (lines, pool) = (crate::log::read(self.common), self.pool());
        let written = |p: &str| crate::dispatch::reap::written(p);
        self.gone(
            now,
            ceiling,
            proc,
            &super::orphan::said(&super::lines(self.common), now - super::stall::AGAIN_S),
        )
        .into_iter()
        .filter(|t| {
            super::heal::heal((&lines, &pool), t, &super::heal::clean, &written)
                != super::heal::Heal::Said
        })
        .collect()
    }

    // THE MEND (477 T547, [`super::heal`]): each tree [`Self::orphans`] would read gone, said or not, whose run-list builder ended
    // in it with its report written, or whose repair closed (477 T582), and nothing left in it, freed by `release` of the clone and
    // the tree (`make builder-tree-release`'s own call): one line each to record - the tree, its holder, its `since` and what the
    // release said.
    #[must_use]
    pub fn heal(
        &self,
        (now, ceiling, proc): (f64, f64, &Path),
        clean: &dyn Fn(&Path) -> bool,
        release: &dyn Fn(&Path, &l7r_base::builder_pool::Tree) -> l7r_gate_core::Reply,
    ) -> Vec<Value> {
        let (lines, pool) = (crate::log::read(self.common), self.pool());
        let written = |p: &str| crate::dispatch::reap::written(p);
        self.gone(now, ceiling, proc, &[])
            .into_iter()
            .filter(|t| {
                super::heal::heal((&lines, &pool), t, clean, &written) == super::heal::Heal::Release
            })
            .map(|t| {
                let r = release(self.common, &t);
                let said = format!("{}{}", r.stdout, r.stderr);
                json!({"tree": t.tree.display().to_string(), "holder": t.holder(), "since": t.since,
                    "code": r.code, "said": said.trim()})
            })
            .collect()
    }

    // The pool's log, whose `brief`, `done` and `moot` lines say a hold's repair closed (477 T582, [`super::heal::repair_closed`]).
    fn pool(&self) -> Vec<Value> {
        l7r_lane::lane_log::lines_of(&self.common.join(l7r_base::names::POOL_LOG))
    }

    // The held trees past `ceiling` at `now` with no live builder and not in `said` ([`super::orphan::orphaned`]); none with no
    // transcript.
    fn gone(
        &self,
        now: f64,
        ceiling: f64,
        proc: &Path,
        said: &[(String, String)],
    ) -> Vec<l7r_base::builder_pool::Tree> {
        use super::orphan::{builders, named, orphaned};
        let Some(Ok(briefs)) = self
            .transcript
            .map(l7r_set_down::guards::set_down_hooks::running_briefs)
        else {
            return Vec::new();
        };
        let trees = l7r_base::builder_pool::read(self.common);
        let lives = |t: &Path| !builders(proc, t).is_empty() || named(&briefs, t);
        orphaned(&trees, now, ceiling, &lives, said)
    }
}

#[cfg(test)]
mod tests;

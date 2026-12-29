// What the coordinator's watchdog looks for. A condition that a Stop hook or `make lane-wait` also asks is asked of the same
// reader, never of a second copy of the rule; the held trees, the still commands, the stalls and the progress are asked here
// alone:
//
// - an owed item come due, by its date or by its condition (`karo_lane::owed_due::held_open`);
// - a free tree with work offered (`lane_dispatch::offer::free_pick`), which the lane's runner has not filled within its bound
//   where it is the one that hands the work out (`super::pick`);
// - a tier review or fix-up check that the lane owes and no event log shows dispatched (`lane_wake::owed`);
// - a builder tree held past a limit with no live builder ([`super::orphan`]);
// - a session's command that stands still ([`super::still`]), asked whether or not a lane hold stands;
// - the stalls that the lane's records show ([`super::stall`]) and its lack of progress ([`super::progress`]), but those of a tier that a
//   lane hold holds ([`tier_of`]);
// - promotion standing idle with changes waiting ([`super::idle`]), which names a hold that holds promotion;
// - old code still run and tools built for nobody ([`super::stray`]), asked whether or not a lane hold stands;
// - a hook that kept a session waiting past a bound ([`super::hooks`]), asked whether or not a lane hold stands;
// - open owed items with no builder, agent or background task running, so that nothing would wake the session for them.
//
// What `make lane-wait` writes and wakes on is no finding here: the watch steps that wait itself, and its lines are a wake of
// kind [`LANE`].

use std::path::{Path, PathBuf};

use karo_lane::deliberate::Tier;
use serde_json::{json, Value};

// The kind of a wake on the lines of the wait's own step (`super::watch`).
pub const LANE: &str = "lane-owed";
// The field of a finding's evidence that holds the words in which the wait's own step says the same thing.
pub const AS_LANE: &str = "as_lane";

// One condition that holds: its kind, the line said, and what the report reads later to judge the wake (`judge.rs`).
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub kind: &'static str,
    pub line: String,
    pub evidence: Value,
}

// What [`find`] asks, each handed in so that a test can drive it.
pub struct Readers<'a> {
    // The owed list's open items due now: id and line.
    pub due: &'a dyn Fn() -> Vec<(usize, String)>,
    // The finding of a free tree with work offered, where the session is the one to act on it ([`super::pick`]).
    pub free_pick: &'a dyn Fn() -> Option<Finding>,
    // The dispatch the lane owes and nothing has made: its `owed` line and bundle.
    pub dispatch: &'a dyn Fn() -> Option<(String, String)>,
    // The owed list's open items, due or not.
    pub open: &'a dyn Fn() -> Vec<usize>,
    // Whether anything runs that will wake the session: a builder's tree held, or an agent or task of the session's own.
    pub busy: &'a dyn Fn() -> bool,
    // The held trees whose builder has been gone past the limit, not said this hour ([`super::orphan`]).
    pub orphans: &'a dyn Fn() -> Vec<karo_text::builder_pool::Tree>,
    // The STATE line of the report that an orphan's hold left, if any ([`super::orphan::state`]).
    pub state: &'a dyn Fn(&karo_text::builder_pool::Tree) -> Option<String>,
    // The sessions' commands that have stood still past their bound, not said this hour ([`super::still`]).
    pub still: &'a dyn Fn() -> Vec<Finding>,
    // The lane's stalls and lack of progress past their bounds, not said this hour ([`super::stall`], [`super::progress`]).
    pub stalls: &'a dyn Fn() -> Vec<Finding>,
    // The status line's faults against what was asked for, not said before ([`super::line`]).
    pub line: &'a dyn Fn() -> Vec<Finding>,
    // The launchers behind `develop` and the build folders nobody owns, not said this hour ([`super::stray`]).
    pub stray: &'a dyn Fn() -> Vec<Finding>,
    // The hooks that ran past their bound, each cause found once and left to be filed ([`super::hooks`]).
    pub hooks: &'a dyn Fn() -> Option<Finding>,
    // Promotion standing idle, or held on purpose, not said this period ([`super::idle`]).
    pub idle: &'a dyn Fn() -> Option<Finding>,
    // Whether a recorded lane hold holds a tier (`karo_lane::deliberate::held`), whose own stalls are then no finding. What the hold did
    // not stop still is. A pause of the pool stops nothing of the lane, so it is not read here.
    // PROCESS: `COORDINATOR_KEPT_AWAKE.deliberate_stop`
    pub held: &'a dyn Fn(Tier) -> bool,
}

// The tier whose alarm the finding `f` is; none for one of the machine's, as the split token pool and the disk are, which no hold silences.
// PROCESS: `COORDINATOR_KEPT_AWAKE.deliberate_stop`
fn tier_of(f: &Finding) -> Option<Tier> {
    use super::progress::climb::CLIMB;
    use super::{progress, stall, twice};
    match f.kind {
        progress::SLOW | CLIMB if f.evidence["check"] == true => Some(Tier::Promotion),
        twice::KIND if f.evidence["tier"] == progress::CHECK.tree => Some(Tier::Promotion),
        twice::KIND if f.evidence["tier"] == progress::LAND.tree => Some(Tier::Validation),
        progress::SLOW | CLIMB | progress::MAIN | stall::HAND_IN | stall::QUEUED => {
            Some(Tier::Validation)
        }
        progress::DEVELOP | progress::stuck::STUCK | stall::TIER_RED => Some(Tier::Promotion),
        _ => None,
    }
}

// Every condition that holds. Open owed items count only with nothing running, and a tier's stalls only where no lane hold holds it.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub fn find(r: &Readers) -> Vec<Finding> {
    let mut out = Vec::new();
    // each item a finding of its own, so that one more come due says no other again
    out.extend((r.due)().into_iter().map(|(id, item)| Finding {
        kind: "owed-due",
        line: format!("watchdog: owed item due - {item} (make owed names it)"),
        evidence: json!({"owed": [id], (AS_LANE): crate::wake::due_line(id, &item)}),
    }));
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
    // a tree this check has just said as an orphan is not said again as one the line calls empty
    out.extend(standing(r).into_iter().filter(|f| {
        f.kind != super::line::EMPTY
            || !gone
                .iter()
                .any(|t| f.evidence["tree"] == t.tree.display().to_string().as_str())
    }));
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

// What stands past its bound. Promotion idle comes first and is said each 10 minutes, naming the hold where one holds promotion. A command
// that stands still, old code still run, a slow hook, and the lane's stalls and its lack of progress, less those of a tier that a lane hold holds, are
// each said once and then hourly; the status line's faults are each said once, whether a hold stands or not. The stand-in for a
// watchdog that is down asks these alone, because the other findings repeat at each check until the session acts, and the
// session's own prompts and Stops say them.
#[must_use]
pub fn standing(r: &Readers) -> Vec<Finding> {
    let mut out: Vec<Finding> = (r.idle)().into_iter().collect();
    out.extend((r.still)());
    out.extend((r.stray)());
    out.extend((r.hooks)());
    let held = |f: &Finding| tier_of(f).is_some_and(|t| (r.held)(t));
    out.extend((r.stalls)().into_iter().filter(|f| !held(f)));
    out.extend((r.line)());
    out
}

// The briefs of the agents and background tasks running in the session of `transcript`; none where it cannot be read.
#[must_use]
pub fn briefs(transcript: Option<&Path>) -> Vec<String> {
    transcript
        .and_then(|t| karo_set_down::guards::set_down_hooks::running_briefs(t).ok())
        .unwrap_or_default()
}

// The briefs of the agents of the session of `transcript` that keep a reminder they work on unsaid ([`karo_lane::quiet_job::KEEPS`]); none
// where it cannot be read.
#[must_use]
pub fn working(transcript: Option<&Path>) -> Vec<String> {
    let young = |t| {
        karo_set_down::guards::set_down_hooks::young_briefs(t, karo_lane::quiet_job::KEEPS).ok()
    };
    transcript.and_then(young).unwrap_or_default()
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

// What the watchdog itself reads through: the git common directory and the session's `transcript`, where it is found.
pub struct Live<'a> {
    pub common: &'a Path,
    // The clone's event logs' directory ([`super::events_dir`]).
    pub events: &'a Path,
    pub transcript: Option<&'a Path>,
}

impl Live<'_> {
    // The owed list's open items due now, by date or because their condition holds, as for an item that waits on a landing.
    #[must_use]
    pub fn due(&self, now: f64) -> Vec<(usize, String)> {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "epoch seconds"
        )]
        karo_lane::owed_due::held_open(self.common, now as u64, &|| working(self.transcript))
    }

    // The finding of the work `picks` that a free tree is offered at `now` ([`super::pick::finding`]), the runner given `bound`
    // seconds where it hands the work out. Each pick's tree is the one longest free among those that would take it; one whose `since`
    // does not parse reads as free from the start. A light task's is no one tree, but the light trees' count and last change. A pick names a repair's task bare
    // (`offer::named`), so the refusals that count are those of the task and of any repair of it.
    #[must_use]
    pub fn pick(&self, picks: &[String], now: f64, bound: f64) -> Option<Finding> {
        use super::pick::{finding, offered, Light, Runner, Stood};
        use crate::dispatch::run::refused;
        let Some(run) = refused::hands_out(self.common).filter(|_| !picks.is_empty()) else {
            return finding(picks, None);
        };
        let first = offered(self.common, picks, now, bound);
        // the moves of this run, each naming it by its `utc`
        let of = format!("\"{}\"", run.utc);
        let lines = crate::log::holding(&crate::log::path(self.common), &[&of]);
        let trees = karo_text::builder_pool::read(self.common);
        let tree = crate::git::pool_tree(self.common);
        let count = karo_lane::tiers::lights(self.common);
        let lights = karo_queue::builder_queue::light::Lights::at(&tree, self.common, count);
        let stood = |p: &str| {
            let offered = first[p];
            let (key, ids) = p.split_once(' ').unwrap_or((p, ""));
            let ids: Vec<String> = ids.split(',').map(str::to_owned).collect();
            if lights.takes(key, &ids) {
                let ours = trees.iter().filter(|t| t.light());
                return Stood {
                    light: Some(Light {
                        at_work: karo_queue::builder_queue::light::held(
                            self.common,
                            &crate::real::proc(),
                            &trees,
                        )
                        .len(),
                        count,
                        // a take and a release both stamp the tree's `since`
                        changed: ours
                            .filter_map(|t| karo_os::iso::parse(&t.since))
                            .fold(0.0, f64::max),
                    }),
                    offered,
                    ..Stood::default()
                };
            }
            let ours = |n: &str| n.split(" (repair ").next() == Some(p);
            Stood {
                tree: trees
                    .iter()
                    .filter(|t| t.free() && !t.light() && t.tree.is_dir())
                    .map(|t| {
                        let since = karo_os::iso::parse(&t.since).unwrap_or(0.0);
                        (t.tree.display().to_string(), since)
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1)),
                refused: refused::standing(&lines, &run.utc, &ours),
                offered,
                light: None,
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
        let o = karo_lane::lane_wake::owed::dispatch_owed(self.common)?;
        let made = karo_lane::lane_wake::owed::logged(self.events, &o.bundle, &o.since)
            || self
                .transcript
                .is_some_and(|t| karo_lane::lane_wake::owed::dispatched(t, &o.bundle, &o.since));
        (!made).then_some((o.line, o.bundle))
    }

    // A builder's tree held, or an agent or background task of the session's own other than a watchdog running.
    #[must_use]
    pub fn busy(&self) -> bool {
        let held = karo_text::builder_pool::read(self.common)
            .iter()
            .any(|t| !t.free());
        let own = || {
            self.transcript.is_some_and(|t| {
                karo_set_down::guards::set_down_hooks::running_briefs(t)
                    .is_ok_and(|b| b.iter().any(|x| !x.contains("watchdog")))
            })
        };
        held || own()
    }

    // The builder trees held `ceiling` seconds or more at `now` whose builder is gone ([`super::orphan`]), less those said by a
    // wake line within the hour and those that the end of their run-list builder already told ([`super::heal::Heal::Said`]) and
    // those that wait on purpose ([`super::orphan::on_hold`]) or `make designate` leaves ([`super::orphan::told`]). Nor is one whose builder's end a live runner has still to read
    // ([`super::orphan::unread`]); with no runner alive it is said at once. Nor is one whose hand-briefed builder was just
    // briefed or ended ([`super::orphan::by_hand`]). None with no transcript, since a
    // builder the session briefed could not then be told from one that is gone.
    #[must_use]
    pub fn orphans(
        &self,
        now: f64,
        ceiling: f64,
        proc: &Path,
    ) -> Vec<karo_text::builder_pool::Tree> {
        let hour = now - super::stall::AGAIN_S;
        let said = super::orphan::said(&super::state::since(self.common, hour), hour);
        let mut gone = self.gone(now, ceiling, proc, &said);
        // most checks find none gone, and then neither log is parsed
        if gone.is_empty() {
            return gone;
        }
        let (lines, pool) = (self.ends(), self.pool());
        let on_hold = karo_lane::pool_hold::read_at_work(self.common);
        let written = |p: &str| crate::dispatch::reap::written(p);
        let runner = crate::wake::quiet::alive(self.common, &|| false);
        let clone = crate::git::pool_tree(self.common);
        let all = karo_queue::builder_queue::policy::designated::standing(&clone);
        let off = karo_queue::builder_queue::policy::early::standing(self.common, &clone, now);
        super::orphan::told(&mut gone, &|| all.as_ref(), &|| pool.clone());
        gone.into_iter()
            .filter(|t| !super::orphan::on_hold(&on_hold, &off, &pool, t))
            .filter(|t| !(runner && super::orphan::unread(&lines, t, (now, ceiling), &written)))
            .filter(|t| !super::orphan::by_hand(&pool, t, (now, ceiling)))
            .filter(|t| {
                super::heal::heal((&lines, &pool), t, &super::heal::clean, &written)
                    != super::heal::Heal::Said
            })
            .collect()
    }

    // Frees, through `release`, each tree whose builder is gone, whether or not it was said, where [`super::heal`] rules that it
    // can be freed. One line each to record: the tree, its holder, its `since` and what the release said.
    #[must_use]
    pub fn heal(
        &self,
        (now, ceiling, proc): (f64, f64, &Path),
        clean: &dyn Fn(&Path) -> bool,
        release: &dyn Fn(&Path, &karo_text::builder_pool::Tree) -> karo_gate_core::Reply,
    ) -> Vec<Value> {
        let gone = self.gone(now, ceiling, proc, &[]);
        if gone.is_empty() {
            return Vec::new();
        }
        let (lines, pool) = (self.ends(), self.pool());
        let written = |p: &str| crate::dispatch::reap::written(p);
        gone.into_iter()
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

    // The lane log's dispatches, the runner's own ending of them and their ends, which [`super::heal::ended_in`] reads.
    fn ends(&self) -> Vec<Value> {
        use crate::dispatch::reap::REAP;
        use crate::dispatch::run::{DISPATCHED, ENDED};
        let of = [DISPATCHED, REAP, ENDED].map(|m| format!("\"{m}\""));
        let of = of.each_ref().map(String::as_str);
        crate::log::holding(&crate::log::path(self.common), &of)
    }

    // The pool's log, whose `brief`, `done` and `moot` lines say whether a hold's repair is closed
    // ([`super::heal::repair_closed`]), and the builders' ends ([`super::orphan::by_hand`]).
    fn pool(&self) -> Vec<Value> {
        crate::log::pool_holding(
            self.common,
            &["\"brief\"", "\"repair_of\"", "\"builder-ended\""],
        )
    }

    // The trees held past `ceiling` at `now` with no live builder and not in `said` ([`super::orphan::orphaned`]); none with no
    // transcript.
    fn gone(
        &self,
        now: f64,
        ceiling: f64,
        proc: &Path,
        said: &[(String, String)],
    ) -> Vec<karo_text::builder_pool::Tree> {
        use super::orphan::{named, orphaned, standing};
        let Some(Ok(briefs)) = self
            .transcript
            .map(karo_set_down::guards::set_down_hooks::running_briefs)
        else {
            return Vec::new();
        };
        let trees = karo_text::builder_pool::read(self.common);
        let lives = |t: &Path| !standing(proc, t).is_empty() || named(&briefs, t);
        orphaned(&trees, now, ceiling, &lives, said)
    }
}

#[cfg(test)]
mod tests;

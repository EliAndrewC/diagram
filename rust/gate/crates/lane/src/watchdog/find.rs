//! WHAT THE COORDINATOR WATCHDOG LOOKS FOR (477 T398): the conditions the coordinator's Stop hooks hold a stop over, each asked of
//! the reader those hooks (or `make lane-wait`) already ask, never a second copy - an owed item come due (`l7r_shared::owed_due`), a
//! free tree with work offered (`wake::offer::free_pick`, the pool-idle Stop's walk), a tier review or fix-up check the lane owes a
//! dispatch no event log holds (`lane_wake::owed`), `origin/main` stalled past the heartbeat with no runner alive
//! (`lane_wake::heartbeat`), the lane's `owed` lines past the read mark that would end `make lane-wait` (477 T494, `crate::wake::owing`: taken at the wake as the wait takes them, so no lane-wait need run beside it for them), a builder tree held past a ceiling with no live builder (477 T487, `super::orphan`; no Stop hook asks it), and open owed items with no builder, agent or background task running (477 T385's unwoken rule).
//! A condition 477 T397's `make wait-for` adds to the owed list's due rule is asked here with it.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// The kind of the lane's owed lines' finding, whose line the wake replaces by the lines it takes (477 T494, `super::watch`).
pub const LANE: &str = "lane-owed";

/// One condition that holds: its kind, the line said, and what the report reads later to judge the wake (`judge.rs`).
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub kind: &'static str,
    pub line: String,
    pub evidence: Value,
}

/// The readers [`find`] asks, each a seam a test drives.
pub struct Readers<'a> {
    /// The owed list's open items due now: id and line.
    pub due: &'a dyn Fn() -> Vec<(usize, String)>,
    /// The work a free tree would be offered now, by name.
    pub free_pick: &'a dyn Fn() -> Vec<String>,
    /// The dispatch the lane owes and nothing has made: its `owed` line and bundle.
    pub dispatch: &'a dyn Fn() -> Option<(String, String)>,
    /// The heartbeat's stall line, where no runner lives.
    pub stall: &'a dyn Fn() -> Option<String>,
    /// The owed list's open items, due or not.
    pub open: &'a dyn Fn() -> Vec<usize>,
    /// Whether anything runs that will wake the session: a builder's tree held, or an agent or task of the session's own.
    pub busy: &'a dyn Fn() -> bool,
    /// The held trees whose builder is gone past the ceiling, not said before (477 T487, [`super::orphan`]).
    pub orphans: &'a dyn Fn() -> Vec<l7r_shared::builder_pool::Tree>,
    /// The lane's `owed` lines past the read mark that would end `make lane-wait` now (477 T494, `crate::wake::owing`).
    pub lane: &'a dyn Fn() -> Vec<String>,
}

/// Every condition that holds, in the order above; open owed items count only with nothing running.
#[must_use]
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
    let picks = (r.free_pick)();
    if let Some(first) = picks.first() {
        out.push(Finding {
            kind: "pick",
            line: format!(
                "watchdog: a builder tree is free and make builder-next offers {first} - brief it"
            ),
            evidence: json!({"picks": picks}),
        });
    }
    if let Some((line, bundle)) = (r.dispatch)() {
        out.push(Finding {
            kind: "dispatch",
            line: format!("watchdog: the lane owes a dispatch no log holds - {line}"),
            evidence: json!({"bundle": bundle}),
        });
    }
    let owed = (r.lane)();
    if !owed.is_empty() {
        out.push(Finding {
            kind: LANE,
            line: owed.join("\n"),
            evidence: json!({"lines": owed.len()}),
        });
    }
    if let Some(line) = (r.stall)() {
        out.push(Finding {
            kind: "stall",
            line: format!("watchdog: no lane runner lives and {line}"),
            evidence: json!({}),
        });
    }
    let gone = (r.orphans)();
    if !gone.is_empty() {
        let named: Vec<String> = gone
            .iter()
            .map(|t| {
                format!(
                    "{} (held by {} since {})",
                    t.tree.display(),
                    t.holder(),
                    t.since
                )
            })
            .collect();
        let trees: Vec<Value> = gone
            .iter()
            .map(|t| json!({"tree": t.tree.display().to_string(), "since": t.since, "holder": t.holder()}))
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

/// The session's transcript: `<home>/.claude/projects/<any>/<sid>.jsonl`; none where either is unknown or no such file stands.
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

/// The session's last activity, epoch seconds: its transcript's last write; none with no transcript.
#[must_use]
pub fn last_write(transcript: Option<&Path>) -> Option<f64> {
    let modified = std::fs::metadata(transcript?).ok()?.modified().ok()?;
    let since = modified.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some(since.as_secs_f64())
}

/// The production readers' answers under the git common directory `common` at `now`, the session's `transcript` where found.
pub struct Live<'a> {
    pub common: &'a Path,
    /// The clone's event logs' directory ([`super::events_dir`]).
    pub events: &'a Path,
    pub transcript: Option<&'a Path>,
}

impl Live<'_> {
    /// The owed list's open items due now.
    #[must_use]
    pub fn due(&self, now: f64) -> Vec<(usize, String)> {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "epoch seconds"
        )]
        l7r_shared::owed_due::due_open(self.common, now as u64)
    }

    /// The dispatch owed that neither the clone's event logs nor the session's transcript holds.
    #[must_use]
    pub fn dispatch(&self) -> Option<(String, String)> {
        let o = l7r_shared::lane_wake::owed::dispatch_owed(self.common)?;
        let made = l7r_shared::lane_wake::owed::logged(self.events, &o.bundle, &o.since)
            || self
                .transcript
                .is_some_and(|t| l7r_shared::lane_wake::owed::dispatched(t, &o.bundle, &o.since));
        (!made).then_some((o.line, o.bundle))
    }

    /// The heartbeat's stall line at `now`, where no lane runner lives.
    #[must_use]
    pub fn stall(&self, now: f64) -> Option<String> {
        use l7r_shared::lane_wake::{heartbeat, runner_lives};
        if runner_lives(self.common) {
            return None;
        }
        heartbeat::stall(self.common, now, heartbeat::bound()).map(|s| s.line())
    }

    /// A builder's tree held, or an agent or background task of the session's own other than a watchdog running.
    #[must_use]
    pub fn busy(&self) -> bool {
        let held = l7r_shared::builder_pool::read(self.common)
            .iter()
            .any(|t| !t.free());
        let own = || {
            self.transcript.is_some_and(|t| {
                l7r_shared::guards::set_down_hooks::running_briefs(t)
                    .is_ok_and(|b| b.iter().any(|x| !x.contains("watchdog")))
            })
        };
        held || own()
    }

    /// The builder trees held `ceiling` seconds or more at `now` whose builder is gone - no process under `proc` stands in it, no
    /// agent the session's transcript reads as running names it - and not said before by a wake line ([`super::orphan`], 477 T487),
    /// nor by its run-list builder's own end ([`super::heal::Heal::Said`], 477 T547). None with no transcript: a builder the session
    /// briefed could not be told from a gone one.
    #[must_use]
    pub fn orphans(
        &self,
        now: f64,
        ceiling: f64,
        proc: &Path,
    ) -> Vec<l7r_shared::builder_pool::Tree> {
        let lines = crate::log::read(self.common);
        let written = |p: &str| crate::dispatch::reap::written(p);
        self.gone(
            now,
            ceiling,
            proc,
            &super::orphan::said(&super::lines(self.common)),
        )
        .into_iter()
        .filter(|t| {
            super::heal::heal(&lines, t, &super::heal::clean, &written) != super::heal::Heal::Said
        })
        .collect()
    }

    /// THE MEND (477 T547, [`super::heal`]): each tree [`Self::orphans`] would read gone, said or not, whose run-list builder ended
    /// in it with its report written and nothing left in it, freed by `release` of the clone and the tree (`make
    /// builder-tree-release`'s own call): one line each to record - the tree, its holder, its `since` and what the release said.
    #[must_use]
    pub fn heal(
        &self,
        (now, ceiling, proc): (f64, f64, &Path),
        clean: &dyn Fn(&Path) -> bool,
        release: &dyn Fn(&Path, &l7r_shared::builder_pool::Tree) -> l7r_gate_core::Reply,
    ) -> Vec<Value> {
        let lines = crate::log::read(self.common);
        let written = |p: &str| crate::dispatch::reap::written(p);
        self.gone(now, ceiling, proc, &[])
            .into_iter()
            .filter(|t| super::heal::heal(&lines, t, clean, &written) == super::heal::Heal::Release)
            .map(|t| {
                let r = release(self.common, &t);
                let said = format!("{}{}", r.stdout, r.stderr);
                json!({"tree": t.tree.display().to_string(), "holder": t.holder(), "since": t.since,
                    "code": r.code, "said": said.trim()})
            })
            .collect()
    }

    /// The held trees past `ceiling` at `now` with no live builder and not in `said` ([`super::orphan::orphaned`]); none with no
    /// transcript.
    fn gone(
        &self,
        now: f64,
        ceiling: f64,
        proc: &Path,
        said: &[(String, String)],
    ) -> Vec<l7r_shared::builder_pool::Tree> {
        use super::orphan::{cwd_in, named, orphaned};
        let Some(Ok(briefs)) = self
            .transcript
            .map(l7r_shared::guards::set_down_hooks::running_briefs)
        else {
            return Vec::new();
        };
        let trees = l7r_shared::builder_pool::read(self.common);
        let lives = |t: &Path| cwd_in(proc, t) || named(&briefs, t);
        orphaned(&trees, now, ceiling, &lives, said)
    }
}

#[cfg(test)]
mod tests;

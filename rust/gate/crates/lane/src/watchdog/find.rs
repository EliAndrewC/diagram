//! WHAT THE COORDINATOR WATCHDOG LOOKS FOR (477 T398): the conditions the coordinator's Stop hooks hold a stop over, each asked of
//! the reader those hooks (or `make lane-wait`) already ask, never a second copy - an owed item come due (`l7r_shared::owed_due`), a
//! free tree with work offered (`wake::offer::free_pick`, the pool-idle Stop's walk), a tier review or fix-up check the lane owes a
//! dispatch no event log holds (`lane_wake::owed`), `origin/main` stalled past the heartbeat with no runner alive
//! (`lane_wake::heartbeat`), and open owed items with no builder, agent or background task running (477 T385's unwoken rule).
//! A condition 477 T397's `make wait-for` adds to the owed list's due rule is asked here with it.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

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
    if let Some(line) = (r.stall)() {
        out.push(Finding {
            kind: "stall",
            line: format!("watchdog: no lane runner lives and {line}"),
            evidence: json!({}),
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
}

#[cfg(test)]
mod tests;

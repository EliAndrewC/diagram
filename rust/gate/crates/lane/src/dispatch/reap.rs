//! THE REAP OF A HEADLESS AGENT THAT OUTLIVES ITS WORK (feature 477 T05). Lane-224's tier review (`claude -p --agent tier-cycle`,
//! pid 949677) was alive at 2026-12-06 14:55Z, 10 h 46 min after it started and long after lane-224 landed: a Stop hook of the
//! user's own (`memwatch-hook.sh wait`, an `asyncRewake` waiter armed whenever a turn ends with background work in flight) holds a
//! `claude -p` open after its last turn, and the coordinator killed it by hand. The hook is the host's and is not edited here; the
//! runner that started the agent ends it.
//!
//! WHAT IS REAPED, in the runner's sweep after every step (`crate::moves`): each agent the runner started (a moved `owed` line of a
//! batch naming its pid: the tier review, the fix-up check, the fix-up builder) that still lives with its batch's marker
//! (`agent::lives`) and whose work is DONE ([`done`]) - its batch ended (landed or stopped: nothing it does is read any more), its
//! reply recorded (the review's `reviewed`, the check's `fixed` or `voided` of its fix-up commit, `lane_wake::owed::replied`), or,
//! a builder's, its fix-up's commit arrived at the batch's ref - and quiet since for [`REAP_S`]: the later of the moment the work was
//! done and its output file's last write. Its process group, its process and every process under it are sent TERM, one `reap` move
//! logged; still alive [`KILL_S`] after, KILL, a second `reap` move; then nothing more. A DECISION (the task line's "its process tree
//! is the only thing left"): read as the work's record standing, not as a census of what runs under the agent - a hook's waiter
//! cannot be told from a builder's own `make` by its command line alone, and the record is what the runner already reads.
//!
//! WHY A GRACE: a builder writes its report file after its hand-in, and any agent its final message after its reply - so its work is
//! done before its process is. The task line asks for the grace; its length is [`REAP_S`].
//!
//! A RED MERGE'S REPAIR BUILDER the tier's owe starts (`builder/tier.rs`, 477 T09) names no batch of the lane and its end is read
//! by its repair entry, not by a ref of the lane's: it is reaped by that module's own `reap`, through the same [`Sweep::end`].

use std::path::Path;

use l7r_shared::lane_log::{batches, Batch, REVIEW_FIELD};
use l7r_shared::lane_wake::agent::{self, LOG, MOVED, PID};
use serde_json::{json, Value};

use super::builder::{descendants, signal, Target, FIELD, SIGKILL, SIGTERM};
use crate::{log, moves};

/// The move a reap logs.
pub const REAP: &str = "reap";
/// GUESS knob (`LANE_AGENT_REAP_S`; unresearched): the seconds an agent's work stands done, its output unwritten, before its process
/// is ended. WHY 15 minutes: long enough for a builder's report and final message after its hand-in (the hand-in is its last
/// command, the report a file write), short against lane-224's 10 h 46 min and inside the runner's hour of idling
/// (`runner::LANE_IDLE_S`), so the runner that saw the work end is still there to end the agent.
pub const REAP_S: f64 = 15.0 * 60.0;
/// GUESS knob (unresearched): the seconds from the TERM to the KILL of an agent that ignores it - `claude -p` ends at once on TERM.
pub const KILL_S: f64 = 60.0;

/// The grace the runner's environment `env` names (`LANE_AGENT_REAP_S`, seconds), else [`REAP_S`]: a value that is no number, or
/// below 0, is [`REAP_S`].
#[must_use]
pub fn grace(env: &dyn Fn(&str) -> Option<String>) -> f64 {
    env("LANE_AGENT_REAP_S")
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|s| *s >= 0.0)
        .unwrap_or(REAP_S)
}

/// The moment (epoch seconds) agent line `line` of batch `b` had its work done, and why; none where it is not done.
fn done(common: &Path, b: &Batch, line: &Value) -> Option<(f64, &'static str)> {
    let at = |l: &Value| l["utc"].as_str().and_then(l7r_shared::iso::parse);
    if !b.open() {
        let end = b
            .lines
            .iter()
            .rev()
            .find(|l| l["event"] == "landed" || l["event"] == "stop");
        return Some((end.and_then(at).unwrap_or(0.0), "its batch ended"));
    }
    if line[FIELD].is_string() {
        return arrived(common, b).map(|t| (t, "its fix-up's commit arrived"));
    }
    line[REVIEW_FIELD].as_str()?;
    let fixup = line["fixup"].as_str();
    let findings = log::lines_of(
        &l7r_shared::lane_wake::dir(common).join(l7r_shared::lane_wake::owed::FINDINGS),
    );
    let reply = findings.iter().find(|f| {
        f["batch"] == b.id.as_str()
            && match fixup {
                Some(c) => f["commit"] == c && (f["event"] == "fixed" || f["event"] == "voided"),
                None => f["event"] == "reviewed",
            }
    })?;
    Some((at(reply).unwrap_or(0.0), "its reply is recorded"))
}

/// The commit time of what batch `b`'s fix-up ref holds, where it holds a commit other than its `fixup` line's base.
fn arrived(common: &Path, b: &Batch) -> Option<f64> {
    let asked = b.lines.iter().rev().find(|l| l["event"] == "fixup")?;
    let name = asked["ref"].as_str()?;
    let out = l7r_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(common)
            .args(["log", "-1", "--format=%H %ct", name, "--"]),
    )
    .ok()?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let (tip, when) = text.trim().split_once(' ')?;
    (asked["base"].as_str() != Some(tip)).then(|| when.parse().ok())?
}

/// The last write of the file at `path`, in epoch seconds; none where it cannot be read.
fn written(path: &str) -> Option<f64> {
    let m = std::fs::metadata(path).ok()?.modified().ok()?;
    Some(m.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs_f64())
}

/// THE REAP (the module's doc) of the lane under `common` at `now`, `proc` the `/proc` read and `grace` the seconds of quiet: each
/// agent due ended, a `reap` move logged for each signal sent; the move lines written.
#[must_use]
pub fn reap(common: &Path, now: &str, proc: &Path, grace: f64) -> Vec<Value> {
    let Some(clock) = l7r_shared::iso::parse(now) else {
        return Vec::new();
    };
    let lane = log::read(common);
    let reaped: Vec<&Value> = lane
        .iter()
        .filter(|l| l["event"] == moves::MOVE && l["move"] == REAP)
        .collect();
    let mut made = Vec::new();
    for b in batches(&lane) {
        // the newest moved line naming each pid: a later line riding the builder's (its reds) carries the same fields
        let mut seen = Vec::new();
        for line in b
            .lines
            .iter()
            .rev()
            .filter(|l| l["event"] == "owed" && l[MOVED] == true)
        {
            let Some(pid) = line[PID].as_u64().and_then(|p| u32::try_from(p).ok()) else {
                continue;
            };
            if seen.contains(&pid) {
                continue;
            }
            seen.push(pid);
            if !agent::lives(proc, u64::from(pid), &b.id) {
                continue;
            }
            let Some((at, why)) = done(common, &b, line) else {
                continue;
            };
            let out = line[LOG].as_str().unwrap_or_default();
            let sweep = Sweep {
                common,
                now,
                clock,
                proc,
                grace,
                reaped: &reaped,
            };
            made.extend(sweep.end(pid, (at, why), out, ("batch", &b.id)));
        }
    }
    made
}

/// One reap sweep's reading, shared by the lane's agents ([`reap`]) and the correctness tier's repair builders (477 T09,
/// `builder/tier.rs`'s `reap`): the lane under `common`, the sweep's moment `now` (`clock` in epoch seconds), the `/proc` read,
/// the seconds of quiet and the `reap` moves already logged.
pub(crate) struct Sweep<'a> {
    pub common: &'a Path,
    pub now: &'a str,
    pub clock: f64,
    pub proc: &'a Path,
    pub grace: f64,
    pub reaped: &'a [&'a Value],
}

impl Sweep<'_> {
    /// Agent `pid`, its work done at `at` for `why` and its output file `out`, ended where it is due: quiet for the grace since the
    /// later of `at` and its output's last write, then TERM - or KILL [`KILL_S`] after a TERM it ignored, then nothing more - to its
    /// group, itself and every process under it, one `reap` move logged naming it by `key` (its field and value: the lane's
    /// `batch`, the tier's `repair`), by which its earlier reaps are found. The move line written; none where nothing was sent.
    pub(crate) fn end(
        &self,
        pid: u32,
        (at, why): (f64, &str),
        out: &str,
        key: (&str, &str),
    ) -> Option<Value> {
        let quiet = at.max(written(out).unwrap_or(0.0));
        if self.clock - quiet < self.grace {
            return None;
        }
        let before = self
            .reaped
            .iter()
            .rfind(|r| r["pid"] == pid && r[key.0] == key.1);
        let sig = match before {
            None => SIGTERM,
            Some(r)
                if r["signal"] == "TERM"
                    && r["utc"]
                        .as_str()
                        .and_then(l7r_shared::iso::parse)
                        .is_some_and(|t| self.clock - t >= KILL_S) =>
            {
                SIGKILL
            }
            Some(_) => return None,
        };
        let below = descendants(self.proc, pid);
        let targets: Vec<Target> = [Target::Group(pid), Target::Process(pid)]
            .into_iter()
            .chain(below.iter().map(|p| Target::Process(*p)))
            .collect();
        signal(&targets, sig);
        let name = if sig == SIGKILL { "KILL" } else { "TERM" };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "whole seconds of quiet, well inside u64 and never below the grace, itself not below 0"
        )]
        let idle = (self.clock - quiet) as u64;
        let mut fields = json!({"move": REAP, "pid": pid, "agent_log": out, "why": why, "signal": name, "quiet_s": idle, "below": below.len()});
        fields[key.0] = json!(key.1);
        log::append(self.common, self.now, moves::MOVE, &fields).ok()?;
        log::read(self.common).pop()
    }
}

#[cfg(test)]
mod tests;

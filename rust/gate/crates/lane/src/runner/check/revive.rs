//! THE KILLED TIER'S RUNNER RESTARTED (feature 470 T39, 470 T38's third part): at 2026-12-02 about 01:40Z and again about 08:43Z the
//! laptop's memguard killed the correctness tier's runner (`l7r-gate lane --work --tier check`, 1.6 GB, at 9.0 GB in use), and both
//! times it came back only on the next hand-in ([`super::super::on_hand_in_check_tier`]), so promotion to `develop` stood still
//! meanwhile. So the lane's runner, before each of its steps ([`with`]), looks for a tier's runner that was KILLED - its lock not
//! held ([`super::lock_path`]) and its last line on the lane's log not a `stop` (every end the tier or its stopper writes is one:
//! `idle`, `make lane-stop`, `NOW=1`, an error, a move) - and restarts it through [`super::start`] once the memory in use is under the
//! handout's line (`l7r_shared::memuse::reading` against `Use::handout_line(memuse::reserve(..))`, 470 T25, T38, T41: the line
//! reserves the tier's peak while it is not running, so the restart lands where a new tree would). Only at the `staged` base, where a
//! hand-in would start it (`on_hand_in_check_tier`).
//!
//! A RUNNER STOPPED ON ITS STEP'S ERROR (477 T433: its `stop` line's why `error: ...`, [`errored`]) is restarted the same way past
//! [`ERROR_WAIT_S`]: on 2026-12-12 four such stops (check-2432, check-2434, check-2435, check-2436) waited each for a hand-in, a
//! filing or the session's `make lane-start`, the promotion to `develop` standing still meanwhile.
//!
//! IT SAYS SO: a `restart` line of the tier's on the lane's log (`"tier": "check"`, so the lane's wake never reads it as its own
//! runner's) naming the killed pid, the new one, the reading and the line - `outcome` `restarted`, or `held` (memory past the line;
//! written once a kill, the start waited for) or `failed` (the start's words; written once a kill, tried again each [`GRACE_S`]).

use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_shared::memuse;
use serde_json::{json, Value};

use crate::snapshot;

/// The event of the line this writes.
pub const EVENT: &str = "restart";

/// GUESS (470 T39): the seconds a kill is seen before it is restarted. A `make lane-stop NOW=1` kills the tier's group and writes
/// its `stop` line only once the lock is let go, waiting up to its own wait and then [`super::super::KILL_WAIT_S`] (10 s) past a
/// KILL (`end_now`), so a kill read sooner could be a stop the stopper has not yet written. A failed start is tried again after it.
pub const GRACE_S: f64 = 30.0;

/// GUESS (477 T433): the seconds a runner stopped on its step's error waits before it is restarted - longer than a kill's grace, so
/// an error every step meets (a tree that cannot be brought, a ref missing) costs one start each wait, not one a poll. A restart
/// never runs the same red snapshot again (`snapshot::step`'s `ran_red`): it waits for `staging` to move, as the stopped one would
/// have. Unmeasured: 2026-12-12's four error stops were restarted by hand or a filing 24 s to 6.8 min after each.
/// PROCESS: GUESS
pub const ERROR_WAIT_S: f64 = 120.0;

/// How [`super::work`]'s `stop` line opens its `why` where a step failed.
const ERROR: &str = "error: ";

/// What one look reads and calls, handed in so a test drives it with a reading and a start of its own.
pub struct Ask<'a> {
    pub common: &'a Path,
    /// `/proc`, for the runners' reserve (`memuse::reserve`).
    pub proc: &'a Path,
    /// This container's cgroup directory, the reading where the samples are not fresh (`memuse::own`).
    pub cgroup: &'a Path,
    /// Seconds since the epoch.
    pub now: f64,
    /// Whether the clone's hand-in base is `staged`.
    pub staged: bool,
    /// The tier's start ([`super::start`]).
    pub start: &'a dyn Fn() -> Reply,
}

/// What the lane's runner keeps between looks: the kill first seen (its pid, when) and the outcome already written of it.
#[derive(Debug, Default)]
pub struct Watch {
    seen: Option<(u64, f64)>,
    said: Option<(u64, &'static str)>,
}

/// The pid of the tier's runner that was killed: its last line on the lane's log (this module's own left out) is no `stop`, and
/// its last `start` names it; none where the log ends on a stop or names no start.
#[must_use]
pub fn killed(common: &Path) -> Option<u64> {
    let own = snapshot::lines(common);
    let last = own.iter().rev().find(|l| l["event"] != EVENT)?;
    // 486 T12: a runner its supervisor gave up on past its cap is restarted no more - the session is woken once
    if last["event"] == "stop" || last["event"] == crate::runner::supervise::GAVE_UP {
        return None;
    }
    own.iter()
        .rev()
        .find(|l| l["event"] == "start")
        .and_then(|l| l["pid"].as_u64())
}

/// The pid of the tier's runner that ended on its step's error (477 T433) and the error: its last line on the lane's log (this
/// module's own left out) a `stop` whose `why` is `error: ...`, as [`super::work`] writes it; none otherwise.
#[must_use]
pub fn errored(common: &Path) -> Option<(u64, String)> {
    let own = snapshot::lines(common);
    let last = own.iter().rev().find(|l| l["event"] != EVENT)?;
    let why = last["why"].as_str().filter(|w| w.starts_with(ERROR))?;
    (last["event"] == "stop")
        .then(|| last["pid"].as_u64())
        .flatten()
        .map(|p| (p, why.to_owned()))
}

/// One look (the module's doc): the line written, where one was.
pub fn look(ask: &Ask, watch: &mut Watch) -> Option<Value> {
    let common = ask.common;
    // 486 T12: a death a live tier supervisor holds its lock over is its to restart, logged and counted toward its cap - revive
    // acts only where no supervisor watches (one killed with its runner, or one that ended)
    let supervised = super::super::supervise::held(common, super::super::supervise::Which::Check);
    let dead = (ask.staged && !supervised && !super::super::held_at(&super::lock_path(common)))
        .then(|| {
            killed(common)
                .map(|p| (p, None))
                .or_else(|| errored(common).map(|(p, e)| (p, Some(e))))
        })
        .flatten();
    let Some((pid, error)) = dead else {
        *watch = Watch::default();
        return None;
    };
    let since = match watch.seen {
        Some((p, t)) if p == pid => t,
        _ => watch.seen.insert((pid, ask.now)).1,
    };
    let (wait, key, how) = match &error {
        None => (GRACE_S, "killed", "was killed (no stop line)".to_owned()),
        Some(e) => (
            ERROR_WAIT_S,
            "errored",
            format!("stopped on its step's error ({e})"),
        ),
    };
    if ask.now - since < wait {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds, positive and far under 2^52"
    )]
    let at = memuse::reading(&samples(common), ask.cgroup, ask.now as u64);
    let line = at.map(|u| u.handout_line(memuse::reserve(ask.proc, common)));
    let mut fields = json!({});
    fields[key] = json!(pid);
    if let (Some(u), Some(line)) = (at, line) {
        fields["used"] = json!(u.used);
        fields["max"] = json!(u.max);
        fields["from"] = json!(u.from);
        fields["line"] = json!(line);
    }
    let reading = at.zip(line).map_or_else(
        || "no memory reading".to_owned(),
        |(u, l)| {
            format!(
                "{} GiB in use, the line {} GiB",
                memuse::gib(u.used),
                memuse::gib(l)
            )
        },
    );
    let (outcome, why) = if at.zip(line).is_some_and(|(u, l)| u.used > l) {
        ("held", format!("the correctness tier's runner (pid {pid}) {how}; its restart waits for memory under the handout's line ({reading})"))
    } else {
        let started = (ask.start)();
        if let Some(new) = super::holder(common) {
            fields["pid"] = json!(new);
            ("restarted", format!("the correctness tier's runner (pid {pid}) {how}; restarted as pid {new} under the handout's line ({reading})"))
        } else {
            watch.seen = Some((pid, ask.now));
            let said = format!("{}{}", started.stdout, started.stderr);
            ("failed", format!("the correctness tier's runner (pid {pid}) {how}; its restart failed ({reading}): {}", said.trim()))
        }
    };
    if outcome != "restarted" && watch.said == Some((pid, outcome)) {
        return None;
    }
    watch.said = Some((pid, outcome));
    fields["outcome"] = json!(outcome);
    fields["why"] = json!(why);
    super::append(common, EVENT, &fields).ok()?;
    Some(fields)
}

/// The clone's samples file, which `memuse::reading` reads first.
fn samples(common: &Path) -> PathBuf {
    common.join("l7r-events/samples/mem-samples.jsonl")
}

/// The lane's runner's `step`, with a [`look`] before each call on the live seams: `/proc`, `/sys/fs/cgroup`, the clock, the clone's
/// hand-in base and the tier's start as a hand-in makes it.
pub fn with<'a>(
    common: &'a Path,
    mut step: impl FnMut() -> Result<bool, String> + 'a,
) -> impl FnMut() -> Result<bool, String> + 'a {
    let mut watch = Watch::default();
    let exe = std::env::current_exe().unwrap_or_default();
    move || {
        let staged =
            l7r_shared::tiers::hand_in_base(common) == Ok(l7r_shared::builder_pool::Base::Staged);
        let start = live_start(common, &exe);
        let ask = Ask {
            common,
            proc: Path::new("/proc"),
            cgroup: Path::new("/sys/fs/cgroup"),
            now: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs_f64(),
            staged,
            start: &start,
        };
        look(&ask, &mut watch);
        step()
    }
}

/// The tier's start as a hand-in makes it: through the lane tree's launcher (`runner_exe`, else `exe`) under `setsid`. A closure the
/// look calls, made here so the test that calls it reaches every line (a closure written in [`with`] was a line no test reached).
fn live_start<'a>(common: &'a Path, exe: &'a Path) -> impl Fn() -> Reply + 'a {
    move || {
        let launcher = super::super::runner_exe(common, exe);
        super::start(common, &launcher, "setsid", super::super::START_WAIT_S)
    }
}

#[cfg(test)]
mod tests;

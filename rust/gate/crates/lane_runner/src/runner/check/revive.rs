// Starts the correctness tier's runner again after it was killed or stopped on an error. Without this it would come back only at
// the next hand-in or filing, and nothing would be promoted to `develop` until then. The lane's runner looks before each of its own
// steps ([`with`]), and acts only at the `staged` base, where a hand-in would start the tier too, and only where no supervisor
// watches the tier's runner: a live one restarts it itself.
//
// A runner was killed where its lock is free and its last line in the lane's log is no `stop`, since every end that the runner or
// its stopper makes writes one ([`killed`]). It is started again after [`GRACE_S`]. One that stopped on an error, its step's or a
// failed `exec`'s ([`errored`]), is started again after [`ERROR_WAIT_S`].
//
// A start also waits until the memory in use is under a line set below the containers' memory cap (`Use::handout_line` in
// `l7r_gate_memory::memuse`), since what killed the runner may have been a lack of memory. That line keeps the tier's own peak in reserve
// while the tier is not running, so there is room for the restart.
//
// Each outcome is a `restart` line of the tier's in the lane's log, naming the dead pid, the new one, the reading and the line.
// `outcome` is `restarted`, `held` (memory is past the line, and the start waits) or `failed` (with the start's words; it is tried
// again after the wait). `held` and `failed` are written once for each dead runner, not at every look.

use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_gate_memory::memuse;
use serde_json::{json, Value};

// The event of the line this module writes.
pub const EVENT: &str = "restart";

// GUESS: how many seconds a kill is seen before the runner is started again. `make lane-stop NOW=1` writes its `stop` line only
// once the lock is free, which may take its own wait and then [`super::super::KILL_WAIT_S`] more, so a kill acted on sooner could
// be a stop whose line is still to come. A start that failed is tried again after the same time.
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.unsupervised_promotion_restarted
pub const GRACE_S: f64 = 30.0;

// GUESS, unmeasured: how many seconds a runner stopped on its step's error waits before it is started again. It is longer than a
// kill's grace, so that an error every step meets, such as a tree that cannot be brought or a missing ref, costs one start each
// wait and not one each poll. A restart never runs the same red snapshot again: it waits for `staging` to move, as the stopped
// runner would have.
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.unsupervised_promotion_restarted
pub const ERROR_WAIT_S: f64 = 120.0;

// How the `why` of [`super::work`]'s `stop` line opens where a step failed.
const ERROR: &str = "error: ";

// What one look reads and calls, handed in so that a test drives it with a reading and a start of its own.
pub struct Ask<'a> {
    pub common: &'a Path,
    // `/proc`, where the runners' memory in use is read for the reserve.
    pub proc: &'a Path,
    // This container's cgroup directory, read where the samples file is not fresh.
    pub cgroup: &'a Path,
    // Seconds since the epoch.
    pub now: f64,
    // Whether the clone's hand-in base is `staged`.
    pub staged: bool,
    // The tier's start.
    pub start: &'a dyn Fn() -> Reply,
}

// What the lane's runner keeps between looks: the dead runner first seen (its pid, and when) and the outcome already written of it.
#[derive(Debug, Default)]
pub struct Watch {
    seen: Option<(u64, f64)>,
    said: Option<(u64, &'static str)>,
}

// The pid of the tier's runner that was killed: its last `start` line names it and no `stop` line follows. None where the log ends
// on a stop or names no start. This module's own lines do not count.
#[must_use]
pub fn killed(common: &Path) -> Option<u64> {
    let own = crate::tier::lines(common);
    let last = own.iter().rev().find(|l| l["event"] != EVENT)?;
    // A supervisor that gave up on its runner has told the session, so the runner is not started again here either.
    if last["event"] == "stop" || last["event"] == crate::supervised::GAVE_UP {
        return None;
    }
    own.iter()
        .rev()
        .find(|l| l["event"] == "start")
        .and_then(|l| l["pid"].as_u64())
}

// The pid and the error of the tier's runner that ended on an error, its step's or a failed `exec`'s: its last line is a `stop`
// whose `why` opens with [`ERROR`]. This module's own lines do not count.
#[must_use]
pub fn errored(common: &Path) -> Option<(u64, String)> {
    let own = crate::tier::lines(common);
    let last = own.iter().rev().find(|l| l["event"] != EVENT)?;
    let why = last["why"].as_str().filter(|w| w.starts_with(ERROR))?;
    (last["event"] == "stop")
        .then(|| last["pid"].as_u64())
        .flatten()
        .map(|p| (p, why.to_owned()))
}

// One look: the line written, where one was.
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.unsupervised_promotion_restarted
pub fn look(ask: &Ask, watch: &mut Watch) -> Option<Value> {
    let common = ask.common;
    // A live supervisor restarts its runner itself, and counts the restart toward its cap. This look acts only where there is none,
    // for one because it was killed with its runner.
    let supervised = crate::supervised::held(common, crate::supervised::Which::Check);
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

// The clone's samples file, which `memuse::reading` reads first.
fn samples(common: &Path) -> PathBuf {
    common.join("l7r-events/samples/mem-samples.jsonl")
}

// The lane runner's `step`, with a [`look`] before each call.
pub fn with<'a>(
    common: &'a Path,
    mut step: impl FnMut() -> Result<bool, String> + 'a,
) -> impl FnMut() -> Result<bool, String> + 'a {
    let mut watch = Watch::default();
    let exe = std::env::current_exe().unwrap_or_default();
    move || {
        let staged =
            l7r_lane_facts::knobs::hand_in_base(common) == Ok(l7r_base::builder_pool::Base::Staged);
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

// The tier's start as a hand-in makes it: through the lane tree's launcher under `setsid`, or `exe` where there is none. It is a
// function of its own so that a test can call the closure; written inside [`with`], its lines would be reached by no test.
fn live_start<'a>(common: &'a Path, exe: &'a Path) -> impl Fn() -> Reply + 'a {
    move || {
        let launcher = super::super::runner_exe(common, exe);
        super::start(common, &launcher, "setsid", super::super::START_WAIT_S)
    }
}

#[cfg(test)]
mod tests;

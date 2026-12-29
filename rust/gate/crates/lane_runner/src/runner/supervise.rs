// A dead runner is started again by its supervisor: one parent process for each of the two runners, `karo-gate lane --supervise
// <lane|check> <launcher> <common>`, which [`super::start`] and [`super::check::start`] spawn through `setsid` in place of the
// runner. The supervisor spawns the runner's own words as its child and waits on it. The words are unchanged so that the stall
// watchdog still knows the runner by them, and the child has a process group of its own so that `NOW=1`, which kills the runner's
// group, does not kill the supervisor with it.
//
// The supervisor never takes the runner's lock, which tells whether the runner lives. It holds one of its own,
// `karo-lane/supervise-<lane|check>.lock` ([`lock_path`]). `make lane-wait` writes no line about a dead runner while that lock is
// held, so a restart and a death never both wake the session. A supervisor that finds the lock taken as it starts, by an older one
// waiting out its grace, runs its child all the same and waits for the lock when the child ends. The older one sees another runner
// hold the runner's lock and ends.
//
// When the child exits, the supervisor waits out the grace (`LANE_DEAD_GRACE_S`, never longer than `restart-s`), because a stopper
// writes the `stop` line only after its kill. Then it judges the exit ([`judge`]):
//
// - a stop by design ([`BY_DESIGN`]), a standing hold, or another runner that holds the lock: the supervisor ends too. The release
//   of a hold starts the runner again where work waits;
// - a death with work waiting ([`lane_work`], [`check_work`]): the runner is started again as its child, with one `restart` line in
//   the lane's log, and takes up an open batch as any start does. A death is an end with no `stop` line, or with a `stop` on an
//   error;
// - a death with no work waiting: the supervisor ends, and the next hand-in starts the runner. An open batch that was stopped
//   because it had run red too often or for too long, or because its next attempt would only repeat a refused one, is no work: a
//   restarted runner would stop on it at once, again and again until the cap.
//
// A runner restarted `restart-max` times within `restart-window-s` is not started again. The supervisor writes one `gave-up` line
// and ends, and `make lane-wait` wakes the session with it once. The restarts are counted in the log, so a new supervisor counts
// the old one's too. Both bounds and the grace are unmeasured guesses.
//
// Every child is spawned with [`super::UNBUILT`] set, so that a restart never builds in the lane's tree without that tree's lock.
// The start built the first child's tool under that lock where it could take it, and any child rebuilds its tool, and replaces
// itself where the build moved, once it holds that lock.
//
// A supervisor that is killed itself leaves its runner without one until the next start that finds no runner. If the runner dies
// too, `make lane-wait` says so.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::io::{Seek as _, Write as _};
use std::path::Path;

use karo_gate_core::Reply;
use karo_lane_facts::runner::holder_at;
use karo_os::tool::flock_within;
use serde_json::{json, Value};

use super::{reply, Clock, HELD, START_WAIT_S};
use crate::log;
use crate::supervised::{lock_path, Which, GAVE_UP, RESTART};

// The `why`s of a `stop` line by which a runner ends by design. Any other, such as an error or a failed `exec`, is a death.
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.designed_end_stands
pub const BY_DESIGN: [&str; 4] = ["make lane-stop", "make lane-stop NOW=1", "idle", HELD];

// The supervisor's command line.
#[must_use]
pub fn argv(exe: &Path, which: Which, launcher: &Path, common: &Path) -> Vec<String> {
    vec![
        exe.to_string_lossy().into_owned(),
        "lane".to_owned(),
        "--supervise".to_owned(),
        which.name().to_owned(),
        launcher.to_string_lossy().into_owned(),
        common.to_string_lossy().into_owned(),
    ]
}

// The supervisor's bounds: its grace after a death, and its cap on restarts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    // How many seconds after the child's exit it is judged: `LANE_DEAD_GRACE_S`, at most `restart-s`.
    pub grace_s: f64,
    // `restart-max`.
    pub max: usize,
    // `restart-window-s`.
    pub window_s: f64,
}

// The bounds of `common`'s clone, from its switch record (the defaults where that cannot be read) and from `LANE_DEAD_GRACE_S` in
// `env`.
//
// # Errors
//
// A grace that is no number.
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.restarts_capped
pub fn limits(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Result<Limits, String> {
    use karo_lane::tiers::{seconds, whole, RESTART_MAX, RESTART_S, RESTART_WINDOW_S};
    let grace = super::knob(env, "LANE_DEAD_GRACE_S", crate::locks::DEAD_GRACE_S)?;
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        reason = "knob seconds and counts, far under 2^52"
    )]
    let (restart_s, max, window_s) = (
        seconds(common, RESTART_S).unwrap_or(300) as f64,
        whole(common, RESTART_MAX).unwrap_or(3) as usize,
        seconds(common, RESTART_WINDOW_S).unwrap_or(3600) as f64,
    );
    Ok(Limits {
        grace_s: grace.min(restart_s),
        max,
        window_s,
    })
}

// What a supervisor makes of its child's exit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    // It ends too, saying why.
    End(String),
    // It starts the runner again, saying why it took the runner for dead.
    Restart(String),
}

// The judgment, by the rules at the top of this file. `own` is this runner's lines of the lane's log, `hold` whether a hold stands,
// `other` the pid of another runner that holds the lock, and `work` what waits for the runner.
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.restarted_with_work_waiting
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.designed_end_stands
#[must_use]
pub fn judge(own: &[Value], hold: bool, other: Option<u32>, work: Option<String>) -> Verdict {
    if hold {
        return Verdict::End(format!("a hold stands ({HELD})"));
    }
    if let Some(pid) = other {
        return Verdict::End(format!("another runner holds its lock (pid {pid})"));
    }
    // Only the runner's own lines count: a `stop` that names a batch is that batch's end, never the runner's.
    let last = own
        .iter()
        .rev()
        .find(|l| l["batch"].is_null() && (l["event"] == "start" || l["event"] == "stop"));
    let stop = last
        .filter(|l| l["event"] == "stop")
        .map(|l| l["why"].as_str().unwrap_or_default().to_owned());
    if let Some(why) = stop.as_deref().filter(|w| BY_DESIGN.contains(w)) {
        return Verdict::End(format!("it stopped by design ({why})"));
    }
    let how = stop.map_or_else(
        || "it was killed (no stop line)".to_owned(),
        |why| format!("it stopped on {why}"),
    );
    match work {
        Some(w) => Verdict::Restart(format!("{how}, with work waiting ({w})")),
        None => Verdict::End(format!("{how}, with no work waiting")),
    }
}

// This supervisor's `restart` lines among `own` written within `window_s` before `now`.
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.restarts_capped
#[must_use]
pub fn recent(own: &[Value], which: Which, now: f64, window_s: f64) -> Vec<&Value> {
    own.iter()
        .filter(|l| l["event"] == RESTART && l["supervisor"] == which.name())
        .filter(|l| {
            l["utc"]
                .as_str()
                .and_then(karo_os::iso::parse)
                .is_some_and(|t| now - t < window_s)
        })
        .collect()
}

// What waits for the lane's runner: its open batch, hand-ins not landed, or `develop` ahead of `origin/main`.
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.restarted_with_work_waiting
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.refused_batch_is_no_work
#[must_use]
pub fn lane_work(common: &Path) -> Option<String> {
    let lane = crate::tier::lane_only(&log::read(common));
    if let Some(b) = log::batches(&lane).pop().filter(log::Batch::open) {
        // A batch stopped because it had run red too often or for too long, or because its next attempt would only repeat a refused
        // one, is the session's to answer: a restarted runner would stop on it at once.
        return karo_gate_lane_batch::run::stopped_before(&lane, &b.id)
            .is_none()
            .then(|| format!("batch {} open", b.id));
    }
    let waiting = crate::waiting::waiting_on(common);
    if !waiting.is_empty() {
        return Some(format!("{} hand-in(s) waiting", waiting.len()));
    }
    let out = karo_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(common)
            .args([
                "rev-list",
                "--count",
                "refs/remotes/origin/main..refs/heads/develop",
                "--",
            ]),
    )
    .ok()
    .filter(|o| o.status.success())?;
    let ahead: u64 = String::from_utf8_lossy(&out.stdout).trim().parse().ok()?;
    (ahead > 0).then(|| format!("develop {ahead} commit(s) ahead of origin/main"))
}

// What waits for the correctness tier's runner: changes on `staging` not promoted to `develop`, else the pool's builders where this
// runner starts them, since every free tree waits on it while it is dead.
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.restarted_with_work_waiting
#[must_use]
pub fn check_work(common: &Path) -> Option<String> {
    let changes = crate::waiting::ahead(common).map_or(0, |(_, c)| c.len());
    if changes > 0 {
        return Some(format!("{changes} change(s) on staging not promoted"));
    }
    let starts = karo_lane::lane_wake::promotion_dispatches(common);
    starts.then(|| "the pool's builders are its to start".to_owned())
}

// What one supervisor reads and calls, handed in so that a test drives it with a child and a clock of its own.
pub struct Sup<'a> {
    pub common: &'a Path,
    pub which: Which,
    pub limits: Limits,
    // Seconds since the epoch.
    pub now: &'a dyn Fn() -> f64,
    pub sleep: &'a dyn Fn(f64),
    // Spawns the runner and waits for its end: its pid, or why it could not be spawned.
    pub run_child: &'a mut dyn FnMut() -> Result<u32, String>,
    // Takes the supervisor's lock, waiting where another holds it; true once it is held, false where it never came.
    pub take_lock: &'a mut dyn FnMut() -> bool,
    // Whether a hold stands. It is asked for the lane's runner alone, since a hold does not stop the correctness tier.
    pub hold: &'a dyn Fn() -> bool,
    // The pid of another runner that holds the runner's lock.
    pub other: &'a dyn Fn() -> Option<u32>,
    // What waits for the runner.
    pub work: &'a dyn Fn() -> Option<String>,
}

// The supervisor's loop. It returns why it ended.
//
// A restart that cannot be spawned is no end: just after a death for lack of memory a spawn may fail as well, and the runner is
// still dead. So the death is judged again after the grace, and the next try has its own `restart` line, which names the spawn's
// error and counts toward the cap.
//
// # Errors
//
// The first child that could not be spawned, or a line that could not be written.
pub fn supervise(s: &mut Sup) -> Result<String, String> {
    let mut last = None;
    loop {
        let failed = match ((s.run_child)(), last) {
            (Ok(pid), _) => {
                last = Some(pid);
                None
            }
            (Err(e), None) => return Err(e),
            (Err(e), Some(_)) => Some(e),
        };
        let died = last.unwrap_or_default();
        if !(s.take_lock)() {
            return Ok("another supervisor watches the runner".to_owned());
        }
        (s.sleep)(s.limits.grace_s);
        let own = s.which.own(&log::read(s.common));
        let why = match judge(&own, (s.hold)(), (s.other)(), (s.work)()) {
            Verdict::End(why) => return Ok(why),
            Verdict::Restart(why) => match failed {
                None => why,
                Some(e) => format!("{why}; its restart could not be spawned ({e})"),
            },
        };
        let past = recent(&own, s.which, (s.now)(), s.limits.window_s);
        if past.len() >= s.limits.max {
            let at: Vec<&Value> = past.iter().map(|l| &l["utc"]).collect();
            let line = format!(
                "lane: {} (pid {died}) died again - {why} - after {} restart(s) within {} s, so it is not restarted again; make lane shows the lane, make lane-start starts it",
                s.which.said(),
                past.len(),
                s.limits.window_s
            );
            s.which.append(
                s.common,
                GAVE_UP,
                json!({"died": died, "restarts": at, "why": why, "line": line}),
            )?;
            return Ok(format!("gave up after {} restart(s)", past.len()));
        }
        s.which.append(
            s.common,
            RESTART,
            json!({"died": died, "why": why, "n": past.len() + 1, "outcome": "restarted"}),
        )?;
    }
}

// Spawns the runner's words as the supervisor's child, in a process group of its own, and waits for its end: its pid.
fn spawn_and_wait(words: &[String]) -> Result<u32, String> {
    use std::os::unix::process::CommandExt as _;
    let mut child = super::spawn_unbuilt(&words[0], &words[1..], true)
        .process_group(0)
        .spawn()
        .map_err(|e| format!("lane: {}: {e}", words[0]))?;
    let pid = child.id();
    let _ = child.wait();
    Ok(pid)
}

// `karo-gate lane --supervise <which> <launcher> <common>`: the supervisor itself. Exit 0 where it ended; 1 where its first child
// could not be spawned or a line not written; 2 where a knob is no number.
#[must_use]
pub fn supervise_cli(
    which: Which,
    launcher: &Path,
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Reply {
    supervise_by(which, launcher, common, env, &Clock::live())
}

// [`supervise_cli`] on a clock handed in.
fn supervise_by(
    which: Which,
    launcher: &Path,
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    clock: &Clock,
) -> Reply {
    let limits = match limits(common, env) {
        Ok(l) => l,
        Err(e) => return reply(String::new(), e, 2),
    };
    let lock = lock_path(common, which);
    let mine: RefCell<Option<std::fs::File>> = RefCell::new(None);
    let take = |wait_s: f64| {
        if mine.borrow().is_some() {
            return true;
        }
        let Ok(Some(mut f)) = flock_within(&lock, wait_s) else {
            return false;
        };
        let _ = f
            .set_len(0)
            .and_then(|()| f.rewind())
            .and_then(|()| f.write_all(std::process::id().to_string().as_bytes()));
        *mine.borrow_mut() = Some(f);
        true
    };
    // Tried once: an older supervisor in its grace may hold it, and this one's child runs all the same.
    take(clock.take_s);
    let words = which.words(launcher, common);
    let mut run_child = || spawn_and_wait(&words);
    let mut take_lock = || take(limits.grace_s + START_WAIT_S + clock.take_s);
    let hold = || which == Which::Lane && crate::hold::standing(common).is_some();
    let runner_lock = which.runner_lock(common);
    let other = || holder_at(&runner_lock);
    let work = || match which {
        Which::Lane => lane_work(common),
        Which::Check => check_work(common),
    };
    let done = supervise(&mut Sup {
        common,
        which,
        limits,
        now: clock.now,
        sleep: clock.sleep,
        run_child: &mut run_child,
        take_lock: &mut take_lock,
        hold: &hold,
        other: &other,
        work: &work,
    });
    if let Some(f) = mine.take() {
        super::release(f);
    }
    match done {
        Ok(why) => reply(
            format!("lane: {}'s supervisor ended ({why})\n", which.said()),
            String::new(),
            0,
        ),
        Err(e) => reply(String::new(), format!("{e}\n"), 1),
    }
}

// The pid of `which`'s live supervisor, where one holds its lock.
#[must_use]
pub fn holder(common: &Path, which: Which) -> Option<u32> {
    holder_at(&lock_path(common, which))
}

// `make lane`'s line of each runner's supervisor: its pid, where one watches, and its last `restart` or `gave-up` line. None for a
// runner with neither.
#[must_use]
pub fn status_line(common: &Path) -> String {
    let all = log::read(common);
    let mut out = String::new();
    for which in [Which::Lane, Which::Check] {
        let last = all.iter().rev().find(|l| {
            l["supervisor"] == which.name() && (l["event"] == RESTART || l["event"] == GAVE_UP)
        });
        let pid = holder(common, which);
        if pid.is_none() && last.is_none() {
            continue;
        }
        let watch = pid.map_or_else(
            || "no supervisor".to_owned(),
            |p| format!("its supervisor pid {p}"),
        );
        let said = last.map_or_else(String::new, |l| {
            let (utc, died, why) = (text(&l["utc"]), &l["died"], text(&l["why"]));
            if l["event"] == GAVE_UP {
                format!(
                    "; it GAVE UP at {utc} (pid {died} died: {why}) - make lane-start starts it"
                )
            } else {
                format!("; last restarted at {utc} (pid {died} died: {why})")
            }
        });
        let _ = writeln!(out, "lane: {}: {watch}{said}", which.said());
    }
    out
}

// A line's string field, empty where it is none.
fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

// Ends `which`'s supervisor with a TERM to its pid. `NOW=1` does this before it ends the runner's group, so that nothing is
// restarted.
pub fn end(common: &Path, which: Which) {
    if let Some(pid) = holder(common, which) {
        crate::dispatch::builder::signal(
            &[crate::dispatch::builder::Target::Process(pid)],
            crate::dispatch::builder::SIGTERM,
        );
    }
}

// What a start spawns: the runner under its supervisor, where this process is the gate's own binary. In a test harness, which
// cannot serve as a supervisor, it is the runner's own `words`.
pub(super) fn supervised(which: Which, words: &[String], exe: &Path, common: &Path) -> Vec<String> {
    supervised_by(crate::gate::exe().as_deref(), which, words, exe, common)
}

// [`supervised`] with the supervisor's program given as `sup`.
pub(super) fn supervised_by(
    sup: Option<&Path>,
    which: Which,
    words: &[String],
    exe: &Path,
    common: &Path,
) -> Vec<String> {
    sup.map_or_else(|| words.to_vec(), |s| argv(s, which, exe, common))
}

#[cfg(test)]
mod tests;

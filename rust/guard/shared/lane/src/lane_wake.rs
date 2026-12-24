// The lane's read mark: the `owed` lines of the lane's log (`l7r-lane/lane.jsonl` of the git common directory) not yet shown to the
// coordinator, each taken once. `l7r-gate lane wait` (`make lane-wait`, the `lane_watch` crate's `wake.rs`) and the prompt hook
// (`clone-sync-hooks`) both read here, so one rule says what is unread: the lines past `l7r-lane/read-mark`, a byte offset into the
// log.
//
// Whichever reader comes first moves the mark, the hook too: were the hook to print without moving it, each new wait would print at
// once what the prompt already showed, and wake the session for nothing. So the read, the lines taken and the mark moved run under
// the mark's own lock (`read-mark.lock`), and the mark is written whole by a rename. The lock is let go by `flock -u` before the
// close, because a child another thread forks holds a copy of the descriptor until its `exec`. Only complete lines are taken: a
// writer's torn last line (no newline yet) is read again once whole. A mark past the log's end (the log replaced) reads from its
// start.
//
// It creates nothing where the lane has no log: a clone with no lane prints nothing and is left as it was.

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;

use serde_json::Value;

use l7r_base::names::{lane_dir, LANE_LOG, POOL_LOG};
use l7r_base::tool::{flock, flock_within};

// The read mark: the byte offset into [`LANE_LOG`] up to which every `owed` line was shown.
pub const MARK: &str = "read-mark";
// The mark's lock, held while a reader reads, takes and moves.
pub const MARK_LOCK: &str = "read-mark.lock";
// GUESS: how long a reader waits for another holding the mark's lock (its read takes milliseconds) before it leaves the lines to
// that reader, which is showing them.
pub const LOCK_S: f64 = 5.0;

// The mark's offset as written; none where it is missing or no number.
fn mark_of(dir: &Path) -> Option<u64> {
    std::fs::read_to_string(dir.join(MARK))
        .ok()
        .and_then(|t| t.trim().parse().ok())
}

// Whether any byte of the log lies past the mark: asked without the lock, so a reader with nothing to take spawns no `flock`.
#[must_use]
pub fn unread(common: &Path) -> bool {
    let d = lane_dir(common);
    std::fs::metadata(d.join(LANE_LOG)).is_ok_and(|m| mark_of(&d) != Some(m.len()))
}

// The `line` of every `owed` event past the mark, in the log's order, and the mark moved past the last complete line read: each
// such line is taken once, by whichever reader comes first. Empty where there is no log, nothing past the mark, or another reader
// holds the lock past [`LOCK_S`].
#[must_use]
pub fn take_unread(common: &Path) -> Vec<String> {
    take_unread_split(common)
        .into_iter()
        .map(|(l, _)| l)
        .collect()
}

// The field of an `owed` line that owes the session nothing: written `true` on news such as a batch landed, main
// fast-forwarded or a heartbeat while the lane's log still moves.
// `make lane-wait` ends on none of them ([`owes`]), since a wake costs the session a turn; each is kept past the mark and summed up
// in one line before the next line that owes an action ([`wake_lines`]). The prompt's reader shows it whole.
pub const INFO: &str = "info";

// [`take_unread`] with each line's [`INFO`] mark beside it.
#[must_use]
pub fn take_unread_split(common: &Path) -> Vec<(String, bool)> {
    if !unread(common) {
        return Vec::new();
    }
    let d = lane_dir(common);
    let Ok(Some(lock)) = flock_within(&d.join(MARK_LOCK), LOCK_S) else {
        return Vec::new();
    };
    let taken = take(&d);
    let _ = flock(&lock, "-u");
    taken
}

// Whether any line past the mark owes the session an action: an `owed` line [`take_unread`] would take that is not [`INFO`]. Read
// without the lock and the mark not moved, as `wake.rs`'s settle window reads it.
#[must_use]
pub fn owes(common: &Path) -> bool {
    unread(common)
        && past_mark(&lane_dir(common)).is_some_and(|(b, _)| owed(&b).iter().any(|(_, info)| !info))
}

// The lines a wake prints from `taken` ([`take_unread_split`]): the [`INFO`] lines summed up in ONE line ahead (each less its
// `lane: `, joined by `; `), then the lines that owe an action, in the log's order.
#[must_use]
pub fn wake_lines(taken: Vec<(String, bool)>) -> Vec<String> {
    let (info, owe): (Vec<_>, Vec<_>) = taken.into_iter().partition(|(_, i)| *i);
    let said: Vec<&str> = info
        .iter()
        .map(|(l, _)| l.strip_prefix("lane: ").unwrap_or(l))
        .collect();
    let head =
        (!said.is_empty()).then(|| format!("lane: meanwhile, owing nothing: {}", said.join("; ")));
    head.into_iter()
        .chain(owe.into_iter().map(|(l, _)| l))
        .collect()
}

// The log's complete lines past the mark and the offset just past them; none where no complete line lies there.
#[must_use]
pub fn past_mark(dir: &Path) -> Option<(Vec<u8>, usize)> {
    let (bytes, from) = from_mark(&dir.join(LANE_LOG), mark_of(dir))?;
    let end = bytes.iter().rposition(|b| *b == b'\n')?;
    let from = usize::try_from(from).ok()?;
    Some((bytes[..end].to_vec(), from + end + 1))
}

// The log's bytes from `mark` to its end and the offset they start at - from its start where no mark is or the mark is past its
// end. Read from the mark because the log grows to many megabytes, of which a prompt needs the last few lines.
fn from_mark(log: &Path, mark: Option<u64>) -> Option<(Vec<u8>, u64)> {
    let mut f = std::fs::File::open(log).ok()?;
    let len = f.metadata().ok()?.len();
    let from = mark.filter(|m| *m <= len).unwrap_or(0);
    f.seek(SeekFrom::Start(from)).ok()?;
    let mut bytes = Vec::new();
    f.read_to_end(&mut bytes).ok()?;
    Some((bytes, from))
}

// [`take_unread`] under the lock: the log read from the mark, its complete lines' owed lines, the mark moved past them.
fn take(dir: &Path) -> Vec<(String, bool)> {
    let Some((rest, to)) = past_mark(dir) else {
        return Vec::new();
    };
    let lines = owed(&rest);
    let tmp = dir.join(format!("{MARK}.{}", std::process::id()));
    let _ =
        std::fs::write(&tmp, to.to_string()).and_then(|()| std::fs::rename(&tmp, dir.join(MARK)));
    lines
}

// The `line` of each `owed` event among `bytes`' lines, with its [`INFO`] mark; a line that does not parse is skipped, as the log's
// reader skips it, and one written `shown` (the Stop rule's block showed it) is passed over.
fn owed(bytes: &[u8]) -> Vec<(String, bool)> {
    String::from_utf8_lossy(bytes)
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        // a line the lane's runner moved is its own agent's, no wake (`agent`)
        .filter(|l| l["event"] == "owed" && l[heartbeat::SHOWN] != true && l[agent::MOVED] != true)
        .filter_map(|l| l["line"].as_str().map(|s| (s.to_owned(), l[INFO] == true)))
        .collect()
}

// What the lane holds for its coordinator, read by `pool-idle-hooks`' Stop rule: an open batch, or a waiting hand-in - the cases in
// which a line owed to the coordinator will come, so its `make lane-wait` or `make watchdog` must run. The lane's states have one
// reading (`crate::lane_log`), which the `lane_base` crate's `log.rs` re-exports: an open batch is `lane_log::batches`' open one, a
// waiting hand-in `lane_log::state`'s `waiting`, so a change to a batch's or a hand-in's state moves this rule with it. Two points
// of the waiting hand-ins:
// - One that `origin/main` contains by plain ancestry waits on nothing, though its done ref may still stand. One landed as a
//   different commit (a cherry-pick by hand) still reads as waiting: finding it takes a git walk, too dear for a hook run at every
//   Stop.
// - Where the hand-in base is `clone`, the coordinator lands each hand-in by hand and none starts the runner, so a hand-in counts
//   only while a runner lives or is being restarted: a wait over it could never wake. On a base that serves hand-ins
//   ([`serves_hand_ins`]) it counts whether the runner lives or not: every hand-in starts the runner there, so one no runner serves
//   is a start that failed, and the wait this rule keeps armed says that death once (`wake::unserved`).

// The runner's lock, in the lane's directory (the `lane_base` crate's `locks::LOCK`): held by `flock` while a runner lives.
pub const RUNNER_LOCK: &str = "lane.lock";

// Whether a runner holds the lane's lock: the file opened (never made) and the lock asked for at once, let go at once.
#[must_use]
pub fn runner_lives(common: &Path) -> bool {
    lock_held(common, RUNNER_LOCK)
}

// A runner its supervisor restarts: each runner runs under a supervisor holding `supervise-<lane|check>.lock` in the lane's
// directory (the `lane_base` crate's `supervised::lock_path`) for its whole life; after its child dies it waits `LANE_DEAD_GRACE_S`
// and starts it again where work waits. So the supervisor's lock held with the runner's free is a restart, not a dead runner: the
// stall line says so, and the readers that ask whether a runner will serve (the Stop's hold, the run list's picks, the tree's drop)
// read it as one living. The grace can also end in no restart (a stop by design the supervisor reads late, no work waiting); until
// then it reads as a restart, and the supervisor's own end frees its lock.
//
// The lock of the supervisor of the lane's runner, in the lane's directory.
pub const SUPERVISE_LOCK: &str = "supervise-lane.lock";
// The lock of the supervisor of the correctness tier's runner, in the lane's directory.
pub const SUPERVISE_CHECK_LOCK: &str = "supervise-check.lock";

// Whether the lane's runner is being restarted: its supervisor holds its lock and no runner holds the runner's.
#[must_use]
pub fn runner_restarting(common: &Path) -> bool {
    !runner_lives(common) && lock_held(common, SUPERVISE_LOCK)
}

// Whether the correctness tier's runner is being restarted, as [`runner_restarting`] asks it of the tier's locks.
#[must_use]
pub fn check_restarting(common: &Path) -> bool {
    !lock_held(common, CHECK_LOCK) && lock_held(common, SUPERVISE_CHECK_LOCK)
}

// Whether the lane's runner lives or its supervisor is restarting it: the reading of a reader that asks whether a runner will
// serve the lane's work.
#[must_use]
pub fn runner_or_restart(common: &Path) -> bool {
    runner_lives(common) || lock_held(common, SUPERVISE_LOCK)
}

// The coordinator watchdog's lock, in the lane's directory (the `lane_watch` crate's `watchdog`): held by `flock` while a `make
// watchdog` of the clone runs, so a second is refused and the pool-idle Stop reads it as a wake source.
// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
// PROCESS: `COORDINATOR_KEPT_AWAKE.unwoken_stop`
pub const WATCHDOG_LOCK: &str = "watchdog.lock";

// The correctness tier's runner's lock, in the lane's directory (the `lane_base` crate's `check_lock::LOCK`).
pub const CHECK_LOCK: &str = "check.lock";

// Whether a process holds the lock file `name` of the lane's directory (the lane's [`RUNNER_LOCK`], the correctness tier's
// [`CHECK_LOCK`]).
#[must_use]
pub fn lock_held(common: &Path, name: &str) -> bool {
    std::fs::File::open(lane_dir(common).join(name)).is_ok_and(|f| {
        let free = flock(&f, "-n");
        // let go by `flock -u`, not the close: a child another thread forks holds a copy of the descriptor
        let _ = free && flock(&f, "-u");
        !free
    })
}

// Whether the lane serves hand-ins, asked in one place: whether `base`, the hand-in base as `crate::tiers::hand_in_base` read it,
// has every hand-in start the runner. `origin` and `staged` do; `clone` (the coordinator lands by hand) and a value the reader
// refuses, whose hand-in starts nothing, do not. The Stop rule ([`holds`]), `make lane-wait` (the `lane_watch` crate's `wake.rs`)
// and the hand-in's runner start (the `land` crate's `lane_door::land_or_hand_in`) all ask it, here because the guard reaches no
// gate crate. The value is the clone's switch record's, never the environment's: the Stop hook and `make lane-wait` never see a
// `HAND_IN_BASE=` given on `make builder-done`'s command line.
#[must_use]
pub fn serves_hand_ins(base: &Result<l7r_base::builder_pool::Base, String>) -> bool {
    use l7r_base::builder_pool::Base;
    matches!(base, Ok(Base::Origin | Base::Staged))
}

// What the lane under the git common directory `common` holds for its coordinator, said in a few words: its first open batch, else
// its first waiting hand-in ([`holds_at`]); none where it holds neither. The base is the clone's record's
// (`crate::tiers::hand_in_base`), asked by [`serves_hand_ins`].
#[must_use]
pub fn holds(common: &Path) -> Option<String> {
    holds_in(&Reading::new(common.to_path_buf()))
}

// [`holds`] asked of the reading `r`, the Stop's one reading of the lane.
#[must_use]
pub fn holds_in(r: &Reading) -> Option<String> {
    holds_at_in(r, serves_hand_ins(&crate::tiers::hand_in_base(r.common())))
}

// [`holds`] on the base given, `origin` true where it serves hand-ins ([`serves_hand_ins`]). Where it does not, a lane with no log
// holds nothing; where it does, a hand-in whose runner never started may have left no log, so the hand-ins are read all the same.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
pub fn holds_at(common: &Path, origin: bool) -> Option<String> {
    holds_at_in(&Reading::new(common.to_path_buf()), origin)
}

// [`holds_at`] asked of the reading `r`.
fn holds_at_in(r: &Reading, origin: bool) -> Option<String> {
    let common = r.common();
    // under validation off a batch is parked, and a hand-in's work is done once it is on develop
    let off = crate::validation::off(common);
    if let Some(b) = r.batches().iter().find(|b| b.open()).filter(|_| !off) {
        return Some(format!("batch {} is open", b.id));
    }
    if !origin && (!r.lane_has_lines() || !runner_or_restart(common)) {
        return None;
    }
    // A hand-in `origin/main` already holds by ancestry waits on nothing. It is asked of all the waiting ones at once, in the
    // reading, since one git run a hand-in would make a Stop take seconds. With validation off main does not move, so a hand-in
    // waits only until `develop` holds it.
    let waits = |c: &str| if off { !r.on_develop(c) } else { !r.on_main(c) };
    let switch = off
        .then(|| crate::validation::said(common, l7r_base::iso::now()))
        .flatten()
        .map(|s| format!(" to reach develop - {s}"))
        .unwrap_or_default();
    r.waiting().iter().find(|h| waits(&h.commit)).map(|h| {
        let short = h.commit.get(..10).unwrap_or(&h.commit);
        format!(
            "hand-in {} {} ({short}) waiting{switch}",
            h.feature,
            h.tasks.join(",")
        )
    })
}

// The hand-ins of `all` waiting on the lane ([`crate::lane_log::waiting_over`]), `origin/main` not asked, over the reading `r`'s
// own batches and lines and the done refs read here: one assembly for [`holds_at`], the heartbeat's stall and the hold's rule
// (`crate::lane_hold::standing`), through [`Reading::waiting`].
fn waiting_over(r: &Reading, all: &[crate::lane_log::HandIn]) -> Vec<crate::lane_log::HandIn> {
    // no hand-in ever: no git spawned, since every Stop on a base that serves hand-ins asks this
    if all.is_empty() {
        return Vec::new();
    }
    // the done refs and the task branches; a read that failed is none
    let refs = crate::task_refs::commits(r.common()).unwrap_or_default();
    crate::lane_log::waiting_over(all, &refs, r.lane_read(), r.batches())
}

pub mod agent;

pub mod owed;

pub mod reading;
pub use reading::Reading;

pub mod dispatcher;
pub use dispatcher::{dispatcher_lives, in_promotion, promotion_dispatches};

pub mod ancestry;

pub mod heartbeat;

pub mod silent;

pub mod launched;

pub mod briefing;

pub mod session_proc;
pub mod watchdog;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod holds_tests;

#[cfg(test)]
mod stop_tests;

// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
// PROCESS: `POOL_TREES_KEPT_BUSY.wake_elsewhere`
// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
//
// The coordinator's watchdog, `make watchdog`, which the session runs in the background. The Stop hooks refuse to let a session
// stop with work owed, but they speak only as a turn ends; a session that sits idle takes no turn, and could sit for hours with
// nothing to wake it. So every [`EVERY_S`] the watchdog asks the conditions those hooks hold a stop over ([`find`]), and exits
// with the ones that hold: the notice of its exit wakes the session. It does so only where the session has written nothing to its
// transcript for [`IDLE_S`], so that it never wakes one for something it has already begun.
//
// It also steps `make lane-wait`'s own wait (`crate::wake::step`) every [`crate::wake::WAIT_POLL_S`], so that one process gives a
// session all its wakes and no lane-wait runs beside it. What that wait wakes on is a wake of kind [`find::LANE`], given at once
// whether the session is idle or not: a busy session's next prompt reads the same lines and moves the same mark, so a wake held
// back could be lost.
//
// - Each start, wake and stop is one line of `karo-lane/watchdog.jsonl`. `make watchdog-report` ([`judge`]) reads them for the
//   share of wakes that the session acted on within [`ACT_S`], so that the knobs can be set from figures.
// - A session that is rightly idle says why with `make watchdog-stop REASON=`, and the running watchdog ends at its next poll.
//   After a wake or a death, the `Watchdog` entry of the session's `Stop` (`karo-guard --watchdog-start`) starts it again.
// - A held tree with nothing left in it, whose builder ended with its report written or whose repair is closed, is freed by the
//   watch itself, which then goes on ([`heal`]).
// - A finding whose only answer is a filing is left for promotion's runner to file, and the watch goes on ([`filing`]).
// - A finding that asks nothing of the session is logged alone, and news for the GM that stops no work waits ([`kept`]).
// - What would wake the session goes to a helper first, and wakes it only with news, what it alone can do, or no answer ([`desk`]).
// - One runs for a clone: its lock ([`karo_lane::lane_wake::WATCHDOG_LOCK`]) refuses a second, and the pool-idle Stop reads the
//   lock as a sign that something will wake the session.
//
// While no session's own watchdog runs, the stall watchdog starts a stand-in (`karo_lane::lane_wake::watchdog`,
// [`Watch::unattended`]). It has no session to wake, so it takes no lane line and asks only what stands past its bound
// ([`find::standing`]). It writes each finding as an `owed` line of the lane's log and watches on, until a session's own watchdog
// asks for its lock ([`take`]).

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_lane_base::program::RUNNING;
use karo_lane::lane_wake::watchdog as state;
use serde_json::{json, Value};

use crate::dispatch::run::refused;
use crate::{locks, real, turns};

pub mod apart;
pub mod desk;
pub mod disk;
pub mod filing;
pub mod find;
pub mod flag;
pub mod guard;
pub mod heal;
pub mod hooks;
pub mod idle;
pub mod judge;
pub mod kept;
pub mod line;
pub mod looks;
pub mod needless;
pub mod orphan;
pub mod pick;
pub mod progress;
pub mod restart;
pub mod stall;
pub mod still;
pub mod stray;
pub mod twice;
pub mod urgent;

pub use find::Finding;
// The log and its lines, which the guards read too.
pub use state::{lines, record};

// GUESS knob (`LANE_WATCHDOG_S`): the seconds between two checks. Each reads the lane's and the pool's records, walks `/proc` and
// the ranking of the open tasks, and calls git; its cost was not measured.
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub const EVERY_S: f64 = 60.0;
pub const EVERY_KNOB: &str = "LANE_WATCHDOG_S";
// GUESS knob (`LANE_WATCHDOG_IDLE_S`): how long the session must have written nothing to its transcript before a finding wakes
// it. A turn at work writes a line at each tool call, so a minute's silence is a session that has stopped, or one waiting on a
// long call.
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub const IDLE_S: f64 = 60.0;
pub const IDLE_KNOB: &str = "LANE_WATCHDOG_IDLE_S";
// GUESS knob (`LANE_WATCHDOG_ACT_S`): the window after a wake in which an act of the session's makes the wake correct
// ([`judge`]). Ten minutes, because a brief, a dispatch or a closed owed item follows a wake within a few turns.
// PROCESS: GUESS
pub const ACT_S: f64 = 600.0;
pub const ACT_KNOB: &str = "LANE_WATCHDOG_ACT_S";
// GUESS: how long a session's own watchdog waits for the stand-in to give its lock over. It covers several of the stand-in's
// polls ([`crate::wake::WAIT_POLL_S`]) and one of its checks.
// PROCESS: GUESS
const HANDOVER_S: f64 = 30.0;

// One watch, with what it reads and calls handed in so that a test can drive it.
pub struct Watch<'a> {
    pub common: &'a Path,
    // The seconds between two steps of the wait ([`Self::lane`]), at most [`Self::every_s`].
    pub poll_s: f64,
    pub every_s: f64,
    pub idle_s: f64,
    pub now: &'a dyn Fn() -> f64,
    pub sleep: &'a dyn Fn(f64),
    // The conditions that hold now.
    pub find: &'a dyn Fn() -> Vec<Finding>,
    // The session's last activity in epoch seconds; none where it cannot be read, and then any finding wakes.
    pub active: &'a dyn Fn() -> Option<f64>,
    // One step of the wait (`crate::wake::step::Waiter::step`): the lines it wakes on, or none.
    pub lane: &'a dyn Fn() -> Result<Option<Vec<String>>, String>,
    // Frees the trees that can be freed and gives one line for each ([`heal`]). Every check calls it, whether the session is idle
    // or not.
    pub heal: &'a dyn Fn() -> Vec<Value>,
    // One step of the desk ([`desk::step`]) at this time on these findings: what wakes the session. The stand-in asks none.
    pub desk: &'a dyn Fn(f64, Vec<Finding>) -> Result<Vec<Finding>, String>,
    // Whether the kept tools' program is another than the one this process runs ([`restart::outrun`]).
    pub outrun: &'a dyn Fn() -> bool,
    // Whether this is the stall watchdog's stand-in, which wakes no session.
    pub unattended: bool,
}

// The clone's event logs' directory: where the coordinator's tree writes them (`event_log_hooks::log_path`).
fn events_dir(common: &Path) -> std::path::PathBuf {
    let log = karo_text::layout::log_path(&crate::git::pool_tree(common), "");
    log.parent().unwrap_or(common).to_path_buf()
}

#[must_use]
pub fn stamp(t: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds"
    )]
    karo_lane::owed_due::stamp(t as u64)
}

// The reason of a stop recorded at or after `since`, where one is.
fn stopped_since(common: &Path, since: f64) -> Option<String> {
    state::since(common, since)
        .into_iter()
        .filter(|l| l["event"] == "stop")
        .find_map(|l| l["reason"].as_str().map(str::to_owned))
}

// Whether a session's own watchdog has asked the stand-in started at `since` for its lock ([`state::ATTEND`]).
fn asked_since(common: &Path, since: f64) -> bool {
    state::since(common, since)
        .iter()
        .any(|l| l["event"] == state::ATTEND)
}

// Hands on what the stand-in found at `now`. The watchdog's log gets a wake line marked as the stand-in's, from which the hourly
// repeat is counted. The lane's log gets an `owed` line for each finding, which the coordinator's next prompt or its own watchdog
// says.
fn hand_on(common: &Path, now: f64, found: &[Finding]) -> Result<(), String> {
    record(
        common,
        &json!({"utc": stamp(now), "t": now, "event": "wake", (state::UNATTENDED): true, "found": said(found)}),
    )?;
    for f in found {
        let line = format!("lane: {}", f.line);
        karo_lane::lane_log::write::append(common, &stamp(now), "owed", &json!({"line": line}))?;
    }
    Ok(())
}

// Findings as the log's line holds them.
fn said(found: &[Finding]) -> Vec<Value> {
    found
        .iter()
        .map(|f| json!({"kind": f.kind, "line": f.line, "evidence": f.evidence}))
        .collect()
}

// The watch: writes its start line, then steps the wait every `poll_s` and makes a check every `every_s`. Each check first frees
// the trees that can be freed (`heal`) and then leaves what only has to be filed ([`filing`]) or logged ([`kept`]), waking no one. The watch ends, giving the lines to print, where
//
// - a stop was recorded since it started;
// - a restart was ([`restart`]), its line then [`restart::TAKEN`];
// - it has stood [`restart::STANDS_S`] and the kept tools' program is a new one, with that same line;
// - the wait's step wakes, its lines given at once ([`find::LANE`]), or the desk does with what its helper reports ([`desk`]);
// - a session's own watchdog asks the stand-in for its lock; or
// - a finding holds and the session has been inactive for `idle_s`, or the finding is a standstill of `develop`, idle or not. The
//   stand-in hands such a finding on ([`hand_on`]) and watches on.
//
// # Errors
// A line of the log, or of the lane's log by the wait's step, cannot be written.
pub fn watch(w: &Watch) -> Result<Vec<String>, String> {
    let started = (w.now)();
    let mut start = json!({"utc": stamp(started), "t": started, "event": "start"});
    if w.unattended {
        start[state::UNATTENDED] = json!(true);
    }
    record(w.common, &start)?;
    let mut checked = started;
    loop {
        (w.sleep)(w.poll_s);
        let now = (w.now)();
        if let Some(why) = stopped_since(w.common, started) {
            return Ok(vec![format!("watchdog: stopped ({why})")]);
        }
        if restart::asked(w.common, started) {
            return Ok(vec![restart::TAKEN.to_owned()]);
        }
        if w.unattended && asked_since(w.common, started) {
            return Ok(vec![
                "watchdog: stopped (a session's own watchdog takes over)".to_owned(),
            ]);
        }
        let idle = || (w.active)().map(|t| (now - t).max(0.0));
        // a runner's stop that only says again what a wake already said wakes no one
        let lines = unsaid(w.common, (w.lane)()?.unwrap_or_default());
        let lines = unowned(w.common, now, lines)?;
        let owed = (!lines.is_empty()).then(|| Finding {
            kind: find::LANE,
            line: lines.join("\n"),
            evidence: json!({"lines": lines.len()}),
        });
        if !w.unattended {
            let woke = (w.desk)(now, owed.into_iter().collect())?;
            if !woke.is_empty() {
                return woken(w.common, now, idle(), woke);
            }
        }
        if now - checked < w.every_s {
            continue;
        }
        checked = now;
        // right after the wait's step, whose state a new watch starts afresh: what falls between the two is said by neither
        if now - started >= restart::STANDS_S && (w.outrun)() {
            restart::took(w.common, now)?;
            return Ok(vec![restart::TAKEN.to_owned()]);
        }
        // what can be freed is freed and recorded, and the watch goes on
        for freed in (w.heal)() {
            let mut line = json!({"utc": stamp(now), "t": now, "event": heal::EVENT});
            for (k, v) in freed.as_object().into_iter().flatten() {
                line[k] = v.clone();
            }
            record(w.common, &line)?;
        }
        let found = filing::left(w.common, now, (w.find)())?;
        let mut found = kept::left(w.common, now, found)?;
        let idle = idle();
        // a standstill waits for no quiet moment: a session at work an hour would else never be told of it
        if idle.is_some_and(|i| i < w.idle_s) {
            found.retain(|f| [progress::DEVELOP, progress::stuck::STUCK].contains(&f.kind));
        }
        if found.is_empty() {
            continue;
        }
        if w.unattended {
            hand_on(w.common, now, &found)?;
            continue;
        }
        let woke = (w.desk)(now, found)?;
        if !woke.is_empty() {
            return woken(w.common, now, idle, woke);
        }
    }
}

// The wake's line written at `now`, and the lines `found` wakes the session with.
fn woken(
    common: &Path,
    now: f64,
    idle: Option<f64>,
    found: Vec<Finding>,
) -> Result<Vec<String>, String> {
    record(
        common,
        &json!({"utc": stamp(now), "t": now, "event": "wake", "idle_s": idle, "found": said(&found)}),
    )?;
    desk::told(common);
    let mut out = Vec::new();
    for f in found {
        if f.kind == find::LANE {
            // these lines do not open with `watchdog: `, so this one goes ahead of them: a reader who picks out only the
            // `watchdog: ` lines would otherwise see nothing but the restart
            out.push(format!(
                "watchdog: woke on the lane's owed line(s) - the {} below, each opening \"lane:\" or \"owed:\"",
                f.line.lines().count()
            ));
        }
        out.extend(f.line.lines().map(str::to_owned));
    }
    out.push(RESTART.to_owned());
    Ok(out)
}

// The lines `got` of the wait's step, without each runner stop that repeats a line some wake of this log already said
// ([`find::LANE`]). A runner that stops on its own `owed` line gives that line as its error (`crate::wake::step::restated`), so a
// watchdog started again after waking on the line would otherwise wake the session for it twice. A stop whose line only the
// prompt has shown is still said, since no wake holds it.
fn unsaid(common: &Path, got: Vec<String>) -> Vec<String> {
    let says = |f: &Value, owed: &str| {
        let line = f["line"].as_str().unwrap_or_default();
        f["kind"] == find::LANE && line.lines().any(|x| x == owed)
    };
    let said = |owed: &str| {
        let wake = |l: &Value| {
            let mut found = l["found"].as_array().into_iter().flatten();
            l["event"] == "wake" && found.any(|f| says(f, owed))
        };
        state::newest(common, &wake).is_some()
    };
    got.into_iter()
        .filter(|l| !crate::wake::step::restated(l).is_some_and(said))
        .collect()
}

// A wake's last line, which tells the session what to do next.
pub const RESTART: &str = "watchdog: act on it - this turn's end starts it again (the Stop's watchdog entry); or, rightly idle, make watchdog-stop REASON=\"<why, two words or more>\" FOR=<minutes>";

pub(crate) fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// The knobs from `env`: every, idle, act.
fn knobs(env: &dyn Fn(&str) -> Option<String>) -> Result<(f64, f64, f64), String> {
    Ok((
        locks::knob(env, EVERY_KNOB, EVERY_S)?,
        locks::knob(env, IDLE_KNOB, IDLE_S)?,
        locks::knob(env, ACT_KNOB, ACT_S)?,
    ))
}

// The lane's stalls ([`stall`]) and its lack of progress ([`progress`]) under `common` at `at`, each past its bound and not yet
// said this period by the watchdog's log.
fn lane_stalls(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    at: f64,
    bounds: &stall::Bounds,
    progressed: &progress::Bounds,
) -> Vec<Finding> {
    let log = lines(common);
    let mut found = stall::stalls(&stall::read(common, at, bounds.queued_s), &log, at, bounds);
    let attempts = karo_text::names::lane_dir(common).join(crate::ask::ATTEMPTS);
    // a knob that is no number is the default
    let unswept = locks::knob(env, disk::STALE_KNOB, disk::STALE_S).unwrap_or(disk::STALE_S);
    found.extend(disk::found(common, &log, at, unswept, bounds.again_s));
    found.extend(needless::found(&events_dir(common), &log, at));
    found.extend(looks::live(common, env, at, bounds.again_s));
    found.extend(disk::filling::found(
        common,
        &log,
        at,
        (unswept, bounds.again_s),
        &disk::filling::Bounds::of(env),
    ));
    let seen = progress::live::read(common, &real::proc(), progress::live::pool(env));
    // a standstill once given is one helper's, who has its reds: none of them starts another
    // PROCESS: COORDINATOR_KEPT_AWAKE.standstill_owned
    found.retain(|f| f.kind != stall::TIER_RED || !progress::stuck::given(common));
    found.extend(compiled_twice(common, &seen.lines, &log, at, progressed));
    let slow = progress::found(
        &seen,
        &log,
        at,
        progressed,
        &progress::Reads {
            attempt: &|id| progress::live::attempt(&attempts, id),
            built: &|tier, since| progress::live::built(common, env, tier, since),
            whole: &|tier, id, since| whole(common, &seen.lines, tier, id, since),
        },
    );
    found.extend(progress::with_load(common, slow, at));
    found
}

// The lines `got` of the wait's step, without those of a red whose search has begun while a helper has the standstill it belongs to: they are
// logged as kept, and the standstill's next wake names the batch. Every other line of a red asks an act of its own, and is said.
//
// # Errors
// The watchdog's log could not be written.
// PROCESS: COORDINATOR_KEPT_AWAKE.standstill_owned
fn unowned(common: &Path, now: f64, got: Vec<String>) -> Result<Vec<String>, String> {
    let red = |l: &String| l.contains(karo_lane::lane_log::promotion::UNNAMED);
    if !got.iter().any(red) || !progress::stuck::given(common) {
        return Ok(got);
    }
    let (reds, rest): (Vec<String>, Vec<String>) = got.into_iter().partition(red);
    let of = |line: String| Finding {
        kind: find::LANE,
        line,
        evidence: json!({}),
    };
    kept::log(common, now, &reds.into_iter().map(of).collect::<Vec<_>>())?;
    Ok(rest)
}

// The runs that compiled crates twice ([`twice`]) and the flags still open ([`flag`]) at `at`, by the lane's `lines` and the watchdog's
// `log`.
fn compiled_twice(
    common: &Path,
    lines: &[Value],
    log: &[Value],
    at: f64,
    bounds: &progress::Bounds,
) -> Vec<Finding> {
    let builds = twice::live::builds(&events_dir(common), at - twice::live::BACK_S);
    let reads = twice::Reads {
        name: &|clone, pid, start| twice::live::name(common, lines, (clone, pid), start),
        output: &|named, clone, start| flag::figures::output(common, named, clone, start),
    };
    let mut found = twice::found(&builds, log, at, bounds.twice_s, &reads);
    found.extend(flag::found(log, at));
    found
}

// What the run `id` of `tier`, begun at `since`, compiled, beside the last day's usual; none where the event logs hold no build of it.
fn whole(
    common: &Path,
    lines: &[Value],
    tier: &progress::Tier,
    id: &str,
    since: f64,
) -> Option<progress::Whole> {
    let builds = twice::live::builds(&events_dir(common), since - twice::live::DAY_S);
    let tree = karo_text::layout::Layout::from_common(common).role_tree(tier.tree);
    let runs = twice::runs(&builds);
    let (key, own) = runs
        .iter()
        .filter(|((clone, _), own)| tree == Path::new(clone) && own.iter().all(|b| b.from >= since))
        .min_by(|a, b| a.1[0].from.total_cmp(&b.1[0].from))?;
    let count = twice::count(own.iter().copied());
    let should = twice::usual(&builds, *key).map(|u| flag::figures::should(&count, u));
    Some(progress::Whole {
        count,
        should,
        change: flag::figures::change(common, lines, tier, id),
    })
}

// The faults of the status line `shown` under `common` at `at` ([`line`]), the session's agents' `briefs` read beside the
// processes; the record of how long each has stood carried on.
fn line_faults(
    common: &Path,
    shown: &line::Shown,
    briefs: &[String],
    at: f64,
    bounds: &line::Bounds,
) -> Vec<Finding> {
    use line::live::{asked, explained};
    let log = lines(common);
    let asked = asked(common, &real::proc(), shown, briefs, &log);
    let mut record = line::Record::read(common);
    let found = line::found((shown, &asked), &mut record, &log, at, bounds);
    let why = explained(common, shown, &found);
    let left = line::unexplained(found, &mut record, at, &why);
    let (changed, gone) = line::gone::swept(common, &log, at, &stamp(at));
    for l in line::noted(&why).into_iter().chain(changed) {
        // a line that cannot be written is let go: the wait it tells of owes nothing
        let told = json!({"line": l, "info": true});
        let _ = karo_lane::lane_log::write::append(common, &stamp(at), "owed", &told);
    }
    record.write(common);
    left.into_iter().chain(gone).collect()
}

// Takes the watchdog's lock under `common`, for a session's own watchdog or for the stand-in (`unattended`), and gives the
// refusal where another watch holds it. A session's own that finds the stand-in holding it asks for it and waits up to `wait`
// seconds.
fn take(common: &Path, unattended: bool, wait: f64) -> Result<std::fs::File, Reply> {
    let lock = karo_text::names::lane_dir(common).join(karo_lane::lane_wake::WATCHDOG_LOCK);
    let failed = |e: String| reply(String::new(), format!("{e}\n"), 1);
    let mut got = karo_os::tool::flock_within(&lock, 0.0);
    if matches!(got, Ok(None)) && !unattended && state::unattended(common) {
        let now = real::now();
        let ask = json!({"utc": stamp(now), "t": now, "event": state::ATTEND});
        record(common, &ask).map_err(failed)?;
        got = karo_os::tool::flock_within(&lock, wait);
    }
    match got {
        Ok(Some(f)) => Ok(f),
        Ok(None) => {
            let why = format!(
                "watchdog: one already runs for this clone (its lock {} is held) - it wakes the session; start no second\n",
                lock.display()
            );
            Err(reply(String::new(), why, 2))
        }
        Err(e) => Err(failed(format!("watchdog: {}: {e}", lock.display()))),
    }
}

// The sessions' commands that have stood still past `bound` at `at` ([`still`]).
fn stood_still(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    at: f64,
    bound: f64,
) -> Vec<Finding> {
    let home = env("HOME");
    // a key names its hour, so only that hour's lines can hold it
    let log = state::since(common, at - stall::AGAIN_S);
    still::still(common, &real::proc(), (at, bound), &log, &|sid| {
        find::transcript(home.as_deref(), Some(sid))
    })
}

// The transcript of the session whose watchdog this is, by its environment.
fn own_transcript(env: &dyn Fn(&str) -> Option<String>) -> Option<std::path::PathBuf> {
    find::transcript(
        env("HOME").as_deref(),
        env("CLAUDE_CODE_SESSION_ID").as_deref(),
    )
}

type AllBounds = (
    stall::Bounds,
    progress::Bounds,
    line::Bounds,
    stray::Bounds,
    idle::Bounds,
);

// The bounds of the findings that have several, from `env`; the stalls' period is the progress's and the strays' too.
fn all_bounds(env: &dyn Fn(&str) -> Option<String>) -> Result<AllBounds, String> {
    let stalled = stall::Bounds::of(env)?;
    Ok((
        stalled,
        progress::Bounds::of(env, stalled.again_s)?,
        line::Bounds::of(env)?,
        stray::Bounds::of(env, stalled.again_s)?,
        idle::Bounds::of(env)?,
    ))
}

// The watch's own knobs.
struct Knobs {
    every_s: f64,
    idle_s: f64,
    orphan_s: f64,
    still_s: f64,
    strayed: stray::Bounds,
    hook_s: f64,
}

impl Knobs {
    // Each from `env`, and those of the children's reads read too, so that a bad one is refused before the watch starts.
    fn of(env: &dyn Fn(&str) -> Option<String>) -> Result<Self, String> {
        let (every_s, idle_s, _) = knobs(env)?;
        let orphan_s = locks::knob(env, orphan::ORPHAN_KNOB, orphan::ORPHAN_S)?;
        let still_s = locks::knob(env, still::STILL_KNOB, still::STILL_S)?;
        locks::knob(env, refused::FREE_KNOB, refused::FREE_S)?;
        let (_, _, _, strayed, _) = all_bounds(env)?;
        let hook_s = locks::knob(env, hooks::SLOW_KNOB, hooks::SLOW_S)?;
        Ok(Self {
            every_s,
            idle_s,
            orphan_s,
            still_s,
            strayed,
            hook_s,
        })
    }
}

// `karo-gate lane watchdog` (`make watchdog`): the watch over `common` with the live readers, under its lock - a second refused
// (exit 2), a knob that is no number refused (exit 2), a line it could not write an error (exit 1); its lines printed, exit 0.
// The reads that take memory are asked through `ask`, each of a short-lived child ([`apart::child`]).
#[must_use]
pub fn cli(common: &Path, env: &dyn Fn(&str) -> Option<String>, ask: &apart::Ask) -> Reply {
    let k = match Knobs::of(env) {
        Ok(k) => k,
        Err(e) => return reply(String::new(), e, 2),
    };
    let tools = stray::tools(env);
    let guard_log = hooks::log_dir(env);
    let seen = std::cell::RefCell::new(stray::Seen::default());
    let unattended = env(state::UNATTENDED_VAR).is_some_and(|v| !v.trim().is_empty());
    let held = match take(common, unattended, HANDOVER_S) {
        Ok(f) => f,
        Err(r) => return r,
    };
    let transcript = own_transcript(env);
    let events = events_dir(common);
    let live = find::Live {
        common,
        events: &events,
        transcript: transcript.as_deref(),
    };
    let now = real::now;
    let proc = real::proc();
    let asked = apart::Asked::new(ask);
    let readers = find::Readers {
        due: &|| asked.due(),
        free_pick: &|| asked.findings(apart::PICK).pop(),
        dispatch: &|| asked.dispatch(),
        open: &|| karo_lane::owed_due::open_ids(common),
        busy: &|| live.busy(),
        orphans: &|| live.orphans(now(), k.orphan_s, proc.as_path()),
        state: &|t| orphan::state(common, t),
        still: &|| stood_still(common, env, now(), k.still_s),
        line: &|| asked.findings(apart::LINE),
        stray: &|| {
            let at = (common, proc.as_path(), tools.as_path());
            let t = now();
            let log = |c: &Path| state::since(c, t - k.strayed.again_s);
            stray::found(at, &mut seen.borrow_mut(), &log, t, &k.strayed)
        },
        hooks: &|| {
            let places = hooks::Places {
                common,
                events: &events,
                log: &guard_log,
                transcript: transcript.as_deref(),
            };
            hooks::found(&places, now(), k.hook_s)
        },
        idle: &|| asked.findings(apart::IDLE).pop(),
        held: &|tier| karo_lane::deliberate::held(common, tier),
        stalls: &|| asked.findings(apart::STALLS),
    };
    let got = watched(env, &k, (&live, &readers, &asked), unattended);
    match got {
        Ok(Ok(l)) if l.first().is_some_and(|f| f == restart::TAKEN) => {
            restart::again(common, env, held, &restart::live)
        }
        Ok(watched) => lines_reply(watched),
        Err(e) => reply(String::new(), e, 2),
    }
}

// The watch by the live clock, stepping the wait that `make lane-wait` waits by: the lines it ends with, or why it could not write one; a
// knob of the wait that is no number, an error.
fn watched(
    env: &dyn Fn(&str) -> Option<String>,
    k: &Knobs,
    (live, readers, asked): (&find::Live, &find::Readers, &apart::Asked),
    unattended: bool,
) -> Result<Result<Vec<String>, String>, String> {
    let (common, now, proc) = (live.common, real::now, real::proc());
    let guarded = std::cell::Cell::new(now());
    let heartbeat = || asked.heartbeat();
    let reads = crate::wake::Reads {
        pick: &|| asked.offer(common),
        unheld: &|| asked.unheld(),
        waiting: &|| asked.waiting(),
        builds: &|| asked.builds(),
        briefs: &|| find::working(live.transcript),
        heartbeat: Some(&heartbeat),
    };
    crate::wake::live(common, env, &reads, &mut |wait| {
        let waiter = std::cell::RefCell::new(crate::wake::step::Waiter::start(wait));
        let w = Watch {
            common,
            poll_s: wait.poll_s.min(k.every_s),
            every_s: k.every_s,
            idle_s: k.idle_s,
            now: &now,
            sleep: &|s| {
                // it lives for days, so what each poll freed goes back, however little
                karo_os::arena::trim();
                real::sleep(s);
            },
            find: &|| {
                let mut found = if unattended {
                    find::standing(readers)
                } else {
                    let mut found = find::find(readers);
                    let active = find::last_write(live.transcript);
                    found.extend(guard::gone(common, &guarded, now(), active));
                    found.extend(kept::due(common, now()));
                    found.extend(urgent::found(
                        common,
                        env,
                        &|t| state::since(common, t),
                        now(),
                    ));
                    found
                };
                // it finds nothing: the counts it keeps are the status line's
                found.extend(asked.findings(apart::TURNS));
                let hour = state::since(common, now() - stall::AGAIN_S);
                found.extend(asked.failed(&hour, now()));
                found
            },
            active: &|| find::last_write(live.transcript),
            // the stand-in takes none of the lane's lines, which stay for the session to read
            lane: &|| {
                if unattended {
                    return Ok(None);
                }
                karo_lane::quiet_job::fallen(common, proc.as_path(), &stamp(now()))?;
                waiter.borrow_mut().step(wait)
            },
            heal: &|| {
                let at = (now(), k.orphan_s, proc.as_path());
                live.heal(at, &heal::clean, &release)
            },
            desk: &|at, found| {
                let desk = desk::Desk {
                    common,
                    proc: proc.as_path(),
                    start: &|agent, prompt| desk::live(common, env, agent, prompt),
                };
                desk::step(&desk, at, found)
            },
            outrun: &|| restart::outrun(env, Path::new(RUNNING)),
            unattended,
        };
        watch(&w)
    })
}

// Frees the held tree `t`, as `make builder-tree-release T=<its tasks> F=<its feature>` does, from `common`'s coordinator tree
// ([`heal`]).
#[must_use]
pub fn release(common: &Path, t: &karo_text::builder_pool::Tree) -> Reply {
    let args = ["release".to_owned(), t.tasks.join(","), t.feature.clone()];
    let coordinator = karo_text::layout::Layout::from_common(common).coordinator();
    karo_gate_task_tree::builder_tree::cli(&args, &coordinator)
}

// A watch's or a report's lines printed, exit 0; its error, exit 1.
fn lines_reply(got: Result<Vec<String>, String>) -> Reply {
    match got {
        Ok(lines) => {
            let mut out = String::new();
            for l in lines {
                let _ = writeln!(out, "{l}");
            }
            reply(out, String::new(), 0)
        }
        Err(e) => reply(String::new(), format!("{e}\n"), 1),
    }
}

// `karo-gate lane watchdog stop` (`make watchdog-stop REASON= [FOR=<minutes>] [WORDS=<the GM's>]`): records at `now` the session's reason for being idle,
// on which a running watchdog ends at its next poll, and till when its guard is quiet about it. A reason of fewer than two words, or
// minutes that are none or past the most a stop may name, is refused (exit 2). Its last line says what happens next, since a stop
// made to take up new code was once left standing. The GM's `words` make it stand past its time while the scheduler is off; while it is
// on they are refused, since the scheduler would end such a stop at once.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_guarded`
pub fn stop(
    common: &Path,
    reason: Option<&str>,
    (minutes, words): (Option<&str>, Option<&str>),
    now: f64,
) -> Reply {
    use state::guard::{AGAIN_S, GM, QUIET_MIN, QUIET_MOST_MIN};
    let why = reason.unwrap_or_default().trim();
    if !karo_base::escape::enough(why) {
        let said = "watchdog: give the reason the session is rightly idle: make watchdog-stop REASON=\"<why, two words or more>\" [FOR=<minutes>]\n";
        return reply(String::new(), said.to_owned(), 2);
    }
    let given = minutes.map(str::trim).filter(|m| !m.is_empty());
    let quiet = given.map_or(Some(QUIET_MIN), |m| m.parse().ok());
    let Some(quiet) = quiet.filter(|m| *m > 0.0 && *m <= QUIET_MOST_MIN) else {
        let said = format!("watchdog: FOR={} is no number of minutes from 1 to {QUIET_MOST_MIN}, the longest a stop is quiet; a longer one is stopped again when its guard speaks, or, the GM having the scheduler off, made with WORDS=\"<their words>\"\n", given.unwrap_or_default());
        return reply(String::new(), said, 2);
    };
    let words = words.map(str::trim).filter(|w| !w.is_empty());
    if words.is_some() && karo_lane::tiers::run_dispatches(common) {
        let said = "watchdog: WORDS= is for a stop while the GM has the scheduler off, and it is on: give FOR=<minutes> alone\n";
        return reply(String::new(), said.to_owned(), 2);
    }
    let until = now + quiet * 60.0;
    let mut line =
        json!({"utc": stamp(now), "t": now, "event": "stop", "reason": why, "until": until});
    let mut stands = "";
    if let Some(w) = words {
        line[GM] = json!(w);
        stands =
            " and, on the GM's word, for as long after as the scheduler is off and no work waits";
    }
    lines_reply(record(common, &line).map(|()| {
        vec![
            format!("watchdog: stop recorded ({why}); a running watchdog ends at its next check"),
            format!(
                "watchdog: IT STAYS OFF until you run `make watchdog` (run_in_background: true) - no turn's end starts it over a stop. \
                 Its guard is quiet till {} ({quiet} min){stands}, then wakes you every {} min until one runs. To take up new code: make \
                 watchdog-restart, not a stop",
                stamp(until),
                AGAIN_S / 60.0
            ),
        ]
    }))
}

// `karo-gate lane watchdog report` (`make watchdog-report [SINCE=<utc>]`): [`judge::report`] over the log at `now`, the window its knob's; a
// `SINCE` that is no time is refused (exit 2).
#[must_use]
pub fn report_cli(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: f64) -> Reply {
    let from = env("SINCE").filter(|s| !s.trim().is_empty());
    let Some(since) = from
        .as_ref()
        .map_or(Some(0.0), |s| karo_os::iso::parse(s.trim()))
    else {
        let said = "watchdog: SINCE= is no time: give it as 2026-12-28T12:00:00Z\n";
        return reply(String::new(), said.to_owned(), 2);
    };
    match knobs(env) {
        Ok((_, _, act_s)) => {
            let events = events_dir(common);
            lines_reply(Ok(judge::report(common, &events, act_s, (since, now))))
        }
        Err(e) => reply(String::new(), e, 2),
    }
}

// `karo-gate lane watchdog slow-run` (`make slow-run`): a flagged run's figures, its answer or its mark ([`flag::figures::cli`]).
#[must_use]
pub fn slow_run_cli(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: f64) -> Reply {
    flag::figures::cli(common, &events_dir(common), env, now)
}

// `karo-gate lane watchdog turns` (`make session-turns [DAYS=<n>]`): the coordinating session's turns, a row a day ([`turns::cli`]).
#[must_use]
pub fn turns_cli(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    let transcript = own_transcript(env);
    let days = env("DAYS");
    turns::cli(
        common,
        transcript.as_deref(),
        days.as_deref(),
        &turns::local_day,
    )
}

// `karo-gate lane watchdog screen-turns` (`make screen-turns SINCE= [UNTIL=]`): the turns that drew a line on the GM's screen
// ([`turns::screen`]).
#[must_use]
pub fn screen_turns_cli(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: &str) -> Reply {
    let of = |k: &str| env(k).unwrap_or_default().trim().to_owned();
    turns::screen::cli(common, (&of("SINCE"), &of("UNTIL")), now)
}

// `karo-gate lane watchdog passed-over` (`make passed-over SINCE= [UNTIL=]`): the tasks started before a weightier one
// ([`crate::passed_over`]).
#[must_use]
pub fn passed_over_cli(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: &str) -> Reply {
    let of = |k: &str| env(k).unwrap_or_default().trim().to_owned();
    crate::passed_over::cli(common, (&of("SINCE"), &of("UNTIL")), now)
}

// `karo-gate lane watchdog screen-drawn` (`make screen-drawn SINCE= [UNTIL=]`): everything drawn that the GM did not ask for
// ([`turns::drawn`]).
#[must_use]
pub fn screen_drawn_cli(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: &str) -> Reply {
    let of = |k: &str| env(k).unwrap_or_default().trim().to_owned();
    turns::drawn::cli(common, (&of("SINCE"), &of("UNTIL")), now)
}

#[cfg(test)]
mod tests;

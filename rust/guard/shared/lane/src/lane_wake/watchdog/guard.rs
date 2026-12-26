// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_guarded`
//
// THE WATCHDOG'S GUARD: a second, small waiter whose one question is whether the coordinator's watchdog runs. Everything that is down
// is seen through the watchdog, so its own absence is seen by nothing: on 2026-12-24 a `make watchdog-stop` made to take up new code
// left it off until the GM asked. The guard sleeps, looks once every [`POLL_S`] at the watchdog's lock, and past [`DOWN_S`] with none
// it ends with one line, which wakes its session as the watchdog's own exit does (`l7r-guard --watchdog-guard`, an `asyncRewake`
// entry at a session's start and each Stop).
//
// - Down is down whatever the reason: died, never started, or stopped on purpose. A stop is quiet for the time it names
//   (`make watchdog-stop FOR=`), and past it the guard speaks.
// - The stall watchdog's stand-in wakes no session, so a clone with it alone is down too.
// - A watchdog that woke its session is down by design until the turn ends: 109 of 569 such gaps passed three minutes in the week to
//   2026-12-24 (measured, each `wake` of `watchdog.jsonl` to the next `start`). So after a wake the bound counts from the session's
//   last write, a turn at work being no outage, and from [`super::DOWN_S`] past the wake at the latest.
// - Its own log ([`LOG`]) holds each line it said, so the next guard says it again only [`AGAIN_S`] later.
//
// The two watch each other: the watchdog says where this one's lock ([`LOCK`]) stands free (`lane_watch`'s `watchdog/guard.rs`).

use std::io::Write as _;
use std::path::Path;

use serde_json::{json, Value};

use super::{newest, seen, tail, unattended, UNATTENDED};
use crate::lane_wake::WATCHDOG_LOCK;
use l7r_lane_facts::runner::lock_held;
use l7r_os::iso;
use l7r_text::names::lane_dir;

// The guard's lock, in the lane's directory: one guard a clone.
pub const LOCK: &str = "watchdog-guard.lock";
// What it said, one line each, beside the watchdog's log.
pub const LOG: &str = "watchdog-guard.jsonl";

// The seconds between two looks, each one try of the watchdog's lock.
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_guarded`
pub const POLL_S: f64 = 60.0;
pub const POLL_KNOB: &str = "L7R_WATCHDOG_GUARD_POLL_S";
// How long the watchdog may be gone before it is said.
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_guarded`
pub const DOWN_S: f64 = 180.0;
pub const DOWN_KNOB: &str = "L7R_WATCHDOG_GUARD_S";
// How long until it is said again.
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_guarded`
pub const AGAIN_S: f64 = 600.0;
pub const AGAIN_KNOB: &str = "L7R_WATCHDOG_GUARD_AGAIN_S";
// The minutes a stop is quiet where it names none, and the most it may name.
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_guarded`
pub const QUIET_MIN: f64 = 10.0;
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_guarded`
pub const QUIET_MOST_MIN: f64 = 120.0;

// The three bounds, in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub poll_s: f64,
    pub down_s: f64,
    pub again_s: f64,
}

impl Bounds {
    // Each its knob's in `env`, else its default. A value that is no number is passed over: a guard that refused to run over it would
    // leave the watchdog unwatched.
    #[must_use]
    pub fn of(env: &dyn Fn(&str) -> Option<String>) -> Self {
        let knob = |name: &str, default: f64| {
            env(name)
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(default)
        };
        Self {
            poll_s: knob(POLL_KNOB, POLL_S),
            down_s: knob(DOWN_KNOB, DOWN_S),
            again_s: knob(AGAIN_KNOB, AGAIN_S),
        }
    }
}

// Why no watchdog of the session's runs, as its log's last start, wake or stop says.
#[derive(Debug, PartialEq)]
pub enum Why {
    // No line of one.
    Never,
    // It woke its session at that time and nothing has started it since.
    Woke(f64),
    // It started at that time and ended without a line of its end.
    Died(f64),
    // `make watchdog-stop`: its reason, its time, and till when it is quiet.
    Stopped { reason: String, at: f64, until: f64 },
}

// Why it is down, and since when as far as is known: `up` a guard's own last sight of it. A stop made again over a stop counts from
// the first.
#[must_use]
pub fn why(common: &Path, up: Option<f64>) -> (Why, Option<f64>) {
    let own = |l: &Value| l[UNATTENDED] != true && l[super::DESK] != true;
    let ends = |l: &Value| ["start", "wake", "stop"].iter().any(|e| l["event"] == *e);
    let time = |l: &Value| l["t"].as_f64().unwrap_or_default();
    let Some(last) = newest(common, &|l| own(l) && ends(l)) else {
        return (Why::Never, None);
    };
    let at = time(&last);
    let sight = [up, seen(common).0]
        .into_iter()
        .flatten()
        .fold(at, f64::max);
    if last["event"] == "wake" {
        return (Why::Woke(at), Some(sight));
    }
    if last["event"] == "start" {
        return (Why::Died(at), Some(sight));
    }
    let first = tail(common, &|l| !own(l) || !ends(l) || l["event"] == "stop")
        .iter()
        .find(|l| l["event"] == "stop")
        .map_or(at, time);
    let why = Why::Stopped {
        reason: last["reason"].as_str().unwrap_or_default().to_owned(),
        at,
        until: last["until"].as_f64().unwrap_or(at + QUIET_MIN * 60.0),
    };
    (why, Some(first))
}

// When a guard last said the watchdog down, and since when it had it down.
fn last_said(common: &Path) -> Option<(f64, f64)> {
    let text = std::fs::read_to_string(lane_dir(common).join(LOG)).unwrap_or_default();
    text.lines()
        .rev()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find_map(|l| Some((l["t"].as_f64()?, l["since"].as_f64()?)))
}

// What one guard knows beside the logs: when it began, and the session's last write.
struct Known {
    began: f64,
    active: Option<f64>,
}

// Whether the outage `why` since `since` is to be said at `now`, `said` when one last was.
fn due((why, since): (&Why, f64), said: Option<f64>, now: f64, known: &Known, b: &Bounds) -> bool {
    // a watchdog that the turn's end starts beside this guard has the bound to take its lock
    let past = |from: f64| now - from.max(known.began) >= b.down_s;
    // what was said before this outage is of another; a stop made since starts the count again
    let (ripe, from) = match why {
        Why::Stopped { at, until, .. } => (now >= *until, *at),
        Why::Never | Why::Died(_) => (past(since), since),
        Why::Woke(at) => {
            let worked = known.active.unwrap_or(*at).min(at + super::DOWN_S);
            (past(since.max(worked)), since)
        }
    };
    ripe && said
        .filter(|s| *s >= from)
        .is_none_or(|s| now - s >= b.again_s)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "epoch seconds and minutes, never negative"
)]
fn whole(s: f64) -> u64 {
    s.max(0.0) as u64
}

// The line that wakes the session.
fn line(why: &Why, since: f64, now: f64, stand_in: bool, b: &Bounds) -> String {
    let utc = |t: f64| iso::utc(whole(t));
    let how = match why {
        Why::Never => "its log holds no start".to_owned(),
        Why::Woke(at) => format!(
            "it woke this session at {} and nothing has started it since",
            utc(*at)
        ),
        Why::Died(at) => format!("it died - started {}, no line of its end", utc(*at)),
        Why::Stopped { reason, at, until } => format!(
            "stopped on purpose at {} ({reason}), quiet till {}, now past",
            utc(*at),
            utc(*until)
        ),
    };
    let alone = if stand_in {
        " The stall watchdog's stand-in runs, which wakes no session."
    } else {
        ""
    };
    format!(
        "watchdog-guard: NO WATCHDOG RUNS since {} ({} min): {how}.{alone} Nothing wakes you for the lane or the owed list. Start it now: \
         `make watchdog`, run_in_background: true (or, rightly off, make watchdog-stop REASON=\"<why>\" FOR=<minutes, at most \
         {QUIET_MOST_MIN}>). Said again every {} min while it is down.",
        utc(since),
        whole(now - since) / 60,
        whole(b.again_s) / 60
    )
}

// Whether the watchdog's lock is held by the stand-in, the log read for it again only once it has changed.
#[derive(Default)]
struct Sight {
    read: Option<u64>,
    stand_in: bool,
}

impl Sight {
    // (a session's own watchdog runs, the stand-in alone runs)
    fn look(&mut self, common: &Path) -> (bool, bool) {
        if !lock_held(common, WATCHDOG_LOCK) {
            return (false, false);
        }
        let len = std::fs::metadata(super::log_path(common)).map_or(0, |m| m.len());
        if self.read != Some(len) {
            self.stand_in = unattended(common);
            self.read = Some(len);
        }
        (!self.stand_in, self.stand_in)
    }
}

// One guard, with what it reads handed in so that a test can drive it.
pub struct Guard<'a> {
    pub common: &'a Path,
    pub bounds: Bounds,
    pub now: &'a dyn Fn() -> f64,
    pub sleep: &'a dyn Fn(f64),
    // The session's last write to its transcript, epoch seconds.
    pub active: &'a dyn Fn() -> Option<f64>,
    // Whether the session still runs: a guard that outlived it would hold the lock from the next one's.
    pub live: &'a dyn Fn() -> bool,
}

// The guard's wait: the line to wake the session with once the watchdog is down past its bound; none where the session has ended.
#[must_use]
pub fn watch(g: &Guard) -> Option<String> {
    let began = (g.now)();
    let mut up = last_said(g.common).map(|(_, since)| since);
    let mut sight = Sight::default();
    loop {
        (g.sleep)(g.bounds.poll_s);
        if !(g.live)() {
            return None;
        }
        let now = (g.now)();
        let (runs, stand_in) = sight.look(g.common);
        if runs {
            up = Some(now);
            continue;
        }
        let (why, since) = why(g.common, up);
        let since = since.unwrap_or(began);
        let known = Known {
            began,
            active: (g.active)(),
        };
        let said = last_said(g.common).map(|(t, _)| t);
        if !due((&why, since), said, now, &known, &g.bounds) {
            continue;
        }
        let line = line(&why, since, now, stand_in, &g.bounds);
        let kept = json!({"utc": iso::utc(whole(now)), "t": now, "since": since, "line": line});
        // one that cannot be written is still said, and said again sooner than its period
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(lane_dir(g.common).join(LOG))
            .and_then(|mut f| f.write_all(format!("{kept}\n").as_bytes()));
        return Some(line);
    }
}

#[cfg(test)]
mod tests;

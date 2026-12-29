// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
//
// The watchdog's reads that take memory, each made by a short-lived child (`karo-gate lane watchdog ask <what>`, [`answer`]) that prints
// what it found and ends. The watchdog lives for days, and one ranking of the open tasks reads the text of every feature's files, as the
// status line and the stalls parse both logs: made in the watchdog itself, they took it to 317 MB each minute (2026-12-24).
//
// The child is the very program the watchdog runs, by the kernel's link ([`OWN`]), so the two are always one build, a newer one laid over
// it or not. A read that fails is not taken for one that found nothing: failing [`FAILS`] times in a row it is a finding of its own
// ([`Asked::failed`]).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;
use std::sync::{Mutex, PoisonError};

use karo_gate_core::Reply;
use karo_lane::lane_log::HandIn;
use karo_lane::lane_wake::{heartbeat, Reading};
use serde_json::{json, Value};

use super::{find, idle, line, reply, stall, Finding};
use crate::dispatch::run::refused;
use crate::wake::promotion::{unheld_of, Open};
use crate::wake::quiet;
use crate::{locks, offer, real, turns};

// The reads, as the command line names them: the findings of a free tree with work offered, of promotion idle, of the lane's stalls and of
// the status line's faults, and the dispatch owed; and what the wait asks, the pool's offer, the repairs no builder holds, the hand-ins
// waiting, whether a builder lives and the heartbeat's line where one is due. And the count of the session's turns, which finds nothing.
pub const PICK: &str = "pick";
pub const IDLE: &str = "idle";
pub const STALLS: &str = "stalls";
pub const LINE: &str = "line";
pub const DISPATCH: &str = "dispatch";
pub const OFFER: &str = "offer";
pub const UNHELD: &str = "unheld";
pub const WAITING: &str = "waiting";
pub const BUILDS: &str = "builds";
pub const HEARTBEAT: &str = "heartbeat";
pub const TURNS: &str = "turns";
// The owed items due, whose conditions read both logs.
pub const DUE: &str = "due";

// The finding's kind where a read goes on failing.
pub const KIND: &str = "read-failed";

// How many times in a row a read fails before it is said. A child that the memory guard ended, or that met a branch moving, answers at the
// next asking, a minute on, and one such failure is worth no wake.
// PROCESS: GUESS
const FAILS: usize = 3;

// This process's program, which opens even once the path it was started from is gone.
const OWN: &str = "/proc/self/exe";

// How a read is asked: [`child`], or a test's.
pub type Ask<'a> = dyn Fn(&str) -> Result<Value, String> + 'a;

// The read `what`, by a child of this program.
//
// # Errors
// A child that could not be started, that failed, or whose answer is no JSON, in a few words.
pub fn child(what: &str) -> Result<Value, String> {
    let mut c = Command::new(OWN);
    c.args(["lane", "watchdog", "ask", what]);
    printed(karo_os::spawn::output(&mut c))
}

// The answer a child printed, `done` what it ended with.
fn printed(done: std::io::Result<std::process::Output>) -> Result<Value, String> {
    let done = done.map_err(|e| format!("it could not start: {e}"))?;
    if !done.status.success() {
        let said = String::from_utf8_lossy(&done.stderr);
        let last = said.lines().last().unwrap_or("it said nothing");
        return Err(format!("{}: {last}", done.status));
    }
    serde_json::from_slice(&done.stdout).map_err(|e| format!("its answer could not be read: {e}"))
}

// The watchdog's side of the reads: each asked through `ask`, and how many times in a row each failed, with its last failure.
pub struct Asked<'a> {
    ask: &'a Ask<'a>,
    fails: RefCell<BTreeMap<String, (usize, String)>>,
}

impl<'a> Asked<'a> {
    #[must_use]
    pub fn new(ask: &'a Ask<'a>) -> Self {
        Self {
            ask,
            fails: RefCell::default(),
        }
    }

    // What the read `what` gives, a list; nothing where it fails, which is counted.
    fn list(&self, what: &str) -> Vec<Value> {
        let mut fails = self.fails.borrow_mut();
        match (self.ask)(what) {
            Ok(got) => {
                fails.remove(what);
                got.as_array().cloned().unwrap_or_default()
            }
            Err(why) => {
                let (n, last) = fails.entry(what.to_owned()).or_default();
                (*n, *last) = (*n + 1, why);
                Vec::new()
            }
        }
    }

    // The findings of the read `what`.
    #[must_use]
    pub fn findings(&self, what: &str) -> Vec<Finding> {
        self.list(what).iter().map(finding).collect()
    }

    // The dispatch the lane owes that no log holds: its line and its bundle ([`find::Live::dispatch`]).
    #[must_use]
    pub fn dispatch(&self) -> Option<(String, String)> {
        let owed = self.list(DISPATCH);
        Some((text(owed.first()?), text(owed.get(1)?)))
    }

    // The owed items due ([`find::Live::due`]).
    #[must_use]
    pub fn due(&self) -> Vec<(usize, String)> {
        let one = |v: Value| serde_json::from_value(v).ok();
        self.list(DUE).into_iter().filter_map(one).collect()
    }

    // The hand-ins waiting on the lane ([`crate::waiting::waiting_on`]).
    #[must_use]
    pub fn waiting(&self) -> Vec<HandIn> {
        let one = |v: Value| serde_json::from_value(v).ok();
        self.list(WAITING).into_iter().filter_map(one).collect()
    }

    // Whether a builder the runner started lives ([`quiet::builds`]). A read that fails is none alive, so that a stall wakes.
    #[must_use]
    pub fn builds(&self) -> bool {
        !self.list(BUILDS).is_empty()
    }

    // The fields of the heartbeat's `owed` line, where one is due.
    #[must_use]
    pub fn heartbeat(&self) -> Option<Value> {
        self.list(HEARTBEAT).pop()
    }

    // The pool's offer (`offer::pick`). A pool with a builder in flight offers nothing, and no child is asked.
    #[must_use]
    pub fn offer(&self, common: &Path) -> Vec<String> {
        if !offer::idle_pool(common) {
            return Vec::new();
        }
        self.list(OFFER).iter().map(text).collect()
    }

    // The repairs no builder holds ([`unheld_of`]).
    #[must_use]
    pub fn unheld(&self) -> Vec<Open> {
        let open = |v: &Value| Open {
            id: text(&v["id"]),
            why: text(&v["why"]),
            since: v["since"].as_f64(),
        };
        self.list(UNHELD).iter().map(open).collect()
    }

    // The finding of the reads that have failed [`FAILS`] times in a row or more, where `log`, the watchdog's log, has not said one within
    // the hour to `now`.
    #[must_use]
    pub fn failed(&self, log: &[Value], now: f64) -> Option<Finding> {
        let fails = self.fails.borrow();
        let long: Vec<_> = fails.iter().filter(|(_, (n, _))| *n >= FAILS).collect();
        let (first, _) = long.first()?;
        let said = log
            .iter()
            .filter(|l| l["event"] == "wake" && l["t"].as_f64() > Some(now - stall::AGAIN_S))
            .flat_map(|l| l["found"].as_array().into_iter().flatten())
            .any(|f| f["kind"] == KIND);
        if said {
            return None;
        }
        let each: Vec<String> = long
            .iter()
            .map(|(what, (n, why))| format!("{what} ({n} times, last {why})"))
            .collect();
        Some(Finding {
            kind: KIND,
            line: format!(
                "watchdog: a read of its own goes on failing, and what it looks for goes unsaid: {} - by hand: scripts/gates/karo-gate.sh lane \
                 watchdog ask {first}",
                each.join("; ")
            ),
            evidence: json!({"reads": long.iter().map(|(what, _)| what).collect::<Vec<_>>()}),
        })
    }
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_owned()
}

// The finding `v` as [`super::said`] writes one.
fn finding(v: &Value) -> Finding {
    Finding {
        kind: kind(v["kind"].as_str().unwrap_or_default()),
        line: text(&v["line"]),
        evidence: v["evidence"].clone(),
    }
}

// The kind `k` as a finding holds one. Each is kept for the process's life: they are this program's own two dozen names.
fn kind(k: &str) -> &'static str {
    static KNOWN: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(own) = known.get(k) {
        return own;
    }
    let own: &'static str = Box::leak(k.into());
    known.insert(own);
    own
}

// The read `what` made in this process, over the live clone at `common`; `shown` reads the status line's fields.
//
// # Errors
// A knob that is no number, or no such read.
pub fn answer(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    shown: &dyn Fn(&Path) -> line::Shown,
    what: &str,
) -> Result<Value, String> {
    let now = real::now();
    let (stalled, progressed, compared, _, idled) = super::all_bounds(env)?;
    let found: Vec<Finding> = match what {
        OFFER => return Ok(json!(offer::pick(common)())),
        UNHELD => {
            let open = unheld_of(common)();
            let one = |o: &Open| json!({"id": o.id, "why": o.why, "since": o.since});
            return Ok(open.iter().map(one).collect());
        }
        WAITING => return Ok(json!(crate::waiting::waiting_on(common))),
        BUILDS => {
            let lives = quiet::builds(common, &real::proc());
            return Ok(lives.then_some(true).into_iter().map(Value::from).collect());
        }
        HEARTBEAT => {
            let bound = locks::knob(env, heartbeat::KNOB, heartbeat::HEARTBEAT_S)?;
            let r = Reading::new(common.to_path_buf());
            let due = heartbeat::stall_in(&r, now, bound).filter(|s| !s.quiet.said(r.lane()));
            return Ok(due.iter().map(heartbeat::Stall::fields).collect());
        }
        DUE => {
            let transcript = super::own_transcript(env);
            let live = find::Live {
                common,
                events: common,
                transcript: transcript.as_deref(),
            };
            return Ok(json!(live.due(now)));
        }
        DISPATCH => {
            let transcript = super::own_transcript(env);
            let live = find::Live {
                common,
                events: &super::events_dir(common),
                transcript: transcript.as_deref(),
            };
            let owed = live.dispatch().into_iter().flat_map(<[String; 2]>::from);
            return Ok(owed.map(Value::String).collect());
        }
        TURNS => {
            if let Some(t) = super::own_transcript(env) {
                turns::count(common, &t, &turns::local_day)?;
            }
            Vec::new()
        }
        PICK => {
            let free_s = locks::knob(env, refused::FREE_KNOB, refused::FREE_S)?;
            let picks = offer::free_pick(common);
            let live = find::Live {
                common,
                events: common,
                transcript: None,
            };
            live.pick(&picks, now, free_s).into_iter().collect()
        }
        IDLE => idle::live::found(common, now, &idled).into_iter().collect(),
        STALLS => super::lane_stalls(common, env, now, &stalled, &progressed),
        LINE => {
            let transcript = super::own_transcript(env);
            let briefs = find::briefs(transcript.as_deref());
            super::line_faults(common, &shown(common), &briefs, now, &compared)
        }
        _ => return Err(format!("watchdog: no such read: {what}\n")),
    };
    Ok(super::said(&found).into())
}

// `karo-gate lane watchdog ask <what>`: [`answer`] printed, exit 0; its error, exit 2.
#[must_use]
pub fn cli(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    shown: &dyn Fn(&Path) -> line::Shown,
    what: &str,
) -> Reply {
    // a log is parsed on several threads, and each new thread's own arena would keep what its part took
    karo_os::arena::cap();
    match answer(common, env, shown, what) {
        Ok(got) => reply(format!("{got}\n"), String::new(), 0),
        Err(e) => reply(String::new(), e, 2),
    }
}

#[cfg(test)]
mod tests;

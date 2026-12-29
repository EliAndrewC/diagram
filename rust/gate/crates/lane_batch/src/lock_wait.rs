// A LANE STEP'S WAIT ON A LOCK SAYS WHO HOLDS IT. Without it a runner can stand for many minutes in a `flock`, every commit behind it
// waiting, while the lane's log shows only the step it is at: which lock, and whose, would have to be found by hand.
//
// Every wait of the lane on a lock file is a `flock(1)` process under its runner: the shell's are, and so are the gate's own
// (`karo_os::tool::flock`, and `flock_within`, a second at a time). So each runner looks at the processes under it ([`watch`], a thread
// of its own, since its step is what stands), and a file one of them has waited on for [`SAID_S`] is a `lock-wait` line on the lane's
// log naming the lock's holder, once a wait; its end is a `lock-waited` line. `make lane` prints the wait while it stands
// ([`status_line`]). A build slot or a compiler token, polled with no `flock` standing, is said each minute by its own wait
// (`build-slot.sh`, `rustc`'s `slot`).
//
// THE WAIT OF AN AGENT IS NOT THE RUNNER'S. The builders are started by promotion's runner and so stand under it, and it goes on with its
// own steps while one of them waits, mostly for its own tree's guard build. So a look stops at each agent (`claude`) it meets. WHY:
// with them counted, 103 of the 108 `lock-wait` lines of 2026-12-23T23:29Z to 12-26T06:36Z named a builder tree's `guard.lock`, and the
// watchdog and `make lane` said promotion waited there (S110).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use karo_lane_facts::runner::holds;
use serde_json::{json, Value};

use crate::dispatch::builder::descendants_outside;
use crate::log;

// How long a wait stands before it is said, so that the short waits of ordinary work are not.
// PROCESS: NONE
const SAID_S: f64 = 120.0;
// PROCESS: GUESS
// HOW OFTEN THE RUNNER LOOKS (a knob): a look reads each process's `stat`, some 1,500 at the container's fullest.
const LOOK_S: f64 = 5.0;
// PROCESS: GUESS
// HOW LONG A WAIT MAY GO UNSEEN and still be the same one: a wait asked a second at a time (`tool-refresh.sh`'s) is between two `flock`s
// at some looks; three looks.
const UNSEEN_S: f64 = 15.0;
// The most of a holder's command line a log line carries.
// PROCESS: NONE
const WORDS: usize = 200;

// One lock file's wait: when it was first and last seen, and whether it has been said.
struct Wait {
    since: f64,
    seen: f64,
    said: bool,
}

// The waits standing under one runner, by lock file.
#[derive(Default)]
pub struct Waits(BTreeMap<PathBuf, Wait>);

// The words of process `pid`'s command line; empty for one gone.
fn words(proc: &Path, pid: u32) -> Vec<String> {
    std::fs::read(proc.join(pid.to_string()).join("cmdline"))
        .unwrap_or_default()
        .split(|b| *b == 0)
        .filter(|w| !w.is_empty())
        .map(|w| String::from_utf8_lossy(w).into_owned())
        .collect()
}

// The file a `flock` of `words` asks for: its first word that is no option or an option's value, a number being a descriptor of its own.
fn asked(proc: &Path, pid: u32, words: &[String]) -> Option<PathBuf> {
    let (program, rest) = words.split_first()?;
    if Path::new(program).file_name()? != "flock" {
        return None;
    }
    let mut rest = rest.iter();
    let file = loop {
        let word = rest.next()?;
        if ["-w", "-E"].contains(&word.as_str()) {
            rest.next()?;
        } else if !word.starts_with('-') {
            break word;
        }
    };
    if file.parse::<u32>().is_ok() {
        return std::fs::read_link(proc.join(pid.to_string()).join("fd").join(file)).ok();
    }
    Some(PathBuf::from(file))
}

// Who holds `lock`: the pid and command line of the first started of the processes that hold it, the others having it from that one.
fn holder(proc: &Path, lock: &Path) -> Option<(u32, String)> {
    let pids = std::fs::read_dir(proc).ok()?.flatten();
    let started = |pid: u32| -> Option<u64> {
        let stat = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).ok()?;
        let after = stat.rsplit_once(')')?.1;
        after.split_whitespace().nth(19)?.parse().ok()
    };
    let pid = pids
        .filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok())
        .filter(|pid| holds(*pid, lock))
        .min_by_key(|pid| (started(*pid).unwrap_or(u64::MAX), *pid))?;
    let line: String = words(proc, pid).join(" ").chars().take(WORDS).collect();
    Some((pid, line))
}

// One look at `now` (seconds) at the processes under `me` and under no agent: the log lines it owes, each an event's name and its fields.
pub fn look(waits: &mut Waits, proc: &Path, me: u32, now: f64) -> Vec<(&'static str, Value)> {
    let agent = |p| {
        words(proc, p)
            .first()
            .is_some_and(|w| w.rsplit('/').next() == Some("claude"))
    };
    for pid in descendants_outside(proc, me, &agent) {
        // a `flock` that has its lock, a command run under it, waits for nothing
        let Some(lock) = asked(proc, pid, &words(proc, pid)).filter(|l| !holds(pid, l)) else {
            continue;
        };
        let wait = waits.0.entry(lock).or_insert(Wait {
            since: now,
            seen: now,
            said: false,
        });
        wait.seen = now;
    }
    let mut lines = Vec::new();
    waits.0.retain(|lock, w| {
        let seconds = (w.seen - w.since).round();
        if now - w.seen > UNSEEN_S {
            if w.said {
                lines.push(("lock-waited", json!({"lock": lock, "seconds": seconds})));
            }
            return false;
        }
        if !w.said && w.seen - w.since >= SAID_S {
            w.said = true;
            let (pid, who) = holder(proc, lock).unzip();
            let v = json!({"lock": lock, "holder": pid, "who": who, "seconds": seconds});
            lines.push(("lock-wait", v));
        }
        true
    });
    lines
}

// The runner's own watch, for as long as `common` stands: a look every `every`, its lines on the lane's log with this process's pid and,
// for the correctness tier's runner, its `tier`. Begun only for a runner that is the gate's program (`gate`, as `runner::keep_logs` asks).
pub fn watch(
    gate: Option<&Path>,
    common: &Path,
    tier: Option<&'static str>,
) -> Option<std::thread::JoinHandle<()>> {
    gate?;
    let common = common.to_owned();
    Some(std::thread::spawn(move || {
        looks(&common, tier, Duration::from_secs_f64(LOOK_S));
    }))
}

fn looks(common: &Path, tier: Option<&str>, every: Duration) {
    let (mut waits, me) = (Waits::default(), std::process::id());
    let t0 = std::time::Instant::now();
    while common.is_dir() {
        let now = t0.elapsed().as_secs_f64();
        for (event, fields) in look(&mut waits, Path::new("/proc"), me, now) {
            say(common, tier, event, fields);
        }
        std::thread::sleep(every);
    }
}

// A line that cannot be written stops nothing.
fn say(common: &Path, tier: Option<&str>, event: &str, mut fields: Value) {
    fields["pid"] = std::process::id().into();
    if let Some(t) = tier {
        fields["tier"] = t.into();
    }
    let _ = log::append(
        common,
        &karo_gate_core::record::repo::utc_now(),
        event,
        &fields,
    );
}

// `make lane`'s lines of the waits standing: each `lock-wait` with no later `lock-waited` of its runner and lock, nor a `start` or `stop`
// of that runner, while the runner lives under `proc`.
#[must_use]
pub fn status_line(lane: &[Value], proc: &Path) -> String {
    let mut standing: BTreeMap<(u64, &str), &Value> = BTreeMap::new();
    for l in lane {
        let (Some(event), Some(pid)) = (l["event"].as_str(), l["pid"].as_u64()) else {
            continue;
        };
        let lock = l["lock"].as_str().unwrap_or_default();
        match event {
            "lock-wait" => drop(standing.insert((pid, lock), l)),
            "lock-waited" => drop(standing.remove(&(pid, lock))),
            "start" | "stop" => standing.retain(|(p, _), _| *p != pid),
            _ => {}
        }
    }
    standing
        .into_iter()
        .filter(|((pid, _), _)| proc.join(pid.to_string()).is_dir())
        .map(|((pid, lock), l)| {
            let whose = if l["tier"] == crate::tier::TIER {
                "promotion"
            } else {
                "validation"
            };
            let by = l["holder"].as_u64().map_or_else(
                || "whose holder was not found".to_owned(),
                |h| format!("held by pid {h}: {}", l["who"].as_str().unwrap_or_default()),
            );
            format!(
                "lane: {whose}'s runner (pid {pid}) waits on {lock}, {} s at {}, {by}\n",
                l["seconds"],
                l["utc"].as_str().unwrap_or_default()
            )
        })
        .collect()
}

#[cfg(test)]
mod tests;

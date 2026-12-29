// A hook that ran past [`Bounds::slow_s`], with the step that took it. A session waits for each of its hooks and nothing said so: on
// 2026-12-25 the GM's prompt waited 12 s for one, as others had for days, and he had to say it himself.
//
// Two records hold the times, and each check reads what they gained since the last:
//
// - The guards' own rows (`karo_text::names::STOP_TIMING`), of every session: a Stop's and a prompt's whole time, and of any other
//   event the guards that took a second or more.
// - The session's transcript, where Claude Code writes how long each hook ran: every Stop hook, and another event's where it said
//   something. It alone holds the hooks that are not this project's, and what `karo-hook` takes outside its guards.
//
// A slow run is first asked whether the machine was stalled while it ran ([`stall`]): one that was tells of the disk or the memory, and is
// recorded as the stall's, never held against its hook. On 2026-12-26 all three wakes there had been were such runs.
//
// A cause is an event, its tool and its slowest step. It is said once its other slow runs in a day, [`SLOW_N`] at least, are [`SHARE`] or more
// of its runs in that day ([`runs`]) or took [`DAY_LOST_S`] together, so a hook that runs often is not said for running often. A prompt of [`PROMPT_S`] is said at its first, since
// the GM sat through it. To say it is to file it: the finding wakes nobody, and promotion's runner puts its figures into the hook's open task
// or files one ([`super::filing`]). A cause was said where the watchdog's log names it, and is found again until then. After [`QUIET_S`]
// without a slow run it begins anew. [`FILE`] keeps what each cause and each day's runs came to, and `make watchdog-report` names the causes
// that lost the most seconds, filed or not ([`tally`]).
//
// PROCESS: STOP_HOOKS_TIME_BUDGET.slow_hook_said

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

use karo_lane_facts::watch_filing::Filing;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::{filing, Finding};

mod runs;
pub mod stall;

// GUESS knob (`LANE_WATCHDOG_HOOK_S`): the seconds past which a hook is slow. The task that asked for this named the figure.
// PROCESS: STOP_HOOKS_TIME_BUDGET.slow_hook_said
pub const SLOW_S: f64 = 3.0;
pub const SLOW_KNOB: &str = "LANE_WATCHDOG_HOOK_S";
// GUESS: a day with no slow run of a cause ends it, a night's quiet being no sign that it was mended.
// PROCESS: STOP_HOOKS_TIME_BUDGET.slow_hook_said
pub const QUIET_S: f64 = 86_400.0;
// GUESS: the share of a hook's runs of the last day that are slow, outside every stall, from which it is said: one in twenty.
// PROCESS: STOP_HOOKS_TIME_BUDGET.slow_hook_said
pub const SHARE: f64 = 0.05;
// GUESS: the seconds that a cause's slow runs of the last day took together, outside every stall, from which it is said at any share. In the
// 33.6 hours to 2026-12-26T01:41Z the hook that lost the most, 3,461 s, was slow in 3.0% of its runs; one of 0.04% lost 97. Under both
// limits a hook is counted alone ([`tally`]).
// PROCESS: STOP_HOOKS_TIME_BUDGET.slow_hook_said
pub const DAY_LOST_S: f64 = 200.0;
// GUESS: the slow runs it takes, so that one slow run of a hook that has run ten times is not a tenth of them. A hook slow each time is said
// at its third.
// PROCESS: STOP_HOOKS_TIME_BUDGET.slow_hook_said
pub const SLOW_N: usize = 3;
// GUESS: the seconds of one prompt that are said at once. The GM waits for it, and it was one that 'took like 10 seconds' (2026-12-25).
// PROCESS: STOP_HOOKS_TIME_BUDGET.slow_hook_said
pub const PROMPT_S: f64 = 10.0;
// GUESS: how much of each record is read from its end, the most one check costs. The rows gain some 5 KB a minute, and the
// transcript of a busy session far less than this.
// PROCESS: NONE - a read's size
const TAIL: u64 = 1 << 20;
// GUESS: how long after a guard's row the harness may write that hook's time, since it writes a Stop's hooks once all have ended.
// PROCESS: NONE - the match of one record's line to the other's
const LATE_S: f64 = 60.0;
// GUESS: how long a run is left before it is read, so that the sample taken after it is there: one is taken every 10 seconds.
// PROCESS: NONE - the match of one record's line to the other's
const SETTLE_S: f64 = 15.0;
// How far back a check reads at most. The end of an event log that [`TAIL`] takes holds about this much, and the slow runs of a longer time
// would be set against the runs of a shorter one.
// PROCESS: NONE - a read's size
const BACK_S: f64 = 3600.0;
// PROCESS: NONE - the causes one line names before it counts the rest
const SHOWN: usize = 5;

// The finding's kind in the watchdog's log.
pub const KIND: &str = "slow-hook";
// The record, in the lane's directory.
const FILE: &str = "slow-hooks.json";
// What a hook of ours took outside its guards: the launcher, and a guard program that had to be found.
const OUTSIDE: &str = "karo-hook outside its guards";

// Where the times are read: the clone's git directory, its event logs' directory, the guard log's and the session's transcript.
#[derive(Debug, Clone, Copy)]
pub struct Places<'a> {
    pub common: &'a Path,
    pub events: &'a Path,
    pub log: &'a Path,
    pub transcript: Option<&'a Path>,
}

// The guard log's directory from `env`, as `karo_os::log::dir` finds it.
#[must_use]
pub fn log_dir(env: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    let home = || PathBuf::from(env("HOME").unwrap_or_default()).join(".claude/guard-log");
    env("GUARD_LOG_DIR")
        .filter(|d| !d.is_empty())
        .map_or_else(home, PathBuf::from)
}

// One run of a hook: when it ended, its event and tool, its slowest step, the seconds of the whole, the session and its directory, and the
// name its runs are counted under ([`runs`]).
#[derive(Debug, Clone, PartialEq)]
struct Run {
    at: f64,
    on: String,
    step: String,
    secs: f64,
    session: String,
    tree: String,
    counted: String,
}

impl Run {
    fn cause(&self) -> String {
        format!("{} {}", self.on, self.step)
    }

    // Whether this run alone is worth saying: a prompt that the GM waited long for.
    fn felt(&self) -> bool {
        self.on == "UserPromptSubmit" && self.secs >= PROMPT_S
    }
}

// An event with the tool it is of, where it is of one.
fn on(event: &str, tool: &str) -> String {
    if tool.is_empty() {
        event.to_owned()
    } else {
        format!("{event} of {tool}")
    }
}

// What a cause came to since `since`, its first slow run after a quiet day: each slow run of the last day, when it was and its seconds; its
// slowest run, its step, the name its runs are counted under, and whether one alone was worth saying.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Cause {
    since: f64,
    slow: Vec<(f64, f64)>,
    secs: f64,
    at: f64,
    session: String,
    counted: String,
    step: String,
    felt: bool,
}

impl Cause {
    fn add(&mut self, r: &Run) {
        if self.last().is_none_or(|last| r.at - last > QUIET_S) {
            *self = Self {
                since: r.at,
                counted: r.counted.clone(),
                step: r.step.clone(),
                ..Self::default()
            };
        }
        self.slow.push((r.at, r.secs));
        self.felt |= r.felt();
        if r.secs > self.secs {
            (self.secs, self.at) = (r.secs, r.at);
            self.session.clone_from(&r.session);
        }
    }

    // When its last slow run was.
    fn last(&self) -> Option<f64> {
        self.slow.last().map(|(at, _)| *at)
    }

    // The seconds its slow runs took together.
    fn lost(&self) -> f64 {
        self.slow.iter().map(|(_, secs)| secs).sum()
    }

    // Its slow runs, of `runs` where any were counted.
    fn share(&self, runs: u32) -> String {
        let slow = self.slow.len();
        if runs == 0 {
            format!("{slow} run(s)")
        } else {
            format!("{slow} of {runs} run(s)")
        }
    }

    // Whether it is worth saying, of `runs` in the last day. With no run counted there is no share to go by.
    fn worth(&self, runs: u32) -> bool {
        let slow = u32::try_from(self.slow.len()).unwrap_or(u32::MAX);
        self.felt
            || (self.slow.len() >= SLOW_N
                && (self.lost() >= DAY_LOST_S
                    || (runs > 0 && f64::from(slow) >= SHARE * f64::from(runs))))
    }
}

// What the last checks saw: how far each record was read, the runs of each hour and the causes.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Seen {
    rows: f64,
    transcript: f64,
    events: f64,
    runs: runs::Hours,
    causes: BTreeMap<String, Cause>,
}

impl Seen {
    // The record under `common`, read on from no earlier than [`BACK_S`] before `now`. One that does not read, as an older form's, is none.
    fn read(common: &Path, now: f64) -> Self {
        let text = std::fs::read_to_string(karo_text::names::lane_dir(common).join(FILE));
        let mut seen: Self = serde_json::from_str(&text.unwrap_or_default()).unwrap_or_default();
        for at in [&mut seen.rows, &mut seen.transcript, &mut seen.events] {
            *at = at.max(now - BACK_S);
        }
        seen
    }

    // A write that fails is passed over: the next check reads the same runs again.
    fn write(&self, common: &Path) {
        let file = karo_text::names::lane_dir(common).join(FILE);
        let tmp = file.with_extension("tmp");
        let _ = std::fs::write(&tmp, json!(self).to_string())
            .and_then(|()| std::fs::rename(&tmp, &file));
    }

    // What is over a day old at `now` goes: the hours' runs, a cause's slow runs but its last, and a cause that has been quiet that long.
    fn forget(&mut self, now: f64) {
        runs::forget(&mut self.runs, now - QUIET_S);
        self.causes
            .retain(|_, c| c.last().is_some_and(|last| now - last <= QUIET_S));
        for c in self.causes.values_mut() {
            c.slow.retain(|(at, _)| now - at <= QUIET_S);
        }
    }
}

// The whole lines among the last [`TAIL`] bytes of `file`; none where it cannot be read.
fn tail(file: &Path) -> String {
    let read = || -> std::io::Result<String> {
        let mut f = std::fs::File::open(file)?;
        let from = f.metadata()?.len().saturating_sub(TAIL);
        f.seek(SeekFrom::Start(from))?;
        let mut bytes = Vec::new();
        f.read_to_end(&mut bytes)?;
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let cut = if from > 0 {
            text.find('\n').map_or(text.len(), |i| i + 1)
        } else {
            0
        };
        Ok(text[cut..].to_owned())
    };
    read().unwrap_or_default()
}

// The runs that the guards' rows `text` hold, in order: the rows one hook wrote share their second, event and session. The whole is the
// `(all)` row, or the guards added up where the event leaves none.
fn rows(text: &str) -> Vec<Run> {
    type Key<'a> = (&'a str, &'a str, &'a str, &'a str, &'a str);
    let mut runs: Vec<(Key, Vec<(&str, f64)>)> = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let [utc, event, guard, secs, session, ref rest @ ..] = f[..] else {
            continue;
        };
        let Ok(secs) = secs.parse() else {
            continue;
        };
        let nth = |n: usize| rest.get(n).copied().unwrap_or_default();
        let key = (utc, event, session, nth(0), nth(1));
        match runs.last_mut().filter(|(k, _)| *k == key) {
            Some((_, steps)) => steps.push((guard, secs)),
            None => runs.push((key, vec![(guard, secs)])),
        }
    }
    let made = |((utc, event, session, tree, tool), steps): (Key, Vec<(&str, f64)>)| {
        let guards = || steps.iter().filter(|(g, _)| !g.contains(['/', '(']));
        let all = steps.iter().find(|(g, _)| *g == "(all)");
        Some(Run {
            at: karo_os::iso::parse(utc)?,
            on: on(event, tool),
            step: slowest(guards().copied(), &steps),
            secs: all.map_or_else(|| guards().map(|(_, s)| s).sum(), |(_, s)| *s),
            session: session.to_owned(),
            tree: tree.to_owned(),
            counted: on(event, tool),
        })
    };
    runs.into_iter().filter_map(made).collect()
}

// The slowest of `guards`, or that of its parts among `steps` that took half of it or more.
fn slowest<'a>(guards: impl Iterator<Item = (&'a str, f64)>, steps: &[(&str, f64)]) -> String {
    let Some((guard, took)) = guards.max_by(|a, b| a.1.total_cmp(&b.1)) else {
        return "no one guard".to_owned();
    };
    let of = format!("{guard}/");
    let parts = steps
        .iter()
        .filter(|(g, s)| g.starts_with(&of) && *s * 2.0 >= took);
    let part = parts.max_by(|a, b| a.1.total_cmp(&b.1));
    part.map_or(guard, |(p, _)| p).to_owned()
}

// The runs that the transcript's lines `text` hold: each record of one hook, and each hook of a Stop's summary, by its command.
fn told(text: &str) -> Vec<Run> {
    let mut out = Vec::new();
    for line in text.lines().filter(|l| l.contains("\"durationMs\"")) {
        let v: Value = serde_json::from_str(line).unwrap_or_default();
        let Some(at) = v["timestamp"].as_str().and_then(karo_os::iso::parse) else {
            continue;
        };
        let one = &v["attachment"];
        let infos = v["hookInfos"].as_array().into_iter().flatten();
        let event = one["hookEvent"].as_str();
        for (event, hook) in event
            .map(|e| (e, one))
            .into_iter()
            .chain(infos.map(|h| ("Stop", h)))
        {
            let step = named(hook["command"].as_str().unwrap_or_default());
            out.extend(hook["durationMs"].as_f64().map(|ms| Run {
                at,
                on: event.to_owned(),
                counted: format!("{event} {step}"),
                step,
                secs: ms / 1000.0,
                session: v["sessionId"].as_str().unwrap_or_default().to_owned(),
                tree: v["cwd"].as_str().unwrap_or_default().to_owned(),
            }));
        }
    }
    out
}

// The name a hook's command goes by: [`OUTSIDE`] for ours, whose guards' rows name the rest; else the last script it names before its
// comment, or its opening words.
fn named(command: &str) -> String {
    let run = command.split(" # ").next().unwrap_or_default();
    if run.contains("/hooks/karo-hook") {
        return OUTSIDE.to_owned();
    }
    let words = run.split(|c: char| c.is_whitespace() || "\"';/".contains(c));
    let script = |w: &&str| [".sh", ".py"].iter().any(|e| w.ends_with(e));
    words
        .filter(script)
        .next_back()
        .map_or_else(|| run.chars().take(60).collect(), str::to_owned)
}

// The run `r` of ours less what the guards' rows `ours` say of it: the time it took outside them. The newest row of its event and session
// at most [`LATE_S`] before it is its own.
fn outside(mut r: Run, ours: &[Run]) -> Run {
    let own = |o: &&Run| {
        let ago = r.at - o.at;
        // the transcript names no tool, so a tool event's is told by its session and time
        o.on.split(' ').next() == Some(&r.on)
            && o.session == r.session
            && (-2.0..=LATE_S).contains(&ago)
    };
    if r.step == OUTSIDE {
        r.secs -= ours.iter().rev().find(own).map_or(0.0, |o| o.secs);
    }
    r
}

// The runs of `all` that ended after `from`, up to `to`.
fn between(all: Vec<Run>, from: f64, to: f64) -> Vec<Run> {
    let new = |r: &Run| r.at > from && r.at <= to;
    all.into_iter().filter(new).collect()
}

// The finding at `now` of each cause worth saying that the watchdog's log does not hold, a run slow past `bound` seconds; none where there is none. The slow
// runs of a stall are recorded as the stall's ([`stall::note`]).
#[must_use]
pub fn found(p: &Places, now: f64, bound: f64) -> Option<Finding> {
    let mut seen = Seen::read(p.common, now);
    let to = now - SETTLE_S;
    let ours = rows(&tail(&p.log.join(karo_text::names::STOP_TIMING)));
    let theirs = told(&p.transcript.map(tail).unwrap_or_default());
    let newest = |runs: &[Run], was: f64| runs.iter().map(|r| r.at).fold(was, f64::max);
    let late = between(theirs, seen.transcript, to);
    seen.transcript = newest(&late, seen.transcript);
    for r in &late {
        runs::add(&mut seen.runs, r.at, &r.counted);
    }
    let mut slow: Vec<Run> = late.into_iter().map(|r| outside(r, &ours)).collect();
    let ours = between(ours, seen.rows, to);
    seen.rows = newest(&ours, seen.rows);
    slow.extend(ours);
    slow.retain(|r| r.secs > bound);
    slow.sort_by(|a, b| a.at.total_cmp(&b.at));
    runs::count(&mut seen.runs, p.events, (seen.events, to));
    seen.events = seen.events.max(to);
    // the stalls first: a check cut off here says one twice, which the count takes as one
    for r in stall::note(p.common, &slow) {
        seen.causes.entry(r.cause()).or_default().add(r);
    }
    seen.forget(now);
    seen.write(p.common);
    said(&unsaid(p.common, &seen), (now, bound))
}

// A cause to say, its name and the runs it is a share of.
type Due<'a> = (&'a String, &'a Cause, u32);

// The causes of `seen` worth saying that the watchdog's log under `common` has not named since they began, the slowest first.
fn unsaid<'a>(common: &Path, seen: &'a Seen) -> Vec<Due<'a>> {
    let runs = |c: &Cause| runs::of(&seen.runs, &c.counted);
    let all = seen.causes.iter().map(|(name, c)| (name, c, runs(c)));
    let mut due: Vec<Due> = all.filter(|(_, c, n)| c.worth(*n)).collect();
    if due.is_empty() {
        return due;
    }
    // a cause is named only once it has begun
    let began = due.iter().map(|d| d.1.since).fold(f64::MAX, f64::min);
    let log = karo_lane::lane_wake::watchdog::since(common, began - 1.0);
    let named: Vec<(&str, f64)> = log
        .iter()
        .flat_map(|l| l["found"].as_array().into_iter().flatten())
        .filter(|f| f["kind"] == KIND)
        .flat_map(|f| f["evidence"]["causes"].as_array().into_iter().flatten())
        .filter_map(|c| Some((c["cause"].as_str()?, c["since"].as_f64()?)))
        .collect();
    let told = |name: &str, c: &Cause| {
        let same = |(n, since): &(&str, f64)| *n == name && (since - c.since).abs() < 1.0;
        named.iter().any(same)
    };
    due.retain(|(name, c, _)| !told(name, c));
    due.sort_by(|a, b| b.1.secs.total_cmp(&a.1.secs));
    due
}

// The causes of the last day to `now` by the seconds their slow runs took, for `make watchdog-report`: those of a share too small to be filed
// are seen here alone.
#[must_use]
pub fn tally(common: &Path, now: f64) -> String {
    let mut seen = Seen::read(common, now);
    seen.forget(now);
    let mut all: Vec<_> = seen.causes.iter().collect();
    all.sort_by(|a, b| b.1.lost().total_cmp(&a.1.lost()));
    let one = |(name, c): &(&String, &Cause)| {
        let of = c.share(runs::of(&seen.runs, &c.counted));
        format!("; {name} {of}, {:.0} s", c.lost())
    };
    let shown: String = all.iter().take(SHOWN).map(one).collect();
    let lost: f64 = all.iter().map(|(_, c)| c.lost()).sum();
    format!(
        "{} cause(s) in the last day, {lost:.0} s together, each filed from {:.0}% of its hook's runs or {DAY_LOST_S:.0} s on{shown}",
        all.len(),
        SHARE * 100.0
    )
}

// What the cause `name` came to, `runs` its hook's runs of the last day.
fn figures((name, c, runs): &Due) -> String {
    let (at, sid) = (super::stamp(c.at), c.session.get(..8).unwrap_or(&c.session));
    format!(
        "{name} is slow in {} of the last day, none of them in a stall of the machine: {:.1} s at the longest (session {sid}, {at})",
        c.share(*runs),
        c.secs
    )
}

// The filing of the cause `due`, found at `now`, a run slow past `bound` seconds. Its task is the hook's: the same step slow under another
// event or tool goes into it too.
fn to_file(due: &Due, now: f64, bound: f64) -> Filing {
    let (name, c, _) = due;
    // a hook's command may run over lines, and a header, a title and a note are each one
    let one_line = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let (hook, said) = (one_line(&c.step), one_line(&figures(due)));
    Filing {
        key: format!("{KIND} {name} {}", super::stamp(c.since)),
        mark: format!("{KIND} {hook}"),
        title: format!("{hook} ends in under {bound} s: {said}; what it waits for is found first"),
        note: format!(
            "to {}, past {bound} s: {said}, {:.0} s of slow runs together",
            super::stamp(now),
            c.lost()
        ),
        asks: "The rows are `stop-timing.tsv` in the guard log (`~/.claude/guard-log`), a line for each step; a stall of the machine is left \
               out of the figures already. Take the slow step apart before a cause is named, and mend what it reads or waits for."
            .to_owned(),
        benefit: format!(
            "{:.1} min/day, the seconds its slow runs took in the day to {}, by the watchdog",
            c.lost() / 60.0,
            super::stamp(now)
        ),
        hook,
        ..Filing::default()
    }
}

// The finding of the causes `due` at `now`, a run slow past `bound` seconds.
fn said(due: &[Due], (now, bound): (f64, f64)) -> Option<Finding> {
    if due.is_empty() {
        return None;
    }
    let shown: Vec<String> = due.iter().take(SHOWN).map(figures).collect();
    let mut line = format!("watchdog: hook(s) past {bound} s - {}", shown.join("; "));
    if let Some(more) = due.len().checked_sub(SHOWN).filter(|n| *n > 0) {
        let _ = write!(line, "; and {more} more");
    }
    line += " - each is filed once while it lasts, by promotion's runner; the rows are stop-timing.tsv in the guard log";
    let cause = |(name, c, runs): &Due| json!({"cause": name, "since": c.since, "secs": c.secs, "at": super::stamp(c.at), "slow": c.slow.len(), "runs": runs, "lost": c.lost()});
    let causes: Vec<Value> = due.iter().map(cause).collect();
    let all: Vec<Filing> = due.iter().map(|d| to_file(d, now, bound)).collect();
    Some(Finding {
        kind: KIND,
        line,
        evidence: filing::with(json!({"causes": causes}), &all),
    })
}

#[cfg(test)]
mod tests;

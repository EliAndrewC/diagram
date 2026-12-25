// A hook that ran past [`Bounds::slow_s`], with the step that took it. A session waits for each of its hooks and nothing said so: on
// 2026-12-25 the GM's prompt waited 12 s for one, as others had for days, and he had to say it himself.
//
// Two records hold the times, and each check reads what they gained since the last:
//
// - The guards' own rows (`l7r_base::names::STOP_TIMING`), of every session: a Stop's and a prompt's whole time, and of any other
//   event the guards that took a second or more.
// - The session's transcript, where Claude Code writes how long each hook ran: every Stop hook, and another event's where it said
//   something. It alone holds the hooks that are not this project's, and what `l7r-hook` takes outside its guards.
//
// A cause is an event and its slowest step. It is said once its slow runs have taken [`WORTH_S`] together, and again only where they do so
// anew after [`QUIET_S`] without one, so a cause that stands is said once and one that came back is said again. [`FILE`] keeps what each
// has taken. A lone run a little past the bound is not said: on a loaded machine nearly every guard has one, and it tells of the load. A
// prompt of [`PROMPT_S`] is said at its first, since the GM sat through it.
//
// PROCESS: STOP_HOOKS_TIME_BUDGET.slow_hook_said

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::Finding;

// GUESS knob (`LANE_WATCHDOG_HOOK_S`): the seconds past which a hook is slow. The task that asked for this named the figure.
// PROCESS: STOP_HOOKS_TIME_BUDGET.slow_hook_said
pub const SLOW_S: f64 = 3.0;
pub const SLOW_KNOB: &str = "LANE_WATCHDOG_HOOK_S";
// GUESS: a day with no slow run of a cause ends it, a night's quiet being no sign that it was mended.
// PROCESS: STOP_HOOKS_TIME_BUDGET.slow_hook_said
pub const QUIET_S: f64 = 86_400.0;
// GUESS: the seconds a cause's slow runs take together before it is said. Over the 27 hours to 2026-12-25T19:01Z, 63 causes had a slow run
// and 33 of them took this much; in the last 21 hours, 8. One run this long is said at once.
// PROCESS: STOP_HOOKS_TIME_BUDGET.slow_hook_said
pub const WORTH_S: f64 = 30.0;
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
// PROCESS: NONE - the causes one line names before it counts the rest
const SHOWN: usize = 5;

// The finding's kind in the watchdog's log.
pub const KIND: &str = "slow-hook";
// The record, in the lane's directory.
const FILE: &str = "slow-hooks.json";
// What a hook of ours took outside its guards: the launcher, and a guard program that had to be found.
const OUTSIDE: &str = "l7r-hook outside its guards";

// Where the times are read: the clone's git directory, the guard log's and the session's transcript.
#[derive(Debug, Clone, Copy)]
pub struct Places<'a> {
    pub common: &'a Path,
    pub log: &'a Path,
    pub transcript: Option<&'a Path>,
}

// The guard log's directory from `env`, as `l7r_base::log::dir` finds it.
#[must_use]
pub fn log_dir(env: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    let home = || PathBuf::from(env("HOME").unwrap_or_default()).join(".claude/guard-log");
    env("GUARD_LOG_DIR")
        .filter(|d| !d.is_empty())
        .map_or_else(home, PathBuf::from)
}

// One run of a hook: when, on which event, its slowest step, the seconds of the whole and the session.
#[derive(Debug, Clone, PartialEq)]
struct Run {
    at: f64,
    event: String,
    step: String,
    secs: f64,
    session: String,
}

impl Run {
    fn cause(&self) -> String {
        format!("{} {}", self.event, self.step)
    }

    // Whether this run alone is worth saying: a prompt that the GM waited long for.
    fn felt(&self) -> bool {
        self.event == "UserPromptSubmit" && self.secs >= PROMPT_S
    }
}

// What a cause's slow runs came to: when the last was, how many, their seconds together, and whether it was said.
type Cost = (f64, u32, f64, bool);

// What the last checks saw: how far each record was read, and the cost of each cause.
#[derive(Debug, Default)]
struct Seen {
    rows: f64,
    transcript: f64,
    causes: BTreeMap<String, Cost>,
}

impl Seen {
    // The record under `common`. With none, only the hour before `now` is read, not all that the files' ends hold.
    fn read(common: &Path, now: f64) -> Self {
        let text = std::fs::read_to_string(l7r_base::names::lane_dir(common).join(FILE));
        let v: Value = serde_json::from_str(&text.unwrap_or_default()).unwrap_or_default();
        let at = |key: &str| v[key].as_f64().unwrap_or(now - 3600.0);
        Self {
            rows: at("rows"),
            transcript: at("transcript"),
            causes: serde_json::from_value(v["causes"].clone()).unwrap_or_default(),
        }
    }

    // A write that fails is passed over: the next check says the cause again.
    fn write(&self, common: &Path) {
        let file = l7r_base::names::lane_dir(common).join(FILE);
        let v = json!({"rows": self.rows, "transcript": self.transcript, "causes": self.causes});
        let tmp = file.with_extension("tmp");
        let _ = std::fs::write(&tmp, v.to_string()).and_then(|()| std::fs::rename(&tmp, &file));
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
    let mut runs: Vec<((&str, &str, &str), Vec<(&str, f64)>)> = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let [utc, event, guard, secs, session, ..] = f[..] else {
            continue;
        };
        let Ok(secs) = secs.parse() else {
            continue;
        };
        let key = (utc, event, session);
        match runs.last_mut().filter(|(k, _)| *k == key) {
            Some((_, steps)) => steps.push((guard, secs)),
            None => runs.push((key, vec![(guard, secs)])),
        }
    }
    let made = |((utc, event, session), steps): ((&str, &str, &str), Vec<(&str, f64)>)| {
        let guards = || steps.iter().filter(|(g, _)| !g.contains(['/', '(']));
        let all = steps.iter().find(|(g, _)| *g == "(all)");
        Some(Run {
            at: l7r_base::iso::parse(utc)?,
            event: event.to_owned(),
            step: slowest(guards().copied(), &steps),
            secs: all.map_or_else(|| guards().map(|(_, s)| s).sum(), |(_, s)| *s),
            session: session.to_owned(),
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
        let Some(at) = v["timestamp"].as_str().and_then(l7r_base::iso::parse) else {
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
            out.extend(hook["durationMs"].as_f64().map(|ms| Run {
                at,
                event: event.to_owned(),
                step: named(hook["command"].as_str().unwrap_or_default()),
                secs: ms / 1000.0,
                session: v["sessionId"].as_str().unwrap_or_default().to_owned(),
            }));
        }
    }
    out
}

// The name a hook's command goes by: [`OUTSIDE`] for ours, whose guards' rows name the rest; else the last script it names before its
// comment, or its opening words.
fn named(command: &str) -> String {
    let run = command.split(" # ").next().unwrap_or_default();
    if run.contains("/hooks/l7r-hook") {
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
        o.event == r.event && o.session == r.session && (-2.0..=LATE_S).contains(&ago)
    };
    if r.step == OUTSIDE {
        r.secs -= ours.iter().rev().find(own).map_or(0.0, |o| o.secs);
    }
    r
}

// The finding at `now` of each cause whose slow run is new, past `bound` seconds; none where nothing new is slow.
#[must_use]
pub fn found(p: &Places, now: f64, bound: f64) -> Option<Finding> {
    let mut seen = Seen::read(p.common, now);
    let ours = rows(&tail(&p.log.join(l7r_base::names::STOP_TIMING)));
    let theirs = told(&p.transcript.map(tail).unwrap_or_default());
    let newest = |runs: &[Run], was: f64| runs.iter().map(|r| r.at).fold(was, f64::max);
    let (to, told_to) = (newest(&ours, seen.rows), newest(&theirs, seen.transcript));
    let late = theirs.into_iter().filter(|r| r.at > seen.transcript);
    let mut slow: Vec<Run> = late.map(|r| outside(r, &ours)).collect();
    slow.extend(ours.iter().filter(|r| r.at > seen.rows).cloned());
    slow.retain(|r| r.secs > bound);
    slow.sort_by(|a, b| a.at.total_cmp(&b.at));
    // of the causes to say, the slowest run read now and how many there were
    let mut fresh: BTreeMap<String, (Run, u32)> = BTreeMap::new();
    let mut worst: BTreeMap<String, Run> = BTreeMap::new();
    for r in slow {
        let cause = r.cause();
        let cost = seen.causes.entry(cause.clone()).or_default();
        if r.at - cost.0 > QUIET_S {
            *cost = Cost::default();
        }
        *cost = (r.at, cost.1 + 1, cost.2 + r.secs, cost.3);
        let worth = cost.2 >= WORTH_S || r.felt();
        let top = worst.entry(cause.clone()).or_insert_with(|| r.clone());
        if r.secs > top.secs {
            *top = r;
        }
        if fresh.contains_key(&cause) || (!cost.3 && worth) {
            cost.3 = true;
            fresh.insert(cause, (top.clone(), cost.1));
        }
    }
    (seen.rows, seen.transcript) = (to, told_to);
    seen.write(p.common);
    said(fresh.into_values().collect(), bound)
}

// The finding of the causes' slowest runs, the slowest first.
fn said(mut runs: Vec<(Run, u32)>, bound: f64) -> Option<Finding> {
    if runs.is_empty() {
        return None;
    }
    runs.sort_by(|a, b| b.0.secs.total_cmp(&a.0.secs));
    let one = |(r, n): &(Run, u32)| {
        let (at, sid) = (super::stamp(r.at), r.session.get(..8).unwrap_or(&r.session));
        let (event, secs, step) = (&r.event, r.secs, &r.step);
        format!(
            "{event} took {secs:.1} s, most of it in {step} (session {sid}, {at}; slow runs: {n})"
        )
    };
    let shown: Vec<String> = runs.iter().take(SHOWN).map(one).collect();
    let mut line = format!("watchdog: hook(s) past {bound} s - {}", shown.join("; "));
    if let Some(more) = runs.len().checked_sub(SHOWN).filter(|n| *n > 0) {
        let _ = write!(line, "; and {more} more");
    }
    line += " - each is said once while it lasts: where no open task holds its cause, file one (make task-add FORM=file KIND=speed/tooling); \
             the rows are stop-timing.tsv in the guard log";
    let causes: Vec<Value> = runs
        .iter()
        .map(|(r, n)| json!({"cause": r.cause(), "secs": r.secs, "at": super::stamp(r.at), "runs": n}))
        .collect();
    Some(Finding {
        kind: KIND,
        line,
        evidence: json!({"causes": causes}),
    })
}

#[cfg(test)]
mod tests;

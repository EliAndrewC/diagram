// THE LINES WRITTEN AFTER A HAND-IN: the work a task's hand-in line misses, and the lines of the tasks that had none.
//
// AN `after` LINE holds what came since the task's line before it, and that alone: its builder's report, a close-out and its steps.
// A task's whole is its last line without `after`, plus the `after` lines that follow it. The sampler writes them ([`sweep`]) once the
// task's transcripts have stood still for [`QUIET_S`], so a report of three turns is one line. A repair and a fix round are tasks
// of their own, each with its own hand-in line, its `for` naming the tasks it was for ([`mended`]).
//
// A `filled` LINE was written later from the transcripts ([`fill`], `make usage-fill`): for a task that finished with no line, or
// whose line came before its parts did, at that line's own `utc`, in place of it. Its percentage is that line's, else `unknown`.
//
// ONE WRITER AT A TIME, under a lock of their own: both look for what the log lacks, then add it.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use l7r_lane::lane_log::write::repairs;
use serde_json::{json, Map, Value};

use super::super::events::{git, ts};
use super::phases::{self, Phase};
use super::read::{agents, number, written, Agent, Head, Index};
use super::{append, fields, log, own, secs, sources, unknown_state, utc_of, Homes, FILE};
use crate::Reply;

// How long a task's transcripts stand still before what they hold is written. GUESS: a close-out's steps follow each other within
// seconds and a report's turns within a minute; one cut in two is two lines, their sum the same.
// PROCESS: TASK_USAGE_LOGGED.later_work_its_own_line
pub const QUIET_S: f64 = 600.0;
// How far back [`sweep`] looks for a task's line. GUESS: a close-out starts within hours of its hand-in; what comes later waits for
// `make usage-fill`.
// PROCESS: TASK_USAGE_LOGGED.later_work_its_own_line
const SWEEP_S: f64 = 2.0 * 86_400.0;
// The seconds between two sweeps: each reads the opening of every transcript written lately, which can be hundreds.
// PROCESS: NONE (a record's reading, no process decision)
pub const EVERY_S: u64 = 300;

type Row = Map<String, Value>;
// A task as a line names it: its feature's number and its tasks, joined.
type Key = (String, String);

fn key_of(row: &Row) -> Option<Key> {
    let tasks = row.get("tasks")?.as_array()?.iter().map(Value::as_str);
    let tasks = tasks.collect::<Option<Vec<_>>>()?.join(",");
    Some((row.get("feature")?.as_str()?.to_owned(), tasks))
}

fn time_of(row: &Row) -> Option<f64> {
    ts(row.get("utc")?.as_str()?).ok()
}

// Whether `row` says what its work went on: an old line, or one whose transcripts were not found, does not.
fn has_parts(row: &Row) -> bool {
    row.get("parts").is_some_and(Value::is_array)
}

// The tasks `tasks` mended, as `<feature's number>:<task>`: a repair's from the lane's entry, a fix round's the one whose
// close-out sent it.
// PROCESS: TASK_USAGE_LOGGED.later_work_its_own_line
#[must_use]
pub fn mended(
    common: &Path,
    index: &Index,
    tasks: &[String],
    found: &[&(PathBuf, Head)],
) -> Vec<String> {
    let mut out: Vec<String> = repairs(common)
        .iter()
        .filter(|r| tasks.iter().any(|t| r["repair"] == t.as_str()))
        .flat_map(|r| {
            let feature = number(r["feature"].as_str().unwrap_or_default()).to_owned();
            let named = r["tasks"].as_array().into_iter().flatten();
            let named: Vec<String> = named
                .filter_map(Value::as_str)
                .map(|t| {
                    if t.contains(':') {
                        t.to_owned()
                    } else {
                        format!("{feature}:{t}")
                    }
                })
                .collect();
            named
        })
        .collect();
    let builders = found.iter().filter(|(_, h)| matches!(h, Head::Builder(_)));
    for (feature, task) in builders.filter_map(|(p, _)| index.fix_round_of(p)) {
        let one = format!("{feature}:{task}");
        // a round resumed into the task's own tree mends no other
        if !out.contains(&one) && !tasks.contains(&task) {
            out.push(one);
        }
    }
    out
}

// What a pass over the log reads and adds to.
struct Pass<'a> {
    common: &'a Path,
    homes: &'a Homes,
    index: Index,
    // The event logs' steps where the pass read them once for all; none, and each line reads its own.
    phases: Option<Vec<Phase>>,
    now: u64,
    lines: usize,
}

impl Pass<'_> {
    // The fields of `key`'s work inside `range`, its `for` among them; none where it holds no turn.
    fn fields(&self, key: &Key, range: (f64, f64)) -> Option<Row> {
        let tasks: Vec<String> = key.1.split(',').map(str::to_owned).collect();
        let found = self.index.of(&key.0, &tasks);
        let from = (self.common, &self.index);
        fields(from, (&tasks, &found), range, self.phases.as_deref())
    }

    fn add(&mut self, key: &Key, utc: &str, with: Row, fields: Row) {
        let tasks: Vec<&str> = key.1.split(',').collect();
        let mut row = with;
        row.insert("utc".to_owned(), utc.into());
        row.insert("feature".to_owned(), key.0.clone().into());
        row.insert("tasks".to_owned(), json!(tasks));
        row.extend(fields);
        append(&self.common.join(FILE), row);
        self.lines += 1;
    }

    // `key`'s `after` line, where its transcripts hold work since `last` and have stood still.
    fn after(&mut self, key: &Key, last: f64, filled: bool) {
        let tasks: Vec<String> = key.1.split(',').map(str::to_owned).collect();
        let found = self.index.of(&key.0, &tasks);
        let moved = found.iter().map(|(p, _)| written(p)).fold(0.0, f64::max);
        let now = secs(self.now);
        if moved <= last || now - moved < QUIET_S {
            return;
        }
        let Some(fields) = self.fields(key, (last, f64::INFINITY)) else {
            return;
        };
        let mut with = if filled {
            unknown_state()
        } else {
            own(self.common, self.homes, self.now)
        };
        with.insert("after".to_owned(), utc_of(last).into());
        if filled {
            with.insert("filled".to_owned(), true.into());
        }
        // a line filled in stands at its work's end, so a window takes it where it belongs
        let utc = utc_of(if filled { moved.ceil() } else { now });
        self.add(key, &utc, with, fields);
    }
}

// Each task's last line since `floor`: when it was written. A task whose last line has no parts is left to [`fill`], which rewrites it.
fn last_lines(rows: &[Row], floor: f64) -> BTreeMap<Key, f64> {
    let mut out: BTreeMap<Key, (f64, bool)> = BTreeMap::new();
    for row in rows {
        if let (Some(key), Some(at)) = (key_of(row), time_of(row)) {
            let one = out.entry(key).or_insert((at, false));
            if at >= one.0 {
                *one = (at, has_parts(row));
            }
        }
    }
    let whole = out
        .into_iter()
        .filter(|(_, (at, parts))| *parts && *at >= floor);
    whole.map(|(k, (at, _))| (k, at)).collect()
}

// The lines of the finished hours and the `after` lines owed at `now`, written; nothing while another pass runs.
// PROCESS: TASK_USAGE_LOGGED.later_work_its_own_line
pub fn sweep(common: &Path, homes: &Homes, now: u64) {
    sweep_within(common, homes, now, SWEEP_LOCK_S);
}

// [`sweep`], waiting `wait` seconds for the lock.
fn sweep_within(common: &Path, homes: &Homes, now: u64, wait: f64) {
    let lock = l7r_base::tool::flock_within(&common.join(LOCK), wait);
    let (Ok(Some(_lock)), Some(projects)) = (lock, homes.projects.as_deref()) else {
        return;
    };
    let rows = log(common);
    sources::write((common, projects), &rows, (secs(now) - SWEEP_S, now), false);
    let last = last_lines(&rows, secs(now) - SWEEP_S);
    let Some(since) = last.values().copied().reduce(f64::min) else {
        return;
    };
    let mut pass = Pass {
        common,
        homes,
        index: Index::new(projects, since),
        phases: None,
        now,
        lines: 0,
    };
    for (key, at) in last {
        pass.after(&key, at, false);
    }
}

// The lock file of a pass, beside the log.
const LOCK: &str = "l7r-events/usage/usage.lock";
// How long a sweep waits for the lock: past the instant a process just forked holds a copy of it, and no longer, since the sampler's
// next sample waits on it. GUESS.
// PROCESS: NONE (a record's reading, no process decision)
const SWEEP_LOCK_S: f64 = 1.0;
// How long a fill waits for a sweep to end.
// PROCESS: NONE (a record's reading, no process decision)
const LOCK_S: f64 = 60.0;

// When the last of `agents`' hand-ins that finished the task ended.
fn handed_in(agents: &[Agent]) -> Option<f64> {
    let calls = agents.iter().flat_map(|a| &a.calls);
    let ends = calls.filter(|c| c.handed_in).filter_map(|c| c.t1);
    // to the whole second its line will say
    ends.reduce(f64::max).map(f64::ceil)
}

// How long after a hand-in was asked its commit may come: the harness moves a long one to the background. GUESS.
// PROCESS: TASK_USAGE_LOGGED.filled_and_marked
const HAND_IN_S: f64 = 1800.0;

// The hand-ins a session or a close-out ran for a builder, whose own transcripts show none. What such a call printed is often cut to
// its last lines, so it is known by two records: that it was asked, and the task's commit on `staging` soon after.
struct Elsewhere {
    asked: Vec<(String, Vec<String>, f64)>,
    // Each commit's time and subject.
    commits: Vec<(f64, String)>,
}

impl Elsewhere {
    fn new(common: &Path, index: &Index) -> Self {
        let log = ["log", "refs/heads/staging", "--format=%ct %s"];
        let log = git(common, &log).unwrap_or_default();
        let commit = |l: &str| {
            let (at, subject) = l.split_once(' ')?;
            Some((at.parse().ok()?, subject.to_owned()))
        };
        Self {
            asked: index.asked(),
            commits: log.lines().filter_map(commit).collect(),
        }
    }

    // When the last hand-in of one of `tasks` of `feature` was committed.
    fn landed(&self, feature: &str, tasks: &[String]) -> Option<f64> {
        let ours = |t: &str| tasks.iter().any(|w| w == t);
        let asked = self.asked.iter();
        let asked = asked.filter(|(f, t, _)| f == feature && t.iter().any(|t| ours(t)));
        let asked: Vec<f64> = asked.map(|(_, _, at)| *at).collect();
        let names = |subject: &str| {
            let mut words = subject.split(' ');
            let first = words.next() == Some(feature);
            let named = words.next().unwrap_or_default();
            first && named.trim_end_matches(':').split(',').any(ours)
        };
        let soon = |at: f64| asked.iter().any(|t| at >= t.floor() && at <= t + HAND_IN_S);
        let commits = self.commits.iter();
        let landed = commits.filter(|(at, s)| soon(*at) && names(s));
        landed.map(|(at, _)| *at).reduce(f64::max)
    }
}

// The lines the log lacks, for every task whose transcripts still stand: how many were written, and the tasks briefed with no hand-in.
//
// # Errors
//
// No transcripts' directory, or a sweep still at work past [`LOCK_S`].
// PROCESS: TASK_USAGE_LOGGED.filled_and_marked
pub fn fill(common: &Path, homes: &Homes, now: u64) -> Result<(usize, Vec<String>), String> {
    fill_within(common, homes, now, LOCK_S)
}

// [`fill`], waiting `wait` seconds for the lock.
fn fill_within(
    common: &Path,
    homes: &Homes,
    now: u64,
    wait: f64,
) -> Result<(usize, Vec<String>), String> {
    let projects = homes
        .projects
        .as_deref()
        .ok_or("no HOME, so no transcripts")?;
    let _lock = l7r_base::tool::flock_within(&common.join(LOCK), wait)
        .map_err(|e| e.to_string())?
        .ok_or("the sampler is writing the log - run it again")?;
    let rows = log(common);
    let index = Index::new(projects, 0.0);
    // a transcript's first rows may be a day before its last write
    let oldest = index.oldest() - 86_400.0;
    // an hour before the oldest was last written may lack the transcript of one since deleted
    let hours = sources::write((common, projects), &rows, (index.oldest(), now), true);
    let mut pass = Pass {
        common,
        homes,
        index,
        phases: Some(phases::load(common, oldest)),
        now,
        lines: hours,
    };
    // a line without its parts, written again at its own time; the ones that have them, left
    let whole: HashSet<(Key, String)> = rows
        .iter()
        .filter(|r| has_parts(r))
        .filter_map(|r| Some((key_of(r)?, r["utc"].as_str()?.to_owned())))
        .collect();
    for old in rows.iter().filter(|r| !has_parts(r)) {
        let (Some(key), Some(at)) = (key_of(old), time_of(old)) else {
            continue;
        };
        let utc = utc_of(at);
        if whole.contains(&(key.clone(), utc.clone())) {
            continue;
        }
        if let Some(fields) = pass.fields(&key, (f64::MIN, at)) {
            let mut with = old.clone();
            with.insert("filled".to_owned(), true.into());
            pass.add(&key, &utc, with, fields);
        }
    }
    let known: HashSet<Key> = rows.iter().filter_map(key_of).collect();
    let mut open = Vec::new();
    // read only once a task's own transcripts say nothing
    let mut elsewhere: Option<Elsewhere> = None;
    for key in pass.index.briefed() {
        if known.contains(&key) {
            continue;
        }
        let tasks: Vec<String> = key.1.split(',').map(str::to_owned).collect();
        let own = handed_in(&agents(&pass.index.of(&key.0, &tasks)));
        let Some(at) = own.or_else(|| {
            let all = elsewhere.get_or_insert_with(|| Elsewhere::new(common, &pass.index));
            all.landed(&key.0, &tasks)
        }) else {
            open.push(format!("{} {}", key.0, key.1));
            continue;
        };
        if let Some(fields) = pass.fields(&key, (f64::MIN, at)) {
            let mut with = unknown_state();
            with.insert("filled".to_owned(), true.into());
            pass.add(&key, &utc_of(at), with, fields);
        }
    }
    for (key, at) in last_lines(&log(common), 0.0) {
        pass.after(&key, at, true);
    }
    Ok((pass.lines, open))
}

// `l7r-gate measure usage-fill --root <tree>`, `make usage-fill`.
#[must_use]
pub fn cli(args: &[String], var: &dyn Fn(&str) -> String, now: u64) -> Reply {
    let [flag, root] = args else {
        let usage = "usage: l7r-gate measure usage-fill --root <tree>\n";
        return super::super::reply(String::new(), usage.to_owned(), 2);
    };
    let done = l7r_base::layout::common_dir(Path::new(root))
        .filter(|_| flag == "--root")
        .ok_or_else(|| format!("{flag} {root} names no repository"))
        .and_then(|common| fill(&common, &Homes::of(var), now).map(|got| (common, got)));
    match done {
        Ok((common, (lines, open))) => {
            let named = if open.is_empty() {
                "none".to_owned()
            } else {
                open.join("; ")
            };
            let said = format!(
                "{lines} line(s) filled in, marked `filled`, in {}\nbriefed, and no finished hand-in in their transcripts, so no line: {named}\n",
                common.join(FILE).display()
            );
            super::super::reply(said, String::new(), 0)
        }
        Err(why) => super::super::reply(String::new(), format!("usage-fill: {why}\n"), 1),
    }
}

#[cfg(test)]
mod tests;

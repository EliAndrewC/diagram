// THE STATUS LINE COMPARED WITH WHAT WAS ASKED FOR. Every other finding asks whether a process lives, a log moves or an item is owed;
// none compares what the line shows with the settings or with the GM's priorities. Without this comparison, builders past the recorded
// count can run for hours in plain sight.
//
// The fields are the line's own ([`Shown`], filled by the `lane` crate's `segment::shown`), never a second reading of the same
// things. Each fault below is said ONCE, not hourly as the stalls are: it is keyed by the time it began, and one that ends and
// comes back is another.
//
// - [`OVER`]: the builders past the count `make tiers` records, or the light ones past theirs, for [`LINE_S`], where they are past the
//   count in force when the newest of them took its task too. Where they are not, the count was lowered under builders at work, who
//   finish and are not replaced: that is a fault only once their number has not fallen for [`FALL_S`]. The builders of repairs and
//   fix-ups stand outside the count.
// - [`EMPTY`]: a held tree the line calls empty for [`LINE_S`], but one `super::orphan` has said for the same hold. One the line calls
//   waiting is idle on purpose, and no fault.
// - [`STAGE`]: a stage the line shows at work with no process of it alive for [`LINE_S`]; or validation shown at work that long while it
//   is switched off, whatever is alive: the line and the setting disagree.
// - `super::research`: a research place empty for [`LINE_S`] with work waiting for it.
// - [`PRIORITY`]: a task the GM named a priority neither landed nor moved for [`PRIORITY_S`], and nothing in motion explains the wait.
//   Which tasks those are, what counts as a move and what explains one is `live.rs`'s. A name whose task moved, closed or is lost is
//   `gone.rs`'s.
//
// HOW LONG A FAULT HAS STOOD is kept in [`FILE`], because a watchdog ends at each wake and another starts. For [`OVER`], [`EMPTY`],
// [`STAGE`] and the research places only the time watched counts: between two checks at most [`GAP_S`], so an hour with no watchdog is not an hour the fault
// was seen to stand. [`PRIORITY`] goes by the clock.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{json, Value};

use super::stall::said;
use super::{research, Finding};

// Knob (`LANE_WATCHDOG_LINE_S`): how long the line must show a builder count passed, an empty tree or a stage with no process. A stage
// needs some such wait, since a runner has no process for a moment between two commands.
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub const LINE_S: f64 = 600.0;
// The knob's variable.
pub const LINE_KNOB: &str = "LANE_WATCHDOG_LINE_S";
// Knob (`LANE_WATCHDOG_FALL_S`): how long the builders a lowered count left past it may go with none of them done. GUESS: 99 in 100 of
// the waits from one compiling builder's release to the next were under 55 minutes, 2026-12-20 to 2026-12-28 (builder-pool.log).
// PROCESS: COORDINATOR_KEPT_AWAKE.watchdog_idle_wake
pub const FALL_S: f64 = 3600.0;
// The knob's variable.
pub const FALL_KNOB: &str = "LANE_WATCHDOG_FALL_S";
// Knob (`LANE_WATCHDOG_PRIORITY_S`): how long a priority may go without a move.
// PROCESS: COORDINATOR_KEPT_AWAKE.watchdog_idle_wake
pub const PRIORITY_S: f64 = 3600.0;
// The knob's variable.
pub const PRIORITY_KNOB: &str = "LANE_WATCHDOG_PRIORITY_S";
// GUESS: the most time between two checks that counts as watched: a few checks and the turn that starts a watchdog again.
// PROCESS: GUESS
pub const GAP_S: f64 = 300.0;

// The record of what stands and since when, in the lane's directory.
pub const FILE: &str = "line-watch.json";

// The findings' kinds, in the watchdog's log.
pub const OVER: &str = "over-count";
pub const EMPTY: &str = "tree-empty";
pub const STAGE: &str = "stage-idle";
pub const PRIORITY: &str = "priority-unmoved";

// What the status line shows, as its fields hold it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shown {
    pub builders: usize,
    pub light: usize,
    // The held trees with no builder in them, by name: those whose every task `make pool-hold` holds, those whose builder ended with a
    // question for the session, whether or not the line shows them yet, and the rest.
    pub waiting: Vec<String>,
    pub asking: Vec<String>,
    pub empty: Vec<String>,
    // The step promotion is shown at, where a snapshot's checks are under way; none where it is stuck, stopped or has none open.
    pub promoting: Option<String>,
    // The step or steps validation is shown at, where a batch is open.
    pub validating: Option<String>,
}

// The bounds, each its knob's or its default.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub line_s: f64,
    pub fall_s: f64,
    pub priority_s: f64,
}

impl Bounds {
    // The bounds from `env`.
    //
    // # Errors
    // A knob that is no number.
    pub fn of(env: &dyn Fn(&str) -> Option<String>) -> Result<Self, String> {
        Ok(Self {
            line_s: crate::locks::knob(env, LINE_KNOB, LINE_S)?,
            fall_s: crate::locks::knob(env, FALL_KNOB, FALL_S)?,
            priority_s: crate::locks::knob(env, PRIORITY_KNOB, PRIORITY_S)?,
        })
    }
}

// A tree the line calls empty: its path, its holder and its hold's start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    pub path: String,
    pub holder: String,
    pub since: String,
}

// A priority not landed, with no builder at work on it: its last move, and the GM's words where they were recorded with it.
#[derive(Debug, Clone, PartialEq)]
pub struct Waiting {
    pub name: String,
    pub moved: Option<f64>,
    pub words: Option<String>,
    // Why `make pool-hold` holds it, where it does. A hold is the session's word, so it silences no task the GM named.
    pub held: Option<String>,
}

// What the line is compared with.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Asked {
    // The coordinator's tree, whose files a command names.
    pub clone: std::path::PathBuf,
    // The recorded builder count, and the light builders'.
    pub count: usize,
    pub lights: usize,
    // The count in force when the newest builder's task took its tree, and the newest light one's; none where the pool's log does not say.
    pub count_then: Option<usize>,
    pub lights_then: Option<usize>,
    pub empty: Vec<Tree>,
    // How validation is switched off, where it is.
    pub off: Option<String>,
    // The stages shown at work with no process alive: the stage and its step.
    pub idle: Vec<(&'static str, String)>,
    pub priorities: Vec<Waiting>,
    // The research places standing empty with work waiting for them ([`super::research`]).
    pub research: Option<crate::research::Look>,
}

// How long one fault has been seen to stand.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Stood {
    since: f64,
    last: f64,
    watched: f64,
    // The fewest builders seen meanwhile, for a count lowered under them.
    low: Option<u64>,
}

// The record ([`FILE`]): each fault standing, by name.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Record {
    stood: BTreeMap<String, Stood>,
}

impl Record {
    // The record under `common`; empty where none is kept or it does not parse.
    #[must_use]
    pub fn read(common: &Path) -> Self {
        let file = l7r_text::names::lane_dir(common).join(FILE);
        let text = std::fs::read_to_string(file).unwrap_or_default();
        let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        let stood = v["stood"].as_object().into_iter().flatten();
        Self {
            stood: stood
                .filter_map(|(k, s)| {
                    let at = |n: &str| s[n].as_f64();
                    let (since, last, watched) = (at("since")?, at("last")?, at("watched")?);
                    Some((
                        k.clone(),
                        Stood {
                            since,
                            last,
                            watched,
                            low: s["low"].as_u64(),
                        },
                    ))
                })
                .collect(),
        }
    }

    // The record written under `common`, through a scratch file and a rename. A write that fails is passed over: the next check
    // counts from what was last kept, so a fault is said late and never wrongly.
    pub fn write(&self, common: &Path) {
        let dir = l7r_text::names::lane_dir(common);
        let stood: BTreeMap<&String, Value> = self
            .stood
            .iter()
            .map(|(k, s)| {
                let mut v = json!({"since": s.since, "last": s.last, "watched": s.watched});
                if let Some(low) = s.low {
                    v["low"] = json!(low);
                }
                (k, v)
            })
            .collect();
        let text = json!({"stood": stood}).to_string() + "\n";
        let scratch = dir.join(format!("{FILE}.{}.tmp", std::process::id()));
        let _ =
            std::fs::write(&scratch, text).and_then(|()| std::fs::rename(&scratch, dir.join(FILE)));
    }

    // The fault `name` seen standing at `now`.
    fn see(&mut self, name: &str, now: f64) -> Stood {
        let s = self.stood.entry(name.to_owned()).or_insert(Stood {
            since: now,
            last: now,
            watched: 0.0,
            low: None,
        });
        s.watched += (now - s.last).clamp(0.0, GAP_S);
        s.last = now;
        *s
    }

    // The fault `name` seen standing at `now` with `n` builders, its time counted afresh from each check that finds fewer than any before.
    fn see_unfallen(&mut self, name: &str, now: f64, n: usize) -> Stood {
        let n = n as u64;
        if self
            .stood
            .get(name)
            .and_then(|s| s.low)
            .is_some_and(|low| n < low)
        {
            self.stood.remove(name);
        }
        self.see(name, now);
        let s = self.stood.get_mut(name).expect("just seen");
        s.low.get_or_insert(n);
        *s
    }
}

impl Record {
    // The priority `task`'s wait is explained at `now` (`live::moving`): its clock starts again there.
    pub fn explained(&mut self, task: &str, now: f64) {
        if let Some(s) = self.stood.get_mut(&format!("priority:{task}")) {
            s.since = now;
        }
    }
}

// The findings `found` at `now` but for each priority whose task is among the `explained` ([`live::explained`]); its clock in `record`
// starts again there. One owed its tick alone stays, its line saying so.
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub fn unexplained(
    mut found: Vec<Finding>,
    record: &mut Record,
    now: f64,
    explained: &[(String, live::Wait)],
) -> Vec<Finding> {
    found.retain_mut(|f| {
        let task = f.evidence["task"].as_str().unwrap_or_default();
        let why = explained
            .iter()
            .find(|(t, _)| f.kind == PRIORITY && t == task);
        match why {
            None => true,
            // built, and only its tick is owed: said as that
            Some((_, live::Wait::Tick(commit))) => {
                f.line = tick_owed(task, commit);
                true
            }
            Some(_) => {
                record.explained(task, now);
                false
            }
        }
    });
    found
}

// The line of the priority `task`, whose hand-in `commit` has landed with its box still open.
fn tick_owed(task: &str, commit: &str) -> String {
    let (feature, id) = task.split_once(' ').unwrap_or_default();
    let short = commit.get(..10).unwrap_or(commit);
    format!(
        "watchdog: {task}, a priority of the GM's, is built and landed ({short}), and its box is still open: only its tick is owed - make \
         tick F={feature} T={id} NOTE=\"<what was verified>\""
    )
}

// The lines that tell of the priorities `explained` by a task still open, each said again no sooner than its clock's whole bound. They
// owe nothing, so they wake no one and stand in the lane's log alone.
// PROCESS: `COORDINATOR_KEPT_AWAKE.woken_only_to_act`
pub fn noted(explained: &[(String, live::Wait)]) -> Vec<String> {
    explained
        .iter()
        .filter_map(|(task, wait)| match wait {
            live::Wait::Moving | live::Wait::Tick(_) => None,
            live::Wait::Open(on) => Some(format!(
                "lane: {task}, a priority of the GM's, waits on {}, still open",
                on.join(", ")
            )),
        })
        .collect()
}

// Whole minutes in `s` seconds.
fn minutes(s: f64) -> f64 {
    (s / 60.0).floor()
}

// One fault's finding of `kind`, keyed by its `name` and start.
fn finding(kind: &'static str, name: &str, since: f64, line: String, more: Value) -> Finding {
    let mut evidence = more;
    evidence["key"] = json!(format!("{name}@{}", super::stamp(since)));
    Finding {
        kind,
        line: format!("watchdog: {line}"),
        evidence,
    }
}

// Each fault of the line `shown`, against what was `asked`, that has stood past its bound at `now` and that no wake line of the
// watchdog's log `log` holds; `record` carried on to `now`, a fault that has ended dropped from it.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub fn found(
    (shown, asked): (&Shown, &Asked),
    record: &mut Record,
    log: &[Value],
    now: f64,
    b: &Bounds,
) -> Vec<Finding> {
    let mut seen = Vec::new();
    let mut out = over((shown, asked), record, &mut seen, now, b);
    out.extend(empty(asked, record, &mut seen, now, b));
    out.extend(off((shown, asked), record, &mut seen, now, b));
    out.extend(idle(asked, record, &mut seen, now, b));
    out.extend(priorities(asked, record, &mut seen, now, b));
    if let Some(l) = &asked.research {
        let s = record.see(research::KIND, now);
        seen.push(research::KIND.to_owned());
        let after = (s.watched >= b.line_s).then(|| minutes(now - s.since));
        out.extend(after.map(|m| {
            let (line, more) = research::said(l, &asked.clone, m);
            finding(research::KIND, research::KIND, s.since, line, more)
        }));
    }
    let standing: BTreeSet<String> = seen.into_iter().collect();
    record.stood.retain(|k, _| standing.contains(k));
    out.retain(|f| !said(log, f.kind, f.evidence["key"].as_str().unwrap_or_default()));
    out
}

// [`OVER`], of the builders and of the light ones: started past the count, or left past it by a lower one and not falling.
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
fn over(
    (shown, asked): (&Shown, &Asked),
    record: &mut Record,
    seen: &mut Vec<String>,
    now: f64,
    b: &Bounds,
) -> Vec<Finding> {
    let mut out = Vec::new();
    for (what, n, max, then, knob) in [
        (
            "builders",
            shown.builders,
            asked.count,
            asked.count_then,
            "make tiers",
        ),
        (
            "light builders",
            shown.light,
            asked.lights,
            asked.lights_then,
            "make tiers SET=builders-light=",
        ),
    ] {
        if n <= max {
            continue;
        }
        // no more than the count in force when the newest started: it was lowered since, and none was started past it
        let lowered = then.is_some_and(|c| n <= c);
        let (name, s, bound) = if lowered {
            let name = format!("lowered:{what}:{max}");
            let s = record.see_unfallen(&name, now, n);
            (name, s, b.fall_s)
        } else {
            let name = format!("over:{what}");
            let s = record.see(&name, now);
            (name, s, b.line_s)
        };
        seen.push(name.clone());
        if s.watched >= bound {
            let m = minutes(now - s.since);
            let line = if lowered {
                format!(
                    "{n} {what} still run past the count of {max} ({knob}), lowered while they were at work, and none has finished for \
                     {m:.0} minutes, repairs not counted - see what holds each (make lane)"
                )
            } else {
                format!(
                    "{n} {what} have run past the count of {max} ({knob}) for {m:.0} minutes, repairs not counted - brief none until \
                     they are back under it, and find what started them past it"
                )
            };
            out.push(finding(
                OVER,
                &name,
                s.since,
                line,
                json!({"builders": n, "count": max}),
            ));
        }
    }
    out
}

// [`EMPTY`], a finding a tree.
fn empty(
    asked: &Asked,
    record: &mut Record,
    seen: &mut Vec<String>,
    now: f64,
    b: &Bounds,
) -> Vec<Finding> {
    let mut out = Vec::new();
    for t in &asked.empty {
        let name = format!("empty:{}:{}", t.path, t.since);
        let s = record.see(&name, now);
        seen.push(name.clone());
        if s.watched >= b.line_s {
            let line = format!(
                "the status line has called {} empty for {:.0} minutes, held by {} since {} - brief its task into it again, or free it \
                 (make builder-tree-release T=<task> F=<feature>)",
                t.path,
                minutes(now - s.since),
                t.holder,
                t.since
            );
            out.push(finding(
                EMPTY,
                &name,
                s.since,
                line,
                json!({"tree": t.path}),
            ));
        }
    }
    out
}

// [`STAGE`], of validation shown at work while it is switched off.
fn off(
    (shown, asked): (&Shown, &Asked),
    record: &mut Record,
    seen: &mut Vec<String>,
    now: f64,
    b: &Bounds,
) -> Option<Finding> {
    let (step, how) = (shown.validating.as_ref()?, asked.off.as_ref()?);
    let name = "stage:validation-off";
    let s = record.see(name, now);
    seen.push(name.to_owned());
    if s.watched < b.line_s {
        return None;
    }
    let line = format!(
        "validation is off ({how}), and the status line has shown it at work ({step}) for {:.0} minutes - make lane shows its state; \
         stop what runs, or mend the line where nothing does",
        minutes(now - s.since)
    );
    let more = json!({"stage": "validation", "step": step, "off": how});
    Some(finding(STAGE, name, s.since, line, more))
}

// [`STAGE`], a finding a stage.
fn idle(
    asked: &Asked,
    record: &mut Record,
    seen: &mut Vec<String>,
    now: f64,
    b: &Bounds,
) -> Vec<Finding> {
    let mut out = Vec::new();
    for (stage, step) in &asked.idle {
        let name = format!("stage:{stage}");
        let s = record.see(&name, now);
        seen.push(name.clone());
        if s.watched >= b.line_s {
            let line = format!(
                "the status line shows {stage} at work ({step}), and no process of it has been alive for {:.0} minutes - make lane \
                 shows its state; start what it waits for, or mend the line where it is wrong",
                minutes(now - s.since)
            );
            out.push(finding(
                STAGE,
                &name,
                s.since,
                line,
                json!({"stage": stage, "step": step}),
            ));
        }
    }
    out
}

// [`PRIORITY`], a finding a task, its clock started by its last move or, later, by its first being seen to wait.
fn priorities(
    asked: &Asked,
    record: &mut Record,
    seen: &mut Vec<String>,
    now: f64,
    b: &Bounds,
) -> Vec<Finding> {
    let mut out = Vec::new();
    for w in &asked.priorities {
        let name = format!("priority:{}", w.name);
        let s = record.see(&name, now);
        seen.push(name.clone());
        let since = w.moved.map_or(s.since, |m| m.max(s.since));
        if now - since >= b.priority_s {
            let words = w
                .words
                .as_ref()
                .map_or(String::new(), |g| format!(" (\"{g}\")"));
            let next = w.held.as_ref().map_or_else(
                || "make builder-next says what passes it over; start it".to_owned(),
                |why| format!("make pool-hold holds it ({why}); lift it (make pool-hold CLEAR=1 TASKS=\"{}\")", w.name),
            );
            let line = format!(
                "{}, a priority of the GM's{words}, has neither landed nor moved for {:.0} minutes - {next}, or tell the GM why it waits",
                w.name,
                minutes(now - since)
            );
            out.push(finding(
                PRIORITY,
                &name,
                since,
                line,
                json!({"task": w.name}),
            ));
        }
    }
    out
}

pub mod gone;
pub mod live;

#[cfg(test)]
mod tests;

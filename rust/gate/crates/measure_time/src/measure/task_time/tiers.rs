// The batches and the carries read from the logs, for the booking's second tier (the rule is `book/tier.rs`'s doc).
//
// A BATCH is found from the landing's own `Phase` lines, never from its run's label: each `src: land`, `step: end` line carries its
// `tasks` and whether it `landed`, its `gate` step the gate's seconds. Attempts over the same tasks of one feature join one batch until
// one lands. A `make land` run with no end line (in flight at the window's end, or killed) is an open attempt, its tasks read from its
// command's `T=`, else the task its line names.
//
// A CARRY's task is not taken from its line, whose mark names whatever the session last started. It is read from the pool's `done` rows,
// which name the commit and the tree of each hand-in, because a tree is released at `make builder-done` and may be handed to the next
// task BEFORE its carry. A `COMMIT=` names the done row whose commit it opens, or is itself a done ref `refs/karo/done/<feature>-<task>`
// or a task branch `task/<feature>-<T1>[+<T2>...]`, whose name holds the tasks. A `FROM=<tree>` alone names the tree's last done row at
// or before the run's start.
//
// Where neither is found (a tree with no done row yet), the carry is the task's that held the `FROM=` tree when the run BEGAN, by the
// builder pool's log (`builder-pool.log` in the clone's git directory, `make builder-tree`'s record), and a command with no `FROM=` is no
// carry. Read at the run's end it could be the next task's: a landing's release and the next handout can both fall in the run's last
// second.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use super::super::events::{get, is, or_s, re, t_of, ts, Event, Lines, Raised, Word};
pub(super) use super::super::shared::dir_name;
use super::super::where_time::columns::{Run, Runs};
use super::book::{ran, Attempt, Batch};

static FROM: LazyLock<Regex> = LazyLock::new(|| re(r#"\bFROM=["']?([^\s"']+)"#));
static COMMIT: LazyLock<Regex> = LazyLock::new(|| re(r#"\bCOMMIT=["']?([^\s"']+)"#));
static DONE_REF: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:^|/)done/(\d+|standalone)-([ST]\d+[a-z]?)$"));
static TASKS: LazyLock<Regex> =
    LazyLock::new(|| re(r#"\bland\b[^\n;&|]*?\sT=(?:"([^"]*)"|'([^']*)'|(\S+))"#));

// One tree handed to a task: (when, the tree's directory name, `<feature number> <task> ...`).
pub type Take = (f64, String, String);

// Every handout of every tree's pool log ([`super::held::opens`]), in time order.
#[must_use]
pub fn takes(bases: &[std::path::PathBuf]) -> Vec<Take> {
    takes_in(&super::held::logs(bases))
}

// Every handout of the pool logs `texts` ([`super::held::logs`]), in time order.
#[must_use]
pub fn takes_in(texts: &[String]) -> Vec<Take> {
    let mut out: Vec<Take> = Vec::new();
    for text in texts {
        for v in text
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        {
            let field = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
            let take = (
                ts(&field("utc")).unwrap_or(0.0),
                dir_name(&field("tree")),
                field("detail"),
            );
            // every row that hands the tree to a holder: a tree's first holder is written as its `make`, never as a `take`
            let handed = super::held::opens(&field("event"), &super::held::holder(&take.2).1);
            if handed && !out.contains(&take) {
                out.push(take);
            }
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

// One hand-in's `done` row: (when, the tree's directory name, the commit kept, `<feature number> <task> ...`).
pub type HandIn = (f64, String, String, String);

// Every `done` row of the pool logs `texts` ([`super::held::logs`]) that names a commit, in time order.
#[must_use]
pub fn hand_ins_in(texts: &[String]) -> Vec<HandIn> {
    let mut out: Vec<HandIn> = Vec::new();
    for text in texts {
        for v in text
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        {
            let field = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
            let (at, commit) = (ts(&field("utc")), field("commit"));
            if let (true, false, Ok(at)) = (field("event") == "done", commit.is_empty(), at) {
                out.push((at, dir_name(&field("tree")), commit, field("detail")));
            }
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

// The task a carry's command carried, from the hand-ins `handed` before `t0` (the module's doc): the one its `COMMIT=` names, as a done
// ref, a task branch or a done row's commit, else its `FROM=` tree's last done row; `None` where neither names one.
fn carried_by(command: &str, t0: f64, handed: &[HandIn]) -> Option<String> {
    let arg = |re: &Regex| re.captures(command).ok().flatten().map(|m| m[1].to_owned());
    if let Some(commit) = arg(&COMMIT) {
        if let Ok(Some(m)) = DONE_REF.captures(&commit) {
            return Some(format!("{} {}", &m[1], &m[2]));
        }
        if let Some(detail) = branch_tasks(&commit) {
            return Some(detail);
        }
        let commit = commit.to_ascii_lowercase();
        return handed
            .iter()
            .rfind(|(at, _, sha, _)| *at <= t0 && commit.len() >= 7 && sha.starts_with(&commit))
            .map(|h| h.3.clone());
    }
    let tree = dir_name(&arg(&FROM)?);
    handed
        .iter()
        .rfind(|(at, name, _, _)| *at <= t0 && *name == tree)
        .map(|h| h.3.clone())
}

// The tasks a `COMMIT=` naming a handout's task branch (`task/<feature>-<T1>[+<T2>...]`, whole or under `refs/heads/`) carried, as a
// `done` row's detail reads them (`<feature> T1,T2`; a task of another feature `464:T82`), read by `karo_lane_facts::ref_names::names`; `None` for any
// other name.
fn branch_tasks(commit: &str) -> Option<String> {
    let full = if commit.starts_with("refs/") {
        commit.to_owned()
    } else {
        format!("refs/heads/{commit}")
    };
    let names = karo_lane_facts::ref_names::names(&full);
    let (lead, _) = names.first()?.rsplit_once('-')?;
    let tasks: Vec<String> = names
        .iter()
        .filter_map(|n| n.rsplit_once('-'))
        .map(|(f, t)| {
            if f == lead {
                t.to_owned()
            } else {
                format!("{f}:{t}")
            }
        })
        .collect();
    Some(format!("{lead} {}", tasks.join(",")))
}

// A carry found: its run's id, when it ended, and the pool's detail of what it carried (`451 T309`).
pub type Carry = (String, f64, String);

// Each main session's `make carry` whose task a hand-in's `done` row names, else the holder of its tree when the run began (the
// module's doc).
#[must_use]
#[expect(clippy::implicit_hasher, reason = "the map `read_subagents` makes")]
pub fn carries(
    runs: &Runs,
    commands: &HashMap<Word, Word>,
    (takes, handed): (&[Take], &[HandIn]),
) -> Vec<Carry> {
    let mut out = Vec::new();
    for r in runs
        .runs
        .iter()
        .filter(|r| r.by.is_empty() && ran(r, commands).iter().any(|m| m == "carry"))
    {
        let command = commands.get(&r.id).map_or("", |c| c.as_str());
        let held = || {
            let tree = FROM
                .captures(command)
                .ok()
                .flatten()
                .map(|m| dir_name(&m[1]))?;
            takes
                .iter()
                .rfind(|(at, name, _)| *name == tree && *at <= r.t0)
                .map(|t| t.2.clone())
        };
        if let Some(detail) = carried_by(command, r.t0, handed).or_else(held) {
            out.push((r.id.to_string(), r.t1, detail));
        }
    }
    out
}

// The tasks a landing's command names (`make land ... T="A B"` or `T=A,B`).
fn named(command: &str) -> Vec<String> {
    let Ok(Some(c)) = TASKS.captures(command) else {
        return Vec::new();
    };
    let text = c
        .get(1)
        .or(c.get(2))
        .or(c.get(3))
        .map_or("", |m| m.as_str());
    text.split([' ', ','])
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .collect()
}

// The tree the landing `r`, which wrote no end line, holds: the `clone` of a line of its session's among `lines`, the landings'
// own, begun in its span. Its first step's line is written before its gate begins, so a gate in flight has a tree; empty before.
fn tree_of(r: &Run, lines: &[&Event]) -> String {
    lines
        .iter()
        .filter(|e| or_s(e, "sid") == r.sid)
        .find(|e| ts(&or_s(e, "t0")).is_ok_and(|t| r.t0 <= t && t <= r.t1))
        .map_or_else(String::new, |e| dir_name(&or_s(e, "clone")))
}

// The batches of the lines read (the module's doc): `aside` the set-aside lines, `stream` the calls' (a run's feature is its call's).
//
// # Errors
//
// A line's time the reader cannot read.
#[expect(clippy::implicit_hasher, reason = "the map `read_subagents` makes")]
#[expect(
    clippy::too_many_lines,
    reason = "the batches' one pass, its closures sharing the gate spans (lane-74's fix-up r118)"
)]
pub fn batches<'l>(
    (stream, aside): (impl Into<Lines<'l>>, &[Event]),
    runs: &Runs,
    commands: &HashMap<Word, Word>,
    carried: &[Carry],
) -> Result<Vec<Batch>, Raised> {
    let land = |step: &'static str| {
        aside
            .iter()
            .filter(move |e| is(e, "ev", "Phase") && is(e, "src", "land") && is(e, "step", step))
    };
    let span = |e: &Event, k: &str| ts(&or_s(e, k));
    let mut gates: Vec<(String, f64, f64)> = Vec::new();
    for e in land("gate") {
        gates.push((or_s(e, "feature"), span(e, "t0")?, span(e, "t1")?));
    }
    let gate_in = |feature: &str, t0: f64, t1: f64| -> f64 {
        gates
            .iter()
            .filter(|(f, a, b)| f == feature && t0 <= *a && *b <= t1)
            .map(|(_, a, b)| b - a)
            .sum()
    };
    let spans_in = |feature: &str, t0: f64, t1: f64| -> Vec<(f64, f64)> {
        gates
            .iter()
            .filter(|(f, a, b)| f == feature && t0 <= *a && *b <= t1)
            .map(|(_, a, b)| (*a, *b))
            .collect()
    };
    let mut found: Vec<(String, Vec<String>, Attempt)> = Vec::new();
    for e in land("end") {
        let (feature, t1) = (or_s(e, "feature"), t_of(e)?);
        let t0 = span(e, "t0").unwrap_or(t1);
        let tasks: Vec<String> = get(e, "tasks")
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        let attempt = Attempt {
            t0,
            t1,
            landed: get(e, "landed").as_bool() == Some(true),
            gate: gate_in(&feature, t0, t1),
            open: false,
            gates: spans_in(&feature, t0, t1),
            tree: dir_name(&or_s(e, "clone")),
        };
        found.push((feature, tasks, attempt));
    }
    // a landing's run that wrote no end line: in flight at the window's end, or killed
    let landing: Vec<&Run> = runs
        .runs
        .iter()
        .filter(|r| r.by.is_empty() && ran(r, commands).iter().any(|m| m == "land"))
        .collect();
    let ids: HashSet<Word> = landing.iter().map(|r| r.id).collect();
    let feature_of: HashMap<String, String> = stream
        .into()
        .each()
        .filter(|e| is(e, "ev", "PreToolUse") && ids.contains(&e.word("id")))
        .map(|e| (or_s(&e, "id"), or_s(&e, "feature")))
        .collect();
    let lines: Vec<&Event> = aside
        .iter()
        .filter(|e| is(e, "ev", "Phase") && is(e, "src", "land"))
        .collect();
    for r in landing {
        let feature = feature_of.get(r.id.as_str()).cloned().unwrap_or_default();
        if found
            .iter()
            .any(|(f, _, a)| *f == feature && r.t0 - 1.0 <= a.t0 && a.t0 <= r.t1)
        {
            continue;
        }
        let mut tasks = commands.get(&r.id).map_or_else(Vec::new, |c| named(c));
        if tasks.is_empty() {
            tasks.push(r.task.to_string());
        }
        // in flight with no gate line yet (a line is written at its step's end): its whole span, a GUESS
        let mut held = spans_in(&feature, r.t0, r.t1);
        if held.is_empty() {
            held.push((r.t0, r.t1));
        }
        let attempt = Attempt {
            t0: r.t0,
            t1: r.t1,
            landed: false,
            gate: gate_in(&feature, r.t0, r.t1),
            open: true,
            gates: held,
            tree: tree_of(r, &lines),
        };
        found.push((feature, tasks, attempt));
    }
    found.sort_by(|a, b| a.2.t0.total_cmp(&b.2.t0));
    let mut out: Vec<Batch> = Vec::new();
    for (feature, tasks, attempt) in found {
        match out
            .iter_mut()
            .rfind(|b| b.feature == feature && b.tasks == tasks && b.landed().is_none())
        {
            Some(b) => b.attempts.push(attempt),
            None => out.push(Batch {
                feature,
                tasks,
                attempts: vec![attempt],
                carried: Vec::new(),
            }),
        }
    }
    // each carry's end, by each (feature number, task) its holder names, in the carries' order
    let mut carry_of: HashMap<(String, String), Vec<f64>> = HashMap::new();
    for (_, at, detail) in carried {
        let (f, held) = super::held::holder(detail);
        let number = f.split('-').next().unwrap_or_default();
        for h in held {
            let key = (number.to_owned(), h);
            carry_of.entry(key).or_default().push(*at);
        }
    }
    for b in &mut out {
        let end = b.attempts.last().map_or(0.0, |a| a.t1);
        for task in &b.tasks {
            // a task of another feature, listed `<number>:T<n>`, is carried under its own feature
            let (number, id) = super::super::shared::split_own(task)
                .unwrap_or((b.feature.split('-').next().unwrap_or_default(), task));
            // the task's FIRST carry before the landing: a second (a repair's) is the batch's own. A bundle's carry is each of its
            // tasks', so the holder's detail is read by `held::holder`
            let own = carry_of.get(&(number.to_owned(), id.to_owned()));
            let first = own.and_then(|c| c.iter().find(|at| **at <= end));
            if let Some(at) = first {
                b.carried.push((task.clone(), *at));
            }
        }
    }
    Ok(out)
}

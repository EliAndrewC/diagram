// `make spent TASK="<feature> <task>"`: what a conversion cost, as the tables its close-out's figures step records - each builder's
// tokens, then the close-out's dispatches by agent type, then the minutes any of them was at work.
//
// The step's agent used to find these transcripts itself, by a `grep` of every one whole, which took most of its minutes. A task
// stands at its transcript's start, so this reads each file only that far, and whole only where the task matches. No file is passed over
// by its age: a task briefed twice has a builder from before the brief its close-out is given.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_trials::measure::subagent_cache::commas;
use serde_json::Value;

use super::super::model_trial::{fold_usage, records_of};
use super::super::prompt_head::said;
use super::super::task_time::book::lane::union;

// The longest silence between two records of a transcript that counts as work, in seconds: the longest a foreground command runs. A
// longer one is a run that stood waiting. GUESS.
// PROCESS: `GATE_TIME_ATTRIBUTED.clock_read`
const AT_WORK: f64 = 600.0;

const COLUMNS: &str = "calls | in | cached | out | total |\n";

pub fn tables(projects: &Path, feature: &str, task: &str) -> String {
    let mut builders: Vec<(String, [i64; 5])> = Vec::new();
    let mut stages: BTreeMap<String, (i64, [i64; 5])> = BTreeMap::new();
    let mut worked = Vec::new();
    for path in transcripts(projects) {
        let text = karo_base::harness::first_task(said(&path));
        let Some(part) = part_of(&text, feature, task) else {
            continue;
        };
        let records = records_of(&path);
        let cost = cost_of(&records);
        worked.extend(at_work(&records));
        match part {
            Part::Builder(note) => builders.push((format!("{}{note}", path.display()), cost)),
            Part::Stage(stood_in) => {
                let (n, sum) = stages
                    .entry(stood_in.unwrap_or_else(|| type_of(&path)))
                    .or_default();
                *n += 1;
                add(sum, cost);
            }
        }
    }
    let (mut built, mut closed, mut dispatches) = ([0; 5], [0; 5], 0);
    let mut out = format!("| builder | {COLUMNS}|---|---|---|---|---|---|\n");
    for (name, cost) in &builders {
        let _ = writeln!(out, "| {name} |{}", cells(cost));
        add(&mut built, *cost);
    }
    let _ = write!(
        out,
        "\n| agent type | n | {COLUMNS}|---|---|---|---|---|---|---|\n"
    );
    let mut rows: Vec<_> = stages.into_iter().collect();
    rows.sort_by_key(|(_, (_, cost))| -cost[4]);
    for (name, (n, cost)) in rows {
        let _ = writeln!(out, "| {name} | {n} |{}", cells(&cost));
        add(&mut closed, cost);
        dispatches += n;
    }
    let _ = writeln!(out, "| total | {dispatches} |{}", cells(&closed));
    add(&mut built, closed);
    let _ = writeln!(
        out,
        "\nBuilder plus close-out dispatches = {} tokens in {} calls.\nWorking minutes = {:.1}: one or more of them at work, a silence over 10 min left out.",
        commas(built[4]),
        commas(built[0]),
        union(worked) / 60.0
    );
    out
}

enum Part {
    // what is said of it after its path
    Builder(&'static str),
    // the type a general-purpose agent stood in for, where one did
    Stage(Option<String>),
}

fn part_of(text: &str, feature: &str, task: &str) -> Option<Part> {
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let (first, second) = (lines.next()?, lines.next().unwrap_or(""));
    let closes = format!("CLOSE-OUT {feature} {task} ");
    if first.starts_with(&closes) {
        return Some(Part::Stage(None));
    }
    if second.starts_with(&closes) {
        let read = first.strip_prefix("Read .claude/agents/")?;
        let kind = read.split(".md").next().unwrap_or(read);
        return Some(Part::Stage(Some(format!(
            "{kind} (general-purpose fallback, 485 T145)"
        ))));
    }
    if first.starts_with(&format!("BUILDER-BRIEF {feature} {task} ")) {
        return Some(Part::Builder(""));
    }
    // a fix round's brief opens with a task of its own; the source notes it is told to read are the conversion's
    let notes = format!("/karo-handoffs/{feature}-{task}-sources.md) first");
    (first.starts_with("BUILDER-BRIEF ") && text.contains(&notes))
        .then_some(Part::Builder(" (fix round)"))
}

// Every transcript under the checkout's project directories: the sessions', their agents' and their workflows' agents'.
fn transcripts(projects: &Path) -> Vec<PathBuf> {
    let entries = |dir: &Path| {
        let read = std::fs::read_dir(dir).into_iter().flatten().flatten();
        read.map(|e| e.path()).collect::<Vec<_>>()
    };
    let mut found = Vec::new();
    let mut left = entries(projects);
    left.retain(|p| {
        p.file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("-karo"))
    });
    while let Some(path) = left.pop() {
        if path.extension().is_some_and(|e| e == "jsonl") {
            found.push(path);
        } else if path.extension().is_none() {
            left.extend(entries(&path));
        }
    }
    found.sort();
    found
}

fn type_of(transcript: &Path) -> String {
    let meta = std::fs::read(transcript.with_extension("meta.json")).unwrap_or_default();
    let meta: Value = serde_json::from_slice(&meta).unwrap_or_default();
    meta["agentType"].as_str().unwrap_or("unknown").to_owned()
}

// The spans one transcript's agent was at work in, in epoch seconds: from each timed record to the next, but for a silence over
// `AT_WORK`.
fn at_work(records: &[Value]) -> Vec<(f64, f64)> {
    let time = |r: &Value| r["timestamp"].as_str().and_then(karo_os::iso::parse);
    let mut times: Vec<f64> = records.iter().filter_map(time).collect();
    times.sort_by(f64::total_cmp);
    let spans = times.windows(2).map(|w| (w[0], w[1]));
    spans.filter(|(a, b)| b - a <= AT_WORK).collect()
}

fn cost_of(records: &[Value]) -> [i64; 5] {
    let folded = fold_usage(records);
    let [calls, fresh, cached, output] =
        ["turns", "fresh", "cached", "output"].map(|k| folded[k].as_i64().unwrap_or(0));
    [calls, fresh, cached, output, fresh + cached + output]
}

fn add(sum: &mut [i64; 5], cost: [i64; 5]) {
    for (s, c) in sum.iter_mut().zip(cost) {
        *s += c;
    }
}

fn cells(cost: &[i64; 5]) -> String {
    cost.iter().map(|n| format!(" {} |", commas(*n))).collect()
}

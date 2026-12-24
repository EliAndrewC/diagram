// `make spent TASK="<feature> <task>"`: what a conversion cost, as the tables its close-out's figures step records - each builder's
// tokens, then the close-out's dispatches by agent type.
//
// The step's agent used to find these transcripts itself, by a `grep` of every one whole, which took most of its minutes. A task
// stands at its transcript's start, so this reads each file only that far, and whole only where the task matches. No file is passed over
// by its age: a task briefed twice has a builder from before the brief its close-out is given.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_trials::measure::subagent_cache::commas;
use serde_json::Value;

use super::super::model_trial::{fold_usage, records_of};
use super::super::prompt_head::said;

const COLUMNS: &str = "calls | in | cached | out | total |\n";

pub fn tables(projects: &Path, feature: &str, task: &str) -> String {
    let mut builders: Vec<(String, [i64; 5])> = Vec::new();
    let mut stages: BTreeMap<String, (i64, [i64; 5])> = BTreeMap::new();
    for path in transcripts(projects) {
        let text = l7r_base::harness::first_task(said(&path));
        let Some(part) = part_of(&text, feature, task) else {
            continue;
        };
        let cost = cost_of(&path);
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
        "\nBuilder plus close-out dispatches = {} tokens in {} calls.",
        commas(built[4]),
        commas(built[0])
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
    let notes = format!("/l7r-handoffs/{feature}-{task}-sources.md) first");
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
            .is_some_and(|n| n.to_string_lossy().starts_with("-diagram"))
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

fn cost_of(transcript: &Path) -> [i64; 5] {
    let folded = fold_usage(&records_of(transcript));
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

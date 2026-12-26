// PROCESS: STATIC_RUNS_PER_TASK.whole_task_counted
// A bundle of small tasks started as one, for tasks so small that they are worked together. `make task-start T=a,b,c` (commas or spaces, as
// `make land` takes them) marks the bundle: every member's refusal is asked before anything is written, then the mark names the bundle's
// first task as `task` and every member as `tasks`. The first task is the one that every reader of the mark reads, so the event log files
// the bundle's lines under it, the static-runs guard counts its runs once and the plan-round tripwire its rounds once. Each member's start
// is logged, the first task's last, so it is the task in force (`filed::in_force`) and every member counts as started for a landing beside
// the mark.
//
// A phase task is never a bundle's member: its stage's old code is held for it alone ([`crate::phase_sources`]), and nothing in the record
// says how one hold would serve several stages. It is refused, named, and started by itself.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use l7r_os::plan_text::task_sections;
use l7r_records::features::py_path;
use l7r_text::pyjson::dumps;
use serde_json::json;

use super::{perf_first, task_block, Holds};
use crate::re;
use crate::tick::Raise;
use crate::{common_text, now_secs, read_strict, utc_text};
use l7r_records::features::task_view::own_text;

// The tasks `T=` names: split at commas and spaces, each once, in their order.
pub fn members(words: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in words.split([',', ' ', '\t']).filter(|t| !t.is_empty()) {
        if !out.iter().any(|o| o == t) {
            out.push(t.to_owned());
        }
    }
    out
}

// The mark, the feature named and each start logged, for one task or a bundle (`tasks[0]` its first). Returns the tree's top, where the
// phase hold is written. A single task's mark has no `tasks`.
pub fn mark(common: &Path, d: &Path, name: &str, tasks: &[&str]) -> Raise<PathBuf> {
    let lead = tasks.first().copied().unwrap_or_default();
    let value = if tasks.len() > 1 {
        json!({"feature": name, "task": lead, "tasks": tasks})
    } else {
        json!({"feature": name, "task": lead})
    };
    // the task's own mark, in the tree that started it, so no start moves another task's or another worktree's; the tree it stands in and
    // its path there, open or closed
    let (top, home) = l7r_records::features::lookup::place_of(d);
    let utc = utc_text(now_secs());
    l7r_records::features::marks::write(common, &top, value, &utc)?;
    // the feature is named where `active_task` reads it, because a mark naming another feature than `.tooling/feature.json` is ignored, and
    // the task's work would be charged to the feature still named there
    let pointer = json!({"feature_directory": home});
    l7r_os::tooling_home::point(&top, &format!("{}\n", dumps(&pointer, Some(2), true)))
        .map_err(|e| format!("{}'s feature.json: {e}", top.display()))?;
    // when each started, for the report's per-task split, the bundle's first task last; each row names its tree, so that a reader asking
    // for this tree's task in force reads only its own
    let starts = common.join(l7r_records::features::marks::STARTS);
    let mut rows = String::new();
    let tree = top.to_string_lossy();
    for t in tasks.iter().skip(1).chain(tasks.first()) {
        let row = dumps(
            &json!({"feature": name, "task": t, "utc": utc, "tree": tree}),
            None,
            true,
        );
        let _ = writeln!(rows, "{row}");
    }
    std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(&starts)
        .and_then(|mut f| f.write_all(rows.as_bytes()))
        .map_err(|e| format!("{}: {e}", starts.display()))?;
    Ok(top)
}

// The bundle started, or why it was not: every member's refusal together, nothing written while any stands.
pub fn start(
    cwd: &Path,
    tree: &Path,
    feature: &str,
    tasks: &[String],
    holds: Holds,
    out: &mut String,
) -> Raise<Option<String>> {
    // a parked stage is named by its task's `phase:` line, so its task is a phase task, refused below with the rest
    let (hold_ok, perf_later, _) = holds;
    let root = crate::toplevel_or_dot(cwd)?;
    let Some(d) = l7r_gate_plan::plan::resolve_feature(feature, &root) else {
        return Ok(Some(format!("task-start: no single feature {feature}\n")));
    };
    let d = py_path(&d.to_string_lossy());
    let read = |f: &str| -> Raise<String> {
        let p = d.join(f);
        if p.is_file() {
            read_strict(&p)
        } else {
            Ok(String::new())
        }
    };
    read("tasks.md")?;
    // the whole plan, a rolled-over part's sections too
    read("plan.md")?;
    let plan = l7r_records::features::archive::plan_parts::full(&d);
    let text = l7r_records::features::tasks::open_text(&d)?;
    let sections = task_sections(&plan);
    let name = d
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let number = name.split('-').next().unwrap_or(&name).to_owned();
    let common = PathBuf::from(common_text(cwd)?);
    let mut why: Vec<String> = Vec::new();
    for t in tasks {
        let open = re(&format!(r"(?m)^- \[ \] {}\b", fancy_regex::escape(t)));
        if !open.is_match(&text).unwrap_or(false) {
            why.push(format!("{t} is not an open task of {name}/tasks.md"));
            continue;
        }
        let block = format!("{}{}", task_block(&text, t), own_text(&d, t));
        let (phase, _) = crate::phase_sources::phase_of(&block);
        if !phase.is_empty() {
            why.push(format!("{t} is a phase task (phase: {phase}): its stage's old code is held for it alone - start it by itself, make task-start F={number} T={t}"));
            continue;
        }
        let held =
            crate::plan_hold::refusal(tree, &d, t, sections.get(t).map(String::as_str), hold_ok)?;
        if !held.is_empty() && !why.contains(&held) {
            why.push(held);
        }
    }
    let list = tasks.join(",");
    if !why.is_empty() {
        return Ok(Some(format!(
            "task-start: refused - the bundle T={list} was not started, nothing written (451 T141):\n  {}\n",
            why.join("\n  ")
        )));
    }
    // the scheduling policy's class pick is asked of each member, so that no task passes by being bundled with a class task; a bundle
    // holding the pick starts with it
    if let Some(refused) = perf_first((&common, &root), &name, tasks, perf_later) {
        return Ok(Some(refused));
    }
    let refs: Vec<&str> = tasks.iter().map(String::as_str).collect();
    let top = mark(&common, &d, &name, &refs)?;
    let shown = refs.join(", ");
    let _ = writeln!(out, "task-start: {name} {shown} is the active bundle (451 T141) - one plan section, `### {shown} (bundle)` and `### {shown} Approach (checklist part A)`, each item answered per task where they differ; decide it once (make decide F={number} T={list}), close it once (make closing-checks T={list} F={number}), land it once (make land F={number} T={list})");
    // no member is a phase task: the hold any earlier task left is cleared, as any other task's start clears it
    crate::phase_sources::record(&top, &name, &tasks[0], "")?;
    Ok(None)
}

#[cfg(test)]
mod tests;

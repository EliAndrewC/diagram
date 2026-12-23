// `l7r-gate task-unstart <feature> <task>` - `make task-unstart F= T=`: the undo of `make task-start`. Without it a task started by mistake
// in a tree holds every landing that carries its edits, until somebody moves its mark file by hand.
//
// It removes this tree's mark of the task (`task-marks/<feature>/<task>/<tree key>.json`, one a tree, so another tree's mark of the same
// task stays; or the main worktree's `active-task`, [`marks::LEGACY`], the older form that held one mark for the whole repository, where
// that names it). It appends to `task-starts.jsonl` one
// `unstart` row for each task the mark names, `{"unstart": {"feature", "task"}, "tree", "utc"}`. Every reader of that file then reads every
// earlier start of that task in that tree as no start (`l7r_records::features::marks::live_starts`, the one filter), so a task started
// twice here and unstarted once reads as not started, as it has no mark. The row names its feature and task under `unstart` and never at
// its top: a reader that does not use the filter then reads it as no task's row, not as a second start.
//
// A mark of a tree that no longer exists (a pool tree dropped, a worktree removed: `marks::gone`) is removed from any tree, since nothing
// can be run in its own; its `unstart` row names the tree the mark named.
//
// Refused: a mark another tree wrote (run it there: the command is printed), a task with no mark, and a bundle's member that is not its
// first task, since the bundle's one mark is its first task's, and unstarting that unstarts every member. A phase task's hold on its
// stage's old code (`phase-sources.json`) goes with its start. `.tooling/feature.json` stays: it names the tree's feature, which the next
// start writes again.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::pyjson::dumps;
use l7r_records::features::{marks, py_path};
use serde_json::{json, Value};

use crate::tick::Raise;
use crate::{common_text, now_secs, raised, reply, utc_text, Reply};

const USAGE: &str = "usage: make task-unstart F=<feature> T=<task>\n";

// The start undone: what was printed, or the refusal.
fn unstart(cwd: &Path, feature: &str, task: &str) -> Raise<Result<String, String>> {
    let root = crate::toplevel_or_dot(cwd)?;
    let Some(d) = l7r_gate_plan::plan::resolve_feature(feature, &root) else {
        return Ok(Err(format!("task-unstart: no single feature {feature}\n")));
    };
    let d = py_path(&d.to_string_lossy());
    let name = d
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let number = name.split('-').next().unwrap_or(&name);
    let common = PathBuf::from(common_text(cwd)?);
    let all = marks::all(&common);
    let ours = |m: &&Value| m["feature"].as_str() == Some(name.as_str());
    // this tree's mark of the task first: a task started in two trees has a mark in each
    let here =
        |m: &&Value| marks::same_tree(Path::new(m["tree"].as_str().unwrap_or_default()), &root);
    let exact = |m: &&Value| m["task"].as_str() == Some(task);
    let found = all.iter().filter(ours).filter(exact).find(here);
    // else a mark of a tree that no longer exists, any tree's to remove, before a live tree's, which is refused
    let gone = |m: &&Value| marks::gone(&common, m);
    let found = found.or_else(|| all.iter().filter(ours).filter(exact).find(gone));
    let Some(mark) = found.or_else(|| all.iter().filter(ours).find(exact)) else {
        let bundle = all
            .iter()
            .filter(ours)
            .find(|m| marks::tasks_of(m).iter().any(|t| t == task));
        return Ok(Err(match bundle {
            Some(b) => {
                let lead = b["task"].as_str().unwrap_or_default();
                format!("task-unstart: refused - {task} is a member of the bundle started under {lead}, whose one mark is {lead}'s (451 T141): make task-unstart F={number} T={lead} unstarts the bundle\n")
            }
            None => format!("task-unstart: refused - {name} {task} has no start mark in any tree: nothing to unstart (make open-features lists what is started)\n"),
        }));
    };
    let tree = mark["tree"].as_str().unwrap_or_default();
    if !marks::same_tree(Path::new(tree), &root) && !marks::gone(&common, mark) {
        return Ok(Err(format!("task-unstart: refused - {name} {task} was started in {tree}, not in this tree ({}): its mark is that tree's to remove - make -C {tree} task-unstart F={number} T={task}\n", root.display())));
    }
    // the mark's own tree's file of the task (this tree's, or a gone tree's), else `active-task`, which `marks::all` reads as the main
    // worktree's
    let file = marks::own_file(&common, &name, task, Path::new(tree))
        .unwrap_or_else(|| common.join(marks::LEGACY));
    std::fs::remove_file(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let utc = utc_text(now_secs());
    let members = marks::tasks_of(mark);
    let mut rows = String::new();
    for t in &members {
        let row = json!({"unstart": {"feature": name, "task": t}, "tree": tree, "utc": utc});
        let _ = writeln!(rows, "{}", dumps(&row, None, true));
    }
    let starts = common.join(marks::STARTS);
    std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(&starts)
        .and_then(|mut f| f.write_all(rows.as_bytes()))
        .map_err(|e| format!("{}: {e}", starts.display()))?;
    // a phase task's hold on its stage's old code goes with its start
    let state = crate::phase_sources::state_path(&root)?;
    let held: Value = std::fs::read_to_string(&state)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null);
    let lifted =
        held["feature"].as_str() == Some(name.as_str()) && held["task"].as_str() == Some(task);
    let said = if lifted {
        let _ = std::fs::remove_file(&state);
        "; its hold on its stage's old code is lifted"
    } else {
        ""
    };
    Ok(Ok(format!("task-unstart: {name} {} is no longer started in {tree} - its mark removed ({}), an unstart row in {}{said}\n", members.join(", "), file.display(), starts.display())))
}

// `l7r-gate task-unstart <feature> <task>` from `cwd`.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    let [feature, task] = args else {
        return reply(String::new(), USAGE.to_owned(), 2);
    };
    match unstart(cwd, feature, task) {
        Ok(Ok(out)) => reply(out, String::new(), 0),
        Ok(Err(refused)) => reply(String::new(), refused, 2),
        Err(raise) => raised("task-unstart", String::new(), "", &raise),
    }
}

#[cfg(test)]
mod tests;

// The feature report a closing tick asks for, written by the tools. A tick of a feature's last open boxes runs the closing check,
// which refuses while the feature has no `report.md`; that refusal would stop the hand-in until its builder wrote the report by
// hand. So where the tasks about to be ticked are the feature's last open boxes ([`last_boxes`]) and its spec directory holds no
// `report.md`, the report is written first, as `make feature-report F= WRITE=1` writes it ([`write`]):
// - by the hand-in whose tick closes the feature (`hand_in/own_tick.rs`), into the tree before its ticks, so that its one commit
//   holds the work, the ticks and the report together;
// - by `make builder-done ALREADY_BUILT=` before it ticks a feature's last boxes (`hand_in/already_built.rs`), whether or not a
//   report stands;
// - by `make tick`, before the tick (`land_filing`'s `file_staged/tick.rs`);
// - by `make task-move`, where the task it takes away was the last ([`finish`]), which closes the feature too.
//
// The GM's review box is no task here: whatever box of his stands, the last task done writes the report.
//
// A report that cannot be written is said, and refuses the hand-in, or for a moot repair the tick alone.

use std::path::Path;

use l7r_records::features::archive::stage_paths;
use l7r_records::features::lookup::{is_home_dir, place_of};
use l7r_records::features::{
    gm_box_open, gm_boxes_ticked, gm_rows, only_gm_open, shelf, state, task_view,
};

use crate::task_withdraw::last_boxes;
use crate::tick;
use crate::{read_strict, write_file};

// What writes a feature's report into a tree: `(tree, feature)`, its refusal said ([`write`] in production, its `home` given; a test's stand-in).
pub type Writer<'a> = &'a dyn Fn(&Path, &str) -> Result<(), String>;

// `make feature-report F=<feature> WRITE=1` run in process over `tree`, its review passes priced from the transcripts under `home`.
//
// # Errors
// The report's refusal, as it said it.
pub fn write(tree: &Path, feature: &str, home: &str) -> Result<(), String> {
    use l7r_gate_measure_where::measure::feature_report;
    let args: Vec<String> = [feature, "--write", "--root", &tree.to_string_lossy()]
        .iter()
        .map(|a| (*a).to_owned())
        .collect();
    let env = l7r_gate_review_ledger::reviews::ledger_passes::Env::in_tree(tree, home);
    let r = feature_report::cli(&args, &env);
    (r.code == 0).then_some(()).ok_or(r.stderr)
}

// The report of `feature` written into `tree` by `write` where `tasks` are its last open boxes and its spec directory holds no
// `report.md`: true where it was written, false where none was owed.
//
// # Errors
// The writer's refusal.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.hand_in_writes_report
pub fn written(
    tree: &Path,
    feature: &str,
    tasks: &[String],
    write: Writer,
) -> Result<bool, String> {
    let owed = !tasks.is_empty()
        && last_boxes(tree, feature, tasks)
        && tick::spec_dir(&tick::repo_root(tree), feature)
            .is_some_and(|d| !d.join("report.md").is_file());
    if owed {
        write(tree, feature)?;
    }
    Ok(owed)
}

// Why the feature at `dir` of the repository `root` stands open with no task open and no row waiting on the GM: what its close check says, none
// where the feature is closed, has a task, or waits for him. It is what the session is told, since no task of the feature is left to say it.
//
// # Errors
// The feature's tasks or its close check cannot be read.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.unclosed_said
pub fn unclosed(root: &Path, dir: &Path) -> Result<Vec<String>, String> {
    if is_home_dir(dir) || !only_gm_open(&task_view::open_tasks(dir)) || gm_rows(dir)? > 0 {
        return Ok(Vec::new());
    }
    Ok(tick::closes_in(root, root, dir)?.reasons)
}

// The feature at `dir` of the repository `root` closed where a move took its last open task away: its report written by `write`, the closing
// check asked, what a task can hold filed, the GM's box ticked, its folder moved, all staged. What it says, "" where a task is still open. A close that is refused leaves the feature open, which is said with what it owes.
//
// # Errors
// A file of the feature cannot be read or written, or its folder cannot be moved.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.last_task_moved_away
pub fn finish(root: &Path, dir: &Path, write: Writer) -> Result<String, String> {
    let open = task_view::open_tasks(dir);
    let task_open = open
        .lines()
        .any(|l| l.starts_with("- [ ] ") && !gm_box_open(l));
    if is_home_dir(dir) || task_open {
        return Ok(String::new());
    }
    let name = l7r_gate_core::spec_dir::name(dir);
    let number = crate::task_add::task_move::number(dir);
    // with none of its tasks done, whether the feature is over is not for a tool to say
    if state(dir)? == "filed" {
        return Ok(format!("task-move: {name} has no task left and none done, so it stays open: close it by its spec's status line (Withdrawn, Superseded by) or file its next task\n"));
    }
    let stays = |why: &str| {
        format!("task-move: {name} has no open task left and STAYS OPEN, owing: {why} - pay it, then make open-features SETTLE=1\n")
    };
    if !dir.join("report.md").is_file() {
        if let Err(why) = write(root, &number) {
            return Ok(stays(&format!(
                "its report, which could not be written: {}",
                why.trim_end()
            )));
        }
    }
    stage_paths(dir, &["report.md", "report"])?;
    if gm_rows(dir)? > 0 {
        return Ok(format!(
            "task-move: {name} has no open task left; it closes when the GM has reviewed its rows\n"
        ));
    }
    let close = tick::closes_in(root, root, dir)?;
    if !close.reasons.is_empty() {
        return Ok(stays(&close.reasons.join("; ")));
    }
    let held = close.hold(dir)?;
    let tasks = dir.join("tasks.md");
    if gm_box_open(&open) {
        let text = read_strict(&tasks)?;
        write_file(&tasks, gm_boxes_ticked(&text).as_bytes())?;
        stage_paths(dir, &["tasks.md"])?;
    }
    let mut said: Vec<String> = held.into_iter().collect();
    said.extend(shelf::settle(
        root,
        [format!("{}/tasks.md", place_of(dir).1).as_str()],
    )?);
    said.push(format!("{name} closed: its last open task moved away"));
    Ok(said.iter().map(|s| format!("task-move: {s}\n")).collect())
}

#[cfg(test)]
mod tests;

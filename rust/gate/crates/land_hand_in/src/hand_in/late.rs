// PROCESS: SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open
// A late note the builder's tree held is handed in unmarked. `make task-add FOLD_INTO=T<n>` marks a note late where T<n> was in
// flight when it was filed (`l7r_gate_plan::plan::folded::LATE`), and the tick of T<n> keeps each late note open as a box of its
// own. That is right where the builder never saw the note, and wrong where its own tree held it: `make plan-section` printed it
// beside the task's section, so the builder built it. So before the hand-in's first pass, each late note under a handed task whose
// finding the tree's own tasks.md held when its work was first put aside (the first scratch commit, `Hand::held`) loses its mark in
// the tree, and the tick archives it with its task. A note the tree did not hold keeps its mark.
//
// It is never a later scratch commit that is read: a resume whose base moved, and a lost swap's carry, each commit the work again
// on a base whose late notes the builder never saw.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_plan::plan::folded;
use l7r_records::features::archive::tasks_parts;
use l7r_records::features::task_view;

use super::{io, must, Hand};

// The marks cut from the tasks.md of `hand`'s feature in its tree; what the hand-in says of it, one line a task whose notes lost
// their mark, "" where none did (no spec directory, no tasks.md, or none the first scratch commit holds).
pub(super) fn seen(hand: &Hand) -> Result<String, String> {
    let Some((dir, paths, held)) = read(hand) else {
        return Ok(String::new());
    };
    let mut said = String::new();
    // tasks.md and each rolled-over part it lists: a task's notes are unmarked in the file holding its block
    for path in paths {
        let now = std::fs::read_to_string(&path).unwrap_or_default();
        let mut text = now.clone();
        for task in hand.f.tasks() {
            text = unmarked(&mut said, &text, task, &held);
        }
        written(&path, &now, &text)?;
    }
    // and in the handed task's own file, where it is one
    for task in hand.f.tasks() {
        let own = task_view::file_of(&dir, task).filter(|(_, open)| *open);
        let Some((path, _)) = own else {
            continue;
        };
        let now = io(std::fs::read_to_string(&path))?;
        let text = folded::in_file(&now, task, |notes| unmarked(&mut said, notes, task, &held))?;
        written(&path, &now, &text)?;
    }
    Ok(said)
}

// `path`, which held `now`, written as `text` where that is another.
fn written(path: &Path, now: &str, text: &str) -> Result<(), String> {
    if text == now {
        return Ok(());
    }
    io(std::fs::write(path, text))
}

// `text`, the open tasks of one file, with the late notes under `task` that `held`, the first scratch commit's tasks, has unmarked; what
// is said of them goes into `said`.
fn unmarked(said: &mut String, text: &str, task: &str, held: &str) -> String {
    let findings = folded::findings(held, task);
    let cut: Vec<&str> = folded::late(text, task)
        .into_iter()
        .map(|l| l.finding)
        .filter(|f| findings.contains(f))
        .collect();
    if !cut.is_empty() {
        let _ = writeln!(
            said,
            "hand-in: {task}'s late note(s) this tree held handed in unmarked - its builder had them beside its section, so the tick archives them with {task} (477 T42): {}",
            cut.join("; ")
        );
    }
    folded::unmarked(text, task, &findings)
}

// The directory of `hand`'s feature in its tree, the files of its list (tasks.md and its rolled-over parts) and its whole open tasks in
// the first scratch commit; none where the tree holds no spec directory of the feature.
fn read(hand: &Hand) -> Option<(PathBuf, Vec<PathBuf>, String)> {
    let dir = l7r_gate_task_base::place::spec_dir(&hand.tree, hand.f.feature())?;
    let name = super::super::name_of(&dir);
    // where the commit holds the feature, whichever layout of `specs/` it has
    let home = l7r_gate_core::spec_dir::rel_at(&hand.tree, &hand.held, &name);
    let shown = |rel: &str| {
        must(
            &hand.tree,
            &["show", &format!("{}:{home}/{rel}", hand.held)],
        )
        .ok()
    };
    let held = task_view::open_tasks_at(&shown, &hand.tree, &hand.held, &home);
    let files = tasks_parts::files(&dir);
    Some((dir, files, held))
}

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

use super::{io, must, Hand};

// The marks cut from the tasks.md of `hand`'s feature in its tree; what the hand-in says of it, one line a task whose notes lost
// their mark, "" where none did (no spec directory, no tasks.md, or none the first scratch commit holds).
pub(super) fn seen(hand: &Hand) -> Result<String, String> {
    let Some((paths, held)) = read(hand) else {
        return Ok(String::new());
    };
    let mut said = String::new();
    // tasks.md and each rolled-over part it lists: a task's notes are unmarked in the file holding its block
    for path in paths {
        let now = std::fs::read_to_string(&path).unwrap_or_default();
        said += &unmarked(hand, &path, &now, &held)?;
    }
    Ok(said)
}

// [`seen`] over one file of the open tasks, `path` holding `now`, the first scratch commit's tasks `held`.
fn unmarked(hand: &Hand, path: &Path, now: &str, held: &str) -> Result<String, String> {
    let mut text = now.to_owned();
    let mut said = String::new();
    for task in hand.f.tasks() {
        let findings = folded::findings(held, task);
        let cut: Vec<&str> = folded::late(&text, task)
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
        text = folded::unmarked(&text, task, &findings);
    }
    if text != now {
        io(std::fs::write(path, text))?;
    }
    Ok(said)
}

// The open tasks' files of `hand`'s feature in its tree (tasks.md and its rolled-over parts) and its whole open tasks in the first
// scratch commit; none where the tree holds no spec directory of the feature, or either cannot be read.
fn read(hand: &Hand) -> Option<(Vec<PathBuf>, String)> {
    let dir = l7r_gate_task_base::place::spec_dir(&hand.tree, hand.f.feature())?;
    std::fs::read_to_string(dir.join("tasks.md")).ok()?;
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
    shown("tasks.md")?;
    let held = tasks_parts::full_with(&shown);
    Some((tasks_parts::files(&dir), held))
}

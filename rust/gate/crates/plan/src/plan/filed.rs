// WHETHER AN OPEN TASK'S OWN FILE STILL SAYS WHAT ITS FILING WROTE. A program that files a task writes its finding there with no template
// (promotion's runner, the watchdog), as did the move of the old tasks, so text that is no template is not yet work: 86 of the 114
// standalone tasks that held such text on 2026-12-28 held what they were filed with (S2094). THE ONE QUESTION ([`unworked`]) of every
// reader that asks whether a task's section is still nobody's work: the withdrawal, `make decide`, the tick and the hand-in (S2576).

use std::path::Path;

use karo_gate_core::cohort::git;
use karo_records::features::{lookup, task_file, task_view};

use super::template::without_stub;

// Whether nobody has worked on `task`'s plan section in the feature directory `d`: `plan`, the open plan's text, holds its unfilled stub
// alone or no section of it, or its own file still says what its filing wrote ([`unchanged`]).
// PROCESS: PLAN_LINTED_BEFORE_REVIEW.built_here_stands
#[must_use]
pub fn unworked(d: &Path, plan: &str, task: &str) -> bool {
    without_stub(plan, task).is_ok() || unchanged(d, task)
}

// Whether the text of `task`'s open file in the feature directory `d` is that of the commit that filed it,
// the header and the folded notes aside. False where it has no such file, or no commit holds it yet.
// PROCESS: TASK_IS_ITS_OWN_FILE.line_not_read
#[must_use]
pub fn unchanged(d: &Path, task: &str) -> bool {
    let files = task_view::of_dir(d);
    let Some(file) = task_view::holding(&files, task).filter(|f| f.open) else {
        return false;
    };
    let root = lookup::place_of(d).0;
    let said = |args: &[&str]| git(&root, args).1;
    let added = said(&[
        "log",
        "--format=%H",
        "--diff-filter=A",
        "--",
        file.path.as_str(),
    ]);
    // the oldest: a task closed and opened again is added a second time
    let Some(sha) = added.lines().last() else {
        return false;
    };
    let then = said(&["show", &format!("{sha}:{}", file.path)]);
    let own = |text: &str| {
        let text = task_file::split(text).ok()?.1.trim_start_matches('\n');
        Some(task_view::notes_of(text).1.trim().to_owned())
    };
    let now = std::fs::read_to_string(task_view::on_disk(d, file)).unwrap_or_default();
    own(&now).is_some_and(|now| own(&then) == Some(now))
}

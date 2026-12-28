// WHETHER AN OPEN TASK'S OWN FILE STILL SAYS WHAT ITS FILING WROTE. A program that files a task writes its finding there with no template
// (promotion's runner, the watchdog), as did the move of the old tasks, so text that is no template is not yet work: 86 of the 114
// standalone tasks that held such text on 2026-12-28 held what they were filed with (S2094).

use std::path::Path;

use l7r_records::features::{task_file, task_view};

use crate::git;

// Whether the text of `task`'s open file in the feature directory `d` of the repository at `root` is that of the commit that filed it,
// the header and the folded notes aside. False where it has no such file, or no commit holds it yet.
// PROCESS: TASK_IS_ITS_OWN_FILE.line_not_read
pub(super) fn unchanged(root: &Path, d: &Path, task: &str) -> bool {
    let files = task_view::of_dir(d);
    let Some(file) = task_view::holding(&files, task).filter(|f| f.open) else {
        return false;
    };
    let said = |args: &[&str]| String::from_utf8_lossy(&git(root, args).1).into_owned();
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

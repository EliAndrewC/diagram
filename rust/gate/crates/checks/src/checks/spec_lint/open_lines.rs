// Check 14: an open task on a line of `tasks.md`, or its section in `plan.md` or a part of it. Every reader leaves both out
// (`tasks::listed_in` and `task_view::apart` of `karo_records::features`), so the task would be work nobody knows is open, and the section
// words that no builder and no review is shown.
// PROCESS: TASK_IS_ITS_OWN_FILE.line_not_read

use std::path::Path;

use karo_records::features::archive::plan_parts;
use karo_records::features::task_view;

use super::read;

// What check 14 says of the feature directory `spec_dir`, a finding a line.
pub(super) fn check_open_lines(spec_dir: &Path) -> Vec<String> {
    let tasks = spec_dir.join("tasks.md");
    let text = read(&tasks);
    let open = text.lines().enumerate().filter_map(|(n, line)| {
        let id = karo_records::features::tasks::open_box(line)?;
        Some(format!(
            "{}:{}: {id} is an open task on a line, which no tool reads - file it by make task-add and take the line out",
            tasks.display(),
            n + 1
        ))
    });
    open.chain(open_sections(spec_dir)).collect()
}

// The sections of the open tasks of `spec_dir` that stand in its plan's own files, a finding each.
fn open_sections(spec_dir: &Path) -> Vec<String> {
    let tasks = task_view::of_dir(spec_dir);
    let mut out = Vec::new();
    for file in plan_parts::files(spec_dir) {
        let text = read(&file);
        for (id, (at, _)) in task_view::sections_of(&text, &tasks) {
            out.push(format!(
                "{}:{}: the plan section of {id}, an open task, stands where no tool reads it - move it into the task's own file, under its header",
                file.display(),
                text[..at].matches('\n').count() + 1
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests;

// Check 14: an open task on a line of `tasks.md`. Every reader leaves such a line out (`l7r_records::features::tasks::listed_in`), so the task
// would be work nobody knows is open.
// PROCESS: TASK_IS_ITS_OWN_FILE.line_not_read

use std::path::Path;

use super::read;

// What check 14 says of the feature directory `spec_dir`, a finding a line.
pub(super) fn check_open_lines(spec_dir: &Path) -> Vec<String> {
    let tasks = spec_dir.join("tasks.md");
    let text = read(&tasks);
    let open = text.lines().enumerate().filter_map(|(n, line)| {
        let id = l7r_records::features::tasks::open_box(line)?;
        Some(format!(
            "{}:{}: {id} is an open task on a line, which no tool reads - file it by make task-add and take the line out",
            tasks.display(),
            n + 1
        ))
    });
    open.collect()
}

#[cfg(test)]
mod tests;

// The box of an open task in a `tasks.md`, which no reader takes for a task.
// PROCESS: TASK_IS_ITS_OWN_FILE.line_not_read

use super::{block_end, line_id};

// A feature's `tasks.md`, `list`, as every reader takes it: without the open box of a task, the lines under it with it, since an open task
// is a file of its own. The check spec-lint names such a box.
#[must_use]
pub fn listed_in(list: &str) -> String {
    let lines: Vec<&str> = list.split_inclusive('\n').collect();
    let mut out = String::with_capacity(list.len());
    let mut at = 0;
    while at < lines.len() {
        if open_box(lines[at]).is_some() {
            at = block_end(&lines, at);
        } else {
            out.push_str(lines[at]);
            at += 1;
        }
    }
    out
}

// The id of the task whose open box `line` is, at column 0; none for any other line, the GM review box's among them.
#[must_use]
pub fn open_box(line: &str) -> Option<&str> {
    line_id(line).filter(|_| line.starts_with("- [ ]"))
}

#[cfg(test)]
mod tests;

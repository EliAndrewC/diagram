// A feature's open tasks as one text, for a command that judges a task by its line, such as the tick or a withdrawal: what a
// closed feature's `tasks.md` holds that is no task's line, then a line for each task's file. Nothing writes that text back: a task is
// closed in its own file.

use std::path::Path;

use karo_records::features::task_view;
use karo_records::features::tasks::{joined, listed_in, OPEN};

// The `tasks.md` of feature directory `d` as it stands; "" where it has none, as the standalone tasks' home.
fn list(d: &Path) -> Result<String, String> {
    let path = d.join(OPEN);
    if path.is_file() {
        crate::read_strict(&path)
    } else {
        Ok(String::new())
    }
}

// PROCESS: TASK_IS_ITS_OWN_FILE.no_list_in_open
// The open tasks of feature directory `d`, each task's research boxes under its line.
//
// # Errors
// A tasks.md that cannot be read.
pub fn whole(d: &Path) -> Result<String, String> {
    let own = task_view::of_dir(d);
    let open = own.iter().filter(|f| f.open);
    let files: String = open
        .map(|f| task_view::line(f) + &task_view::boxes(f))
        .collect();
    Ok(joined(&listed_in(&list(d)?), &files))
}

#[cfg(test)]
pub mod tests;

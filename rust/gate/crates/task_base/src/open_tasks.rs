// A feature's open tasks as one text, for a command that judges a task by its line, such as the tick or a withdrawal: the feature's
// `tasks.md` (its GM review line), then a line for each task's file. Nothing writes that text back: a task is closed in its own file, and
// the GM review line alone is changed in `tasks.md` ([`tick_review`]).

use std::path::Path;

use l7r_records::features::tasks::{joined, listed_in, OPEN};
use l7r_records::features::{gm_boxes_ticked, task_view};

// The `tasks.md` of feature directory `d` as it stands; "" where it has none, as the standalone tasks' home.
fn list(d: &Path) -> Result<String, String> {
    let path = d.join(OPEN);
    if path.is_file() {
        crate::read_strict(&path)
    } else {
        Ok(String::new())
    }
}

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

// The open GM review line of feature directory `d` ticked in its tasks.md, all else there left as it stands.
//
// # Errors
// A file that cannot be read or written.
pub fn tick_review(d: &Path) -> Result<(), String> {
    let text = list(d)?;
    let new = gm_boxes_ticked(&text);
    if new == text {
        return Ok(());
    }
    crate::write_file(&d.join(OPEN), new.as_bytes())
}

#[cfg(test)]
pub mod tests;

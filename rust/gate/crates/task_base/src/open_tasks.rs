// A feature's open tasks as one text: the lines of its `tasks.md`, then a line for each task that is a file of its own. A command that edits
// the text, such as the tick or a withdrawal, takes it from [`whole`] and gives the lists' part of it back to [`write`].

use std::path::Path;

use l7r_records::features::lookup::is_home_dir;
use l7r_records::features::task_view;
use l7r_records::features::tasks::OPEN;

// The tasks.md of feature directory `d`.
//
// # Errors
// A tasks.md that cannot be read.
pub fn read(d: &Path) -> Result<String, String> {
    // the standalone tasks' home has no list: every one of its tasks is a file
    if is_home_dir(d) {
        return Ok(String::new());
    }
    crate::read_strict(&d.join(OPEN))
}

// What stands between a feature's lists and its task files' lines in [`whole`].
const FILES: &str = "<!-- below: the tasks that are files of their own, never written back -->\n";

// [`read`], then the line of each open task of `d` that is a file of its own, its research boxes under it: the text a tick edits, whose
// lists' part [`lists`] gives back to [`write`].
//
// # Errors
// A tasks.md that cannot be read.
pub fn whole(d: &Path) -> Result<String, String> {
    let lists = read(d)?;
    let own = task_view::of_dir(d);
    let open = own.iter().filter(|f| f.open);
    let files: String = open
        .map(|f| task_view::line(f) + &task_view::boxes(f))
        .collect();
    if files.is_empty() {
        return Ok(lists);
    }
    let gap = if lists.ends_with('\n') { "" } else { "\n" };
    Ok(format!("{lists}{gap}{FILES}{files}"))
}

// The lists' part of a text [`whole`] gave, edited or not.
#[must_use]
pub fn lists(whole: &str) -> &str {
    whole.split_once(FILES).map_or(whole, |(lists, _)| lists)
}

// The lists' part `new` of the open tasks ([`lists`]) written back to feature directory `d`'s tasks.md.
//
// # Errors
// A file that cannot be written.
pub fn write(d: &Path, new: &str) -> Result<(), String> {
    if is_home_dir(d) {
        return Ok(());
    }
    crate::write_file(&d.join(OPEN), new.as_bytes())
}

#[cfg(test)]
pub mod tests;

// A TASK FILE'S FILING AND TICK IN GIT'S HISTORY, read as its line's. The tools that ask history when a task was filed or ticked read
// `git log -p` for the box lines that came or went in a feature's `tasks.md` and its archive. A task that is a file of its own is filed
// by a file added and ticked by one moved to `closed/`, so [`as_lines`] rewrites such a diff to the lines a list would have shown, and
// each reader keeps its own rules over one form. A standalone task's file is filed and ticked the same way, between the two folders of
// standalone tasks, and reads as a line of a list in their home ([`list_of`]).
//
// A file only edited shows no line: an edit of its header or its text is neither a filing nor a tick.
//
// THE LOG IS READ WITH `--no-renames`: a tick shown as a rename adds and removes no file.

use super::archive::tasks_parts;
use super::lookup::{read, standalone_home, task_file, Folder, Unit};
use super::task_file::{self as file, Listed};
use super::task_view::line;
use super::tasks::{DONE, OPEN};

// A feature's task files from its directory, for the pathspecs of a log read for them: the open ones, then the finished.
pub const FILES: [&str; 2] = ["tasks/F*.md", "tasks/closed/F*.md"];

// Git's pathspecs for the files of the standalone tasks, the open ones, then the finished: beside a feature's in a log read for both.
pub const STANDALONE_FILES: [&str; 2] = [
    ":(glob)specs/open/standalone-tasks/S*.md",
    ":(glob)specs/closed/standalone-tasks/S*.md",
];

// Git's pathspecs, from the root, for what a landing of tasks writes in the feature directory `home` (its path from the root): its
// `tasks.md` and its `tasks/`, where a rolled-over part and a task's own file stand; of the standalone tasks' home, the finished files
// alone, since a standalone task is filed many times a day, and a filing lands nothing.
#[must_use]
pub fn landed_in(home: &str) -> Vec<String> {
    if super::lookup::is_home_dir(std::path::Path::new(home)) {
        return vec![STANDALONE_FILES[1].to_owned()];
    }
    vec![
        format!("{home}/{OPEN}"),
        format!("{home}/{}/", super::archive::tasks_parts::DIR),
    ]
}

// How each line of one file's diff opens before its first hunk, and in a hunk.
const HEADER: [&str; 8] = [
    "new file mode",
    "deleted file mode",
    "old mode",
    "new mode",
    "index ",
    "--- ",
    "+++ ",
    HUNK,
];
const HUNK: &str = "@@ -";
const BODY: [&str; 5] = ["+", "-", " ", "\\", HUNK];

// The directory of the feature `path` is a task file of, or the standalone tasks' home where it is one's, and whether that task is open;
// none for any other path.
fn home(path: &str) -> Option<(String, bool)> {
    let read = read(path)?;
    if matches!(read.unit, Unit::Standalone(_)) {
        return Some((standalone_home().path, read.folder == Some(Folder::Open)));
    }
    let rel = read
        .file
        .strip_prefix(tasks_parts::DIR)?
        .strip_prefix('/')?;
    let closed = rel
        .strip_prefix(Folder::Closed.name())
        .and_then(|r| r.strip_prefix('/'));
    task_file(closed.unwrap_or(rel)).map(|_| (read.home.to_owned(), closed.is_none()))
}

// The feature that a file named in a log [`as_lines`] gave belongs to, by its directory's name, and the file inside it; a list of the
// standalone tasks' belongs to their home, `standalone-tasks`. None for a path in no feature, or a feature's directory alone.
#[must_use]
pub fn list_of(path: &str) -> Option<(String, String)> {
    let home = standalone_home();
    if let Some(list) = path
        .strip_prefix(&home.path)
        .and_then(|rest| rest.strip_prefix('/'))
        .filter(|list| [OPEN, DONE].contains(list))
    {
        return Some((home.name, list.to_owned()));
    }
    let read = read(path)?;
    match read.unit {
        Unit::Feature(name) if !read.file.is_empty() => {
            Some((name.to_owned(), read.file.to_owned()))
        }
        _ => None,
    }
}

// `log`, the output of a `git log -p`, with the diff of each task file that was added or removed as the diff of its line, added to or
// removed from its feature's `tasks.md`, or its `tasks-done.md` where the task is finished; that of one only edited left out. All else
// is as it was.
#[must_use]
pub fn as_lines(log: &str) -> String {
    let mut out = String::with_capacity(log.len());
    let mut lines = log.split_inclusive('\n').peekable();
    while let Some(first) = lines.next() {
        let paths = first.strip_prefix("diff --git ").map(str::trim_end);
        let path = paths.and_then(|p| p.rsplit_once(" b/")).map(|(_, p)| p);
        let Some((path, (home, open))) = path.and_then(|p| Some((p, home(p)?))) else {
            out.push_str(first);
            continue;
        };
        let (mut sign, mut text, mut opens) = (None, String::new(), &HEADER[..]);
        while let Some(line) = lines.next_if(|l| opens.iter().any(|o| l.starts_with(o))) {
            if line.starts_with(HUNK) {
                opens = &BODY;
            } else if opens == BODY {
                text.push_str(line.strip_prefix(['+', '-']).unwrap_or_default());
            } else if line.starts_with(HEADER[0]) {
                sign = Some("+");
            } else if line.starts_with(HEADER[1]) {
                sign = Some("-");
            }
        }
        let Some(sign) = sign else {
            continue;
        };
        let name = path.rsplit('/').next().unwrap_or_default();
        let task = Listed {
            path: path.to_owned(),
            open,
            task: file::read(name, &text),
        };
        let list = if open { OPEN } else { DONE };
        out.extend([
            "diff --git a/",
            &home,
            "/",
            list,
            " b/",
            &home,
            "/",
            list,
            "\n",
        ]);
        for line in line(&task).split_inclusive('\n') {
            out.extend([sign, line]);
        }
    }
    out
}

#[cfg(test)]
mod tests;

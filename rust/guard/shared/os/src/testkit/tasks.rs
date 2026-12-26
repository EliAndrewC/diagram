// A feature's tasks for a test, each a file of its own as `make task-add` files it (`TASK_IS_ITS_OWN_FILE`), written from a short list:
// one box line a task, with the lines under it.

use std::path::{Path, PathBuf};

// The list with only what no task's file holds: the feature's GM review line.
const LIST: &str = "tasks.md";
// The fields a line under a box is, not text.
const UNDER: [&str; 2] = ["research", "verify"];

// Writes the tasks of `list` as the files of the feature directory `d` (`451-x`), in place of every task file it had: `- [ ] T1 ...` is
// `tasks/F451.T1.md`, a ticked one is in `tasks/closed/`. The tags a line opens with are the file's fields: `[bugfix]`,
// `[touches: a, b]`, `[type: Hook]` (`Check` where an open task says none). `(waits: T2 lands)` is its `waits-on`. A ticked task is
// `verify: DONE.` as a tick leaves it, where the list says no other end. A line that is no task's stays in `tasks.md`, which is there for
// such lines alone.
//
// # Panics
//
// Where a write fails: a test's setup, which stops the test that asked.
pub fn put(d: &Path, list: impl AsRef<str>) {
    let _ = std::fs::remove_dir_all(d.join("tasks"));
    let _ = std::fs::remove_file(d.join(LIST));
    std::fs::create_dir_all(d).unwrap();
    add(d, list);
}

// Writes the tasks of `list` beside those the feature directory `d` has.
//
// # Panics
//
// As [`put`] does.
pub fn add(d: &Path, list: impl AsRef<str>) {
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    for (rel, text) in files(&name, list.as_ref()) {
        let path = d.join(rel);
        std::fs::create_dir_all(path.parent().unwrap_or(d)).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

// Task `id`'s file in the feature directory `d`, open or finished.
#[must_use]
pub fn path(d: &Path, id: &str, open: bool) -> PathBuf {
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    d.join(place(number(&name), id, open))
}

// The files [`put`] writes for the feature named `name`: each path in its directory, with its text.
#[must_use]
pub fn files(name: &str, list: &str) -> Vec<(String, String)> {
    let number = number(name);
    let mut out: Vec<(String, String)> = Vec::new();
    let mut rest = String::new();
    let mut lines = list.split_inclusive('\n').peekable();
    while let Some(line) = lines.next() {
        let Some((id, open, title)) = task(line) else {
            rest += line;
            continue;
        };
        let mut under = String::new();
        while let Some(more) = lines.next_if(|l| l.starts_with(' ')) {
            under += more;
        }
        let text = file(&format!("F{number}.{id}"), open, title, &under);
        out.push((place(number, id, open), text));
    }
    if !rest.trim().is_empty() {
        out.push((LIST.to_owned(), rest));
    }
    out
}

// The number a task's file has of the feature named `name`: `007-x` is `F7`.
fn number(name: &str) -> &str {
    let number = name.split_once('-').map_or(name, |(number, _)| number);
    let bare = number.trim_start_matches('0');
    if bare.is_empty() {
        "0"
    } else {
        bare
    }
}

fn place(number: &str, id: &str, open: bool) -> String {
    let home = if open { "tasks" } else { "tasks/closed" };
    format!("{home}/F{number}.{id}.md")
}

// The id, whether it is open and the words of a task's box line; none for any other line.
fn task(line: &str) -> Option<(&str, bool, &str)> {
    let (mark, words) = line.strip_prefix("- [")?.split_once("] ")?;
    let words = words.trim_end();
    let (id, title) = words.split_once(' ').unwrap_or((words, words));
    let numbered = id
        .strip_prefix('T')?
        .starts_with(|c: char| c.is_ascii_digit());
    (numbered && matches!(mark, " " | "x" | "X")).then_some((id, mark == " ", title))
}

// The file of the task `id` (`F451.T1`) that is titled `title` and has the lines `under` under its box.
fn file(id: &str, open: bool, title: &str, under: &str) -> String {
    let (mut fields, title) = tags(title);
    let home = id.split_once('.').map_or(id, |(home, _)| home);
    let (waits, title) = waits(home, title);
    if !waits.is_empty() {
        fields.push(("waits-on", waits));
    }
    if open && fields.iter().all(|(key, _)| *key != "type") {
        fields.insert(0, ("type", "Check".to_owned()));
    }
    let mut text = String::new();
    for line in under.split_inclusive('\n') {
        match line.trim().split_once(": ") {
            Some((key, value)) if UNDER.contains(&key) => fields.push((key, value.to_owned())),
            _ => text += line,
        }
    }
    let ended = |key: &str| ["verify", "withdrawn", "built-inside"].contains(&key);
    if !open && !fields.iter().any(|(key, _)| ended(key)) {
        fields.push(("verify", "DONE.".to_owned()));
    }
    let mut out = format!("---\nid: {id}\ntitle: {title}\n");
    for (key, value) in fields {
        out.extend([key, ": ", &value, "\n"]);
    }
    out + "---\n\n" + &text
}

// The tags `title` opens with as fields, a bare one `yes`, and the title after them.
fn tags(mut title: &str) -> (Vec<(&str, String)>, &str) {
    let mut fields = Vec::new();
    while let Some((tag, after)) = title.strip_prefix('[').and_then(|t| t.split_once("] ")) {
        let (key, value) = tag.split_once(": ").unwrap_or((tag, "yes"));
        fields.push((key, value.to_owned()));
        title = after;
    }
    (fields, title)
}

// The tasks of `home` (`F451`) that `title` opens by waiting on, `(waits: T2, T3 land) `, as the field names them, and the title after
// it. Any other wait stays in the title, where its reader finds it.
fn waits<'t>(home: &str, title: &'t str) -> (String, &'t str) {
    let said = title
        .strip_prefix("(waits: ")
        .and_then(|t| t.split_once(") "));
    let Some((on, after)) = said else {
        return (String::new(), title);
    };
    let on = on.trim_end_matches(" lands").trim_end_matches(" land");
    let own = |id: &str| id.starts_with('T') && id[1..].bytes().all(|b| b.is_ascii_digit());
    if !on.split(", ").all(own) {
        return (String::new(), title);
    }
    let named: Vec<String> = on.split(", ").map(|id| format!("{home}.{id}")).collect();
    (named.join(", "), after)
}

#[cfg(test)]
mod tests;

// A TASK'S FILE: the one reading of `S123.md`, a standalone task, and of `F498.T06.md`, a feature's, for every tool that reads
// either.
//
//     ---
//     id: F498.T06
//     title: the task's file
//     type: Task handling, Check
//     waits-on: F498.T04, S118
//     touches: rust/guard/shared/records
//     ---
//
//     the rest of the task
//
// [`read`] gives the task, or every fault of its file. [`listed`] gives every task file of a feature, or every standalone one, a
// malformed one in its place with its faults, so none drops out of a list. A field not in [`KNOWN`] is no fault: it is kept in
// [`TaskFile::others`], and a tool that does not ask for it never sees it. [`misspelled`] is for the command that files a task.
//
// AN OPEN TASK'S TYPE IS OWED IN THE FEATURES' NEW LAYOUT ([`super::work_type`], 498 T37), so [`listed`] and [`listed_at`], which know where
// a file stands, give one without it as malformed. [`read`] judges a file's form alone: what it is given may come out of git's history.
// PROCESS: TASK_IS_ITS_OWN_FILE.header_fields_read
// PROCESS: TASK_IS_ITS_OWN_FILE.malformed_reported

use std::path::Path;

use super::archive::tasks_parts;
use super::lookup::{
    self, in_open_feature, is_feature_id, is_task_id, same_number, task_file, At, Feature, Folder,
};
use super::rulings;
use super::task_view::{VERIFY, WITHDRAWN};
use super::work_type;

// The line that opens the header, and the one that ends it.
pub const FENCE: &str = "---";
// The most lines a header has between its two [`FENCE`] lines: a file with no ending line is told by it, where its whole text would
// else be read as fields.
// A GUESS, a knob: some three times the fields a filing can write.
// PROCESS: TASK_IS_ITS_OWN_FILE.header_fields_read
pub const HEADER_LINES: usize = 40;

const ID: &str = "id";
const TITLE: &str = "title";
pub const TYPE: &str = "type";
const WAITS_ON: &str = "waits-on";
pub const TOUCHES: &str = "touches";
// How the `verify` a tick writes opens.
const TICKED: &str = "DONE.";
// The fields every tool may read.
pub const KNOWN: [&str; 5] = [ID, TITLE, TYPE, WAITS_ON, TOUCHES];

// A task as its file has it. `work_type` is its `type`, none where it was made before the
// features' new layout; `waits_on` names tasks (`S118`, `F123.T118`) and
// features (`F123`); `others` is every other field, in the file's order; `text` is what follows the header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskFile {
    pub id: String,
    pub title: String,
    pub work_type: Option<String>,
    pub waits_on: Vec<String>,
    pub touches: Vec<String>,
    pub others: Vec<(String, String)>,
    pub text: String,
}

impl TaskFile {
    // The value of the field `key` that no reader names of itself, none where it has none.
    #[must_use]
    pub fn other(&self, key: &str) -> Option<&str> {
        let found = self.others.iter().find(|(k, _)| k == key);
        found.map(|(_, value)| value.as_str())
    }

    // Whether its header says it is finished, wherever it stands: ticked, or withdrawn.
    #[must_use]
    pub fn finished(&self) -> bool {
        let ticked = self.other(VERIFY).is_some_and(|v| v.starts_with(TICKED));
        ticked || self.other(WITHDRAWN).is_some()
    }
}

// A header's fields in order, and the text after it.
pub type Split<'t> = (Vec<(&'t str, &'t str)>, &'t str);

// `text`'s header split from the rest: each field and its value.
//
// # Errors
// No opening line, no ending line within [`HEADER_LINES`], or each header line that is not `key: value`.
pub fn split(text: &str) -> Result<Split<'_>, Vec<String>> {
    let mut lines = text.split_inclusive('\n');
    let first = lines.next().unwrap_or_default();
    if first.trim_end() != FENCE {
        return Err(vec![format!("its first line is not `{FENCE}`")]);
    }
    let mut at = first.len();
    let (mut fields, mut faults) = (Vec::new(), Vec::new());
    for (n, line) in lines.take(HEADER_LINES + 1).enumerate() {
        at += line.len();
        let line = line.trim_end();
        if line == FENCE {
            return if faults.is_empty() {
                Ok((fields, &text[at..]))
            } else {
                Err(faults)
            };
        }
        match line.split_once(':').filter(|(key, _)| is_key(key)) {
            Some((key, value)) => fields.push((key, value.trim())),
            None => faults.push(format!("line {} is not `key: value`: `{line}`", n + 2)),
        }
    }
    Err(vec![format!(
        "no line `{FENCE}` ends its header within {HEADER_LINES} lines"
    )])
}

// A field's name: one word of letters, digits, `-` and `_`.
fn is_key(key: &str) -> bool {
    let part = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
    !key.is_empty() && key.bytes().all(part)
}

// The value of `fields`' `key`, none where it is absent or empty; a field given twice goes to `faults`.
fn value(fields: &[(&str, &str)], key: &str, faults: &mut Vec<String>) -> Option<String> {
    let mut all = fields.iter().filter(|(k, _)| *k == key).map(|(_, v)| *v);
    let first = all.next().filter(|v| !v.is_empty());
    if all.next().is_some() {
        faults.push(format!("the field `{key}` is given twice"));
    }
    first.map(str::to_owned)
}

// The task the file named `name` (`S123.md`) holds in `text`.
//
// # Errors
// Every fault that makes it malformed.
pub fn read(name: &str, text: &str) -> Result<TaskFile, Vec<String>> {
    let (fields, rest) = split(text)?;
    let mut faults = Vec::new();
    let [id, title, work_type, waits_on, touches] =
        KNOWN.map(|key| value(&fields, key, &mut faults));
    let id = id.unwrap_or_default();
    let own = name.strip_suffix(".md").unwrap_or(name);
    if id.is_empty() {
        faults.push(format!("no `{ID}`"));
    } else if !is_task_id(&id) {
        faults.push(format!(
            "`{ID}: {id}` names no task: S123, or F498.T06 for a feature's"
        ));
    } else if id != own {
        faults.push(format!("`{ID}: {id}` is not the file's name, {own}"));
    }
    if title.is_none() {
        faults.push(format!("no `{TITLE}`"));
    }
    let waits_on = words(&waits_on.unwrap_or_default());
    for word in &waits_on {
        if !is_task_id(word) && !is_feature_id(word) {
            faults.push(format!(
                "`{WAITS_ON}` names `{word}`: S118 is a standalone task, F123.T118 a feature's, F123 a feature"
            ));
        }
    }
    if !faults.is_empty() {
        return Err(faults);
    }
    let others = fields.iter().filter(|(k, _)| !KNOWN.contains(k));
    Ok(TaskFile {
        id,
        title: title.unwrap_or_default(),
        work_type,
        waits_on,
        touches: words(&touches.unwrap_or_default()),
        others: others
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect(),
        // the rulings that close a task's file are no part of what it says of itself
        text: rulings::above(rest.strip_prefix('\n').unwrap_or(rest)).to_owned(),
    })
}

// A list's words, parted by commas, spaces or both.
fn words(value: &str) -> Vec<String> {
    let parted = value.split(|c: char| c == ',' || c.is_whitespace());
    parted
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

// A task's file: `fields` in order, those of no value left out, then `text`.
#[must_use]
pub fn written(fields: &[(&str, &str)], text: &str) -> String {
    let head: String = fields
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .flat_map(|(key, value)| [*key, ": ", *value, "\n"])
        .collect();
    format!("{FENCE}\n{head}{FENCE}\n\n{text}")
}

// The task's file `text` with the field `key` given `value`: in its place where the header has it, else the header's last.
//
// # Errors
// Every fault that leaves the header unread ([`split`]).
pub fn with_field(text: &str, key: &str, value: &str) -> Result<String, Vec<String>> {
    let (mut fields, rest) = split(text)?;
    match fields.iter_mut().find(|(k, _)| *k == key) {
        Some(field) => field.1 = value,
        None => fields.push((key, value)),
    }
    Ok(written(&fields, rest.strip_prefix('\n').unwrap_or(rest)))
}

// The field of `known` that `key` looks like a misspelling of; none where it is one of them, or like none: the same letters but for case,
// `-` and `_`, the beginning of one (`waits`), or a few letters off (one, for a field of four letters or fewer; else two).
#[must_use]
pub fn misspelled<'k>(key: &str, known: &[&'k str]) -> Option<&'k str> {
    if known.contains(&key) {
        return None;
    }
    let bare = |k: &str| k.replace(['-', '_'], "").to_ascii_lowercase();
    let given = bare(key);
    known.iter().copied().find(|k| {
        let k = bare(k);
        let far = if k.len() <= 4 { 1 } else { 2 };
        (given.len() > 2 && k.starts_with(&given)) || letters_off(&given, &k) <= far
    })
}

// How many letters added, dropped or changed make `a` into `b`.
fn letters_off(a: &str, b: &str) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.bytes().enumerate() {
        let mut before = i;
        row[0] = i + 1;
        for (j, y) in b.bytes().enumerate() {
            let changed = before + usize::from(x != y);
            before = row[j + 1];
            row[j + 1] = changed.min(before + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

// A task file as a list has it: its path from the root, whether it stands among the open ones, and the task, or its faults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub path: String,
    pub open: bool,
    pub task: Result<TaskFile, Vec<String>>,
}

impl Listed {
    // Its id as its file's name gives it, which stands where the header cannot be read.
    #[must_use]
    pub fn id(&self) -> &str {
        let name = self.path.rsplit('/').next().unwrap_or_default();
        name.strip_suffix(".md").unwrap_or(name)
    }
}

// Every task file of feature `home`, or with none every standalone one, open and closed, by path: each `.md` file in its folder that
// is no part of `tasks.md`, one whose name is no task's id among them, with that for its fault.
//
// # Errors
// The revision that cannot be read.
pub fn listed(at: At, home: Option<&Feature>) -> Result<Vec<Listed>, String> {
    let mut found = Vec::new();
    for (dir, folder) in at.task_dirs(home) {
        let names = named(at, &dir)?;
        let mut texts = at.texts(&dir, &names);
        // asked once, and only where a file has no type
        let mut owed = None;
        for rel in names {
            let text = texts.remove(&rel).flatten();
            let mut file = as_listed(&dir, &rel, folder, home, text);
            if let Some(why) = untyped(&file) {
                let owed = match owed {
                    Some(owed) => owed,
                    None => *owed.insert(work_type::owed_at(at, &dir)?),
                };
                if owed {
                    file.task = Err(vec![why]);
                }
            }
            found.push(file);
        }
    }
    Ok(found)
}

// Why `file` would be malformed where a type is owed: open, and with none, or with one that is no type. None for any other.
fn untyped(file: &Listed) -> Option<String> {
    let task = file.task.as_ref().ok().filter(|_| file.open)?;
    if task.finished() {
        return None;
    }
    work_type::named(task.work_type.as_deref().unwrap_or_default()).err()
}

// The file `rel` of the task folder `dir` as a list has it, its text `text`.
fn as_listed(
    dir: &str,
    rel: &str,
    folder: Option<Folder>,
    home: Option<&Feature>,
    text: Option<String>,
) -> Listed {
    let name = rel.rsplit('/').next().unwrap_or_default();
    let task = match (astray(name, home), text) {
        (Some(why), _) => Err(vec![why]),
        (None, None) => Err(vec!["it cannot be read".to_owned()]),
        (None, Some(text)) => read(name, &text),
    };
    Listed {
        open: folder.map_or(rel == name, |f| f == Folder::Open),
        path: format!("{dir}/{rel}"),
        task,
    }
}

// [`listed`] of many features of the revision `rev` under `dir`, in the order of `homes`: one `git ls-tree` for them all, and one
// `git cat-file --batch` where any has a task file. A revision that cannot be read has none.
#[must_use]
pub fn listed_at(dir: &Path, rev: &str, homes: &[Feature]) -> Vec<Vec<Listed>> {
    let at = At::Rev(dir, rev);
    let dirs: Vec<String> = homes
        .iter()
        .map(|h| format!("{}/{}", h.path, tasks_parts::DIR))
        .collect();
    let folders: Vec<String> = dirs.iter().map(|d| format!("{d}/")).collect();
    let all = at.under(&folders).unwrap_or_default();
    let mut names: Vec<String> = all
        .into_iter()
        .filter(|p| p.to_ascii_lowercase().ends_with(".md") && !tasks_parts::is_part(p))
        .filter_map(|p| p.strip_prefix("specs/").map(str::to_owned))
        .collect();
    names.sort();
    let mut texts = at.texts("specs", &names);
    let mut found = Vec::new();
    for ((home, d), folder) in homes.iter().zip(&dirs).zip(&folders) {
        let mut own = Vec::new();
        for name in &names {
            let path = format!("{}/{name}", lookup::SPECS);
            // a task's file stands in the folder itself or in its `closed/`
            let rel = path.strip_prefix(folder.as_str()).filter(|r| {
                let closed = r.strip_prefix(Folder::Closed.name());
                !closed
                    .and_then(|r| r.strip_prefix('/'))
                    .unwrap_or(r)
                    .contains('/')
            });
            if let Some(rel) = rel {
                let text = texts.remove(name).flatten();
                let mut file = as_listed(d, rel, None, Some(home), text);
                if let Some(why) = untyped(&file).filter(|_| in_open_feature(d)) {
                    file.task = Err(vec![why]);
                }
                own.push(file);
            }
        }
        found.push(own);
    }
    found
}

// The ids of [`listed`]'s files by their names alone, none of them read, a file whose name is no id of this folder's left out: what
// a filing takes the next id past.
//
// # Errors
// The revision that cannot be read.
pub fn ids(at: At, home: Option<&Feature>) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    for (dir, _) in at.task_dirs(home) {
        for rel in named(at, &dir)? {
            let name = rel.rsplit('/').next().unwrap_or_default();
            if astray(name, home).is_none() {
                found.push(name.trim_end_matches(".md").to_owned());
            }
        }
    }
    Ok(found)
}

// The `.md` files of the task folder `dir` and of its `closed/` that are no part of a feature's `tasks.md`.
fn named(at: At, dir: &str) -> Result<Vec<String>, String> {
    let files = at.files_of(dir)?.into_iter();
    Ok(files
        .filter(|n| n.to_ascii_lowercase().ends_with(".md"))
        .filter(|n| !tasks_parts::is_part(&format!("{dir}/{n}")))
        .collect())
}

// Why a file named `name` is no task file of the folder it stands in; none where it is one.
fn astray(name: &str, home: Option<&Feature>) -> Option<String> {
    let Some(id) = name.strip_suffix(".md").filter(|id| is_task_id(id)) else {
        return Some(
            "its name is no task's id: S123.md, or F498.T06.md for a feature's".to_owned(),
        );
    };
    let (own, folder) = match (home, task_file(id)) {
        (None, of) => (of.is_none(), "the standalone tasks"),
        (Some(h), of) => (
            of.is_some_and(|(feature, _)| same_number(feature, &h.name)),
            h.name.as_str(),
        ),
    };
    (!own).then(|| format!("it is none of {folder}, whose folder it stands in"))
}

#[cfg(test)]
mod tests;

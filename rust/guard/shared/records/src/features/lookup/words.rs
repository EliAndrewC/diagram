// The forms a reference to a feature or a task takes, read from their own letters with no look at the disk.

use std::path::Path;

use karo_text::py_text::{is_feature_task, is_standalone};

use super::{Folder, FEATURES, SPECS, STANDALONE};
use crate::features::tasks::id_key;

// What a path under the spec root belongs to: a feature by its directory's name, or a standalone task by its id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit<'a> {
    Feature(&'a str),
    Standalone(&'a str),
}

impl<'a> Unit<'a> {
    #[must_use]
    pub fn name(self) -> &'a str {
        match self {
            Self::Feature(n) | Self::Standalone(n) => n,
        }
    }
}

// A path as it reads: what it belongs to, that thing's own path (a feature's directory, a standalone task's file), the file inside
// the feature ("" for the directory itself and for a standalone task), and the folder, none in the flat layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PathRead<'a> {
    pub unit: Unit<'a>,
    pub home: &'a str,
    pub file: &'a str,
    pub folder: Option<Folder>,
}

// A reference as [`word`] reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Word {
    // A feature by its number or its directory's name, and the file inside it where the reference is a path to one.
    Feature { key: String, file: String },
    // A feature's task by its feature (as above) and its id, `T06`.
    Task { feature: String, id: String },
    Standalone(String),
}

// The number a feature's name opens with: `498` of `498` and of `498-standalone-tasks`, none of any other word.
fn number(name: &str) -> Option<&str> {
    let end = name.bytes().take_while(u8::is_ascii_digit).count();
    let ends = matches!(name.as_bytes().get(end), None | Some(b'-'));
    (end > 0 && ends).then(|| &name[..end])
}

// Whether two names or numbers of features hold one number, leading zeros dropped.
#[must_use]
pub fn same_number(a: &str, b: &str) -> bool {
    let bare = |n| number(n).map(|d| d.trim_start_matches('0'));
    bare(a).is_some() && bare(a) == bare(b)
}

fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

// Whether `word` is a task's id in the form a task's header writes: `S118`, or `F123.T118` of a feature's.
#[must_use]
pub fn is_task_id(word: &str) -> bool {
    is_standalone(word) || (!is_md(word) && task_file(word).is_some())
}

// Whether `word` is a feature's id in that form: `F123`.
#[must_use]
pub fn is_feature_id(word: &str) -> bool {
    word.strip_prefix('F').is_some_and(digits)
}

// Whether two standalone ids hold one number, leading zeros dropped.
pub(super) fn same_standalone(a: &str, b: &str) -> bool {
    fn bare(id: &str) -> &str {
        id.trim_start_matches('S').trim_start_matches('0')
    }
    bare(a) == bare(b)
}

// The feature's number and the task's id in `F498.T06`, as a word or as a task's file name.
#[must_use]
pub fn task_file(name: &str) -> Option<(&str, &str)> {
    let word = name.strip_suffix(".md").unwrap_or(name);
    let (feature, id) = word.strip_prefix('F')?.split_once('.')?;
    (digits(feature) && is_feature_task(id)).then_some((feature, id))
}

// What `path`, from the repository's root, names under the spec root; none for any other path. A feature's directory alone must open
// with a number, so the files that stand beside the features (the task map) are none.
#[must_use]
pub fn read(path: &str) -> Option<PathRead<'_>> {
    let path = path
        .strip_prefix("./")
        .unwrap_or(path)
        .trim_end_matches('/');
    let under = path.strip_prefix(SPECS)?.strip_prefix('/')?;
    let (top, rest) = under.split_once('/').unwrap_or((under, ""));
    let Some(folder) = Folder::ALL.into_iter().find(|f| f.name() == top) else {
        return in_feature(path, under, None);
    };
    let (kind, rest) = rest.split_once('/')?;
    match kind {
        FEATURES => in_feature(path, rest, Some(folder)),
        STANDALONE => {
            let id = rest.strip_suffix(".md").filter(|id| is_standalone(id))?;
            Some(PathRead {
                unit: Unit::Standalone(id),
                home: path,
                file: "",
                folder: Some(folder),
            })
        }
        _ => None,
    }
}

// [`read`] of `rest`, the end of `path` that opens with a feature's name.
fn in_feature<'a>(path: &'a str, rest: &'a str, folder: Option<Folder>) -> Option<PathRead<'a>> {
    let (name, file) = rest.split_once('/').unwrap_or((rest, ""));
    if name.is_empty() || (file.is_empty() && number(name).is_none()) {
        return None;
    }
    Some(PathRead {
        unit: Unit::Feature(name),
        home: &path[..path.len() - rest.len() + name.len()],
        file,
        folder,
    })
}

// [`read`] of a path written from anywhere - absolute, or from a directory above the root: from the first spec root in it that a
// numbered feature or a standalone task follows, else the first that [`read`] takes at all.
#[must_use]
pub fn read_in(path: &str) -> Option<PathRead<'_>> {
    let starts = path
        .match_indices(SPECS)
        .filter(|(i, _)| *i == 0 || path.as_bytes()[i - 1] == b'/');
    let found: Vec<PathRead> = starts.filter_map(|(i, _)| read(&path[i..])).collect();
    let numbered = |r: &&PathRead| match r.unit {
        Unit::Feature(name) => number(name).is_some(),
        Unit::Standalone(_) => true,
    };
    found.iter().find(numbered).or(found.first()).copied()
}

// What `text` refers to, none where it is in no form of a reference. The forms: `498` and `F498`, a directory's name, `F498.T06` and
// `498 T06`, `S123`, `F498/spec.md`, `196-x/spec.md` and `196-x.T06` (of two features with one number, by the directory's name), a task's
// file name, and a path, old or new, relative or absolute, read by the number in it.
#[must_use]
pub fn word(text: &str) -> Option<Word> {
    let text = text.trim();
    if let Some((feature, file)) = in_numbered(text) {
        return Some(feature_word(feature, file));
    }
    if text.contains('/') {
        return path_word(&read_in(text)?);
    }
    let bare = text.strip_suffix(".md").unwrap_or(text);
    if is_standalone(bare) {
        return Some(Word::Standalone(bare.to_owned()));
    }
    let spaced = text
        .split_once(' ')
        .filter(|(f, t)| digits(f) && is_feature_task(t));
    if let Some((feature, id)) = task_file(text).or(spaced) {
        return Some(task_word(feature, id));
    }
    if let Some((name, id)) = text.rsplit_once('.') {
        if is_folder_name(name) && is_feature_task(id) {
            return Some(task_word(name, id));
        }
    }
    let key = match text.strip_prefix('F') {
        Some(n) => digits(n).then_some(n)?,
        None => number(text).map(|_| text)?,
    };
    Some(feature_word(key, ""))
}

// Whether `name` has the form of a feature's directory's name: three digits, a hyphen and a letter, so a date (`2026-12-25`) is none.
fn is_folder_name(name: &str) -> bool {
    name.split_once('-').is_some_and(|(number, rest)| {
        number.len() == 3 && digits(number) && rest.starts_with(|c: char| c.is_ascii_alphabetic())
    })
}

// The feature's key and the file in it of the number form of a file inside a feature: `498` of `F498/spec.md`, and the directory's
// name of `196-x/spec.md`, which tells apart two features that share a number.
#[must_use]
pub fn in_numbered(text: &str) -> Option<(&str, &str)> {
    let (feature, file) = text.split_once('/')?;
    let key = match feature.strip_prefix('F') {
        Some(number) => digits(number).then_some(number),
        None => is_folder_name(feature).then_some(feature),
    }?;
    (!file.is_empty()).then_some((key, file))
}

fn feature_word(key: &str, file: &str) -> Word {
    Word::Feature {
        key: key.to_owned(),
        file: file.to_owned(),
    }
}

fn task_word(feature: &str, id: &str) -> Word {
    Word::Task {
        feature: feature.to_owned(),
        id: id.to_owned(),
    }
}

// A path's reference: a standalone task, a feature's task where the path is its file, else the feature and the file in it.
fn path_word(read: &PathRead) -> Option<Word> {
    let name = match read.unit {
        Unit::Standalone(id) => return Some(Word::Standalone(id.to_owned())),
        Unit::Feature(name) => name,
    };
    number(name)?;
    let task = read
        .file
        .strip_prefix("tasks/")
        .map(|f| f.strip_prefix("closed/").unwrap_or(f))
        .filter(|f| is_md(f))
        .and_then(task_file);
    Some(match task {
        Some((_, id)) => task_word(name, id),
        None => feature_word(name, read.file),
    })
}

fn is_md(name: &str) -> bool {
    Path::new(name).extension().is_some_and(|e| e == "md")
}

// The id the file `file` writes, where it is the task file of `feature`'s task `id`, an id's leading zeros dropped.
pub(super) fn own_id<'a>(file: &'a str, feature: &str, id: &str) -> Option<&'a str> {
    let (f, t) = task_file(file).filter(|_| is_md(file))?;
    (same_number(f, feature) && id_key(t) == id_key(id)).then_some(t)
}

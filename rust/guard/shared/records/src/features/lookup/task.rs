// A task found by its reference: a line of its feature's lists, or a file of its own.

use super::words::own_id;
use super::{feature, no_word, one, word, At, Feature, Folder, Missed, Word};
use crate::features::archive::{self, tasks_parts, INDEX};
use crate::features::moved;
use crate::features::tasks::{id_key, line_id, DONE, OPEN};

// How a task stands in its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    // A line of a list: its number from 1, and its words.
    Line(usize, String),
    // A file of its own.
    File,
}

// A task found: its feature (none of a standalone one), its id as its file writes it, the file from the root, and whether it is open -
// by its box, or by its file's folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub feature: Option<Feature>,
    pub id: String,
    pub path: String,
    pub place: Place,
    pub open: bool,
}

impl Task {
    // Where it stands, as a message tells two of one id apart.
    fn said(&self) -> String {
        let Some(home) = &self.feature else {
            let folder = if self.open {
                Folder::Open
            } else {
                Folder::Closed
            };
            return folder.name().to_owned();
        };
        let file = &self.path[home.path.len() + 1..];
        match &self.place {
            Place::Line(n, _) => format!("{file} line {n}"),
            Place::File => file.to_owned(),
        }
    }
}

// The task `reference` names, followed through the task map where it moved.
//
// # Errors
// [`Missed`]: no reference to a task, found nowhere (its feature too), found twice or more, or the revision unreadable.
pub fn task(at: At, reference: &str) -> Result<Task, Missed<Task>> {
    match word(reference) {
        Some(Word::Standalone(id)) => match moved_to(at, l7r_base::names::STANDALONE, &id) {
            Some((feature, id)) if !feature.is_empty() => of_feature(at, &feature, &id),
            Some((_, id)) => standalone(at, &id),
            None => standalone(at, &id),
        },
        Some(Word::Task { feature: key, id }) => match moved_to(at, &key, &id) {
            Some((feature, id)) if feature.is_empty() => standalone(at, &id),
            Some((feature, id)) => of_feature(at, &feature, &id),
            None => of_feature(at, &key, &id),
        },
        Some(Word::Feature { key, .. }) => Err(Missed::NotOne(format!(
            "{key} is a feature, not a task: F498.T06 or 498 T06 names a task of one"
        ))),
        None => Err(Missed::NotOne(no_word(reference))),
    }
}

// Where the map, the tree's or the revision's, has the task now; none where it never moved.
fn moved_to(at: At, key: &str, id: &str) -> Option<moved::Reference> {
    if let At::Tree(root) = at {
        return moved::moved_to(root, key, id);
    }
    let (dir, name) = moved::MAP.rsplit_once('/')?;
    let text = at.texts(dir, &[name.to_owned()]).remove(name).flatten()?;
    moved::moved_in(&moved::parse(&text).ok()?, key, id)
}

fn standalone(at: At, id: &str) -> Result<Task, Missed<Task>> {
    let found = at.standalone(id).map_err(Missed::Unread)?;
    let found = found
        .into_iter()
        .map(|(path, folder)| Task {
            feature: None,
            id: id.to_owned(),
            path,
            place: Place::File,
            open: folder == Folder::Open,
        })
        .collect();
    one(found, at, &format!("task {id}"), Task::said)
}

fn of_feature(at: At, key: &str, id: &str) -> Result<Task, Missed<Task>> {
    // a feature found twice matches no task yet: the sentence names the features
    let home = feature(at, key).map_err(|m| m.turned(|_| Vec::new()))?;
    let mut found = lines(at, &home, id);
    found.extend(files(at, &home, id).map_err(Missed::Unread)?);
    let number = home.name.split('-').next().unwrap_or_default();
    one(found, at, &format!("task F{number}.{id}"), Task::said)
}

// The lines of `home`'s lists that carry `id`: `tasks.md`, its rolled-over parts, and the archive's parts and flat file.
fn lines(at: At, home: &Feature, id: &str) -> Vec<Task> {
    let firsts = [INDEX, OPEN, DONE].map(str::to_owned);
    let first = at.texts(&home.path, &firsts);
    let read = |rel: &str| first.get(rel).cloned().flatten();
    let parts: Vec<String> = tasks_parts::listed(&read(OPEN).unwrap_or_default())
        .into_iter()
        .chain(archive::part_paths(&read, DONE))
        .collect();
    let more = at.texts(&home.path, &parts);
    let key = id_key(id);
    let mut found = Vec::new();
    let lists = [OPEN, DONE].into_iter();
    for rel in lists.chain(parts.iter().map(String::as_str)) {
        let text = read(rel).or_else(|| more.get(rel).cloned().flatten());
        for (n, line) in text.unwrap_or_default().lines().enumerate() {
            if let Some(own) = line_id(line).filter(|own| id_key(own) == key) {
                found.push(Task {
                    feature: Some(home.clone()),
                    id: own.to_owned(),
                    path: format!("{}/{rel}", home.path),
                    place: Place::Line(n + 1, line.to_owned()),
                    open: line.starts_with("- [ ]"),
                });
            }
        }
    }
    found
}

// The files of `home`'s `tasks/` and `tasks/closed/` that are its task `id`'s.
fn files(at: At, home: &Feature, id: &str) -> Result<Vec<Task>, String> {
    let dir = format!("{}/{}", home.path, tasks_parts::DIR);
    let mut found = Vec::new();
    for rel in at.files_of(&dir)? {
        let name = rel.rsplit('/').next().unwrap_or_default();
        if let Some(own) = own_id(name, &home.name, id) {
            found.push(Task {
                feature: Some(home.clone()),
                id: own.to_owned(),
                path: format!("{dir}/{rel}"),
                place: Place::File,
                open: rel == name,
            });
        }
    }
    Ok(found)
}

// The open tasks as they stood at any moment of a stretch of time, read from `staging`'s history: its files at the stretch's start, then
// each commit's changes to them in turn. Both layouts are read, a file a task and, before 2026-12-24, a feature's `tasks.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use karo_records::features::task_file::{self, Listed};
use karo_records::features::{lookup, task_view, tasks};
use karo_text::names::{key_of, STANDALONE};

// What the history is asked of.
pub trait Asks {
    // `git <args>`'s answer in the clone, where it gave one.
    fn git(&self, args: &[&str]) -> Option<String>;
    // What `git cat-file --batch` says for `names`, a name a line.
    fn batch(&self, names: String) -> Option<Vec<u8>>;
}

// The branch the tasks are filed on.
pub const STAGING: &str = "refs/heads/staging";

// `key` and `id` as one name, the id's leading zeros dropped: `502 T8`, `standalone S12`.
pub fn name(key: &str, id: &str) -> String {
    format!("{key} {}", tasks::id_key(id))
}

// The name of the task whose own file is called `id` (`F503.T65`, `S12`).
pub fn name_of(id: &str) -> String {
    let feature = lookup::task_file(id);
    feature.map_or_else(|| name(STANDALONE, id), |(key, id)| name(key, id))
}

// What the file at `path` may hold of open tasks: a feature's list, by the feature's key, or one task, by its id.
fn holds(path: &str) -> Option<Result<String, String>> {
    let (dir, file) = path.rsplit_once('/')?;
    if !dir.starts_with("specs/") || dir.split('/').any(|d| d == "closed" || d == "archive") {
        return None;
    }
    if file == "tasks.md" {
        let key = key_of(dir.rsplit('/').next()?);
        return (!key.is_empty()).then_some(Ok(key));
    }
    let id = file.strip_suffix(".md")?;
    lookup::is_task_id(id).then(|| Err(id.to_owned()))
}

// The line of the task whose own file holds `text`, after its id; none where it is finished or cannot be read as one.
pub fn line_of(id: &str, text: &str) -> Option<String> {
    let task = task_file::read(&format!("{id}.md"), text).ok()?;
    if task.finished() {
        return None;
    }
    let line = task_view::line(&Listed {
        path: format!("{id}.md"),
        open: true,
        task: Ok(task),
    });
    after_id(&line)
}

// Whether the task whose own file holds `text`, finished or not, is of the type Measurement.
pub fn measures(id: &str, text: &str) -> bool {
    let task = task_file::read(&format!("{id}.md"), text).ok();
    let types = task.and_then(|t| t.work_type).unwrap_or_default();
    types.split(',').any(|t| t.trim() == "Measurement")
}

// A box's text after its id, its mark whatever it is.
fn after_id(block: &str) -> Option<String> {
    let id = tasks::line_id(block)?;
    let (_, rest) = block.split_once(id)?;
    Some(rest.trim().to_owned())
}

// The open tasks that the file at `path` holds in `text`, each its name and its line, with what stands under it.
fn open_in(path: &str, text: &str) -> Vec<(String, String)> {
    match holds(path) {
        None => Vec::new(),
        Some(Err(id)) => line_of(&id, text)
            .map(|line| (name_of(&id), line))
            .into_iter()
            .collect(),
        Some(Ok(key)) => {
            let mut blocks: Vec<String> = Vec::new();
            for line in text.lines() {
                if line.starts_with(' ') {
                    if let Some(b) = blocks.last_mut() {
                        b.push('\n');
                        b.push_str(line);
                    }
                } else {
                    blocks.push(line.to_owned());
                }
            }
            blocks
                .iter()
                .filter(|b| b.starts_with("- [ ] "))
                .filter_map(|b| Some((name(&key, tasks::line_id(b)?), after_id(b)?)))
                .collect()
        }
    }
}

// The answers of `git cat-file --batch`, one for each name asked, in their order; none for a name it holds nothing by.
pub fn blobs(out: &[u8], asked: usize) -> Vec<Option<String>> {
    let mut at = 0;
    let mut all = Vec::with_capacity(asked);
    for _ in 0..asked {
        let rest = out.get(at..).unwrap_or_default();
        let head = rest.split(|b| *b == b'\n').next().unwrap_or_default();
        at += head.len() + 1;
        let head = String::from_utf8_lossy(head);
        let size = head.rsplit_once(" blob ").and_then(|(_, n)| n.parse().ok());
        all.push(size.map(|n: usize| {
            let text = out.get(at..at + n).unwrap_or_default();
            at += n + 1;
            String::from_utf8_lossy(text).into_owned()
        }));
    }
    all
}

// One file's content from a moment on: none where it went.
#[derive(Clone)]
struct Change {
    at: f64,
    path: String,
    blob: Option<String>,
}

// The open tasks of a stretch of time, moved on from its start.
#[derive(Clone, Default)]
pub struct Past {
    changes: std::vec::IntoIter<Change>,
    next: Option<Change>,
    texts: Rc<BTreeMap<String, String>>,
    // each file's open tasks as they stand
    files: BTreeMap<String, Vec<String>>,
    // each task's line as last seen, one closed since too
    pub lines: BTreeMap<String, String>,
    // when each task was first seen, for one that was not open as the stretch began
    pub filed: BTreeMap<String, f64>,
    // the file each task was last seen in
    pub paths: BTreeMap<String, String>,
}

// A commit's id from `git rev-list -1 --before`: the last on `staging` by then.
fn tip(asks: &dyn Asks, by: &str) -> Option<String> {
    let before = format!("--before={by}");
    let said = asks.git(&["rev-list", "--first-parent", "-1", &before, STAGING])?;
    Some(said.trim().to_owned()).filter(|c| !c.is_empty())
}

// The changes that `git log --raw` says, each with its commit's time.
fn changes(log: &str) -> Vec<Change> {
    let mut at = 0.0;
    let mut out = Vec::new();
    for line in log.lines() {
        if let Some(secs) = line.strip_prefix("C ") {
            at = secs.parse().unwrap_or(at);
        } else if let Some((head, path)) = line.split_once('\t') {
            let blob = head.split(' ').nth(3).unwrap_or_default();
            if holds(path).is_some() {
                out.push(Change {
                    at,
                    path: path.to_owned(),
                    blob: Some(blob.to_owned()).filter(|b| b.bytes().any(|c| c != b'0')),
                });
            }
        }
    }
    out
}

impl Past {
    // The stretch from `since` to `until`, standing at its start; none where `staging` cannot be read there.
    pub fn read(asks: &dyn Asks, since: &str, until: &str) -> Option<Self> {
        let (from, to) = (tip(asks, since)?, tip(asks, until)?);
        let listed = asks.git(&["ls-tree", "-r", &from, "--", "specs"])?;
        let range = format!("{from}..{to}");
        let log = asks.git(&[
            "log",
            "--first-parent",
            "-m",
            "--raw",
            "--no-abbrev",
            "--no-renames",
            "--reverse",
            "--format=C %ct",
            &range,
            "--",
            "specs",
        ])?;
        let first: Vec<(String, String)> = listed
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .filter(|(_, path)| holds(path).is_some())
            .filter_map(|(head, path)| Some((path.to_owned(), head.rsplit(' ').next()?.to_owned())))
            .collect();
        let later = changes(&log);
        let mut ids: Vec<&String> = first.iter().map(|(_, id)| id).collect();
        ids.extend(later.iter().filter_map(|c| c.blob.as_ref()));
        ids.sort();
        ids.dedup();
        let names: String = ids.iter().flat_map(|id| [id.as_str(), "\n"]).collect();
        let read = blobs(&asks.batch(names)?, ids.len());
        let texts: BTreeMap<String, String> = ids
            .into_iter()
            .cloned()
            .zip(read)
            .filter_map(|(id, text)| Some((id, text?)))
            .collect();
        let mut past = Self {
            changes: later.into_iter(),
            texts: Rc::new(texts),
            ..Self::default()
        };
        for (path, blob) in first {
            past.put(&path, Some(&blob), None);
        }
        past.next = past.changes.next();
        Some(past)
    }

    // The file at `path` as `blob` has it, a task not seen before filed at `at`, where that is known.
    fn put(&mut self, path: &str, blob: Option<&String>, at: Option<f64>) {
        let text = blob.and_then(|b| self.texts.get(b));
        let open = text.map_or_else(Vec::new, |t| open_in(path, t));
        let names = open.iter().map(|(n, _)| n.clone()).collect();
        self.files.insert(path.to_owned(), names);
        for (name, line) in open {
            self.paths.insert(name.clone(), path.to_owned());
            if self.lines.insert(name.clone(), line).is_none() {
                self.filed.extend(at.map(|at| (name, at)));
            }
        }
    }

    // Moved on to `at`, epoch seconds, that moment's commits with it.
    pub fn go_to(&mut self, at: f64) {
        while let Some(change) = self.next.take_if(|c| c.at <= at) {
            self.put(&change.path, change.blob.as_ref(), Some(change.at));
            self.next = self.changes.next();
        }
    }

    // The tasks open now.
    pub fn open(&self) -> BTreeSet<&str> {
        self.files.values().flatten().map(String::as_str).collect()
    }
}

#[cfg(test)]
mod tests;

// A TASK'S FILE FOLLOWED BY ITS ID (S1548). A task's file moves when it is finished, so a commit cut before that changes a path its new
// base lacks. git then looks for the file the path became by likeness, and task files are alike: on 2026-12-25 S1532 had closed, much
// rewritten, beside S1314's unfilled stub, and git laid S1523's 19 lines for S1532 on S1314's file, where the merge by words settled the conflict and said nothing. So the commit is
// written again with each such task's file where the base holds that id, and git has nothing to look for.

use std::collections::BTreeMap;
use std::path::Path;

use karo_gate_land_base::lay::lay;
use karo_os::tempdir::TempDir;
use karo_records::features::lookup::{self, Unit};

use super::store::{Entry, Store};

// A task's own key: whose it is and its file's name, which is its id; none where `path` is no task's file.
fn key(path: &str) -> Option<(String, String)> {
    let read = lookup::read(path)?;
    let name = path.rsplit('/').next()?.to_owned();
    match read.unit {
        Unit::Standalone(_) => Some((String::new(), name)),
        Unit::Feature(f) => {
            (read.file.starts_with("tasks/") && name.starts_with('F')).then(|| (f.to_owned(), name))
        }
    }
}

// The commit's change of one task's file: its path and entry before and after.
type Change = [Option<(String, Entry)>; 2];

// What is written over the parent's tree and over the commit's.
type Puts = [Vec<(String, Option<Entry>)>; 2];

// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.task_file_by_id
// `sha` as it is to be picked onto `rev`: itself where every task's file it changes stands at its own path there. A merge and a first
// commit are themselves too.
//
// # Errors
// git that cannot be run or fails.
pub(super) fn onto(root: &Path, sha: &str, rev: &str) -> Result<String, String> {
    let store = Store::new(root);
    // the commit, then its parents
    let named = store.line(&["rev-list", "--parents", "--no-walk", sha])?;
    let [_, parent] = named.split(' ').collect::<Vec<_>>()[..] else {
        return Ok(sha.to_owned());
    };
    let mut tasks: BTreeMap<(String, String), Change> = BTreeMap::new();
    for (path, sides) in store.changes(parent, sha)? {
        let Some(key) = key(&path) else { continue };
        let change = tasks.entry(key).or_default();
        for (held, side) in change.iter_mut().zip(sides) {
            *held = held.take().or(side.map(|e| (path.clone(), e)));
        }
    }
    tasks.retain(|_, change| change.iter().all(Option::is_some));
    if tasks.is_empty() {
        return Ok(sha.to_owned());
    }
    let listed = store.line(&["ls-tree", "-r", "--name-only", rev, "--", "specs/"])?;
    let mut at: BTreeMap<(String, String), Vec<&str>> = BTreeMap::new();
    for path in listed.lines() {
        if let Some(key) = key(path).filter(|k| tasks.contains_key(k)) {
            at.entry(key).or_default().push(path);
        }
    }
    let mut puts: Puts = Puts::default();
    for (key, [was, now]) in tasks {
        let places = at.remove(&key).unwrap_or_default();
        if let (Some(was), Some(now)) = (was, now) {
            laid(&store, rev, &places, (was, now), &mut puts)?;
        }
    }
    if puts.iter().all(Vec::is_empty) {
        return Ok(sha.to_owned());
    }
    let before = store.tree(parent, &puts[0])?;
    let after = store.tree(sha, &puts[1])?;
    let parent = store.commit(sha, &before, parent, Some(PARENT))?;
    store.commit(sha, &after, &parent, None)
}

// The message of the rewritten parent, which no branch holds.
const PARENT: &str =
    "the tree before this work, each task's file where its new base has it (S1548)\n";

// One task's change, `was` and `now`, put where the base `rev` holds its file, `places`.
fn laid(
    store: &Store,
    rev: &str,
    places: &[&str],
    (was, now): ((String, Entry), (String, Entry)),
    puts: &mut Puts,
) -> Result<(), String> {
    let stays = places.contains(&was.0.as_str());
    let moves = was.0 != now.0;
    match places.first() {
        Some(at) if !stays => {
            puts[0].extend([(was.0, None), ((*at).to_owned(), Some(was.1))]);
            puts[1].extend([(now.0, None), ((*at).to_owned(), Some(now.1))]);
        }
        // the work finishes a task whose file the base changed: the base's change goes into the finished file here
        Some(_) if moves => {
            let texts = [
                store.text(rev, &was.0),
                store.blob(&was.1.blob),
                store.blob(&now.1.blob),
            ];
            // a file that is no text reads as empty, and is left to git
            let [tip, old, new] = texts.map(Option::unwrap_or_default);
            if tip == old {
                return Ok(());
            }
            match lay(TempDir::new("karo-followed").path(), &tip, &old, &new)? {
                Some(text) => {
                    puts[0].push((was.0, Some(store.entry(&was.1.mode, &tip)?)));
                    puts[1].push((now.0, Some(store.entry(&now.1.mode, &text)?)));
                }
                // no clean merge: a conflict in the task's own open file
                None => puts[1].extend([(now.0, None), (was.0, Some(now.1))]),
            }
        }
        // the base has the task nowhere: an empty file is like no other, so the edit stops at its own path
        None if !moves => {
            let empty = store.entry(&was.1.mode, "")?;
            if empty != was.1 {
                puts[0].push((was.0, Some(empty)));
            }
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests;

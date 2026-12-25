// A FEATURE'S QUEUE AS THE RANKING READS IT: the coordinator's own `queue.txt`, with the waits `staging` holds and it does not have yet.
// The queue is written in the coordinator's tree (`make queue-add`), so its file there is the newest but in one case: a builder whose task
// must wait on another writes that wait onto `staging` (`make builder-done WAITS=`, the land crate's `hand_in/waiting.rs`) and frees its tree.
// Read from the coordinator's file alone, that task would be handed out again until the coordinator's tree caught up.
//
// WHAT IS JOINED ([`joined`]): only `staging`'s entries that wait on a task. One with the same tasks and kind as an entry here adds the waits
// that entry lacks, on its own line; one whose tasks no entry here names is added after the last line, so no line's number moves; any other
// is left. A wait taken off a line in the coordinator's tree therefore holds until that change is filed.
//
// Read at `hand-in-base` `staged` alone, by one `git grep` of `staging`, kept for a ranking's length ([`super::memo`]).

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use l7r_records::features::spec_dir;
use l7r_text::names::QUEUE_FILE;

use super::{facts, parse, Entry};

// Each feature's directory name, to its directory under the clone and the lines of its queue on `staging` that hold a `waits=`.
type Staged = BTreeMap<String, (PathBuf, Vec<String>)>;

// The queue text of the feature at `dir`; the error where neither the clone nor `staging` holds one.
pub fn read(dir: &Path) -> io::Result<String> {
    let own = std::fs::read_to_string(dir.join(QUEUE_FILE));
    let all = staged(&spec_dir::tree_of(dir).0);
    match all.get(&spec_dir::name(dir)) {
        Some((_, lines)) => match own {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            own => Ok(joined(&own.unwrap_or_default(), lines)),
        },
        None => own,
    }
}

// Each feature directory `staging` holds a waiting entry for, under `clone`.
pub(super) fn dirs(clone: &Path) -> Vec<PathBuf> {
    staged(clone).values().map(|(d, _)| d.clone()).collect()
}

// [`Staged`] of `clone`; empty at any other `hand-in-base`, or where `staging` cannot be read.
fn staged(clone: &Path) -> Rc<Staged> {
    super::memo::kept("staged waits", clone, || {
        let mut out = Staged::new();
        if super::memo::knob_is(clone, l7r_lane_facts::knobs::HAND_IN_BASE, "staged") {
            // it takes the standalone tasks' too, and is cut so that the move leaves it
            let glob = format!(concat!(":(glob)specs", "/**/{}"), QUEUE_FILE);
            let args = ["grep", "-I", "-F", " waits=", facts::STAGING, "--", &glob];
            let head = format!("{}:", facts::STAGING);
            for l in facts::git_ok(clone, &args).unwrap_or_default().lines() {
                // `<rev>:<path>:<the line>`
                let split = l.strip_prefix(&head).and_then(|r| r.split_once(':'));
                let Some((path, line)) = split else { continue };
                let dir = clone.join(path.strip_suffix(QUEUE_FILE).unwrap_or(path));
                let kept = out.entry(spec_dir::name(&dir));
                kept.or_insert((dir, Vec::new())).1.push(line.to_owned());
            }
        }
        Rc::new(out)
    })
}

// The queue's text `own` with the waits of `staging`'s `lines` joined (the module's doc); `own` as it is where it is no builders' queue.
fn joined(own: &str, lines: &[String]) -> String {
    let Ok(mut entries) = parse(own) else {
        return own.to_owned();
    };
    let mut text: Vec<String> = own.lines().map(str::to_owned).collect();
    let mut changed = false;
    // each line read by itself, so one that is no entry hides no other
    let theirs = lines.iter().filter_map(|l| parse(l).ok()).flatten();
    for s in theirs.filter(|s| !s.waits.is_empty()) {
        if let Some(e) = entries.iter_mut().rfind(|e| same(e, &s)) {
            let had = e.waits.len();
            for w in s.waits {
                if !e.waits.contains(&w) {
                    e.waits.push(w);
                }
            }
            if e.waits.len() > had {
                text[e.line - 1] = e.text();
                changed = true;
            }
        } else if !entries.iter().any(|e| shares(e, &s)) {
            text.push(s.text());
            changed = true;
        }
    }
    if changed {
        text.join("\n") + "\n"
    } else {
        own.to_owned()
    }
}

// Whether two entries are of the same kind and tasks, in any order.
fn same(a: &Entry, b: &Entry) -> bool {
    a.kind == b.kind
        && a.tasks.len() == b.tasks.len()
        && a.tasks.iter().all(|t| b.tasks.contains(t))
}

// Whether two entries name a task in common.
fn shares(a: &Entry, b: &Entry) -> bool {
    a.tasks.iter().any(|t| b.tasks.contains(t))
}

#[cfg(test)]
mod tests;

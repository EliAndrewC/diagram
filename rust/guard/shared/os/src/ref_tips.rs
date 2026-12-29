// WHERE A BRANCH STANDS, ASKED OF GIT ONCE A READING. A ranking asks it of `staging` and `develop` at every read of their spec files,
// each ask a git process: 61,479 of them in 30 minutes, 18% of all git calls (S1573,
// specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1573-git-processes/results.md). So while a [`Reading`] stands on a thread, git's first
// answer for a ref serves every later ask of the repository, whichever of its trees asks.
//
// A READING STARTS WITH NOTHING, one inside another too: a ranking is kept under a print of the refs taken just before it
// (`builder_queue::policy::kept`), and an answer older than that print would be kept as the newer refs' ranking. Outside a reading every ask
// is git's, so no long-lived process (the lane's runner) holds an answer past its ranking. What outlives the reading is read at the commit
// a ref stood at, never by the ref's name, which may have moved since it was asked.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use crate::tool::command;

// Each answer, by the repository's common directory and the name asked.
type Tips = HashMap<(PathBuf, String), String>;

thread_local! {
    // The answers of the reading that stands on this thread; none where none does.
    static TIPS: RefCell<Option<Tips>> = const { RefCell::new(None) };
    // What a name that opens with an object's whole id stood at (`<commit>:specs`), kept for good, a reading or none: the id names its content, so
    // no later ask can answer otherwise. One line for each tip asked of; `make builder-brief`, whose steps are no one reading, asked 16 times.
    static OF_IDS: RefCell<BTreeMap<(PathBuf, String), String>> = const { RefCell::new(BTreeMap::new()) };
}

// A reading's length. The answers of the one it stands in are put back at its end.
#[must_use = "the answers are kept only while the reading is held"]
pub struct Reading(Option<Tips>);

impl Reading {
    // A reading begun on this thread, nothing answered yet.
    pub fn begin() -> Self {
        Self(TIPS.replace(Some(Tips::new())))
    }
}

impl Drop for Reading {
    fn drop(&mut self) {
        let outer = self.0.take();
        if outer.is_none() {
            crate::objects::end();
            crate::made::end();
        }
        TIPS.set(outer);
    }
}

// Whether a [`Reading`] stands on this thread.
pub(crate) fn standing() -> bool {
    TIPS.with_borrow(Option::is_some)
}

// Whether `name` opens with an object's whole id, what is asked of it after (`:specs`).
fn of_id(name: &str) -> bool {
    name.bytes().take_while(u8::is_ascii_hexdigit).count() >= 40
}

// Whether every tree of a repository reads `name` alike: a full ref, or an object's whole id, each with what is asked of it (`:specs`).
fn shared(name: &str) -> bool {
    name.starts_with("refs/") || of_id(name)
}

// `name`'s commit where a [`Reading`] stands and keeps it ([`id`]), so that all it asks of a branch is asked of one commit; else `name`.
#[must_use]
pub fn pinned(dir: &Path, name: &str) -> String {
    (name.starts_with("refs/") && standing())
        .then(|| id(dir, name))
        .flatten()
        .unwrap_or_else(|| name.to_owned())
}

// The id `name` stands at in the repository `dir` is in: git's first answer while a [`Reading`] stands, for a name every tree of the
// repository reads alike, and for good where the name opens with an id. A ref that is not there, or a git that failed, is asked again.
#[must_use]
pub fn id(dir: &Path, name: &str) -> Option<String> {
    let fixed = of_id(name);
    if !fixed && (!shared(name) || !standing()) {
        return now(dir, name);
    }
    let home = karo_text::layout::common_dir(dir).unwrap_or_else(|| dir.to_path_buf());
    let key = (home, name.to_owned());
    let kept = if fixed {
        OF_IDS.with_borrow(|ids| ids.get(&key).cloned())
    } else {
        TIPS.with_borrow(|t| t.as_ref()?.get(&key).cloned())
    };
    if kept.is_some() {
        return kept;
    }
    let id = now(dir, name)?;
    if fixed {
        OF_IDS.with_borrow_mut(|ids| ids.insert(key, id.clone()));
    } else {
        TIPS.with_borrow_mut(|t| t.as_mut().map(|t| t.insert(key, id.clone())));
    }
    Some(id)
}

// [`id`] as git gives it at this moment.
fn now(dir: &Path, name: &str) -> Option<String> {
    let args = ["rev-parse", "--verify", "--quiet", name];
    let out = crate::spawn::output(command("git").arg("-C").arg(dir).args(args)).ok()?;
    let id = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    (out.status.success() && !id.is_empty()).then_some(id)
}

#[cfg(test)]
mod tests;

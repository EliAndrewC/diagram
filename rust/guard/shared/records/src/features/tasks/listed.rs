// A REVISION'S SPEC FILES READ BY OBJECT ID. Asked for `<rev>:<path>`, git reads the revision's trees again from the top for each
// name, about 1.2 ms a name with some 440 features under `specs/`: 2,999 names took 3.7 s of processor time where one listing of the
// whole spec root took 0.05 s and the same files by their ids 1.2 s (docs/process/audits/spec-names-listed.md). One ranking asked
// thousands of names, each file in the three places a feature may stand.
//
// So a call that asks many names lists the spec root once and reads its files by id. What is kept in the process answers later calls:
// the listing under the id of the tree it lists, asked of git at every call, or once a ranking (`karo_os::ref_tips`), so that a moved
// branch is seen, and each file's text under its own id. An id names its content, so neither can go stale; both are dropped as the listings that name them are replaced. Of the
// commits asked by their ids the last few listings are kept (`recent.rs`), so that a filing's two ends, read in turn, are listed once each.

use std::cell::Cell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, PoisonError};

use crate::features::recent::{is_id, Recent};
use karo_os::ref_tips;

// The names from which a call lists the spec root rather than asks git by name: a listing and its `rev-parse` cost about what 48 names
// do (0.06 s against 1.2 ms a name, 2026-12-24). A GUESS knob: it moves cost alone, the texts read are the same.
// PROCESS: GUESS
pub const LIST_FROM: usize = 48;

// Each file of a spec root, its path from there to its object's id.
type Files = HashMap<String, String>;

// A listing with the id of the tree it lists.
type Listing = (String, Arc<Files>);

struct Kept {
    // By the directory git runs in and the revision's name.
    listings: BTreeMap<(PathBuf, String), Listing>,
    // Of commits asked by their ids, by the directory and the id of the tree listed.
    commits: Recent<(PathBuf, String), Listing>,
    texts: BTreeMap<String, Arc<str>>,
    // What a reader made of a spec root ([`of_root`]), by the root's id and the reader's own words.
    made: BTreeMap<(String, String), String>,
}

const fn nothing() -> Mutex<Kept> {
    Mutex::new(Kept {
        listings: BTreeMap::new(),
        commits: Recent::new(),
        texts: BTreeMap::new(),
        made: BTreeMap::new(),
    })
}

#[cfg(not(test))]
static KEPT: Mutex<Kept> = nothing();

// In this crate's test build what is kept is the thread's own: the commits other tests ask beside it would push a test's listings out of
// the last few between two of its reads.
#[cfg(test)]
thread_local! {
    // PROCESS: NONE (a test build's store)
    static KEPT: Mutex<Kept> = const { nothing() };
}

thread_local! {
    // How many reads of a revision git has failed on this thread. One that failed reads as a file or a feature that is not there, so
    // what was made over it is not kept ([`of_root`]); another thread's failure says nothing of this one's reading.
    // PROCESS: NONE
    static FAILED: Cell<usize> = const { Cell::new(0) };
}

// Said by a reader of a revision whose git failed.
pub(in crate::features) fn failed() {
    FAILED.set(FAILED.get() + 1);
}

// What `read` gives, and whether no git failed under it.
pub(in crate::features) fn whole<T>(read: impl FnOnce() -> T) -> (T, bool) {
    let before = FAILED.get();
    let given = read();
    (given, FAILED.get() == before)
}

fn kept<T>(f: impl FnOnce(&mut Kept) -> T) -> T {
    let with = |kept: &Mutex<Kept>| f(&mut kept.lock().unwrap_or_else(PoisonError::into_inner));
    #[cfg(not(test))]
    return with(&KEPT);
    #[cfg(test)]
    KEPT.with(with)
}

impl Kept {
    fn all(&self) -> impl Iterator<Item = &Listing> {
        let commits = self.commits.iter().map(|(_, l)| l);
        self.listings.values().chain(commits)
    }

    // Whether a listing is kept that may be `rev`'s: its own by its name, or any there where it is a commit's id.
    fn may_hold(&self, dir: &Path, rev: &str) -> bool {
        if is_id(rev) {
            let named = self.listings.keys().any(|(d, _)| d == dir);
            named || self.commits.iter().any(|((d, _), _)| d == dir)
        } else {
            let key = (dir.to_path_buf(), rev.to_owned());
            self.listings.contains_key(&key)
        }
    }

    fn keep(&mut self, dir: &Path, rev: &str, listing: Listing) {
        let dir = dir.to_path_buf();
        if is_id(rev) {
            self.commits.put((dir, listing.0.clone()), listing);
        } else {
            self.listings.insert((dir, rev.to_owned()), listing);
        }
    }

    // The texts and the readings that no listing kept names, dropped.
    fn drop_unnamed(&mut self) {
        let lists: Vec<Listing> = self.all().cloned().collect();
        let named: HashSet<&String> = lists.iter().flat_map(|l| l.1.values()).collect();
        self.texts.retain(|id, _| named.contains(id));
        let roots: HashSet<&String> = lists.iter().map(|l| &l.0).collect();
        self.made.retain(|(id, _), _| roots.contains(id));
    }
}

fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let out = karo_os::spawn::output(Command::new("git").arg("-C").arg(dir).args(args)).ok()?;
    let said = out.status.success().then_some(out.stdout)?;
    Some(karo_text::lossy::owned(said))
}

// The id of `rev`'s spec root, asked once a ranking ([`ref_tips`]); none where it has none.
fn root(dir: &Path, rev: &str) -> Option<String> {
    ref_tips::id(dir, &format!("{}:specs", ref_tips::pinned(dir, rev)))
}

// What `read` makes of `rev`'s spec root alone, told from other readers' by `what`: kept while a listing of that root is, so that a text
// one ranking asks for many times is put together once. With no listing kept it is read each time. `read` is given the revision to read:
// the commit `rev` stands at where its text is kept, so that a branch that moves meanwhile gives no text of another root. A branch's root
// is listed first where the listing kept is of an older one: a commit's id asked for few names is not listed ([`files`]), so each text made
// after a move was read by git itself, and none was kept.
pub fn of_root(dir: &Path, rev: &str, what: &str, read: impl FnOnce(&str) -> String) -> String {
    let found = kept(|k| k.may_hold(dir, rev))
        .then(|| ref_tips::id(dir, rev))
        .flatten()
        .and_then(|at| Some((root(dir, &at)?, at)));
    let Some((id, at)) = found else {
        return read(rev);
    };
    let key = (id, what.to_owned());
    if let Some(text) = kept(|k| k.made.get(&key).cloned()) {
        return text;
    }
    let (text, good) = whole(|| {
        if !is_id(rev) {
            let _ = listing(dir, rev, &key.0, true);
        }
        read(&at)
    });
    if good {
        kept(|k| {
            if k.all().any(|l| l.0 == key.0) {
                k.made.insert(key, text.clone());
            }
        });
    }
    text
}

// The files of `rev`'s spec root, where a call that asks `names` names is served by a listing; none where it asks git by name.
fn files(dir: &Path, rev: &str, names: usize) -> Option<Arc<Files>> {
    let many = names >= LIST_FROM;
    if !many && !kept(|k| k.may_hold(dir, rev)) {
        return None;
    }
    listing(dir, rev, &root(dir, rev)?, many || !is_id(rev))
}

// The files of the spec root whose id is `root`, kept as `rev`'s: by a listing kept of that tree under any name, else, where git is to be
// asked (`ask`), by git's. None where neither gives one.
fn listing(dir: &Path, rev: &str, root: &str, ask: bool) -> Option<Arc<Files>> {
    let same = kept(|k| k.all().find(|l| l.0 == root).cloned());
    if let Some(listing) = same {
        let files = Arc::clone(&listing.1);
        kept(|k| k.keep(dir, rev, listing));
        return Some(files);
    }
    if !ask {
        return None;
    }
    let listed = git(dir, &["ls-tree", "-r", "-z", "--full-tree", root])?;
    // `<mode> <type> <oid>\t<path>`
    let blob = |line: &str| {
        let (head, path) = line.split_once('\t')?;
        let (_, id) = head.split_once(" blob ")?;
        Some((path.to_owned(), id.to_owned()))
    };
    let files: Arc<Files> = Arc::new(listed.split('\0').filter_map(blob).collect());
    kept(|k| {
        k.keep(dir, rev, (root.to_owned(), Arc::clone(&files)));
        k.drop_unnamed();
    });
    Some(files)
}

// What a path of the spec root's listing opens with where it stands in the directory `path`, from the repository's root: "" for the spec
// root itself, none where `path` is outside it.
pub(super) fn own(path: &str) -> Option<String> {
    let rest = path.trim_end_matches('/').strip_prefix("specs")?;
    if rest.is_empty() {
        return Some(String::new());
    }
    Some(format!("{}/", rest.strip_prefix('/')?))
}

// The files anywhere under the directories `dirs`, each path from the repository's root, in order, as a kept listing of `rev`'s spec root
// has them; none at all where none is kept or a directory is outside it, and git is to be asked.
pub(in crate::features) fn under(dir: &Path, rev: &str, dirs: &[String]) -> Option<Vec<String>> {
    let own: Vec<String> = dirs.iter().map(|d| own(d)).collect::<Option<_>>()?;
    let files = files(dir, rev, 0)?;
    let within = |p: &&String| own.iter().any(|d| p.starts_with(d.as_str()));
    let mut found: Vec<String> = files
        .keys()
        .filter(within)
        .map(|p| format!("specs/{p}"))
        .collect();
    found.sort_unstable();
    Some(found)
}

// The files `rels` of `rev`'s spec root under `dir`, each `None` where it holds none; none at all where the call is to ask git by name:
// it asks few names with no listing kept, or git gave no listing.
pub(super) fn read(
    dir: &Path,
    rev: &str,
    rels: &[impl AsRef<str>],
) -> Option<HashMap<String, Option<String>>> {
    let files = files(dir, rev, rels.len())?;
    let mut texts: HashMap<&str, Arc<str>> = HashMap::new();
    let mut asked: Vec<&str> = Vec::new();
    kept(|k| {
        for id in rels.iter().filter_map(|r| files.get(r.as_ref())) {
            match k.texts.get(id) {
                Some(t) => _ = texts.insert(id, Arc::clone(t)),
                None => asked.push(id),
            }
        }
    });
    asked.sort_unstable();
    asked.dedup();
    if !asked.is_empty() {
        let mut got = asked.iter().map(|id| ((*id).to_owned(), None)).collect();
        super::batch(dir, &mut got, &asked, &str::to_owned);
        kept(|k| {
            for id in asked {
                if let Some(text) = got.remove(id).flatten() {
                    let text: Arc<str> = text.into();
                    k.texts.insert(id.to_owned(), Arc::clone(&text));
                    texts.insert(id, text);
                }
            }
        });
    }
    let text = |r: &str| texts.get(files.get(r)?.as_str()).map(|t| t.to_string());
    let read = rels.iter().map(AsRef::as_ref);
    Some(read.map(|r| (r.to_owned(), text(r))).collect())
}

#[cfg(test)]
mod tests;

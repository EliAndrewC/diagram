//! The earlier texts of a plan's blocks (feature 449 T066): the digests a verdict was written at, kept in the clone's git directory
//! (feature 405 T102, `plan_seen.py`), and plan.md's versions read from git newest first, in chunks, only as far back as a question
//! needs (D63). Where nothing can be read it knows nothing, and a block's earlier text found nowhere is no typo: the conservative side.
//!
//! A VERSION IS THE WHOLE PLAN AT ITS COMMIT (477 T331): a plan rolled over into `plan/` parts (477 T238) is read with each part it
//! lists at that commit (`plan_parts::full_with`), and the versions are the commits that changed plan.md or a part - so a section
//! edited in its part has its earlier texts, where reading plan.md's commits alone found none.
//!
//! EACH VERSION IS FETCHED AND PARSED ONCE A PROCESS (451 T457): a version, a commit's plan.md, never changes, so its blocks and task
//! sections are indexed by digest the first time any History reads it, kept for the thread's life and shared by every History and
//! question after. WHY: a landing's first pass asked 69 questions a task, each over a fresh History, and each question parsed every
//! version it walked again - a block whose earlier text is found nowhere walks all of them - so one task cost 16,773 parses of a 1 MB
//! plan.md with 477 versions (63 s), and a batch of 35 tasks 34 minutes, growing with every commit. A History's own list of versions
//! is never shared: the landing commits between its questions, and its callers read at different references.
//!
//! AND EACH VERSION'S DIGESTS ARE KEPT ON DISK FOR EVERY PROCESS AFTER (451 T465, `history/index.rs`): a walk over a commit the
//! index covers is a lookup, and only the version a question returns is fetched for its text, so a process reads from git only
//! the versions committed since the index last caught up, and those answers. WHY: after T457 the one indexing pass still cost
//! about 5 s in each process that asked - a landing's tick checks, `plan push`, the push table's plan row.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::sections::{block_digest, digest, digests};
use crate::codeid::common_git_dir;
use index::Index;
use l7r_shared::speckit::archive::plan_parts;

mod index;

const DIR: &str = "plan-seen";
/// Versions of plan.md read per `cat-file --batch` while a block's earlier text is sought (D63).
const CHUNK: usize = 25;
/// The wall-clock limit of one `cat-file --batch`, past which it is killed and the gate fails red naming it (477 T530); a knob,
/// UNRESEARCHED, 60 times the ~5 s indexing pass (451 T465).
/// PROCESS: GUESS
const LIMIT: Duration = Duration::from_secs(300);

fn store(plan: &Path) -> Option<PathBuf> {
    git_dir_of(plan.parent()?).map(|d| d.join(DIR))
}

/// The common git directory of `dir`, one `git rev-parse` process.
fn git_dir_of(dir: &Path) -> Option<PathBuf> {
    #[cfg(test)]
    GIT_DIRS.with(|n| n.set(n.get() + 1));
    common_git_dir(dir)
}

/// Keep each (digest, text) a verdict was written at, whether or not that version was ever committed.
pub(super) fn keep(plan: &Path, pairs: &[(String, String)]) {
    if let Some(dir) = store(plan) {
        let _ = std::fs::create_dir_all(&dir);
        for (sha, text) in pairs {
            let _ = std::fs::write(dir.join(format!("{sha}.txt")), text);
        }
    }
}

/// The text kept for `sha` in `store` (the git directory's `plan-seen/`), where one is.
fn recall(store: Option<PathBuf>, sha: &str) -> Option<String> {
    if sha.is_empty() || !sha.chars().all(char::is_alphanumeric) {
        return None;
    }
    std::fs::read_to_string(store?.join(format!("{sha}.txt"))).ok()
}

/// One version of plan.md, indexed: each block's key -> (its block digest, its text), and each task -> (its section's digest, the
/// section), every string interned. Keys are unique within a version (`blocks` numbers a repeated heading `#2`), so a lookup is the
/// walk's `find`.
#[derive(Default)]
struct Version {
    blocks: HashMap<Rc<str>, (Rc<str>, Rc<str>)>,
    sections: HashMap<Rc<str>, (Rc<str>, Rc<str>)>,
    /// Whether it was read whole from git (451 T465): only such a version is kept in the index on disk.
    whole: bool,
}

impl Version {
    fn of(text: &str) -> Self {
        let (blocks, sections) = digests::of(text);
        let interned = |all: Vec<(String, String, String)>| {
            all.into_iter()
                .map(|(key, sha, text)| (intern(key), (intern(sha), intern(text))))
                .collect()
        };
        Version {
            blocks: interned(blocks),
            sections: interned(sections),
            whole: false,
        }
    }

    /// Its blocks when `block`, else its task sections.
    fn map(&self, block: bool) -> &HashMap<Rc<str>, (Rc<str>, Rc<str>)> {
        if block {
            &self.blocks
        } else {
            &self.sections
        }
    }

    /// The text at `key` (a block's key or a task) of `index` whose digest is `sha`.
    fn at(index: &HashMap<Rc<str>, (Rc<str>, Rc<str>)>, key: &str, sha: &str) -> Option<String> {
        index
            .get(key)
            .filter(|(at, _)| &**at == sha)
            .map(|(_, text)| String::from(&**text))
    }
}

thread_local! {
    /// Every version read on this thread, by its path in the repository and then its commit: a commit names one content.
    static VERSIONS: RefCell<HashMap<String, HashMap<String, Rc<Version>>>> = RefCell::new(HashMap::new());
    /// Each plan's list of versions by (its path, the commit its reference named), read by [`History::load_revisions`].
    static LISTS: RefCell<HashMap<(PathBuf, String), Listed>> = RefCell::new(HashMap::new());
    /// Each distinct string once: a key, digest, block or section unchanged across versions is held by all of them.
    static TEXTS: RefCell<std::collections::HashSet<Rc<str>>> = RefCell::new(std::collections::HashSet::new());
    /// The digest index of each plan path, by its file (451 T465): read from disk once a thread, and again where a walk meets a
    /// commit it does not cover.
    static INDEXES: RefCell<HashMap<PathBuf, Shared>> = RefCell::new(HashMap::new());
}

type Shared = Rc<RefCell<Index>>;

fn intern(text: String) -> Rc<str> {
    TEXTS.with(|texts| {
        let mut texts = texts.borrow_mut();
        if let Some(have) = texts.get(text.as_str()) {
            return Rc::clone(have);
        }
        let rc: Rc<str> = Rc::from(text);
        texts.insert(Rc::clone(&rc));
        rc
    })
}

fn cached(rel: &str, commit: &str) -> Option<Rc<Version>> {
    VERSIONS.with(|v| v.borrow().get(rel).and_then(|at| at.get(commit)).cloned())
}

fn remember(rel: &str, commit: &str, version: Version) -> Rc<Version> {
    let version = Rc::new(version);
    VERSIONS.with(|v| {
        let mut v = v.borrow_mut();
        let at = v.entry(rel.to_owned()).or_default();
        at.insert(commit.to_owned(), Rc::clone(&version));
    });
    version
}

/// (plan.md's commits at a reference, newest first; its path in the repository).
type Listed = Rc<(Vec<String>, String)>;

/// plan.md's earlier versions, newest first.
pub(super) struct History {
    path: PathBuf,
    reference: String,
    revisions: RefCell<Option<Listed>>,
    /// The index this History reads and its file (none outside a repository: an index of this History's own, never written).
    index: RefCell<Option<(Option<PathBuf>, Shared)>>,
    /// Whether this History has read the file again since it met a commit the index did not cover.
    reread: std::cell::Cell<bool>,
    /// Its common git directory, looked up once (462 T543: `make plan-delta F=451` started a `git rev-parse` for each kept text it
    /// sought, 413 a call, about 2 s of its 2.4 s on a copy).
    git_dir: std::cell::OnceCell<Option<PathBuf>>,
}

impl History {
    pub(super) fn new(plan: &Path, reference: &str) -> Self {
        Self {
            path: plan.to_owned(),
            reference: reference.to_owned(),
            revisions: RefCell::new(None),
            index: RefCell::new(None),
            reread: std::cell::Cell::new(false),
            git_dir: std::cell::OnceCell::new(),
        }
    }

    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    fn dir(&self) -> &Path {
        self.path.parent().unwrap_or(Path::new("."))
    }

    fn git_dir(&self) -> Option<PathBuf> {
        self.git_dir.get_or_init(|| git_dir_of(self.dir())).clone()
    }

    fn git(&self, args: &[&str]) -> String {
        let done = Command::new("git")
            .arg("-C")
            .arg(self.dir())
            .args(args)
            .output();
        done.map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default()
    }

    fn name(&self) -> String {
        self.path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    }

    /// The versions at the reference's commit: listed once a thread for each commit the reference names when asked (`git log` over
    /// the path walks the whole repository's history, 0.3 s at 19,603 commits, measured 2026-11-27, and the first pass made 70
    /// Histories), so a commit made between two Histories gives the second its own list.
    fn load_revisions(&self) {
        if self.revisions.borrow().is_some() {
            return;
        }
        let at = self.git(&[
            "rev-parse",
            "--verify",
            "-q",
            &format!("{}^{{commit}}", self.reference),
        ]);
        let key = (self.path.clone(), at.trim().to_owned());
        let listed = LISTS.with(|l| l.borrow().get(&key).cloned());
        let listed = listed.unwrap_or_else(|| {
            let listed = Rc::new(self.list());
            LISTS.with(|l| l.borrow_mut().insert(key, Rc::clone(&listed)));
            listed
        });
        *self.revisions.borrow_mut() = Some(listed);
    }

    /// (plan.md's commits at the reference, newest first; its path in the repository).
    fn list(&self) -> (Vec<String>, String) {
        let name = self.name();
        let mut rel = self
            .git(&["ls-files", "--full-name", "--", &name])
            .trim()
            .to_owned();
        if rel.is_empty() {
            rel = self.git(&["rev-parse", "--show-prefix"]).trim().to_owned() + &name;
        }
        // a commit that changed only a rolled-over part is a version of the plan too (477 T331)
        let revs = self.git(&[
            "log",
            "--format=%H",
            &self.reference,
            "--",
            &name,
            plan_parts::DIR,
        ]);
        (revs.split_whitespace().map(str::to_owned).collect(), rel)
    }

    /// The index of `rel` this History reads: the thread's, loaded from the clone's git directory on its first use there.
    fn index(&self, revs: &[String], rel: &str) -> (Option<PathBuf>, Shared) {
        if let Some(have) = &*self.index.borrow() {
            return have.clone();
        }
        let file = self.git_dir().map(|d| index::file(&d, rel));
        let shared = file.as_ref().map_or_else(Shared::default, |file| {
            let have = INDEXES.with(|i| i.borrow().get(file).cloned());
            have.unwrap_or_else(|| {
                let shared = Rc::new(RefCell::new(self.load(file, revs, rel)));
                INDEXES.with(|i| i.borrow_mut().insert(file.clone(), Rc::clone(&shared)));
                shared
            })
        });
        *self.index.borrow_mut() = Some((file, shared));
        self.index.borrow().clone().unwrap_or_default()
    }

    /// The index on disk at `file`, kept only where one commit it covers, parsed now, has the digests it records - the first of
    /// `revs` it covers, else the one it took last (the canary: a parser that digests differently drops the file, never answers
    /// from it; an index that covers nothing is kept).
    fn load(&self, file: &Path, revs: &[String], rel: &str) -> Index {
        let read = index::read(file);
        let probe = revs
            .iter()
            .map(String::as_str)
            .find(|r| read.covers(r).is_some());
        let Some(probe) = probe.or_else(|| read.last_added()).map(str::to_owned) else {
            return read;
        };
        let version = cached(rel, &probe).or_else(|| {
            let got = fetch(self.dir(), &[probe.as_str()], rel).pop().flatten()?;
            Some(remember(rel, &probe, got))
        });
        let id = read.covers(&probe).unwrap_or_default();
        match version {
            Some(version) if index::entries(&version) == read.entries_of(id) => read,
            _ => Index::default(),
        }
    }

    /// Read the versions of the chunk at `from` that neither this thread nor the index holds, in one `cat-file --batch`, into the
    /// thread's store and the index.
    fn load_chunk(&self, from: usize, revs: &[String], rel: &str, index: &Shared) {
        let chunk = &revs[from..(from + CHUNK).min(revs.len())];
        let unread: Vec<&str> = chunk
            .iter()
            .map(String::as_str)
            .filter(|c| cached(rel, c).is_none() && index.borrow().covers(c).is_none())
            .collect();
        let got = fetch(self.dir(), &unread, rel);
        for (commit, version) in unread.into_iter().zip(got) {
            match version {
                Some(version) => index
                    .borrow_mut()
                    .add(commit, &remember(rel, commit, version)),
                // a version that cannot be read is read as empty, as the walk read it, and never kept on disk: it may be a passing failure
                None => drop(remember(rel, commit, Version::of(""))),
            }
        }
    }

    /// The version at `commit` read from git alone (an index's hit: the text it returns), kept for the thread.
    fn one(&self, rel: &str, commit: &str) -> Rc<Version> {
        let got = fetch(self.dir(), &[commit], rel).pop().flatten();
        remember(rel, commit, got.unwrap_or(Version::of("")))
    }

    /// The text the first version, newest first, holding `key` (a block's key when `block`, else a task) at the digest `sha` had.
    fn first(&self, block: bool, key: &str, sha: &str) -> Option<String> {
        self.load_revisions();
        let store = self.revisions.borrow().clone()?;
        let (revs, rel) = &*store;
        let (file, index) = self.index(revs, rel);
        let mut found = None;
        let mut i = 0;
        while i < revs.len() {
            let commit = revs[i].as_str();
            let covered = index.borrow().covers(commit);
            let version = match (cached(rel, commit), covered) {
                (Some(version), covered) => {
                    // a version read for another reason (a canary, a dropped index) is caught up here
                    if version.whole && covered.is_none() {
                        index.borrow_mut().add(commit, &version);
                    }
                    version
                }
                (None, Some(id)) if !index.borrow().holds(block, key, sha, id) => {
                    i += 1;
                    continue;
                }
                (None, Some(_)) => {
                    let kept = file
                        .as_deref()
                        .and_then(|f| kept_text(f, commit, block, key, sha));
                    if kept.is_some() {
                        found = kept;
                        break;
                    }
                    self.one(rel, commit)
                }
                (None, None) => {
                    if let Some(file) = file.as_ref().filter(|_| !self.reread.replace(true)) {
                        // another process may have indexed it since this thread read the file
                        let on_disk = self.load(file, revs, rel);
                        index.borrow_mut().absorb(on_disk);
                        continue;
                    }
                    self.load_chunk(i, revs, rel, &index);
                    continue;
                }
            };
            found = Version::at(version.map(block), key, sha);
            if let Some(text) = &found {
                if let Some(path) = file.as_deref().filter(|_| version.whole) {
                    index::keep_text(&index::text_file(path, commit, block, key), text);
                }
                break;
            }
            i += 1;
        }
        if let Some(file) = file.filter(|_| index.borrow().dirty) {
            let on_disk = self.load(&file, revs, rel);
            index::save(&file, &mut index.borrow_mut(), on_disk);
        }
        found
    }

    /// The text a block had when its digest was `sha`, as its verdict kept it or from the plan's history.
    pub(super) fn block(&self, key: &str, sha: &str) -> Option<String> {
        if let Some(kept) =
            recall(self.git_dir().map(|d| d.join(DIR)), sha).filter(|k| block_digest(k) == sha)
        {
            return Some(kept);
        }
        self.first(true, key, sha)
    }

    /// A task section's text at `sha`: kept by its verdict's record (`record::record_task`, 467 T15 - T87's sections were judged
    /// uncommitted, so git never held them and each round's bundle said every block was new), else read from git.
    pub(super) fn section(&self, task: &str, sha: &str) -> Option<String> {
        if let Some(kept) =
            recall(self.git_dir().map(|d| d.join(DIR)), sha).filter(|k| digest(k.as_bytes()) == sha)
        {
            return Some(kept);
        }
        self.first(false, task, sha)
    }
}

/// The text kept beside the index `file` that `key` had at `commit`, where its digest is still `sha`.
fn kept_text(file: &Path, commit: &str, block: bool, key: &str, sha: &str) -> Option<String> {
    let path = index::text_file(file, commit, block, key);
    let text = std::fs::read_to_string(&path).ok()?;
    let at = if block {
        block_digest(&text)
    } else {
        digest(text.as_bytes())
    };
    // a hit is a read: touched, so the texts' prune keeps it (451 T478)
    (at == sha).then(|| index::touch(&path)).map(|()| text)
}

/// Each of `revs`' version of `rel`, read WHOLE (477 T331: a plan rolled over into `plan/` parts read with each part it lists, at
/// the same commit, `plan_parts::full_with`) by two `cat-file --batch` at most - the plans, then the parts they list - and parsed;
/// None for one that could not be read whole, a listed part missing included.
fn fetch(dir: &Path, revs: &[&str], rel: &str) -> Vec<Option<Version>> {
    let heads = blobs(
        dir,
        &revs
            .iter()
            .map(|r| format!("{r}:{rel}"))
            .collect::<Vec<_>>(),
    );
    #[cfg(test)]
    count(revs.len(), revs.len());
    let base = rel
        .rsplit_once('/')
        .map_or(String::new(), |(d, _)| format!("{d}/"));
    let at_rev = |r: &str, part: &str| format!("{r}:{base}{part}");
    let asks: Vec<String> = revs
        .iter()
        .zip(&heads)
        .flat_map(|(r, head)| {
            plan_parts::listed(head.as_deref().unwrap_or_default())
                .into_iter()
                .map(|part| at_rev(r, &part))
        })
        .collect();
    let parts: HashMap<String, Option<String>> =
        asks.iter().cloned().zip(blobs(dir, &asks)).collect();
    revs.iter()
        .zip(heads)
        .map(|(r, head)| {
            let head = head?;
            let missing = std::cell::Cell::new(false);
            let whole = plan_parts::full_with(&|f| {
                if f == plan_parts::PLAN {
                    return Some(head.clone());
                }
                let got = parts.get(&at_rev(r, f)).cloned().flatten();
                missing.set(missing.get() || got.is_none());
                got
            });
            (!missing.get()).then(|| Version {
                whole: true,
                ..Version::of(&whole)
            })
        })
        .collect()
}

/// Each object `names` (`<rev>:<path>`) names, read by one `cat-file --batch`; None for one that could not be read whole.
fn blobs(dir: &Path, names: &[String]) -> Vec<Option<String>> {
    if names.is_empty() {
        return Vec::new();
    }
    let input: String = names.iter().flat_map(|n| [n.as_str(), "\n"]).collect();
    let got = batch(dir, &input).unwrap_or_default();
    let mut at = 0;
    let mut out = Vec::new();
    for _ in names {
        let end = got[at..]
            .iter()
            .position(|b| *b == b'\n')
            .map_or(got.len(), |p| at + p);
        let head = String::from_utf8_lossy(&got[at..end]).into_owned();
        let size: Option<usize> = head.split_whitespace().nth(2).and_then(|s| s.parse().ok());
        let body = size.and_then(|size| got.get(end + 1..end + 1 + size));
        at = size.map_or(end + 1, |size| end + size + 2).min(got.len());
        out.push(body.map(|body| String::from_utf8_lossy(body).into_owned()));
    }
    out
}

#[cfg(test)]
thread_local! {
    static COUNTS: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) };
}

/// (versions fetched, versions parsed) on this thread, for the tests (451 T457).
#[cfg(test)]
fn counted() -> (usize, usize) {
    COUNTS.with(std::cell::Cell::get)
}

/// The common git directories looked up on this thread, for the tests (462 T543).
#[cfg(test)]
fn git_dirs() -> usize {
    GIT_DIRS.with(std::cell::Cell::get)
}

#[cfg(test)]
thread_local! {
    static GIT_DIRS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
fn count(fetched: usize, parsed: usize) {
    COUNTS.with(|c| c.set((c.get().0 + fetched, c.get().1 + parsed)));
}

fn batch(dir: &Path, input: &str) -> Option<Vec<u8>> {
    let mut git = Command::new("git");
    git.arg("-C").arg(dir).args(["cat-file", "--batch"]);
    answered(git, input, LIMIT)
}

/// `command`'s standard output, `input` its standard input; none where it could not start. STILL RUNNING AT `limit` IT IS KILLED AND
/// THE GATE FAILS RED, the panic naming the command (477 T530): lane-472's gate sat silent 2h24m, then 1h26m, in `plan push`'s
/// `git cat-file --batch` on 2026-12-14, its snapshot older than T520's deadlock fix; a hang of any cause now ends at the limit.
fn answered(mut command: Command, input: &str, limit: Duration) -> Option<Vec<u8>> {
    let spawned = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let mut child = spawned.ok()?;
    // written on its own thread while the answers are read: written whole first, a batch past the pipe's buffer deadlocked, git
    // blocked writing its answers and this blocked writing the rest (477 T520, `make plan-delta F=477` stuck 2026-12-14)
    let writer = child.stdin.take().map(|mut pipe| {
        let input = input.to_owned();
        std::thread::spawn(move || {
            let _ = pipe.write_all(input.as_bytes());
        })
    });
    let reader = child.stdout.take().map(|mut pipe| {
        std::thread::spawn(move || {
            let mut got = Vec::new();
            let _ = std::io::Read::read_to_end(&mut pipe, &mut got);
            got
        })
    });
    let start = Instant::now();
    let ended = loop {
        if !matches!(child.try_wait(), Ok(None)) {
            break true;
        }
        if start.elapsed() >= limit {
            // std's kill(2) of this child alone, its pid its own (468 T190: never a computed pid)
            let _ = child.kill();
            break false;
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let _ = child.wait();
    writer.map(std::thread::JoinHandle::join);
    let got = reader.and_then(|r| r.join().ok()).unwrap_or_default();
    assert!(ended, "{}", stuck(&command, limit));
    Some(got)
}

/// The red line of a command killed at its limit, the command named as it was run.
fn stuck(command: &Command, limit: Duration) -> String {
    let words: Vec<String> = std::iter::once(command.get_program())
        .chain(command.get_args())
        .map(|w| w.to_string_lossy().into_owned())
        .collect();
    format!(
        "`{}` was still running after {} s and was killed: the gate fails here rather than hang (477 T530)",
        words.join(" "),
        limit.as_secs_f64()
    )
}

#[cfg(test)]
mod tests;

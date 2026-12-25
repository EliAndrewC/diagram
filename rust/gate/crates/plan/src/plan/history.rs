// The earlier texts of a plan's blocks, found by digest: the texts a verdict was written at, kept in the clone's git directory, and
// plan.md's versions read from git newest first, in chunks, only as far back as a question needs. Where nothing can be read it knows
// nothing, and a block whose earlier text is found nowhere is never taken for a typo's mend: that errs on the side of a review.
//
// A VERSION IS THE WHOLE PLAN AT ITS COMMIT: a plan rolled over into `plan/` parts is read with each part it lists at that commit
// (`plan_parts::full_with`), and the versions are the commits that changed plan.md or a part. From plan.md's commits alone, a section
// edited in its part would have no earlier text. A commit that changed a task's own file (`tasks/F498.T06.md`) is a version too: the plan
// with the sections of the files it changed ([`changed_files`]), so each text such a file ever had is in the version that wrote it.
//
// A FEATURE MOVES between the spec root's folders with its state, so a version is read where its commit has the plan ([`places`]), and
// the thread's stores and the index on disk name the plan by the first of those places wherever it stands: a move rereads nothing.
//
// EACH VERSION IS FETCHED AND PARSED ONCE A THREAD: a commit's plan never changes, so its blocks and task sections are indexed by digest
// the first time any History reads it, and every History and question after shares them. A landing asks many questions a task, each
// over a fresh History, and a block whose earlier text is found nowhere walks every version, so parsing them anew each time takes
// minutes and grows with every commit. The list of versions is shared only between Histories whose reference names the same commit:
// the landing commits between its questions, and its callers read at different references.
//
// EACH VERSION'S DIGESTS ARE KEPT ON DISK for the processes after (`history/index.rs`): a walk over a commit the index covers is a lookup,
// and only the version a question returns is fetched for its text, where no earlier process kept that. So a process reads from git one
// version to check the index by (the canary, [`History::load`]), the versions committed since the index last caught up, and the answers not
// yet kept. The list of the versions is kept beside it, so of the history too only what came since is walked ([`History::changing`]).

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
use l7r_records::features::archive::plan_parts;
use l7r_records::features::lookup::is_home_dir;
use l7r_records::features::spec_dir;
use l7r_records::features::task_file;
use l7r_records::features::{task_diff, task_view::with_sections};

mod index;

const DIR: &str = "plan-seen";
// Versions of plan.md read per `cat-file --batch` while a block's earlier text is sought.
const CHUNK: usize = 25;
// The wall-clock limit of one `cat-file --batch`, past which it is killed and the gate fails red naming it; a knob, UNRESEARCHED,
// 60 times the about 5 s that reading and indexing every version of a long plan takes.
// PROCESS: GUESS
const LIMIT: Duration = Duration::from_secs(300);

fn store(plan: &Path) -> Option<PathBuf> {
    git_dir_of(plan.parent()?).map(|d| d.join(DIR))
}

// The common git directory of `dir`, one `git rev-parse` process.
fn git_dir_of(dir: &Path) -> Option<PathBuf> {
    #[cfg(test)]
    GIT_DIRS.with(|n| n.set(n.get() + 1));
    common_git_dir(dir)
}

// Keep each (digest, text) a verdict was written at, whether or not that version was ever committed.
pub(super) fn keep(plan: &Path, pairs: &[(String, String)]) {
    if let Some(dir) = store(plan) {
        let _ = std::fs::create_dir_all(&dir);
        for (sha, text) in pairs {
            let _ = std::fs::write(dir.join(format!("{sha}.txt")), text);
        }
    }
}

// The text kept for `sha` in `store` (the git directory's `plan-seen/`), where one is.
fn recall(store: Option<PathBuf>, sha: &str) -> Option<String> {
    if sha.is_empty() || !sha.chars().all(char::is_alphanumeric) {
        return None;
    }
    std::fs::read_to_string(store?.join(format!("{sha}.txt"))).ok()
}

// One version of plan.md, indexed: each block's key -> (its block digest, its text), and each task -> (its section's digest, the
// section), every string interned. Keys are unique within a version (`blocks` numbers a repeated heading `#2`), so a lookup is the
// walk's `find`.
#[derive(Default)]
struct Version {
    blocks: HashMap<Rc<str>, (Rc<str>, Rc<str>)>,
    sections: HashMap<Rc<str>, (Rc<str>, Rc<str>)>,
    // Whether it was read whole from git: only such a version is kept in the index on disk.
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

    // Its blocks when `block`, else its task sections.
    fn map(&self, block: bool) -> &HashMap<Rc<str>, (Rc<str>, Rc<str>)> {
        if block {
            &self.blocks
        } else {
            &self.sections
        }
    }

    // The text at `key` (a block's key or a task) of `index` whose digest is `sha`.
    fn at(index: &HashMap<Rc<str>, (Rc<str>, Rc<str>)>, key: &str, sha: &str) -> Option<String> {
        index
            .get(key)
            .filter(|(at, _)| &**at == sha)
            .map(|(_, text)| String::from(&**text))
    }
}

thread_local! {
    // Every version read on this thread, by its path in the repository and then its commit: a commit names one content.
    static VERSIONS: RefCell<HashMap<String, HashMap<String, Rc<Version>>>> = RefCell::new(HashMap::new());
    // Each plan's list of versions by (its path, the commit its reference named), read by [`History::load_revisions`].
    static LISTS: RefCell<HashMap<(PathBuf, String), Listed>> = RefCell::new(HashMap::new());
    // Each distinct string once: a key, digest, block or section unchanged across versions is held by all of them.
    static TEXTS: RefCell<std::collections::HashSet<Rc<str>>> = RefCell::new(std::collections::HashSet::new());
    // The digest index of each plan path, by its file: read from disk once a thread, and again where a walk meets a commit it does
    // not cover.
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

// (plan.md's commits at a reference, newest first; the first of its [`places`], which names it).
type Listed = Rc<(Vec<String>, String)>;

// plan.md's earlier versions, newest first.
pub(super) struct History {
    path: PathBuf,
    reference: String,
    revisions: RefCell<Option<Listed>>,
    // The index this History reads and its file (none outside a repository: an index of this History's own, never written).
    index: RefCell<Option<(Option<PathBuf>, Shared)>>,
    // Whether this History has read the file again since it met a commit the index did not cover.
    reread: std::cell::Cell<bool>,
    // Its common git directory, looked up once: each kept text sought asks for it, and a `git rev-parse` for each would be hundreds of
    // processes a call, most of `make plan-delta`'s time.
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
        let done =
            l7r_base::spawn::output(Command::new("git").arg("-C").arg(self.dir()).args(args));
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

    // The versions at the reference's commit, listed once a thread for each commit the reference names when asked: `git log` over the
    // path walks the whole repository's history, and a landing makes many Histories. Keyed by the commit, so that a commit made
    // between two Histories gives the second its own list.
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
            let listed = Rc::new(self.list(at.trim()));
            LISTS.with(|l| l.borrow_mut().insert(key, Rc::clone(&listed)));
            listed
        });
        *self.revisions.borrow_mut() = Some(listed);
    }

    // (plan.md's commits at the reference, the commit `at`, at each of its places, newest first; the first of them).
    fn list(&self, at: &str) -> (Vec<String>, String) {
        let name = self.name();
        let mut rel = self
            .git(&["ls-files", "--full-name", "--", &name])
            .trim()
            .to_owned();
        if rel.is_empty() {
            rel = self.git(&["rev-parse", "--show-prefix"]).trim().to_owned() + &name;
        }
        let mut places = places(&rel);
        // a commit that changed only a rolled-over part, or a task's own file, is a version of the plan too
        let mut paths = task_files(self.dir(), &places);
        for place in &places {
            paths.push(from_top(place));
            paths.push(from_top(&beside(place, plan_parts::DIR)));
        }
        (self.changing(at, &paths, &places[0]), places.swap_remove(0))
    }

    // The commits up to `at` that changed one of `paths`, newest first. That walks the repository's whole history, some seconds of it, so
    // they are kept beside the index with the commit they were read at, and a later reading asks git only for what `at` holds and that
    // commit does not, less what that commit alone holds. So the branches that ask in turn (a filing's two ends, each builder's own) share
    // one list; kept for a descendant alone, each threw the other's away and walked the whole history again. Read whole again where git
    // knows the kept commit no more, or the paths asked are others.
    fn changing(&self, at: &str, paths: &[String], rel: &str) -> Vec<String> {
        let log = |range: &str| {
            let mut args = vec!["log", "--format=%H", range, "--"];
            args.extend(paths.iter().map(String::as_str));
            self.git(&args)
        };
        let file = self.git_dir().map(|d| index::file(&d, rel));
        let file = file.map(|f| f.with_extension("revs"));
        let kept = file.as_deref().map(std::fs::read_to_string);
        let kept = kept.and_then(Result::ok).unwrap_or_default();
        let asked = paths.join(" ");
        let old = kept
            .split_once('\n')
            .and_then(|(head, old)| Some((head.strip_suffix(&asked)?.trim_end(), old)));
        // none in common, or a commit git no longer has, prints nothing
        let shared = old.filter(|(was, _)| {
            !was.is_empty() && (*was == at || !self.git(&["merge-base", was, at]).trim().is_empty())
        });
        let revs = match shared {
            Some((was, old)) if was == at => old.to_owned(),
            Some((was, old)) => {
                let gone = self.git(&["rev-list", &format!("{at}..{was}")]);
                let gone: std::collections::HashSet<&str> = gone.lines().collect();
                let still = old.lines().filter(|c| !gone.contains(c));
                still.fold(log(&format!("{was}..{at}")), |all, c| all + c + "\n")
            }
            None => log(&self.reference),
        };
        // an empty list may be a git that failed, and is not kept
        if let Some(file) = file.filter(|_| !at.is_empty() && !revs.is_empty()) {
            let now = format!("{at} {asked}\n{revs}");
            if now != kept {
                index::put(&file, &now);
            }
        }
        revs.split_whitespace().map(str::to_owned).collect()
    }

    // The index of `rel` this History reads: the thread's, loaded from the clone's git directory on its first use there.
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

    // The index on disk at `file`, kept only where one commit it covers, parsed now, has the digests it records: the first of `revs`
    // it covers, else the one it took last. This is the canary: where the parser digests differently now, the file is dropped and
    // never answers. An index that covers nothing is kept.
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

    // Read the versions of the chunk at `from` that neither this thread nor the index holds, in one `cat-file --batch`, into the
    // thread's store and the index.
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
                // one that cannot be read counts as empty here and is never kept on disk, since the failure may be a passing one
                None => drop(remember(rel, commit, Version::of(""))),
            }
        }
    }

    // The version at `commit` read from git alone (an index's hit: the text it returns), kept for the thread.
    fn one(&self, rel: &str, commit: &str) -> Rc<Version> {
        let got = fetch(self.dir(), &[commit], rel).pop().flatten();
        remember(rel, commit, got.unwrap_or(Version::of("")))
    }

    // The text of `key` (a block's key when `block`, else a task) in the newest version that holds it at the digest `sha`.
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

    // The text a block had when its digest was `sha`, as its verdict kept it or from the plan's history.
    pub(super) fn block(&self, key: &str, sha: &str) -> Option<String> {
        if let Some(kept) =
            recall(self.git_dir().map(|d| d.join(DIR)), sha).filter(|k| block_digest(k) == sha)
        {
            return Some(kept);
        }
        self.first(true, key, sha)
    }

    // A task section's text at `sha`: kept by its verdict's record (`record::record_task`), else read from git. A section judged while
    // uncommitted is in no version of git's, and without the kept text its next round's bundle would call every block new.
    pub(super) fn section(&self, task: &str, sha: &str) -> Option<String> {
        if let Some(kept) =
            recall(self.git_dir().map(|d| d.join(DIR)), sha).filter(|k| digest(k.as_bytes()) == sha)
        {
            return Some(kept);
        }
        self.first(false, task, sha)
    }
}

// The text kept beside the index `file` that `key` had at `commit`, where its digest is still `sha`.
fn kept_text(file: &Path, commit: &str, block: bool, key: &str, sha: &str) -> Option<String> {
    let path = index::text_file(file, commit, block, key);
    let text = std::fs::read_to_string(&path).ok()?;
    let at = if block {
        block_digest(&text)
    } else {
        digest(text.as_bytes())
    };
    // a hit is a read: touched, so the texts' prune keeps it
    (at == sha).then(|| index::touch(&path)).map(|()| text)
}

// Every path the plan at `rel`, from the repository's root, may have had: its feature's in each folder of the spec root, or `rel` alone
// where it is no feature's.
fn places(rel: &str) -> Vec<String> {
    let mut parts = rel.rsplit('/');
    let file = parts.next().unwrap_or_default();
    let all = spec_dir::places(parts.next().unwrap_or_default(), file);
    if all.iter().any(|p| p == rel) {
        return all.to_vec();
    }
    vec![rel.to_owned()]
}

// The path of `file` in the directory of the plan at `place`.
fn beside(place: &str, file: &str) -> String {
    place
        .rsplit_once('/')
        .map_or_else(|| file.to_owned(), |(dir, _)| format!("{dir}/{file}"))
}

// The pathspec of `path` from the repository's root, whatever directory git is asked in.
fn from_top(path: &str) -> String {
    format!(":/{path}")
}

// The pathspecs of the tasks that are files of their own beside the plan at each of `places`, or of the standalone tasks where the
// feature directory `dir` is their home.
fn task_files(dir: &Path, places: &[String]) -> Vec<String> {
    let files: &[&str] = if is_home_dir(dir) {
        &["S*.md"]
    } else {
        &task_diff::FILES
    };
    places
        .iter()
        .flat_map(|place| files.iter().map(move |f| from_top(&beside(place, f))))
        .collect()
}

// The task files beside the plan at each of `places` (its feature directory now `dir`) that each of `revs` changed, as (commit, path
// from the repository's root), by one `git log`; a merge's by its first parent.
fn changed_files(dir: &Path, revs: &[&str], places: &[String]) -> Vec<(String, String)> {
    // with no commit named, git would read HEAD
    if revs.is_empty() {
        return Vec::new();
    }
    let mut args = vec![
        "log",
        "--no-walk=unsorted",
        "-m",
        "--first-parent",
        "--diff-filter=d",
        "--no-renames",
        "--name-only",
        "--format=@@%H",
    ];
    args.extend(revs);
    args.push("--");
    let files = task_files(dir, places);
    args.extend(files.iter().map(String::as_str));
    let mut git = Command::new("git");
    git.arg("-C").arg(dir).args(args);
    let said = l7r_base::spawn::output(&mut git).map(|o| o.stdout);
    let said = String::from_utf8_lossy(&said.unwrap_or_default()).into_owned();
    let mut commit = "";
    let mut out = Vec::new();
    for line in said.lines().filter(|l| !l.is_empty()) {
        match line.strip_prefix("@@") {
            Some(sha) => commit = sha,
            None => out.push((commit.to_owned(), line.to_owned())),
        }
    }
    out
}

// Each of `revs`' version of the plan `rel` names, read WHOLE at the first of its [`places`] the commit has it at (a plan rolled over
// into `plan/` parts with each part it lists at the same commit, `plan_parts::full_with`, and each task file the commit changed) by two
// `cat-file --batch` at most - the plans, then the parts they list and the files - and parsed; None for one that could not be read
// whole, a listed part missing included. A plan.md that is not there is an empty plan where the commit changed a task's file, since a
// feature of such files alone has none.
fn fetch(dir: &Path, revs: &[&str], rel: &str) -> Vec<Option<Version>> {
    let places = places(rel);
    let names: Vec<String> = revs
        .iter()
        .flat_map(|r| places.iter().map(move |place| format!("{r}:{place}")))
        .collect();
    // each commit's plan.md, by the place it has it at; the first place, which names the plan, where it has none
    let heads: Vec<(&str, Option<String>)> = blobs(dir, &names)
        .chunks(places.len())
        .map(|held| {
            let at = held.iter().position(Option::is_some).unwrap_or_default();
            (places[at].as_str(), held[at].clone())
        })
        .collect();
    #[cfg(test)]
    count(revs.len(), revs.len());
    let at_rev = |r: &str, place: &str, part: &str| format!("{r}:{}", beside(place, part));
    let files = changed_files(dir, revs, &places);
    let named = files.iter().map(|(sha, path)| format!("{sha}:{path}"));
    let asks: Vec<String> = revs
        .iter()
        .zip(&heads)
        .flat_map(|(r, (place, head))| {
            plan_parts::listed(head.as_deref().unwrap_or_default())
                .into_iter()
                .map(|part| at_rev(r, place, &part))
        })
        .chain(named)
        .collect();
    let parts: HashMap<String, Option<String>> =
        asks.iter().cloned().zip(blobs(dir, &asks)).collect();
    revs.iter()
        .zip(heads)
        .map(|(r, (place, head))| {
            let own: Vec<task_file::Listed> = files
                .iter()
                .filter(|(sha, _)| sha == r)
                .map(|(sha, path)| {
                    let text = parts.get(&format!("{sha}:{path}")).cloned().flatten();
                    let name = path.rsplit('/').next().unwrap_or_default();
                    task_file::Listed {
                        path: path.clone(),
                        open: true,
                        task: task_file::read(name, &text.unwrap_or_default()),
                    }
                })
                .collect();
            let head = head.or_else(|| (!own.is_empty()).then(String::new))?;
            let missing = std::cell::Cell::new(false);
            let whole = plan_parts::full_with(&|f| {
                if f == plan_parts::PLAN {
                    return Some(head.clone());
                }
                let got = parts.get(&at_rev(r, place, f)).cloned().flatten();
                missing.set(missing.get() || got.is_none());
                got
            });
            (!missing.get()).then(|| Version {
                whole: true,
                ..Version::of(&with_sections(whole, &own, true))
            })
        })
        .collect()
}

// Each object `names` (`<rev>:<path>`) names, read by one `cat-file --batch`; None for one that could not be read whole.
#[must_use]
pub fn blobs(dir: &Path, names: &[String]) -> Vec<Option<String>> {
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

// (versions fetched, versions parsed) on this thread, for the tests.
#[cfg(test)]
fn counted() -> (usize, usize) {
    COUNTS.with(std::cell::Cell::get)
}

// The common git directories looked up on this thread, for the tests.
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
    match l7r_base::spawn::given(&git, input) {
        Some(given) => Some(given.stdout),
        None => answered(git, input, LIMIT),
    }
}

// `command`'s standard output, `input` its standard input; none where it could not start. One still running at `limit` is killed and
// the gate fails red, the panic naming the command: a hang of any cause ends there, where the gate would otherwise sit silent for hours.
fn answered(mut command: Command, input: &str, limit: Duration) -> Option<Vec<u8>> {
    let spawned = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let mut child = spawned.ok()?;
    // written on its own thread while the answers are read: written whole first, a batch past the pipe's buffer deadlocks, git blocked
    // writing its answers and this blocked writing the rest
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
            // kills this child alone, by the pid std holds for it: a computed pid could reach other processes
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

// The red line of a command killed at its limit, the command named as it was run.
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

// A repository described and not made: the pool fixture's clone as plain values - its commits and what each holds, its refs, its
// worktrees and their indexes - and what `git` would print of them, given to every reader on the test's thread through
// `l7r_base::spawn::answering`. A test of the queue, the run list or the pool's holds then starts no `git`, where the real fixture
// would start one many times over.
//
// The files stand on disk as `git` leaves them (a tree's own, its `.git`, the refs), since the code under test reads those itself.
// A question this module has no answer for panics with its words, so that none is answered wrongly in silence; `told/tests.rs` asks
// real `git` the same questions of the same repository and compares every answer. A change applied is described, and its conflict
// too where git would part it into one; a merge that ends clean, and a remote beside the clone (`told/remote.rs`). Two texts of one file
// merged by their lines are not, nor a merge that stops: a test of one stands on real `git`.

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use l7r_base::spawn::{answering, Answers};
use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{commit, git, put, scratch};

use crate::tests::{root_of, written};

mod changed;
mod differ;
mod merge;
mod read;
mod remote;
mod walk;

type Files = BTreeMap<String, String>;

// One commit: its parents, its message, every file it holds, its time and its author's, an older one where it is a copy.
struct Commit {
    parents: Vec<String>,
    message: String,
    files: Files,
    at: u64,
    // when its author wrote it, which `--date` sets
    authored: u64,
}

// One worktree: its top, its own git directory, the branch its HEAD names (none: detached at `at`), and its index.
struct Tree {
    top: PathBuf,
    dir: PathBuf,
    branch: Option<String>,
    at: Option<String>,
    index: Files,
    unmerged: BTreeMap<String, Clash>,
    // whether `worktree lock` holds it, so that no `worktree remove` takes it
    locked: bool,
}

// A path left unmerged: its text on each side, none where that side lacks it.
struct Clash {
    base: Option<String>,
    ours: Option<String>,
    theirs: Option<String>,
}

impl Clash {
    // The sides that hold it, each by its stage in the index.
    fn stages(&self) -> impl Iterator<Item = (usize, &String)> {
        let sides = [&self.base, &self.ours, &self.theirs];
        let held = sides.into_iter().enumerate();
        held.filter_map(|(n, text)| text.as_ref().map(|t| (n + 1, t)))
    }
}

// Another command's hold of a lock: the asks answered as free before it, the asks that find it held, and its last act.
struct Holder {
    before: usize,
    asks: usize,
    end: Box<dyn FnOnce() + Send>,
}

struct Repo {
    common: PathBuf,
    commits: BTreeMap<String, Commit>,
    refs: BTreeMap<String, String>,
    config: BTreeMap<String, String>,
    trees: Vec<Tree>,
    // the bare repositories beside it, each a tree of its own too
    bares: Vec<remote::Bare>,
    // the indexes `write-tree` wrote, by the name it printed
    written: BTreeMap<String, Files>,
    // the change whose apply is refused ([`Told::refuse`])
    refused: String,
    // whether `flock` is started ([`Told::real_locks`])
    locks: bool,
    // the holder of the lock a test describes ([`Told::held_lock`])
    holder: Option<Holder>,
    // each directory a question was asked in, by its real path: one walk of its links, not one a question
    real: BTreeMap<PathBuf, PathBuf>,
}

// The described repository in force on this thread, its directory with it; dropped, `git` is started again.
pub struct Told {
    dir: TempDir,
    repo: Arc<Mutex<Repo>>,
    was: Option<Rc<Answers>>,
}

impl std::ops::Deref for Told {
    type Target = TempDir;
    fn deref(&self) -> &TempDir {
        &self.dir
    }
}

impl Drop for Told {
    fn drop(&mut self) {
        answering(self.was.take());
    }
}

// `repo` itself, also after a question it had no answer for panicked while it was held.
fn held(repo: &Mutex<Repo>) -> MutexGuard<'_, Repo> {
    repo.lock().unwrap_or_else(PoisonError::into_inner)
}

// What a `flock` says: a lock is free, except in a test that describes its holder ([`Told::held_lock`]) or asks the real one, where
// the child is started.
fn flocked(repo: &Mutex<Repo>, cmd: &Command) -> Option<Output> {
    let mut r = held(repo);
    if r.locks {
        return None;
    }
    if cmd.get_args().any(|a| a == "-u") {
        return Some(said(""));
    }
    match &mut r.holder {
        Some(h) if h.before > 0 => h.before -= 1,
        Some(h) if h.asks > 0 => {
            h.asks -= 1;
            return Some(ended(1, "", ""));
        }
        _ => {
            let ends = r.holder.take();
            // the holder's last act may ask this repository
            drop(r);
            if let Some(h) = ends {
                (h.end)();
            }
        }
    }
    Some(said(""))
}

// The answers of `repo`, for the thread that gives them.
fn answers(repo: &Arc<Mutex<Repo>>) -> Rc<Answers> {
    let repo = Arc::clone(repo);
    Rc::new(move |cmd: &Command, input: &str| {
        if cmd.get_program() == "flock" {
            return flocked(&repo, cmd);
        }
        (cmd.get_program() == "git").then(|| {
            let args: Vec<String> = cmd
                .get_args()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            let cwd = cmd.get_current_dir().unwrap_or(Path::new("."));
            held(&repo).answer(cwd, &args, input)
        })
    })
}

impl Told {
    // Makes every later apply of the commit `change` fail with nothing applied; empty, none does.
    pub fn refuse(&self, change: &str) {
        change.clone_into(&mut held(&self.repo).refused);
    }

    // Starts a real `flock` for every later lock, for a test in which one is held: a described lock is always free.
    pub fn real_locks(&self) {
        held(&self.repo).locks = true;
    }

    // Describes a lock that another command holds: after `before` asks of other locks, each free, the next `asks` find it held, and at
    // the one after them `end` runs, the holder's last act, and the lock is free. A test of a wait then needs no second thread and
    // no clock.
    pub fn held_lock(&self, before: usize, asks: usize, end: impl FnOnce() + Send + 'static) {
        let end = Box::new(end);
        held(&self.repo).holder = Some(Holder { before, asks, end });
    }

    // The same repository given to a thread the test starts, for that thread to call.
    pub fn sharing(&self) -> impl FnOnce() + Send {
        let repo = Arc::clone(&self.repo);
        move || {
            answering(Some(answers(&repo)));
        }
    }
}

// A repository described at `root`, a directory under `dir`, as `git init -b main` leaves it: no commit, `HEAD` on `main`.
#[must_use]
pub fn empty(dir: TempDir, root: &Path) -> Told {
    put(root, ".git/HEAD", "ref: refs/heads/main\n");
    let root = root.canonicalize().unwrap();
    let common = root.join(".git");
    let repo = Arc::new(Mutex::new(Repo {
        common: common.clone(),
        commits: BTreeMap::new(),
        refs: BTreeMap::new(),
        config: BTreeMap::new(),
        written: BTreeMap::new(),
        refused: String::new(),
        locks: false,
        holder: None,
        real: BTreeMap::new(),
        bares: Vec::new(),
        trees: vec![Tree {
            top: root.clone(),
            dir: common,
            branch: Some("refs/heads/main".to_owned()),
            at: None,
            index: Files::new(),
            unmerged: BTreeMap::new(),
            locked: false,
        }],
    }));
    let was = answering(Some(answers(&repo)));
    Told { dir, repo, was }
}

// `ci::fixtures::repo` described: one engine file committed, `origin/main` at it.
#[must_use]
pub fn repo(tag: &str) -> Told {
    let dir = scratch(tag);
    let root = dir.path().to_path_buf();
    let told = empty(dir, &root);
    commit(&root, "l7r/diagram/m.py", "x = 1\n");
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&root, &["config", "user.name", "t"]);
    told
}

// [`crate::world::layout_world`]'s clone, described: the coordinator's tree on `main`, one commit past `origin/main`. It holds no
// guard wrapper, the one file of that fixture a take runs.
#[must_use]
pub fn layout_world(tag: &str) -> (Told, PathBuf) {
    let dir = scratch(&format!("told-{tag}"));
    let root = root_of(&dir);
    let told = empty(dir, &root);
    let root = root.canonicalize().unwrap();
    written(&root);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(
        &root,
        &["commit", "--allow-empty", "-qm", "the guard wrapper"],
    );
    (told, crate::world::into_layout(&root))
}

fn said(text: impl Into<Vec<u8>>) -> Output {
    ended(0, text, "")
}

fn ended(code: i32, out: impl Into<Vec<u8>>, err: &str) -> Output {
    Output {
        status: ExitStatus::from_raw(code << 8),
        stdout: out.into(),
        stderr: format!("{err}\n").into_bytes(),
    }
}

// A name for `text`'s content in the shape of an object's: forty hexadecimal digits. By the standard library's hash, which is built
// optimized, because the workspace's own SHA-256 is built for debugging and took much of a test's time.
fn id_of(text: &str) -> String {
    let part = |n: u8| {
        let mut h = DefaultHasher::new();
        (n, text).hash(&mut h);
        format!("{:016x}", h.finish())
    };
    let mut id = part(0) + &part(1) + &part(2);
    id.truncate(40);
    id
}

// `path`'s text where the change's side `theirs` conflicts with the tree's `ours`, as git marks it with the change's name after it: the
// lines both sides open and end with stand outside the marks.
fn marked(path: &str, base: Option<&String>, [ours, theirs]: [&str; 2], change: &str) -> String {
    let (ours, theirs) = (parted(ours), parted(theirs));
    let (open, end) = unlike(path, base, [&ours, &theirs]);
    let own = |side: &[&str]| side[open..side.len() - end].concat();
    format!(
        "{}<<<<<<< HEAD\n{}=======\n{}>>>>>>> {change}\n{}",
        ours[..open].concat(),
        own(&ours),
        own(&theirs),
        ours[ours.len() - end..].concat()
    )
}

// The lines of `text`, each with its end.
fn parted(text: &str) -> Vec<&str> {
    text.split_inclusive('\n').collect()
}

// How many lines `a` and `b` open with alike, and how many of the rest they end with alike.
fn alike(a: &[&str], b: &[&str]) -> (usize, usize) {
    let open = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let rest = a[open..].iter().rev().zip(b[open..].iter().rev());
    (open, rest.take_while(|(x, y)| x == y).count())
}

// How many lines two sides of `path` in conflict open and end with alike. Refuses sides git would merge by their lines, or part into
// more conflicts than one, which is not described: each side's change of `base` must reach the other's, and between what they open
// and end with alike they may share no line.
fn unlike(path: &str, base: Option<&String>, [ours, theirs]: [&[&str]; 2]) -> (usize, usize) {
    let base = base.map_or_else(Vec::new, |b| parted(b));
    let changed = |side: &[&str]| {
        let (open, end) = alike(&base, side);
        (open, base.len() - end)
    };
    let ((a, a_end), (b, b_end)) = (changed(ours), changed(theirs));
    let (open, end) = alike(ours, theirs);
    let theirs = &theirs[open..theirs.len() - end];
    let ours = &ours[open..ours.len() - end];
    let shared = ours.iter().any(|l| theirs.contains(l));
    let one = a <= b_end && b <= a_end && !shared;
    assert!(one, "{path}: sides merged by their lines, not described");
    (open, end)
}

// Every file under `dir`, by its path from `top`; no git directory and no pool tree, which the fixture keeps out of a status.
fn on_disk(top: &Path, dir: &Path, out: &mut Files) {
    for e in std::fs::read_dir(dir).unwrap() {
        let path = e.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name == ".git" || name == ".worktrees" {
            continue;
        }
        if path.is_dir() {
            on_disk(top, &path, out);
        } else {
            let rel = path.strip_prefix(top).unwrap().to_string_lossy();
            out.insert(rel.into_owned(), std::fs::read_to_string(&path).unwrap());
        }
    }
}

fn disk(top: &Path) -> Files {
    let mut out = Files::new();
    on_disk(top, top, &mut out);
    out
}

// The files `names` of the tree at `top` removed; a directory left empty goes with its last file, as git takes it.
fn gone<'a>(top: &Path, names: impl Iterator<Item = &'a String>) {
    for name in names {
        let path = top.join(name);
        let _ = std::fs::remove_file(&path);
        for dir in path.ancestors().skip(1).take_while(|d| *d != top) {
            let _ = std::fs::remove_dir(dir);
        }
    }
}

// [`crate::world::staged`] for a described repository: its carry's door is `git cherry-pick -n` itself and its land doors are
// [`doors`]', both of which the description answers, so no script is written or started.
#[must_use]
pub fn staged(dir: &Path) -> crate::builder_tree::Env {
    crate::builder_tree::Env {
        origin: true,
        staged: true,
        develop: true,
        land: doors("no rule/"),
        apply: ["git", "cherry-pick", "-n"].map(str::to_owned).to_vec(),
        ..crate::world::env(dir)
    }
}

// The land doors described: the `resolve` form of the land program's `--keep` takes the change's side of each unmerged path that
// starts with `under`, standing in for the carry's rules, and names the rest, with exit 3 while any stands. The `--file-onto-staging`
// form moves `staging` to the commit it is given, or none under [`HOLDING`] and [`REFUSING`].
#[must_use]
pub fn doors(under: &str) -> Vec<String> {
    ["git", "land-doors", under].map(str::to_owned).to_vec()
}

// The [`doors`] whose `--file-onto-staging` moves nothing: every change held back, exit 0, or the filing refused, exit 1.
pub const HOLDING: &str = "holding";
pub const REFUSING: &str = "refusing";

impl Repo {
    // What `git <args>` started in `cwd` prints, `input` on its stdin.
    fn answer(&mut self, cwd: &Path, args: &[String], input: &str) -> Output {
        let mut args: Vec<&str> = args.iter().map(String::as_str).collect();
        let mut cwd = cwd.to_path_buf();
        args.retain(|a| *a != "--literal-pathspecs");
        while let ["-C" | "-c", value, ..] = args[..] {
            if args[0] == "-C" {
                cwd = PathBuf::from(value);
            }
            args.drain(..2);
        }
        let cwd = match self.real.get(&cwd).filter(|_| cwd.is_dir()) {
            Some(real) => real.clone(),
            None => {
                let Ok(real) = cwd.canonicalize() else {
                    let why = format!("fatal: cannot change to '{}'", cwd.display());
                    return ended(128, "", &why);
                };
                self.real.insert(cwd, real.clone());
                real
            }
        };
        // the innermost tree holding the directory; the common directory reads as the checkout's
        let holding = (0..self.trees.len())
            .filter(|&i| cwd.starts_with(&self.trees[i].top))
            .max_by_key(|&i| self.trees[i].top.as_os_str().len());
        let Some(i) = holding else {
            return ended(
                128,
                "",
                "fatal: not a git repository (or any of the parent directories): .git",
            );
        };
        let index = ["add", "checkout", "commit", "reset", "write-tree"];
        if index.contains(&args[0]) && self.trees[i].dir.join("index.lock").exists() {
            return ended(
                128,
                "",
                "fatal: Unable to create 'index.lock': File exists.",
            );
        }
        let bare = self.bare_at(i);
        if let Some(b) = bare {
            self.turned(b);
        }
        let answered = self
            .named(i, &args)
            .or_else(|| self.changes_asked(i, &args))
            .or_else(|| self.read(i, &args, input))
            .or_else(|| self.remote(i, &args))
            .or_else(|| self.joined(i, &args))
            .or_else(|| self.carried(i, &args))
            .or_else(|| self.wrote(i, &args))
            .or_else(|| self.moved_tree(i, &args))
            .or_else(|| self.trees_changed(i, &args));
        if let Some(b) = bare {
            self.turned(b);
        }
        answered.unwrap_or_else(|| {
                panic!("the described repository has no answer for: git {args:?}: describe it in told.rs, or stand the test on real git")
            })
    }

    // The commit `tree`'s HEAD stands at.
    fn head(&self, tree: usize) -> Option<String> {
        let t = &self.trees[tree];
        t.branch
            .as_ref()
            .map_or_else(|| t.at.clone(), |b| self.refs.get(b).cloned())
    }

    // Every file of the commit `tree`'s HEAD stands at.
    fn files(&self, tree: usize) -> Files {
        self.head(tree)
            .map_or_else(Files::new, |c| self.commits[&c].files.clone())
    }

    // The text of `<rev>:<path>`.
    fn file(&self, tree: usize, at: &str) -> Option<&String> {
        let (rev, path) = at.split_once(':')?;
        if rev.is_empty() {
            // `:<stage>:<path>`, a side of an unmerged path
            let (stage, path) = path.split_once(':')?;
            let mut sides = self.trees[tree].unmerged.get(path)?.stages();
            return sides.find(|(n, _)| n.to_string() == stage).map(|s| s.1);
        }
        self.commits[&self.commit(tree, rev)?].files.get(path)
    }

    // A command that carries a change: one undone by a revert, one applied uncommitted, or a tree's index kept as a commit that no
    // branch names. None where the command is another.
    fn carried(&mut self, i: usize, args: &[&str]) -> Option<Output> {
        match args {
            ["revert", "--no-edit", rev] => {
                let id = self.commit(i, rev)?;
                let c = &self.commits[&id];
                let subject = c.message.lines().next().unwrap_or_default();
                let message = format!("Revert \"{subject}\"\n\nThis reverts commit {id}.");
                let (from, to) = (c.files.clone(), self.before(c));
                self.applied(i, [&from, &to], &message, false);
                self.committed(i, &[], &message);
            }
            ["revert", "--no-commit", rev] => return self.changed_back(i, rev),
            ["revert", "--quit"] => {}
            // one that stopped is put back; after one that applied is not described
            ["revert", "--abort"] if !self.trees[i].unmerged.is_empty() => {
                let at = self.head(i);
                self.fill(i, at.as_deref());
            }
            ["cherry-pick", "--abort"] => {
                let why = "error: no cherry-pick or revert in progress\nfatal: cherry-pick failed";
                return Some(ended(128, "", why));
            }
            ["cherry-pick", "-n", "-m", "1", rev] => return self.picked(i, rev, false),
            ["cherry-pick", "--no-commit", rev] => return self.picked(i, rev, false),
            ["cherry-pick", "--no-commit", "-X", "theirs", rev] => {
                return self.picked(i, rev, true)
            }
            // the no-commit carry's door gives an empty word, and `--stacked`, before the commit ([`staged`])
            ["cherry-pick", "-n", door @ .., rev]
                if door.iter().all(|w| ["", "--stacked"].contains(w)) =>
            {
                if *rev == self.refused {
                    return Some(ended(1, "", "error: could not apply it"));
                }
                return self.picked(i, rev, false);
            }
            ["land-doors", HOLDING, "--file-onto-staging", _] => {
                return Some(said(
                    "file-staged: nothing new: every change it holds is held back\n",
                ))
            }
            ["land-doors", REFUSING, "--file-onto-staging", _] => {
                return Some(ended(1, "", "file-staged: STOPPED"))
            }
            ["land-doors", _, "--file-onto-staging", rev] => {
                let at = self.commit(i, rev)?;
                self.point("refs/heads/staging", at);
                return Some(said(format!("file-staged: filed {rev}\n")));
            }
            ["land-doors", under, "--keep", "resolve", _] => return Some(self.resolved(i, under)),
            ["write-tree"] if self.trees[i].unmerged.is_empty() => {
                let index = self.trees[i].index.clone();
                let id = id_of(&format!("{index:?}"));
                self.written.insert(id.clone(), index);
                return Some(said(format!("{id}\n")));
            }
            ["commit-tree", tree, onto @ .., "-m", message] => {
                let Some(files) = self.files_of(i, tree) else {
                    let why = format!("fatal: not a valid object name {tree}");
                    return Some(ended(128, "", &why));
                };
                let named = onto.iter().filter(|w| **w != "-p");
                let parents = named.map(|p| self.commit(i, p)).collect::<Option<_>>()?;
                let id = self.kept(parents, message, files);
                return Some(said(format!("{id}\n")));
            }
            _ => return None,
        }
        Some(said(""))
    }

    // The commit `rev` picked uncommitted into the tree `i`; with `theirs`, a file both sides changed takes the commit's text.
    fn picked(&mut self, i: usize, rev: &str, theirs: bool) -> Option<Output> {
        let id = self.commit(i, rev)?;
        let c = &self.commits[&id];
        let change = format!("{} ({})", &id[..7], c.message.lines().next()?);
        let (from, to) = (self.before(c), c.files.clone());
        self.laid(i, "Cherry-picking", [&from, &to], &change, theirs)
    }

    // The commit `rev` undone uncommitted in the tree `i`.
    fn changed_back(&mut self, i: usize, rev: &str) -> Option<Output> {
        let id = self.commit(i, rev)?;
        let c = &self.commits[&id];
        let change = format!("parent of {} ({})", &id[..7], c.message.lines().next()?);
        let (from, to) = (c.files.clone(), self.before(c));
        self.laid(i, "Reverting", [&from, &to], &change, false)
    }

    // A change laid uncommitted on the tree `i`, refused over unmerged paths; it fails where it leaves one.
    fn laid(
        &mut self,
        i: usize,
        doing: &str,
        change: [&Files; 2],
        name: &str,
        theirs: bool,
    ) -> Option<Output> {
        if !self.trees[i].unmerged.is_empty() {
            let why = format!("error: {doing} is not possible because you have unmerged files.");
            return Some(ended(128, "", &why));
        }
        self.applied(i, change, name, theirs);
        if self.trees[i].unmerged.is_empty() {
            return Some(said(""));
        }
        Some(ended(1, "", &format!("error: could not apply {name}")))
    }

    // The files of `c`'s parent.
    fn before(&self, c: &Commit) -> Files {
        let parent = c.parents.first();
        parent.map_or_else(Files::new, |p| self.commits[p].files.clone())
    }

    // [`doors`]' `resolve` form in the tree `i`.
    fn resolved(&mut self, i: usize, under: &str) -> Output {
        let tree = &mut self.trees[i];
        let (by_rule, left) = std::mem::take(&mut tree.unmerged)
            .into_iter()
            .partition(|(path, _)| path.starts_with(under));
        tree.unmerged = left;
        let by_rule: BTreeMap<String, Clash> = by_rule;
        for (path, clash) in by_rule {
            let theirs = clash.theirs.unwrap();
            put(&tree.top, &path, &theirs);
            tree.index.insert(path, theirs);
        }
        match self.unmerged(i) {
            none if none.is_empty() => ended(0, "", "keep: resolved"),
            left => ended(3, left, "keep: applied uncommitted, IN CONFLICT"),
        }
    }

    // The change between `from` and `to`, named `change`, made in the tree `i`'s index and files; a path that stands there as neither
    // has it is left unmerged, both sides in its file ([`marked`]) or the one that holds it. With `theirs`, the change's text is taken
    // where both hold one.
    fn applied(&mut self, i: usize, [from, to]: [&Files; 2], change: &str, theirs: bool) {
        let tree = &mut self.trees[i];
        let paths: BTreeSet<&String> = from.keys().chain(to.keys()).collect();
        for path in paths.into_iter().filter(|p| from.get(*p) != to.get(*p)) {
            let ours = tree.index.get(path);
            if ours == to.get(path) {
                continue;
            }
            if ours != from.get(path) {
                let clash = Clash {
                    base: from.get(path).cloned(),
                    ours: ours.cloned(),
                    theirs: to.get(path).cloned(),
                };
                if let (Some(ours), Some(text)) = (&clash.ours, &clash.theirs) {
                    if theirs {
                        unlike(path, clash.base.as_ref(), [&parted(ours), &parted(text)]);
                        put(&tree.top, path, text);
                        tree.index.insert(path.clone(), text.clone());
                        continue;
                    }
                    let marks = marked(path, clash.base.as_ref(), [ours, text], change);
                    put(&tree.top, path, &marks);
                } else if let Some(text) = &clash.theirs {
                    put(&tree.top, path, text);
                }
                tree.index.remove(path);
                tree.unmerged.insert(path.clone(), clash);
                continue;
            }
            if let Some(text) = to.get(path) {
                let clear = ours.is_some() || !tree.top.join(path).exists();
                assert!(clear, "{path}: an untracked file in the way");
                put(&tree.top, path, text);
                tree.index.insert(path.clone(), text.clone());
            } else {
                gone(&tree.top, std::iter::once(path));
                tree.index.remove(path);
            }
        }
    }

    // A command that changes the repository; none where it is no such command.
    fn wrote(&mut self, i: usize, args: &[&str]) -> Option<Output> {
        match args {
            ["add", "-A"] => {
                let tree = &mut self.trees[i];
                tree.index = disk(&tree.top);
                tree.unmerged.clear();
            }
            ["add", path] => {
                let tree = &mut self.trees[i];
                let text = std::fs::read_to_string(tree.top.join(path)).unwrap();
                tree.index.insert((*path).to_owned(), text);
                tree.unmerged.remove(*path);
            }
            // the message and the author's time of the commit it copies
            ["commit", how @ .., "-C", rev] => {
                let of = &self.commits[&self.commit(i, rev)?];
                let (message, authored) = (of.message.clone(), of.authored);
                self.committed(i, how, &message);
                let made = self.head(i)?;
                self.commits.get_mut(&made)?.authored = authored;
            }
            ["commit", "-qm", message, "--date", date] => {
                self.committed(i, &[], message);
                let id = self.head(i)?;
                let (at, zone) = l7r_base::iso::moment(date)?;
                self.commits.get_mut(&id)?.authored = ((at - zone?) / 1_000_000).unsigned_abs();
            }
            ["commit", how @ .., message] => self.committed(i, how, message),
            ["mv", from, to] => {
                let tree = &mut self.trees[i];
                let text = tree.index.remove(*from).unwrap();
                put(&tree.top, to, &text);
                gone(&tree.top, std::iter::once(&(*from).to_owned()));
                tree.index.insert((*to).to_owned(), text);
            }
            // the repository is there from the first ([`empty`])
            ["init", "-q", "-b", "main"] => {}
            ["rm", how @ ("-q" | "-rq"), rest @ ..] => {
                let tree = &mut self.trees[i];
                let mut paths = rest.to_vec();
                paths.retain(|a| !a.starts_with('-'));
                let held = tree.index.keys().chain(tree.unmerged.keys());
                let asked = held.filter(|n| {
                    paths.contains(&n.as_str()) || *how == "-rq" && walk::asked_for(n, &paths)
                });
                let named: BTreeSet<String> = asked.cloned().collect();
                gone(&tree.top, named.iter());
                tree.index.retain(|n, _| !named.contains(n));
                tree.unmerged.retain(|n, _| !named.contains(n));
            }
            ["update-ref", "-d", name, ..] => {
                self.refs.remove(*name);
                let _ = std::fs::remove_file(self.common.join(name));
            }
            ["update-ref", name, rev] => {
                let Some(c) = self.commit(i, rev) else {
                    return Some(ended(128, "", &format!("fatal: {rev}: not a valid SHA1")));
                };
                self.point(name, c);
            }
            ["update-ref", name, rev, old] => {
                let at = self.refs.get(*name).cloned();
                let new = self.commit(i, rev)?;
                if at != self.commit(i, old) || at.is_none() {
                    let is = at.map_or_else(
                        || format!("unable to resolve reference '{name}'"),
                        |at| format!("is at {at} but expected {old}"),
                    );
                    let why = format!("fatal: update_ref failed: cannot lock ref '{name}': {is}");
                    return Some(ended(128, "", &why));
                }
                self.point(name, new);
            }
            ["config", "--local", key, value] | ["config", key, value] => {
                self.config.insert((*key).to_owned(), (*value).to_owned());
            }
            // no file is ignored here, so the form that takes ignored ones too removes the same
            ["clean", "-fdq" | "-ffdxq"] => {
                let tree = &self.trees[i];
                let work = disk(&tree.top);
                gone(
                    &tree.top,
                    work.keys().filter(|n| {
                        !tree.index.contains_key(*n) && !tree.unmerged.contains_key(*n)
                    }),
                );
            }
            ["symbolic-ref", "HEAD", branch] => self.stand(i, Some((*branch).to_owned()), None),
            _ => return None,
        }
        Some(said(""))
    }

    // A command that moves a tree, its HEAD and its files, to another commit; none where the command is another.
    fn moved_tree(&mut self, i: usize, args: &[&str]) -> Option<Output> {
        match args {
            ["checkout", "-q", "--detach"] => {
                let at = self.head(i);
                self.stand(i, None, at);
            }
            ["checkout", "-q", "--", "."] => {
                let tree = &self.trees[i];
                for (path, text) in &tree.index {
                    put(&tree.top, path, text);
                }
            }
            ["checkout", "-q", "--", path] => {
                let tree = &self.trees[i];
                put(&tree.top, path, &tree.index[*path]);
            }
            ["checkout", rev, "--", path] => {
                let text = self.files_of(i, rev)?.get(*path)?.clone();
                let tree = &mut self.trees[i];
                put(&tree.top, path, &text);
                tree.index.insert((*path).to_owned(), text);
                tree.unmerged.remove(*path);
            }
            // what is uncommitted would be carried along, which is not described
            ["checkout", "-q", "--detach", rev] if self.settled(i) => {
                let at = self.commit(i, rev);
                self.fill(i, at.as_deref());
                self.stand(i, None, at);
            }
            // to the commit it stands at: nothing moves
            ["checkout", "-q", "--detach", rev] if self.commit(i, rev) == self.head(i) => {
                let at = self.head(i);
                self.stand(i, None, at);
            }
            ["checkout", "-q", "-f", "--detach", rev]
            | ["checkout", "-q", "--detach", "--force", rev] => {
                let at = self.commit(i, rev);
                self.fill(i, at.as_deref());
                self.stand(i, None, at);
            }
            ["checkout", "-q", "-b" | "-B", name] => {
                let at = self.head(i).unwrap();
                let branch = format!("refs/heads/{name}");
                self.point(&branch, at);
                self.stand(i, Some(branch), None);
            }
            ["checkout", "-q", name] if self.refs.contains_key(&format!("refs/heads/{name}")) => {
                let at = self.commit(i, name);
                self.fill(i, at.as_deref());
                self.stand(i, Some(format!("refs/heads/{name}")), None);
            }
            ["reset", "-q", "--soft", rev] => {
                let at = self.commit(i, rev)?;
                self.moved_to(i, at);
            }
            ["reset", "-q", rest @ ..] => {
                let (hard, rev) = match rest {
                    ["--hard"] => (true, "HEAD"),
                    ["--hard", rev] => (true, *rev),
                    [] => (false, "HEAD"),
                    [rev] => (false, *rev),
                    _ => return None,
                };
                let at = self.commit(i, rev).unwrap();
                if hard {
                    self.fill(i, Some(&at));
                } else {
                    self.trees[i].index = self.commits[&at].files.clone();
                    self.trees[i].unmerged.clear();
                }
                self.moved_to(i, at);
            }
            _ => return None,
        }
        Some(said(""))
    }

    // A command that makes, holds or takes away a worktree; none where the command is another.
    fn trees_changed(&mut self, i: usize, args: &[&str]) -> Option<Output> {
        match args {
            ["worktree", "add", "-q", "--detach", path] => {
                let at = self.head(i)?;
                self.added(i, Path::new(path), &at, true);
            }
            // forced: in the place of one still registered whose directory is gone
            ["worktree", "add", "-q", "--detach", path, rev]
            | ["worktree", "add", "-q", "-f", "-f", "--detach", path, rev] => {
                self.added(i, Path::new(path), rev, true);
            }
            ["worktree", "add", "-q", path, rev] => self.added(i, Path::new(path), rev, false),
            ["worktree", "lock", path] => {
                let at = self.tree_at(path)?;
                self.trees[at].locked = true;
            }
            // the entry of a tree gone from disk dropped, so that another can be made at its path
            ["worktree", "prune"] => {
                let all = std::mem::take(&mut self.trees);
                let (stand, gone): (Vec<Tree>, Vec<Tree>) =
                    all.into_iter().partition(|t| t.top.is_dir() || t.locked);
                self.trees = stand;
                for t in gone {
                    std::fs::remove_dir_all(&t.dir).unwrap();
                }
            }
            ["worktree", "remove", how @ .., path] => {
                let at = self.tree_at(path)?;
                let clean = || self.status(at, &["-uall"]).is_empty();
                if self.trees[at].locked || !(*how == ["--force"] || clean()) {
                    return Some(ended(128, "", &format!("fatal: cannot remove '{path}'")));
                }
                let tree = self.trees.remove(at);
                std::fs::remove_dir_all(&tree.top).unwrap();
                std::fs::remove_dir_all(&tree.dir).unwrap();
            }
            _ => return None,
        }
        Some(said(""))
    }

    // Whether the tree `i` holds nothing uncommitted, its untracked files aside.
    fn settled(&self, i: usize) -> bool {
        let tree = &self.trees[i];
        let mut work = disk(&tree.top);
        work.retain(|n, _| tree.index.contains_key(n));
        tree.unmerged.is_empty() && work == tree.index && tree.index == self.files(i)
    }

    // Which worktree stands at `path`.
    fn tree_at(&self, path: &str) -> Option<usize> {
        let path = Path::new(path).canonicalize().ok()?;
        self.trees.iter().position(|t| t.top == path)
    }

    fn point(&mut self, name: &str, at: String) {
        put(&self.common, name, &format!("{at}\n"));
        self.refs.insert(name.to_owned(), at);
    }

    // The commit the tree `i` stands at moved to `at`, its branch with it.
    fn moved_to(&mut self, i: usize, at: String) {
        match self.trees[i].branch.clone() {
            Some(b) => self.point(&b, at),
            None => self.stand(i, None, Some(at)),
        }
    }

    // `tree`'s HEAD at `branch`, or detached at the commit `at`.
    fn stand(&mut self, i: usize, branch: Option<String>, at: Option<String>) {
        let tree = &mut self.trees[i];
        let head = branch.as_ref().map_or_else(
            || format!("{}\n", at.as_deref().unwrap()),
            |b| format!("ref: {b}\n"),
        );
        put(&tree.dir, "HEAD", &head);
        (tree.branch, tree.at) = (branch, at);
    }

    // `tree`'s files and index brought to the commit `at`, an untracked file left.
    fn fill(&mut self, i: usize, at: Option<&str>) {
        let files = at.map_or_else(Files::new, |c| self.commits[c].files.clone());
        let tree = &mut self.trees[i];
        gone(
            &tree.top,
            tree.index
                .keys()
                .chain(tree.unmerged.keys())
                .filter(|n| !files.contains_key(*n)),
        );
        for (name, text) in &files {
            put(&tree.top, name, text);
        }
        tree.index = files;
        tree.unmerged.clear();
    }

    fn committed(&mut self, i: usize, how: &[&str], message: &str) {
        let left = self.unmerged(i);
        assert!(left.is_empty(), "unmerged: {left}");
        if how.contains(&"-qam") {
            let tree = &mut self.trees[i];
            let mut work = disk(&tree.top);
            work.retain(|n, _| tree.index.contains_key(n));
            tree.index = work;
        }
        let amends = how.contains(&"--amend");
        let mut parents: Vec<String> = self.head(i).into_iter().collect();
        let files = self.trees[i].index.clone();
        let was = parents.first().map(|p| &self.commits[p].files);
        let new = amends || how.contains(&"--allow-empty") || was != Some(&files);
        assert!(new, "nothing to commit: {message}");
        if amends {
            parents.clone_from(&self.commits[&parents[0]].parents);
        }
        let id = self.kept(parents, message, files);
        self.moved_to(i, id);
    }

    // A commit of `files` on `parents`, no ref naming it: its name.
    fn kept(&mut self, parents: Vec<String>, message: &str, files: Files) -> String {
        let id = id_of(&format!("{}\0{parents:?}\0{message}", self.commits.len()));
        let at = l7r_gate_task_base::now_secs();
        let commit = Commit {
            parents,
            message: message.to_owned(),
            files,
            at,
            authored: at,
        };
        self.commits.insert(id.clone(), commit);
        id
    }

    // A worktree at `path` on `rev`, as the tree `from` reads it: its branch, or detached there.
    fn added(&mut self, from: usize, path: &Path, rev: &str, detached: bool) {
        let at = self.commit(from, rev);
        let name = path.file_name().unwrap().to_string_lossy();
        let dir = self.common.join("worktrees").join(&*name);
        put(path, ".git", &format!("gitdir: {}\n", dir.display()));
        put(&dir, "commondir", "../..\n");
        put(
            &dir,
            "gitdir",
            &format!("{}\n", path.join(".git").display()),
        );
        self.trees.retain(|t| t.dir != dir);
        self.trees.push(Tree {
            top: path.canonicalize().unwrap(),
            dir,
            branch: None,
            at: None,
            index: Files::new(),
            unmerged: BTreeMap::new(),
            locked: false,
        });
        let i = self.trees.len() - 1;
        self.fill(i, at.as_deref());
        if detached {
            self.stand(i, None, at);
        } else {
            self.stand(i, Some(format!("refs/heads/{rev}")), None);
        }
    }
}

#[cfg(test)]
mod tests;

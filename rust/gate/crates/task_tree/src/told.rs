// A REPOSITORY DESCRIBED, NOT MADE (491 T36): the pool fixture's clone as plain values - its commits and what each holds, its refs,
// its worktrees and their indexes - and what `git` would print of them, given to every reader on the test's thread through
// `l7r_base::spawn::answering`. A test of the queue, the run list or the pool's holds then starts no `git`, where its fixture and its
// readings started 7 to 208 (observed 2026-12-22, method: a stand-in for `git` first on `PATH`, logging each start, as the census's `spy.sh`).
//
// The files stand on disk as `git` leaves them (a tree's own, its `.git`, the refs), since the code under test reads those itself. A
// question this module has no answer for PANICS with its words, so none is answered wrongly in silence; `told/tests.rs` asks real
// `git` the same questions of the same repository and compares every answer. A change applied is described, and its conflict where the
// two sides of a file share no line, so that git's marks stand around the whole of each; a merge is not: a test of one stands on real `git`.

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use l7r_base::spawn::{answering, Answers};
use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put, scratch};

use crate::tests::{root_of, written};

mod read;

type Files = BTreeMap<String, String>;

// One commit: its parent, its message, every file it holds and its time.
struct Commit {
    parent: Option<String>,
    message: String,
    files: Files,
    at: u64,
}

// One worktree: its top, its own git directory, the branch its HEAD names (none: detached at `at`), and its index.
struct Tree {
    top: PathBuf,
    dir: PathBuf,
    branch: Option<String>,
    at: Option<String>,
    index: Files,
    unmerged: BTreeMap<String, Clash>,
}

// A path left unmerged: whether the change's parent held it, and the change's own text.
struct Clash {
    based: bool,
    theirs: String,
}

struct Repo {
    common: PathBuf,
    commits: BTreeMap<String, Commit>,
    refs: BTreeMap<String, String>,
    config: BTreeMap<String, String>,
    trees: Vec<Tree>,
    // the indexes `write-tree` wrote, by the name it printed
    written: BTreeMap<String, Files>,
    // the change whose apply is refused ([`Told::refuse`])
    refused: String,
    // whether `flock` is started ([`Told::real_locks`])
    locks: bool,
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

// The answers of `repo`, for the thread that gives them.
fn answers(repo: &Arc<Mutex<Repo>>) -> Rc<Answers> {
    let repo = Arc::clone(repo);
    Rc::new(move |cmd: &Command, input: &str| {
        // every lock is free, but for a test that holds one
        if cmd.get_program() == "flock" {
            return (!held(&repo).locks).then(|| said(""));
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
    // Every later apply of the commit `change` fails, nothing applied ("": none does).
    pub fn refuse(&self, change: &str) {
        change.clone_into(&mut held(&self.repo).refused);
    }

    // Every later lock asked of a started `flock`: for a test in which one is held, where a described one is always free.
    pub fn real_locks(&self) {
        held(&self.repo).locks = true;
    }

    // The same repository given to a thread the test starts, for that thread to call.
    pub fn sharing(&self) -> impl FnOnce() + Send {
        let repo = Arc::clone(&self.repo);
        move || {
            answering(Some(answers(&repo)));
        }
    }
}

// [`crate::world::layout_world`]'s clone, described: the coordinator's tree on `main`, one commit past `origin/main`. It holds no
// guard wrapper, the one file of that fixture a take runs.
#[must_use]
pub fn layout_world(tag: &str) -> (Told, PathBuf) {
    let dir = scratch(&format!("told-{tag}"));
    let root = root_of(&dir);
    put(&root, ".git/HEAD", "ref: refs/heads/main\n");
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
        real: BTreeMap::new(),
        trees: vec![Tree {
            top: root.clone(),
            dir: common,
            branch: Some("refs/heads/main".to_owned()),
            at: None,
            index: Files::new(),
            unmerged: BTreeMap::new(),
        }],
    }));
    let was = answering(Some(answers(&repo)));
    let told = Told { dir, repo, was };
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

// A name for `text`'s content, in the shape of an object's: forty hexadecimal digits. By the standard library's hash, which is built
// optimized: the workspace's own SHA-256, built for debugging, was a quarter of a grow's work.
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

// `path`'s text where the change's side `theirs` conflicts with the tree's `ours`, as git marks it with the change's name after it.
fn marked(path: &str, ours: &str, theirs: &str, change: &str) -> String {
    let shared = ours.lines().any(|l| theirs.lines().any(|t| t == l));
    assert!(!shared, "{path}: a side shares a line, not described");
    format!("<<<<<<< HEAD\n{ours}=======\n{theirs}>>>>>>> {change}\n")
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
        prewarm: false,
        land: doors("no rule/"),
        apply: ["git", "cherry-pick", "-n"].map(str::to_owned).to_vec(),
        ..crate::world::env(dir)
    }
}

// The land doors described: the keep's `resolve` form takes the change's side of each unmerged path opening with `under` (standing in
// for the carry's rules) and names the rest, exit 3 while any stands.
#[must_use]
pub fn doors(under: &str) -> Vec<String> {
    ["git", "land-doors", under].map(str::to_owned).to_vec()
}

impl Repo {
    // What `git <args>` started in `cwd` prints, `input` on its stdin.
    fn answer(&mut self, cwd: &Path, args: &[String], input: &str) -> Output {
        let mut args: Vec<&str> = args.iter().map(String::as_str).collect();
        let mut cwd = cwd.to_path_buf();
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
        self.named(i, &args)
            .or_else(|| self.read(i, &args, input))
            .or_else(|| self.carried(i, &args))
            .or_else(|| self.wrote(i, &args))
            .unwrap_or_else(|| {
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

    // The commit `rev` names, asked in `tree`.
    fn commit(&self, tree: usize, rev: &str) -> Option<String> {
        let rev = rev.strip_suffix("^{commit}").unwrap_or(rev);
        if let Some((of, back)) = rev.rsplit_once('~') {
            let mut at = self.commit(tree, of)?;
            for _ in 0..back.parse::<usize>().ok()? {
                at = self.commits[&at].parent.clone()?;
            }
            return Some(at);
        }
        if rev == "HEAD" {
            return self.head(tree);
        }
        let named = ["", "refs/", "refs/heads/", "refs/remotes/"]
            .iter()
            .find_map(|under| self.refs.get(&format!("{under}{rev}")));
        named
            .cloned()
            .or_else(|| self.commits.contains_key(rev).then(|| rev.to_owned()))
    }

    // `at` and every commit under it, newest first.
    fn history(&self, at: Option<String>) -> Vec<String> {
        std::iter::successors(at, |c| self.commits[c].parent.clone()).collect()
    }

    // The text of `<rev>:<path>`.
    fn file(&self, tree: usize, at: &str) -> Option<&String> {
        let (rev, path) = at.split_once(':')?;
        self.commits[&self.commit(tree, rev)?].files.get(path)
    }

    // A change carried: undone by a commit, applied uncommitted, or a tree's index kept as a commit no branch names; none where the
    // command is another.
    fn carried(&mut self, i: usize, args: &[&str]) -> Option<Output> {
        match args {
            ["revert", "--no-edit", rev] => {
                let id = self.commit(i, rev)?;
                let c = &self.commits[&id];
                let subject = c.message.lines().next().unwrap_or_default();
                let message = format!("Revert \"{subject}\"\n\nThis reverts commit {id}.");
                let (from, to) = (c.files.clone(), self.before(c));
                self.applied(i, &from, &to, &message);
                self.committed(i, &[], &message);
            }
            // the no-commit carry's door gives an empty word, and `--stacked`, before the commit ([`staged`])
            ["cherry-pick", "-n", door @ .., rev]
                if door.iter().all(|w| ["", "--stacked"].contains(w)) =>
            {
                if *rev == self.refused {
                    return Some(ended(1, "", "error: could not apply it"));
                }
                if !self.trees[i].unmerged.is_empty() {
                    let why =
                        "error: Cherry-picking is not possible because you have unmerged files.";
                    return Some(ended(128, "", why));
                }
                let id = self.commit(i, rev)?;
                let c = &self.commits[&id];
                let subject = c.message.lines().next().unwrap_or_default();
                let change = format!("{} ({subject})", &id[..7]);
                let (from, to) = (self.before(c), c.files.clone());
                self.applied(i, &from, &to, &change);
                if !self.trees[i].unmerged.is_empty() {
                    return Some(ended(1, "", &format!("error: could not apply {change}")));
                }
            }
            ["land-doors", under, "--keep", "resolve", _] => return Some(self.resolved(i, under)),
            ["write-tree"] if self.trees[i].unmerged.is_empty() => {
                let index = self.trees[i].index.clone();
                let id = id_of(&format!("{index:?}"));
                self.written.insert(id.clone(), index);
                return Some(said(format!("{id}\n")));
            }
            ["commit-tree", tree, "-p", parent, "-m", message] => {
                let files = self.written.get(*tree)?.clone();
                let parent = self.commit(i, parent);
                let id = self.kept(parent, message, files);
                return Some(said(format!("{id}\n")));
            }
            _ => return None,
        }
        Some(said(""))
    }

    // The files of `c`'s parent.
    fn before(&self, c: &Commit) -> Files {
        let parent = c.parent.as_ref();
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
            put(&tree.top, &path, &clash.theirs);
            tree.index.insert(path, clash.theirs);
        }
        match self.unmerged(i) {
            none if none.is_empty() => ended(0, "", "keep: resolved"),
            left => ended(3, left, "keep: applied uncommitted, IN CONFLICT"),
        }
    }

    // The change between `from` and `to`, named `change`, made in the tree `i`'s index and files; a path that stands there as neither
    // has it is left unmerged, both sides in its file ([`marked`]).
    fn applied(&mut self, i: usize, from: &Files, to: &Files, change: &str) {
        let tree = &mut self.trees[i];
        let paths: BTreeSet<&String> = from.keys().chain(to.keys()).collect();
        for path in paths.into_iter().filter(|p| from.get(*p) != to.get(*p)) {
            let ours = tree.index.get(path);
            if ours == to.get(path) {
                continue;
            }
            if ours != from.get(path) {
                let (Some(ours), Some(theirs)) = (ours, to.get(path)) else {
                    panic!("{path}: a conflict with a removal is not described: stand the test on real git")
                };
                put(&tree.top, path, &marked(path, ours, theirs, change));
                let clash = Clash {
                    based: from.contains_key(path),
                    theirs: theirs.clone(),
                };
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
            ["commit", how @ .., message] => self.committed(i, how, message),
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
            ["config", "--local", key, value] => {
                self.config.insert((*key).to_owned(), (*value).to_owned());
            }
            ["checkout", "-q", "--detach"] => {
                let at = self.head(i);
                self.stand(i, None, at);
            }
            ["checkout", "-q", "--", path] => {
                let tree = &self.trees[i];
                put(&tree.top, path, &tree.index[*path]);
            }
            // what is uncommitted would be carried along, which is not described
            ["checkout", "-q", "--detach", rev] if disk(&self.trees[i].top) == self.files(i) => {
                let at = self.commit(i, rev);
                self.fill(i, at.as_deref());
                self.stand(i, None, at);
            }
            ["checkout", "-q", "-f", "--detach", rev] => {
                let at = self.commit(i, rev);
                self.fill(i, at.as_deref());
                self.stand(i, None, at);
            }
            ["checkout", "-q", "-b", name] => {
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
            ["clean", "-fdq"] => {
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
            ["worktree", "add", "-q", "--detach", path, rev] => {
                self.added(Path::new(path), rev, true)
            }
            ["worktree", "add", "-q", path, rev] => self.added(Path::new(path), rev, false),
            _ => return None,
        }
        Some(said(""))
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
            tree.index.keys().filter(|n| !files.contains_key(*n)),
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
        let parent = self.head(i);
        let files = self.trees[i].index.clone();
        let was = parent.as_ref().map(|p| &self.commits[p].files);
        let new = how.contains(&"--allow-empty") || was != Some(&files);
        assert!(new, "nothing to commit: {message}");
        let id = self.kept(parent, message, files);
        self.moved_to(i, id);
    }

    // A commit of `files` on `parent`, no ref naming it: its name.
    fn kept(&mut self, parent: Option<String>, message: &str, files: Files) -> String {
        let id = id_of(&format!("{}\0{parent:?}\0{message}", self.commits.len()));
        let commit = Commit {
            parent,
            message: message.to_owned(),
            files,
            at: l7r_gate_task_base::now_secs(),
        };
        self.commits.insert(id.clone(), commit);
        id
    }

    // A worktree at `path` on `rev`: its branch, or detached there.
    fn added(&mut self, path: &Path, rev: &str, detached: bool) {
        let at = self.commit(0, rev);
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

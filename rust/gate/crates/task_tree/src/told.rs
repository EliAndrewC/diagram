// The pool fixture's clone on the git in memory (`karo_held_git`): its commits, refs, worktrees and indexes are values, and what `git` would
// print of them is given to every reader on the test's thread through `karo_os::spawn::answering`. A test of the queue, the run list
// or the pool's holds then starts no `git`, where the real fixture would start one many times over.
//
// The files stand on disk as `git` leaves them (a tree's own, its `.git`, the refs), since the code under test reads those itself.
// This module answers what is not git: a `flock`, a `make` where no Makefile stands, the land program's doors, and a pick the test has
// refused. A question the git in memory has no answer for panics with its words, and so does a program nothing here knows, so that none is
// answered wrongly in silence and none is started unseen; `told/tests.rs` asks real `git` the same questions of the same repository and compares every answer.
// NAMES MAIN: a test's own repository

use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use karo_gate_core::ci::fixtures::{commit, git, scratch};
use karo_os::spawn::{answering, Answers};
use karo_os::tempdir::TempDir;

use crate::tests::{root_of, written};

// Another command's hold of a lock: the asks answered as free before it, the asks that find it held, and its last act.
struct Holder {
    before: usize,
    asks: usize,
    end: Box<dyn FnOnce() + Send>,
}

// What a test asks of the programs beside git.
#[derive(Default)]
struct Asides {
    // the change whose apply is refused ([`Told::refuse`])
    refused: String,
    // what git says as it refuses every question ([`Told::failing`]); empty, it answers them
    fails: String,
    // the words of the last keep asked of a [`keeping`] door
    kept: String,
    // the place and the words each [`carrying`] door and `lane start` was asked with
    doored: Vec<String>,
    // how that carry ends once its pick is made ([`Told::carried`]); None, as the pick does
    carry: Option<(i32, String, String)>,
    // the exit of `lane start` ([`Told::starting`])
    starts: i32,
    // whether `flock` is started ([`Told::real_locks`])
    locks: bool,
    // the holder of the lock a test describes ([`Told::held_lock`])
    holder: Option<Holder>,
}

// The described repository in force on this thread, its directory with it; dropped, `git` is started again.
pub struct Told {
    dir: TempDir,
    asides: Arc<Mutex<Asides>>,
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

// `asides` themselves, also after a question with no answer panicked while they were held.
fn held(asides: &Mutex<Asides>) -> MutexGuard<'_, Asides> {
    asides.lock().unwrap_or_else(PoisonError::into_inner)
}

// What a `flock` says: a lock is free, except in a test that describes its holder ([`Told::held_lock`]) or asks the real one, where
// the child is started.
fn flocked(asides: &Mutex<Asides>, cmd: &Command) -> Option<Output> {
    let mut r = held(asides);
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

// What `make` says of a goal asked in a directory that holds no Makefile, as most described worlds do: it knows no rule for it. Any other
// `make` is started. The tier asks `make -n` of each check it orders, so its tests started one some 2,000 times a run (S2348).
// PROCESS: TESTS_DECIDE_ON_VALUES.no_process_started
fn unmade(cmd: &Command) -> Option<Output> {
    let dir = cmd.get_current_dir()?;
    let words = cmd.get_args().map(|a| a.to_string_lossy());
    let words: Vec<_> = words.collect();
    // an option may name another place or file, but for the two the tier gives
    let known = |w: &str| !w.starts_with('-') || ["-n", "--no-print-directory"].contains(&w);
    let goal = words
        .iter()
        .find(|w| !w.starts_with('-') && !w.contains('='))?;
    let held = ["GNUmakefile", "makefile", "Makefile"].map(|f| dir.join(f).exists());
    let none = dir.is_dir() && !held.contains(&true) && words.iter().all(|w| known(w));
    let why = format!("make: *** No rule to make target '{goal}'.  Stop.");
    none.then(|| ended(2, "", &why))
}

// The programs started as they are in a described world: `date`, which the code asks a zone or a day of; `sh`, a test's own stand-in for a
// check or a door; `timeout`, which holds the gate's own program to its time.
const LET_THROUGH: [&str; 3] = ["date", "sh", "timeout"];

// Stops the test at a program that no answer here knows and [`LET_THROUGH`] does not name, so that none is started unseen, as 1,990
// `make` a run were (S2348). One named by its whole path is the test's own script or program.
// PROCESS: TESTS_DECIDE_ON_VALUES.no_process_started
fn let_through(cmd: &Command) {
    let program = cmd.get_program().to_string_lossy();
    let known = program.starts_with('/') || LET_THROUGH.contains(&program.as_ref());
    assert!(known, "a described world does not know {cmd:?}: answer it in told.rs, or name the program in its LET_THROUGH");
}

// The answers of this thread's repositories and of `asides`, for the thread that gives them.
fn answers(asides: &Arc<Mutex<Asides>>) -> Rc<Answers> {
    let asides = Arc::clone(asides);
    Rc::new(move |cmd: &Command, input: &str| {
        if cmd.get_program() == "flock" {
            return flocked(&asides, cmd);
        }
        if cmd.get_program() == "make" {
            return unmade(cmd);
        }
        if cmd.get_program() == "false" {
            return Some(ended(1, "", ""));
        }
        if cmd.get_program() != "git" {
            let_through(cmd);
            return None;
        }
        let words = cmd.get_args().map(|a| a.to_string_lossy());
        let words: Vec<_> = words.collect();
        let words: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
        let cwd = cmd.get_current_dir().unwrap_or(Path::new("."));
        let said = asked(&mut held(&asides), cwd, &words);
        // git's own answer, by the index and the date its environment names
        Some(said.unwrap_or_else(|| answered(karo_git_seam::output(cmd, input), &words)))
    })
}

// How many of `words` say where git is asked, before its command.
fn placed(words: &[&str]) -> usize {
    match words {
        ["-C", _, ..] => 2,
        _ => 0,
    }
}

// What a test has `git <words>` started in `cwd` print in place of git's own answer: None where it is asked of git as it stands.
fn asked(asides: &mut Asides, cwd: &Path, words: &[&str]) -> Option<Output> {
    if !asides.fails.is_empty() {
        return Some(ended(128, "", &asides.fails));
    }
    // `git -C <dir> ..`: what stands before the command is kept for each question asked in its place
    let (place, rest) = words.split_at(placed(words));
    match rest {
        ["land-doors", KEEPING, code, form @ ..] => {
            asides.kept = form.join(" ");
            Some(ended(code.parse().unwrap(), "rust/lib.rs\n", "keep: said"))
        }
        ["land-doors", under, form @ ..] => {
            let git = |w: &[&str]| given(cwd, &[place, w].concat());
            Some(door(&git, under, form))
        }
        ["land", "--carry", "--no-commit", .., rev] => {
            asides
                .doored
                .push(format!("{}: {}", cwd.display(), rest.join(" ")));
            let picked = given(cwd, &[place, &["cherry-pick", "-n", rev]].concat());
            let end = asides.carry.as_ref();
            Some(end.map_or(picked, |(code, out, err)| ended(*code, out.as_str(), err)))
        }
        ["lane", "start"] => {
            asides.doored.push(format!("{}: lane start", cwd.display()));
            Some(ended(asides.starts, "runner started\n", ""))
        }
        ["cherry-pick", "-n", .., rev] if *rev == asides.refused => {
            Some(ended(1, "", "error: could not apply it"))
        }
        // the no-commit carry's door gives an empty word, and `--stacked`, before the commit ([`staged`])
        ["cherry-pick", "-n", ..] => {
            let mut words = words.to_vec();
            words.retain(|w| !["", "--stacked"].contains(w));
            Some(given(cwd, &words))
        }
        _ => None,
    }
}

// The git in memory's own answer to `git <words>` in `cwd`.
fn given(cwd: &Path, words: &[&str]) -> Output {
    answered(karo_git_seam::given(cwd, words, ""), words)
}

// `said`, or the panic of a question the git in memory has no answer for.
fn answered(said: Option<Output>, words: &[&str]) -> Output {
    said.unwrap_or_else(|| {
        let asked = &words[placed(words)..];
        panic!("the git in memory has no answer for: git {asked:?}: teach it in rust/guard/shared/held_git, or stand the test on real git")
    })
}

// [`doors`]' answer to the words `form` after the `under` it was made with, asking `git` in the door's tree.
fn door(git: &dyn Fn(&[&str]) -> Output, under: &str, form: &[&str]) -> Output {
    match form {
        ["--file-beside" | "--file-onto-staging", _] if under == HOLDING => {
            said("file-staged: nothing new: every change it holds is held back\n")
        }
        ["--file-beside" | "--file-onto-staging", _] if under == REFUSING => {
            ended(1, "", "file-staged: STOPPED")
        }
        ["--file-beside" | "--file-onto-staging", rev] => {
            let moved = git(&["update-ref", "refs/heads/staging", rev]);
            assert!(moved.status.success(), "{moved:?}");
            said(format!("file-staged: filed {rev}\n"))
        }
        _ => {
            assert!(matches!(form, ["--keep", "resolve", _]), "{form:?}");
            let unmerged = || {
                let left = git(&["diff", "--name-only", "--diff-filter=U"]).stdout;
                String::from_utf8(left).unwrap()
            };
            for path in unmerged().lines().filter(|p| p.starts_with(under)) {
                let taken = git(&["checkout", "--theirs", "--", path]);
                assert!(taken.status.success(), "{taken:?}");
                git(&["add", path]);
            }
            match unmerged() {
                none if none.is_empty() => ended(0, "", "keep: resolved"),
                left => ended(3, left, "keep: applied uncommitted, IN CONFLICT"),
            }
        }
    }
}

impl Told {
    // Makes every later apply of the commit `change` fail with nothing applied; empty, none does.
    pub fn refuse(&self, change: &str) {
        change.clone_into(&mut held(&self.asides).refused);
    }

    // Makes git refuse every later question, saying `why`, as it does where it cannot read its config.
    pub fn failing(&self, why: &str) {
        why.clone_into(&mut held(&self.asides).fails);
    }

    // The words the last [`keeping`] door was asked with.
    #[must_use]
    pub fn kept(&self) -> String {
        held(&self.asides).kept.clone()
    }

    // What each [`carrying`] door and each `lane start` was asked, `<directory>: <words>`, the oldest first.
    #[must_use]
    pub fn doored(&self) -> Vec<String> {
        held(&self.asides).doored.clone()
    }

    // Ends every later carry of a [`carrying`] door with the exit `code` and these words, its pick made all the same.
    pub fn carried(&self, code: i32, out: &str, err: &str) {
        held(&self.asides).carry = Some((code, out.to_owned(), err.to_owned()));
    }

    // Ends every later `git lane start`, a gate binary's own words, with the exit `code`.
    pub fn starting(&self, code: i32) {
        held(&self.asides).starts = code;
    }

    // Starts a real `flock` for every later lock, for a test in which one is held: a described lock is always free.
    pub fn real_locks(&self) {
        held(&self.asides).locks = true;
    }

    // Describes a lock that another command holds: after `before` asks of other locks, each free, the next `asks` find it held, and at
    // the one after them `end` runs, the holder's last act, and the lock is free. A test of a wait then needs no second thread and
    // no clock.
    pub fn held_lock(&self, before: usize, asks: usize, end: impl FnOnce() + Send + 'static) {
        let end = Box::new(end);
        held(&self.asides).holder = Some(Holder { before, asks, end });
    }

    // The refs and HEADs of the repository a test made at `root` are written on disk too, for code that reads those files itself: call it
    // before the first commit or tree is made there.
    pub fn mirrored(&self, root: &Path) {
        karo_git_seam::mirrored(root);
    }

    // The same repository given to the threads the test, or the code it runs, starts: for each of them to call.
    pub fn sharing(&self) -> impl Fn() + Send + Sync {
        let asides = Arc::clone(&self.asides);
        let repository = karo_git_seam::sharing();
        move || {
            repository();
            answering(Some(answers(&asides)));
        }
    }
}

// A repository described at `root`, a directory under `dir`, as `git init -b main` leaves it: no commit, `HEAD` on `main`.
#[must_use]
pub fn empty(dir: TempDir, root: &Path) -> Told {
    karo_git_seam::run(&root.to_string_lossy(), &["init", "-q", "-b", "main"]);
    karo_git_seam::mirrored(root);
    let asides = Arc::default();
    let was = answering(Some(answers(&asides)));
    Told { dir, asides, was }
}

// A scratch directory whose thread's git is described: `git init` in it, or anywhere else, makes a repository there and starts nothing.
// It is no repository itself until then.
#[must_use]
pub fn dir(tag: &str) -> Told {
    let dir = TempDir::new(tag);
    let aside = dir.path().join("held-git");
    std::fs::create_dir_all(&aside).unwrap();
    empty(dir, &aside)
}

// `ci::fixtures::repo` described: one engine file committed, `origin/main` at it.
#[must_use]
pub fn repo(tag: &str) -> Told {
    let dir = scratch(tag);
    let root = dir.path().to_path_buf();
    let told = empty(dir, &root);
    commit(&root, "map-data/m.py", "x = 1\n");
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&root, &["config", "user.name", "t"]);
    told
}

// [`crate::world::layout_world`]'s clone, described: the coordinator's tree on `main`, one commit past `origin/main`. It holds no
// guard wrapper, the one file of that fixture a take runs.
#[must_use]
pub fn layout_world(tag: &str) -> (Told, PathBuf) {
    let (told, root) = checkout(tag);
    let coordinator = crate::world::into_layout(&root);
    (told, coordinator)
}

// [`crate::world::world`]'s checkout, described, before the layout: on `main`, one commit past `origin/main`, its `origin` beside it.
#[must_use]
pub fn world(tag: &str) -> (Told, PathBuf) {
    let (told, root) = checkout(tag);
    origin(&told, &root);
    (told, root)
}

fn checkout(tag: &str) -> (Told, PathBuf) {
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
    (told, root)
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

// The clone at `root` given the remote `origin` that [`crate::world::layout_world`]'s has: a bare repository beside it, its `main` at the
// clone's `origin/main`.
pub fn origin(dir: &Told, root: &Path) {
    let far = dir.join("origin.git");
    let far = far.to_string_lossy();
    git(root, &["init", "-q", "--bare", &far]);
    git(root, &["remote", "add", "origin", &far]);
    git(
        root,
        &["push", "-q", "origin", "origin/main:refs/heads/main"],
    );
}

// [`crate::world::staged`] for a described repository: its carry's door is `git cherry-pick -n` itself and its land doors are
// [`doors`]', both of which the description answers, so no script is written or started.
#[must_use]
pub fn staged(dir: &Path) -> crate::builder_tree::Env {
    crate::builder_tree::Env {
        staged: true,
        land: doors("no rule/"),
        apply: ["git", "cherry-pick", "-n"].map(str::to_owned).to_vec(),
        ..crate::world::env(dir)
    }
}

// The land doors described: the `resolve` form of the land program's `--keep` takes the change's side of each unmerged path that
// starts with `under`, standing in for the carry's rules, and names the rest, with exit 3 while any stands. The `--file-beside`
// form moves `staging` to the commit it is given, or none under [`HOLDING`] and [`REFUSING`].
#[must_use]
pub fn doors(under: &str) -> Vec<String> {
    ["git", "land-doors", under].map(str::to_owned).to_vec()
}

// The [`doors`] whose `--file-beside` moves nothing: every change held back, exit 0, or the filing refused, exit 1.
pub const HOLDING: &str = "holding";
pub const REFUSING: &str = "refusing";

// The no-commit carry's door, its words for the `Env`: it picks its last word uncommitted, and [`Told::doored`] reads its words back.
#[must_use]
pub fn carrying() -> Vec<String> {
    ["git", "land", "--carry", "--no-commit"]
        .map(str::to_owned)
        .to_vec()
}

// The [`doors`] that answer any keep with the path `rust/lib.rs`, a word on stderr and the exit `code`, the words asked read back by
// [`Told::kept`].
#[must_use]
pub fn keeping(code: i32) -> Vec<String> {
    ["git", "land-doors", KEEPING, &code.to_string()]
        .map(str::to_owned)
        .to_vec()
}
const KEEPING: &str = "keeping";

#[cfg(test)]
mod tests;

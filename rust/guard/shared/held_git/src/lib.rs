// Git in memory for a test: a repository whose commits, refs and index are values this thread holds, its work tree files on disk as the
// code under test reads them. A fixture that runs the real `git init`, `add` and `commit` starts a process for each; here the fixture
// calls [`run`] with the same words, and every `git` the code then asks is answered from the values.
//
// A library asks it through `karo_git_seam` alone, which [`HELD`] is given to: `karo_os` at its `tool` and its `spawn` (`testkit::git`), and
// a fixture that gives `karo_git_seam::output` to `karo_os::spawn::answering`. A test program names this crate, `use karo_held_git as _;` where
// it calls nothing of it, and no library does, so an edit here compiles test programs alone (S2363).
//
// A test thread with no such repository asks the real git. A subcommand not known here goes to the real git where it is started through
// `spawn` ([`output`]). A command or option not known here panics, so a new question is never answered wrongly. `tests/e2e.rs` and
// the files beside it run scripts of these commands on both and compare each answer, and `rust/gate/crates/task_tree/src/told/tests.rs` two more on a pool's layout.
// PROCESS: TESTS_DECIDE_ON_VALUES.no_process_started
// PROCESS: TESTS_DECIDE_ON_VALUES.unknown_git_stops_test

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io::ErrorKind;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

mod dates;
mod extended;
mod filing;
mod ids;
mod index;
mod lines;
mod list;
mod merge;
mod moved;
mod names;
mod pick;
mod read;
mod remote;
mod runs;
#[path = "../../os/src/sha1.rs"]
mod sha1;
mod stash;
mod state;
mod store;
mod trees;
mod walk;
mod write;

pub use karo_git_seam::{worktree, Said};
use names::set_by;
use state::Repo;

// This crate's answers, given to `karo_git_seam` before the test program's `main`: the linker lists [`GIVE`] among what a program runs as it
// starts, wherever this crate is linked in.
static HELD: karo_git_seam::Git = karo_git_seam::Git {
    answer: |cmd, dir, args| set_by(cmd, || answer(dir, args)),
    output,
    given,
    run,
    dated: |when, make| dated(when, make),
    sharing: || Box::new(sharing()),
    mirrored,
    stage,
};

#[used]
#[link_section = ".init_array"]
static GIVE: extern "C" fn() = give;

extern "C" fn give() {
    karo_git_seam::hold(&HELD);
}

type Repos = Arc<Mutex<Vec<Repo>>>;

thread_local! {
    // The repositories this test thread made, or was given by [`sharing`].
    static REPOS: RefCell<Repos> = RefCell::default();
    // The time a command's `GIT_COMMITTER_DATE` gives, while that command is answered, or [`dated`] a run of them.
    static GIVEN: Cell<Option<u64>> = const { Cell::new(None) };
}

// `make` run with each commit it makes dated `when`, as `GIT_COMMITTER_DATE` and `GIT_AUTHOR_DATE` date the real git's; none is now.
pub fn dated<T>(when: Option<u64>, make: impl FnOnce() -> T) -> T {
    let before = GIVEN.replace(when);
    let made = make();
    GIVEN.set(before);
    made
}

// The time a commit or a ref's move is made at, in seconds: the one its command gives, else the clock's.
fn now() -> u64 {
    let clock = || std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    GIVEN.get().unwrap_or_else(|| clock().as_secs())
}

// The seconds of `cmd`'s `GIT_COMMITTER_DATE`, set as `@<seconds> <zone>` or as [`dates::zoned`] reads it; None where it sets none.
fn date_of(cmd: &Command) -> Option<u64> {
    let mut set = cmd.get_envs().filter(|(k, _)| *k == "GIT_COMMITTER_DATE");
    let date = set.next()?.1?.to_str()?;
    match date.strip_prefix('@') {
        Some(at) => at.split(' ').next()?.parse().ok(),
        None => Some(dates::zoned(date)),
    }
}

// `repos` themselves, also after a command they do not know stopped a test while they were held.
fn held(repos: &Repos) -> MutexGuard<'_, Vec<Repo>> {
    repos.lock().unwrap_or_else(PoisonError::into_inner)
}

// This thread's repositories given to the threads the test, or the code it runs, starts: for each of them to call.
#[must_use]
pub fn sharing() -> impl Fn() + Send + Sync {
    let repos = REPOS.with_borrow(Arc::clone);
    move || REPOS.set(Arc::clone(&repos))
}

// The repository at `repo` has its refs and each tree's HEAD written in its git directory from here on, as git leaves them: for code that
// reads those files itself.
//
// # Panics
//
// Where no repository of this thread is at `repo`: a test's setup.
pub fn mirrored(repo: &Path) {
    let top = repo.canonicalize().unwrap();
    let repos = REPOS.with_borrow(Arc::clone);
    let mut repos = held(&repos);
    let repo = innermost(&mut repos, &top).unwrap();
    repo.mirrored = true;
    repo.mirror(&BTreeMap::new(), "");
}

// A refusal: the exit `code` and git's words for it.
fn refused(code: i32, why: impl Into<String>) -> Said {
    Said {
        err: why.into(),
        ..fails(code)
    }
}

// An answer of `out`, as git prints it but for a list's last newline.
fn said(out: impl AsRef<str>) -> Said {
    Said {
        out: out.as_ref().to_owned(),
        ..Said::default()
    }
}

// An answer of the exit `code` alone, with nothing said: a refusal, or at 0 a success.
fn fails(code: i32) -> Said {
    Said {
        code,
        ..Said::default()
    }
}

// Git's own options read past: the directory its `-C`s, or its `--git-dir`, end at, and the words from its subcommand on.
fn placed<'a>(dir: &Path, args: &'a [&'a str]) -> (PathBuf, &'a [&'a str]) {
    let (mut at, mut rest) = (dir.to_path_buf(), args);
    loop {
        rest = match rest {
            ["-C" | "--git-dir", value, more @ ..] => {
                at.push(value);
                more
            }
            // no path a test names holds a pattern's letters
            ["-c", _, more @ ..] | ["--literal-pathspecs" | "--no-optional-locks", more @ ..] => {
                more
            }
            _ => return (at, rest),
        };
    }
}

// `git <args>` in `dir` as this thread's repositories answer it, its last newlines off as a guard's asker leaves them; None where the thread
// holds none, and the real git is asked.
pub fn answer(dir: &Path, args: &[&str]) -> Option<Said> {
    let mut said = asked(dir, args)?;
    said.out.truncate(said.out.trim_end_matches('\n').len());
    Some(said)
}

// `text` written to the file `at`, its directory made where there is none: asked only then, since most files written have theirs.
fn put(at: &Path, text: &str) -> std::io::Result<()> {
    match std::fs::write(at, text) {
        Err(e) if e.kind() == ErrorKind::NotFound => {
            std::fs::create_dir_all(at.parent().unwrap())?;
            std::fs::write(at, text)
        }
        wrote => wrote,
    }
}

// How long `dir` is, where `at` is it or lies in it: by their bytes, both being real paths, since a walk of each one's parts took much of a
// test's time.
fn within(at: &Path, dir: &Path) -> Option<usize> {
    let dir = dir.as_os_str().as_bytes();
    let below = at.as_os_str().as_bytes().strip_prefix(dir)?;
    (below.is_empty() || below[0] == b'/').then_some(dir.len())
}

// Whether any of `repos` still stands: None where none does, else whether the git directory of one has left its place. One whose directory
// is gone is let go, so a later test of the same thread meets nothing of it.
fn standing(repos: &mut Vec<Repo>) -> Option<bool> {
    let checkouts = repos.iter().filter(|r| r.own == r.common);
    let away: Vec<&Repo> = checkouts.filter(|r| !r.own.exists()).collect();
    let left = !away.is_empty();
    // one inside another's files may only have had its git directory moved ([`moved::found`])
    let inside = |r: &Repo| {
        let mut others = repos.iter().filter(|o| o.top != r.top && o.own.exists());
        others.any(|o| within(&r.top, &o.top).is_some())
    };
    let gone = away.into_iter().filter(|r| !inside(r));
    let gone: Vec<PathBuf> = gone.map(|r| r.common.clone()).collect();
    if !gone.is_empty() {
        repos.retain(|r| !gone.contains(&r.common));
    }
    // and a tree made by hand, whose directory no list of the repository names
    repos.retain(|r| within(&r.own, &r.common).is_some() || r.own.exists());
    (!repos.is_empty()).then_some(left)
}

// The real path of `at`, None where nothing stands there. The top of one of `repos`, where most questions are asked, is one already.
fn real(repos: &[Repo], at: &Path) -> Option<PathBuf> {
    let top = repos.iter().find(|r| r.top == at).map(|r| &r.top);
    let stands = |top: &&PathBuf| top.symlink_metadata().is_ok_and(|m| m.is_dir());
    let top = top.filter(stands).cloned();
    top.or_else(|| at.canonicalize().ok())
}

// The top of the one of `repos` whose top `at` is, where its files and its own git directory both stand: nothing has left its place there,
// so the others are not looked at. Most questions are asked so (S2421). None where the command tells of other trees or repositories, for
// which each one's place is looked at first.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten
fn settled(repos: &mut [Repo], at: &Path, words: &[&str]) -> Option<PathBuf> {
    let of_others = ["for-each-ref", "gc", "worktree"].contains(words.first()?);
    if of_others || between(words) {
        return None;
    }
    let repo = repos
        .iter_mut()
        .find(|r| r.top.as_os_str() == at.as_os_str())?;
    let held = if repo.mirrored {
        repo.own.join("HEAD")
    } else {
        repo.own.clone()
    };
    let files = repo.top.symlink_metadata().is_ok_and(|m| m.is_dir());
    repo.seen = files && !repo.apart() && held.exists();
    repo.seen.then(|| repo.top.clone())
}

// What `then` answers of this thread's repositories, the directory `args` are asked in and the words from their subcommand on; None where
// the thread holds no repository.
fn placed_in(
    dir: &Path,
    args: &[&str],
    then: impl FnOnce(&mut Vec<Repo>, &Path, &[&str]) -> Said,
) -> Option<Said> {
    let repos = REPOS.with_borrow(Arc::clone);
    let mut repos = held(&repos);
    let (at, words) = placed(dir, args);
    if let Some(at) = settled(&mut repos, &at, words) {
        return Some(then(&mut repos, &at, words));
    }
    let left = standing(&mut repos)?;
    let Some(at) = real(&repos, &at) else {
        let why = format!("fatal: cannot change to '{}'", at.display());
        return Some(refused(128, why));
    };
    if left {
        moved::found(&mut repos, &at);
    }
    if innermost(&mut repos, &at).is_none() {
        let by_hand = trees::by_hand(&repos, &at);
        repos.extend(by_hand);
    }
    Some(then(&mut repos, &at, words))
}

// [`answer`]'s, as git prints it but for a list's last newline.
fn asked(dir: &Path, args: &[&str]) -> Option<Said> {
    placed_in(dir, args, |repos, at, words| {
        let options = &args[..args.len() - words.len()];
        told(repos, at, options, words)
    })
}

// Whether `words` ask of a second repository in a form [`remote::remote`] answers.
fn between(words: &[&str]) -> bool {
    match words {
        ["remote", "add" | "set-url", _, _]
        | ["remote", "remove", _]
        | ["remote", "get-url", "--push", _]
        | ["clone", "-q", _, _]
        | ["clone", "-q", "--bare", _, _]
        | ["clone", "-q", "--shared", "--no-checkout", _, _] => true,
        ["push" | "fetch", "-q", asked @ ..] => remote::knows(words[0], asked),
        _ => false,
    }
}

// Where `at` lies under `repo`'s top. Asked in the git directory, or by it, a path is read from the top itself, but not in a tree that
// stands in that directory, as a filing's own does.
fn from_top(repo: &Repo, at: &Path) -> String {
    let from = within(at, &repo.top);
    let common = |of: &Path| within(of, &repo.common).is_some();
    let from = from.filter(|_| common(&repo.top) || !common(at));
    let below = from.map_or(&b""[..], |cut| &at.as_os_str().as_bytes()[cut..]);
    String::from_utf8_lossy(below)
        .trim_start_matches('/')
        .to_owned()
}

// The answer of `repos` to `words` asked in `at`, git's own `options` before them.
fn told(repos: &mut Vec<Repo>, at: &Path, options: &[&str], words: &[&str]) -> Said {
    let sub = words[0];
    if sub == "worktree" {
        return trees::worktree(repos, at, words);
    }
    if between(words) {
        return remote::remote(repos, at, words);
    }
    let trees = ["for-each-ref", "gc"].contains(&sub).then(|| {
        let each = repos.iter();
        let each = each.map(|r| {
            (
                r.common.clone(),
                r.top.display().to_string(),
                r.head.clone(),
            )
        });
        each.collect::<Vec<_>>()
    });
    let empty: Vec<PathBuf> = repos
        .iter()
        .filter(|r| ["add", "status"].contains(&sub) && r.commits.is_empty() && r.own.exists())
        .map(|r| r.top.clone())
        .collect();
    let Some(repo) = innermost(repos, at) else {
        return match sub {
            // it joins three files, in a repository or out of one
            "merge-file" => pick::merge_file(at, &words[1..]),
            _ => outside(),
        };
    };
    let below = empty.iter().filter_map(|t| t.strip_prefix(&repo.top).ok());
    let below = below.map(|p| p.to_string_lossy().into_owned());
    repo.empty = below.filter(|p| !p.is_empty()).collect();
    // a tree whose HEAD file is gone is no repository to git
    let headless =
        !std::mem::take(&mut repo.seen) && repo.mirrored && !repo.own.join("HEAD").exists();
    if headless || repo.points_away() {
        return outside();
    }
    let ours = trees.into_iter().flatten();
    let ours = ours.filter(|(common, ..)| *common == repo.common);
    repo.trees = ours.map(|(_, top, head)| (top, head)).collect();
    let from = from_top(repo, at);
    names::told_by(options, &repo.config);
    repo.failing = options
        .iter()
        .filter_map(|o| o.strip_prefix("merge.")?.strip_suffix(".driver=false"))
        .map(str::to_owned)
        .collect();
    if state::READS.contains(&sub) {
        return repo.git(&from, words);
    }
    let (refs, head) = (repo.refs.clone(), repo.head.clone());
    let stood = repo.standing();
    let count = |r: &Repo| (r.commits.len(), r.written.len(), r.files.len());
    let held = count(repo);
    let said = repo.git(&from, words);
    repo.moves(&refs);
    repo.stands(&stood);
    if repo.mirrored {
        repo.mirror(&refs, &head);
    }
    let same = held == count(repo) && refs == repo.refs;
    if !same || sub == "config" {
        shared(repos, at);
    }
    said
}

// The refusal of a directory that stands in no repository.
fn outside() -> Said {
    let why = "fatal: not a git repository (or any of the parent directories): .git";
    refused(128, why)
}

// What every tree of a repository holds in common, given by the tree `at` stands in to each other one.
fn shared(repos: &mut [Repo], at: &Path) {
    let from = innermost(repos, at).unwrap();
    let (own, common) = (from.own.clone(), from.common.clone());
    let (commits, refs) = (from.commits.clone(), from.refs.clone());
    let (written, config) = (from.written.clone(), from.config.clone());
    let files = from.files.clone();
    let (moved, tagged) = (from.moved.clone(), from.tagged.clone());
    let stashed = from.stashed.clone();
    // but for the refs each tree has of its own
    let own_ref = |name: &str| name.starts_with(state::OF_ONE_TREE);
    let others = repos.iter_mut();
    for tree in others.filter(|r| r.common == common && r.own != own) {
        tree.commits.clone_from(&commits);
        let mut kept = refs.clone();
        kept.retain(|name, _| !own_ref(name));
        tree.refs.retain(|name, _| own_ref(name));
        tree.refs.append(&mut kept);
        tree.moved.clone_from(&moved);
        tree.tagged.clone_from(&tagged);
        tree.stashed.clone_from(&stashed);
        tree.written.clone_from(&written);
        tree.files.clone_from(&files);
        tree.config.clone_from(&config);
    }
}

// The repository `at` stands in, the innermost: a linked tree may stand inside its checkout, and a git directory apart from its files.
fn innermost<'a>(repos: &'a mut [Repo], at: &Path) -> Option<&'a mut Repo> {
    let holds = repos.iter_mut().filter_map(|r| {
        let top = within(at, &r.top).filter(|_| !r.apart());
        Some((top.max(within(at, &r.own))?, r))
    });
    holds.max_by_key(|(deep, _)| *deep).map(|(_, r)| r)
}

// What `cmd`, a git command made by hand and started through `karo_os::spawn` with `input` on its stdin, prints by [`asked`]. None where
// this thread holds no repository, or for a subcommand not known here (`bisect`): that goes to the real git.
pub fn output(cmd: &Command, input: &str) -> Option<Output> {
    if cmd.get_program() != "git" {
        return None;
    }
    let words: Vec<_> = cmd.get_args().map(OsStr::to_string_lossy).collect();
    let words: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
    let dir = cmd.get_current_dir().unwrap_or(Path::new("."));
    let when = date_of(cmd).or(GIVEN.get());
    let index = cmd.get_envs().find(|(name, _)| *name == "GIT_INDEX_FILE");
    let told = || set_by(cmd, || given(dir, &words, input));
    dated(when, || match index.and_then(|(_, at)| at) {
        Some(at) => index::on_index(dir, &words, Path::new(at), told),
        None => told(),
    })
}

// [`output`]'s answer to `git <words>` started in `dir`.
#[must_use]
pub fn given(dir: &Path, words: &[&str], input: &str) -> Option<Output> {
    let rest = placed(dir, words).1;
    let said = match rest {
        // a thread that holds a repository makes each other one in memory too
        ["init", ..] => {
            let repos = REPOS.with_borrow(Arc::clone);
            standing(&mut held(&repos))?;
            run(&dir.to_string_lossy(), words)
        }
        _ if between(rest) => asked(dir, words)?,
        ["patch-id", "--stable"]
        | ["cat-file", "--batch" | "--batch-check" | OBJECT | OBJECT_KIND]
        | ["diff-tree", "--stdin", ..]
        | ["hash-object", "--stdin-paths"]
        | ["hash-object", "-w", "--stdin-paths"]
        | ["update-index", "--index-info"]
        | ["update-index", "--add", "--index-info"] => fed(dir, words, input)?,
        ["cat-file", "commit", _]
        | ["hash-object", "--stdin"]
        | ["hash-object", "-w", "--stdin"]
        | ["hash-object", "-t", "commit", "-w", "--stdin"]
        | ["mktree", "-z"]
        | ["update-index", "--add", "--cacheinfo", _]
        | ["commit-tree", _, "-p", _, "-F", "-"]
        | ["update-index", "-z", "--add", "--remove", "--stdin"]
        | ["checkout-index", "-q", "-u", "-z", "--stdin"]
        | ["update-index", "-z", "--index-info"] => placed_in(dir, words, |repos, at, words| {
            let Some(repo) = innermost(repos, at) else {
                return outside();
            };
            let from = from_top(repo, at);
            let said = repo.stored(&from, words, input);
            shared(repos, at);
            said
        })?,
        // the revisions on its stdin are read as those it names
        ["log", asks @ ..] if asks.contains(&"--stdin") => asked(
            dir,
            &words
                .iter()
                .copied()
                .chain(input.lines())
                .collect::<Vec<_>>(),
        )?,
        ["rev-list", "--stdin", ..] => {
            let named = words.iter().copied().filter(|w| *w != "--stdin");
            asked(dir, &named.chain(input.lines()).collect::<Vec<_>>())?
        }
        _ => {
            state::known(rest.first()?)?;
            asked(dir, words)?
        }
    };
    // a file's text stands as it is; the rest is lines
    let text =
        matches!(rest, ["merge-file", ..] | ["cat-file", "blob", _]) || matches!(rest, ["show", _]);
    Some(printed(said, text))
}

// `said` as a program's output: `text` as it stands, or lines, the last one ended.
fn printed(said: Said, text: bool) -> Output {
    let mut out = said.out;
    if !text && !out.is_empty() && !out.ends_with(['\n', '\0']) {
        out.push('\n');
    }
    Output {
        status: ExitStatus::from_raw(said.code << 8),
        stdout: out.into_bytes(),
        stderr: said.err.into_bytes(),
    }
}

// The forms of `cat-file --batch-check` known here: what an object is named, and its kind too.
const OBJECT: &str = "--batch-check=%(objectname)";
const OBJECT_KIND: &str = "--batch-check=%(objectname) %(objecttype)";

// The answer of a command that reads `input` on its stdin, as [`asked`] gives another command's.
fn fed(dir: &Path, words: &[&str], input: &str) -> Option<Said> {
    placed_in(dir, words, |repos, at, words| {
        let Some(repo) = innermost(repos, at) else {
            return outside();
        };
        let from = from_top(repo, at);
        match words[0] {
            "cat-file" if words[1] == "--batch" => said(repo.batch(&from, input)),
            "cat-file" if words[1] == "--batch-check" => said(repo.batch_sizes(&from, input)),
            "cat-file" => said(repo.batch_check(&from, input, words[1] == OBJECT_KIND)),
            "diff-tree" => said(repo.changed_by_each(words, input)),
            "hash-object" => {
                let said = repo.hash_each(&from, input);
                if said.ok() && words.contains(&"-w") {
                    input.lines().for_each(|p| drop(repo.keep_file(&from, p)));
                }
                said
            }
            "patch-id" => said(read::patch_ids(input)),
            _ => repo.index_info(input),
        }
    })
}

// The stages of an unmerged `path` set as given - the merge base's text, the stopped side's and the incoming one's - as `git update-index
// --index-info` would.
//
// # Panics
//
// Where no repository of this thread is at `repo`: a test's setup.
pub fn stage(repo: &Path, path: &str, stages: [Option<&str>; 3]) {
    let top = repo.canonicalize().unwrap();
    let repos = REPOS.with_borrow(Arc::clone);
    let mut repos = held(&repos);
    let repo = innermost(&mut repos, &top).unwrap();
    repo.index.remove(path);
    let stages = stages.map(|s| s.map(str::to_owned));
    repo.stages.insert(path.to_owned(), stages);
}

// `init [--bare] [-b <branch>] [<directory>]` in `at`: the repository made, or left as it is where this thread holds it already.
fn init(mut at: PathBuf, words: &[&str]) {
    let (named, plain) = write::valued(&words[1..], "-b");
    let head = named.first().map(|b| format!("refs/heads/{b}"));
    if let Some(named) = plain.iter().find(|w| !w.starts_with('-')) {
        at.push(named);
    }
    let bare = words.contains(&"--bare");
    let own = if bare {
        at.join("HEAD")
    } else {
        at.join(".git")
    };
    // a linked tree's `.git` file stands as the fixture wrote it
    let new = !own.exists();
    if new {
        std::fs::create_dir_all(if bare { &at } else { &own }).unwrap();
    }
    let top = at.canonicalize().unwrap();
    let repos = REPOS.with_borrow(Arc::clone);
    let mut repos = held(&repos);
    if new {
        repos.retain(|r| r.top != top);
    }
    if repos.iter().any(|r| r.top == top) {
        return;
    }
    let mut made = if bare {
        Repo::bare(top)
    } else {
        let made = Repo::new(top);
        made.index_stands();
        made
    };
    if let Some(head) = head {
        let was = std::mem::replace(&mut made.head, head);
        if bare {
            made.mirror(&BTreeMap::new(), &was);
        }
    }
    repos.push(made);
}

// A fixture's own `git -C <repo> <args>`: `init` makes the repository, and the rest is asked of it.
//
// # Panics
//
// Where the repository cannot be made, or the command is one this does not know: a test's setup.
pub fn run(repo: &str, args: &[&str]) -> Said {
    let (at, words) = placed(Path::new(repo), args);
    if words.first() == Some(&"init") {
        init(at, words);
        return fails(0);
    }
    answer(Path::new("/"), &[&["-C", repo], args].concat()).unwrap()
}

#[cfg(test)]
mod tests;

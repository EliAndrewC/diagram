// Git in memory for a test: a repository whose commits, refs and index are values this thread holds, its work tree files on disk as the
// code under test reads them. A fixture that runs the real `git init`, `add` and `commit` starts a process for each; here the fixture
// calls [`run`] with the same words, and every `git` the code then asks is answered from the values.
//
// Two places give its answers. In the guards' test builds `l7r_base` does, at its `tool` and its `spawn` (`testkit::git`), since every one
// of the guards' git questions passes one of the two. A gate crate's tests build `l7r_base` without its test parts, so there the fixture
// gives [`output`] to `l7r_base::spawn::answering`. This is a crate of its own, naming none of ours, so that both can reach it.
//
// A test thread with no such repository asks the real git. A subcommand not known here goes to the real git where it is started through
// `spawn` ([`output`]). A command or option not known here panics, so a new question is never answered wrongly. `tests/e2e.rs` runs two
// scripts of these commands on both and compares each answer.

use std::cell::{Cell, RefCell};
use std::ffi::OsStr;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};

mod extended;
mod lines;
mod list;
mod merge;
mod pick;
mod read;
mod runs;
#[path = "../../base/src/sha1.rs"]
mod sha1;
mod state;
mod write;

use merge::let_go;
use state::Repo;

thread_local! {
    // The repositories this test thread made.
    static REPOS: RefCell<Vec<Repo>> = const { RefCell::new(Vec::new()) };
    // The time a command's `GIT_COMMITTER_DATE` gives, while that command is answered.
    static GIVEN: Cell<Option<u64>> = const { Cell::new(None) };
}

// The time a commit or a ref's move is made at, in seconds: the one its command gives, else the clock's.
fn now() -> u64 {
    let clock = || {
        std::time::SystemTime::UNIX_EPOCH
            .elapsed()
            .unwrap()
            .as_secs()
    };
    GIVEN.get().unwrap_or_else(clock)
}

// The seconds of `cmd`'s `GIT_COMMITTER_DATE`, set as `@<seconds> <zone>`; None where it sets none.
fn dated(cmd: &Command) -> Option<u64> {
    let mut set = cmd.get_envs().filter(|(k, _)| *k == "GIT_COMMITTER_DATE");
    let date = set.next()?.1?.to_str()?;
    date.strip_prefix('@')?.split(' ').next()?.parse().ok()
}

// What git answered.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Said {
    pub code: i32,
    pub out: String,
    pub err: String,
}

impl Said {
    // The same exit with `out` printed.
    fn saying(self, out: String) -> Self {
        Self { out, ..self }
    }

    // Its exit was 0.
    #[must_use]
    pub fn ok(&self) -> bool {
        self.code == 0
    }
}

// The linked tree `tree` of the repository whose common directory is `common`, made from files alone: its `.git` file, and its own
// directory under `worktrees/<id>` pointing back.
//
// # Panics
//
// Where a write fails: a test's setup.
pub fn worktree(common: &Path, tree: &Path, id: &str) {
    let gd = common.join("worktrees").join(id);
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(tree).unwrap();
    std::fs::write(gd.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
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
            ["-c", _, more @ ..] | ["--literal-pathspecs", more @ ..] => more,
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

// [`answer`]'s, as git prints it but for a list's last newline. A repository whose directory is gone is let go first, so a later test of
// the same thread meets nothing of it.
fn asked(dir: &Path, args: &[&str]) -> Option<Said> {
    REPOS.with_borrow_mut(|repos| {
        repos.retain(|r| r.own.exists());
        if repos.is_empty() {
            return None;
        }
        let (at, words) = placed(dir, args);
        let Ok(at) = at.canonicalize() else {
            return Some(fails(128));
        };
        let trees = repos.iter().map(|r| {
            (
                r.common.clone(),
                r.top.display().to_string(),
                r.head.clone(),
            )
        });
        let trees: Vec<_> = trees.collect();
        let Some(repo) = innermost(repos, &at) else {
            return Some(fails(128));
        };
        let ours = trees
            .into_iter()
            .filter(|(common, ..)| *common == repo.common);
        repo.trees = ours.map(|(_, top, head)| (top, head)).collect();
        if words.starts_with(&["worktree", "add"]) {
            let tree = repo.linked(&at, words);
            let top = tree.top.clone();
            repos.push(tree);
            shared(repos, &top);
            return Some(fails(0));
        }
        if words.starts_with(&["worktree", "remove"]) {
            let before = repos.len();
            repos.retain(|r| !let_go(r, words));
            return Some(fails(if repos.len() < before { 0 } else { 128 }));
        }
        if words.starts_with(&["worktree", "list"]) {
            let common = repo.common.clone();
            let ours = repos.iter().filter(|r| r.common == common);
            return Some(said(ours.map(Repo::listed_tree).collect::<String>()));
        }
        let from = at.strip_prefix(&repo.top).unwrap_or(Path::new(""));
        let from = from.to_string_lossy().into_owned();
        repo.failing = args[..args.len() - words.len()]
            .iter()
            .filter_map(|o| o.strip_prefix("merge.")?.strip_suffix(".driver=false"))
            .map(str::to_owned)
            .collect();
        let said = repo.git(&from, words);
        shared(repos, &at);
        Some(said)
    })
}

// The commits and refs of the repository `at` stands in given to every other tree of it: a linked tree shares them.
fn shared(repos: &mut [Repo], at: &Path) {
    if repos.len() > 1 {
        let from = innermost(repos, at).unwrap().clone();
        for tree in repos.iter_mut().filter(|r| r.common == from.common) {
            tree.commits.clone_from(&from.commits);
            tree.refs.clone_from(&from.refs);
            tree.moved.clone_from(&from.moved);
        }
    }
}

// The repository `at` stands in, the innermost: a linked tree may stand inside its checkout.
fn innermost<'a>(repos: &'a mut [Repo], at: &Path) -> Option<&'a mut Repo> {
    let holds = repos.iter_mut().filter(|r| at.starts_with(&r.top));
    holds.max_by_key(|r| r.top.as_os_str().len())
}

// What `cmd`, a git command made by hand and started through `l7r_base::spawn` with `input` on its stdin, prints by [`asked`]. None where
// this thread holds no repository, or for a subcommand not known here (`remote`): that goes to the real git.
pub fn output(cmd: &Command, input: &str) -> Option<Output> {
    if cmd.get_program() != "git" {
        return None;
    }
    let words: Vec<_> = cmd.get_args().map(OsStr::to_string_lossy).collect();
    let words: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
    let dir = cmd.get_current_dir().unwrap_or(Path::new("."));
    GIVEN.set(dated(cmd));
    let given = by_hand(dir, &words, input);
    GIVEN.set(None);
    let said = given?;
    let rest = placed(dir, &words).1;
    let mut out = said.out;
    // a file's text stands as it is; the rest is lines
    let text =
        matches!(rest, ["merge-file", ..]) || matches!(rest, ["show", spec] if spec.contains(':'));
    if !text && !out.is_empty() && !out.ends_with(['\n', '\0']) {
        out.push('\n');
    }
    Some(Output {
        status: ExitStatus::from_raw(said.code << 8),
        stdout: out.into_bytes(),
        stderr: said.err.into_bytes(),
    })
}

// What [`output`] tells of `words`, asked in `dir` with `input` on its stdin; None where the real git is asked.
fn by_hand(dir: &Path, words: &[&str], input: &str) -> Option<Said> {
    let rest = placed(dir, words).1;
    match rest {
        // a thread that holds a repository makes each other one in memory too
        ["init", ..] => {
            REPOS.with_borrow(|r| (!r.is_empty()).then_some(()))?;
            Some(run(&dir.to_string_lossy(), words))
        }
        // a repository in memory has no remote
        ["fetch", "-q", "origin"] => asked(dir, &["rev-parse", "--git-dir"]).map(|_| fails(128)),
        ["cat-file", "--batch" | "--batch-check=%(objectname) %(objecttype)"]
        | ["hash-object", "--stdin-paths"]
        | ["update-index", "--add", "--index-info"] => fed(dir, words, input),
        // the revisions on its stdin are read as those it names
        ["rev-list", "--stdin", ..] => {
            let named = words.iter().copied().filter(|w| *w != "--stdin");
            asked(dir, &named.chain(input.lines()).collect::<Vec<_>>())
        }
        _ => {
            state::known(rest.first()?)?;
            asked(dir, words)
        }
    }
}

// The answer of a command that reads `input` on its stdin, as [`asked`] gives another command's.
fn fed(dir: &Path, words: &[&str], input: &str) -> Option<Said> {
    REPOS.with_borrow_mut(|repos| {
        if repos.is_empty() {
            return None;
        }
        let (at, words) = placed(dir, words);
        let Ok(at) = at.canonicalize() else {
            return Some(fails(128));
        };
        let Some(repo) = innermost(repos, &at) else {
            return Some(fails(128));
        };
        let from = at.strip_prefix(&repo.top).unwrap();
        let from = from.to_string_lossy().into_owned();
        Some(match words[0] {
            "cat-file" if words[1] == "--batch" => said(repo.batch(input)),
            "cat-file" => said(repo.batch_check(input)),
            "hash-object" => repo.hash_each(&from, input),
            _ => repo.index_info(input),
        })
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
    REPOS.with_borrow_mut(|repos| {
        let repo = innermost(repos, &top).unwrap();
        repo.index.remove(path);
        let stages = stages.map(|s| s.map(str::to_owned));
        repo.stages.insert(path.to_owned(), stages);
    });
}

// A fixture's own `git -C <repo> <args>`: `init` makes the repository, and the rest is asked of it.
//
// # Panics
//
// Where the repository cannot be made, or the command is one this does not know: a test's setup.
pub fn run(repo: &str, args: &[&str]) -> Said {
    let (mut at, words) = placed(Path::new(repo), args);
    if words.first() == Some(&"init") {
        // `init <directory>`, named whole
        if let Some(named) = words.last().filter(|w| w.starts_with('/')) {
            at = PathBuf::from(named);
        }
        // a linked tree's `.git` file stands as the fixture wrote it
        if !at.join(".git").exists() {
            std::fs::create_dir_all(at.join(".git")).unwrap();
        }
        let made = Repo::new(at.canonicalize().unwrap());
        REPOS.with_borrow_mut(|repos| repos.push(made));
        return fails(0);
    }
    answer(Path::new("/"), &[&["-C", repo], args].concat()).unwrap()
}

#[cfg(test)]
mod tests;

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.whole_history
//
// `karo-gate word-origin [--message] <word> [<path>...]` (`make word-origin`): the commit that brought a word in, its date and subject.
//
// `git log -S<word>` over the whole tree compares every file of every commit: minutes, and gigabytes read from disk, for each session
// that asks. This asks HEAD which files hold the word, and the history of those files alone. The word may have stood elsewhere before a
// file was made or split, so the tree before the commit found is asked the same, until one holds it nowhere: that commit is the origin.
// HEAD is searched and not the files on disk, because every worktree has files of its own to read and all share one object store.
//
// Every search of history by content the gate makes runs through [`Search`]: one at a time over the trees of a repository, by a lock in
// its common git directory, and ended at a deadline.
//
// Not found, each a limit: a word that only a merge brought in, and one gone from HEAD, unless a path it stood in is named.

use std::path::Path;
use std::time::{Duration, Instant};

use karo_os::tool::{ask_within, flock_within, Said};

use crate::Reply;

// The lock's name in the common git directory.
pub const LOCK: &str = "karo-word-origin.lock";

// PROCESS: GUESS - a knob (`docs/process/audits/history-search-bound.md`): the seconds one search may run, all its git calls together.
const LIMIT_S: u64 = 60;

// PROCESS: GUESS - a knob (`docs/process/audits/history-search-bound.md`): the seconds a search waits for the one before it. With
// [`LIMIT_S`] it ends inside the 120 seconds a Bash call is given.
const WAIT_S: f64 = 50.0;

const USAGE: &str = "usage: make word-origin WORD=\"<text>\" [IN=\"<paths>\"] [MESSAGE=1]\n";

// One search of a repository's history, the only one while it stands.
pub struct Search<'a> {
    root: &'a Path,
    end: Instant,
    _lock: std::fs::File,
}

impl<'a> Search<'a> {
    // The search of the repository at `root`, once no other runs.
    //
    // # Errors
    //
    // No repository there, or another search still running after the wait.
    pub fn of(root: &'a Path) -> Result<Self, String> {
        Self::within(root, Duration::from_secs(LIMIT_S), WAIT_S)
    }

    fn within(root: &'a Path, limit: Duration, wait: f64) -> Result<Self, String> {
        let common = karo_text::layout::common_dir(root)
            .ok_or_else(|| format!("{} is in no git repository", root.display()))?;
        let lock = flock_within(&common.join(LOCK), wait)
            .map_err(|e| format!("the lock {LOCK} could not be taken: {e}"))?
            .ok_or("another search of the history is still running; ask again in a minute")?;
        Ok(Search {
            root,
            end: Instant::now() + limit,
            _lock: lock,
        })
    }

    // `git <args>`'s answer.
    fn git(&self, args: &[&str]) -> Result<Said, String> {
        let left = self.end.saturating_duration_since(Instant::now());
        let stopped = || {
            Err(format!(
                "the search was stopped at its {LIMIT_S} second limit; narrow it with IN=\"<paths>\""
            ))
        };
        // past the limit nothing is started: a quick answer would pass for one in time
        if left.is_zero() {
            return stopped();
        }
        let said = ask_within(self.root, "git", args, left);
        match said.code {
            // `ask_within`'s code for a program stopped at its limit
            -1 => stopped(),
            // `git grep` exits 1 where nothing matches, `rev-parse --verify` where there is no such commit
            0 | 1 => Ok(said),
            _ => Err(said.err),
        }
    }

    // `git log <args>`'s text.
    //
    // # Errors
    //
    // The limit passed, or git refused the arguments.
    pub fn log(&self, args: &[&str]) -> Result<String, String> {
        let whole: Vec<&str> = ["log"].iter().chain(args).copied().collect();
        self.git(&whole).map(|said| said.out)
    }

    // The files of `rev` under `paths` that hold `word`, each a pathspec that names it alone.
    fn holders(&self, rev: &str, word: &str, paths: &[String]) -> Result<Vec<String>, String> {
        // one thread: git's own each hold objects of their own, 70 MB more in all, and on a loaded machine are no faster
        let mut args = vec!["grep", "--threads=1", "-lzF", "-e", word, rev, "--"];
        args.extend(paths.iter().map(String::as_str));
        let said = self.git(&args)?;
        let named = |f: &str| f.split_once(':').map(|(_, f)| format!(":(literal){f}"));
        Ok(said.out.split('\0').filter_map(named).collect())
    }

    // The first commit up to `rev` that changed how often `files` hold `word`: its full id, then the line to print.
    fn first(
        &self,
        rev: &str,
        word: &str,
        files: &[String],
    ) -> Result<Option<(String, String)>, String> {
        let pick = format!("-S{word}");
        let mut args = vec!["--format=%H%x09%h %as %s", &pick, rev, "--"];
        args.extend(files.iter().map(String::as_str));
        let text = self.log(&args)?;
        let oldest = text.lines().last().and_then(|l| l.split_once('\t'));
        Ok(oldest.map(|(id, line)| (id.to_owned(), line.to_owned())))
    }

    // The commit that brought `word` into the files under `paths`, or anywhere for none.
    fn origin(&self, word: &str, paths: &[String]) -> Result<Option<String>, String> {
        let mut found = None;
        let mut rev = "HEAD".to_owned();
        loop {
            let mut files = self.holders(&rev, word, paths)?;
            if files.is_empty() && found.is_none() {
                // gone from HEAD: the paths named are where it stood
                files = paths.to_vec();
            }
            if files.is_empty() {
                return Ok(found);
            }
            let Some((id, line)) = self.first(&rev, word, &files)? else {
                return Ok(found);
            };
            found = Some(line);
            rev = format!("{id}^");
            // the first commit of all has none before it
            if self.git(&["rev-parse", "-q", "--verify", &rev])?.code != 0 {
                return Ok(found);
            }
        }
    }

    // The commits whose message holds `word`, newest first.
    fn said(&self, word: &str, paths: &[String]) -> Result<Option<String>, String> {
        let grep = format!("--grep={word}");
        let mut args = vec!["--format=%h %as %s", "-F", &grep, "HEAD", "--"];
        args.extend(paths.iter().map(String::as_str));
        Ok(Some(self.log(&args)?).filter(|t| !t.is_empty()))
    }
}

// The command line `args`, the words after the verb, in the tree at `root`.
#[must_use]
pub fn cli(args: &[String], root: &Path) -> Reply {
    let message = args.first().is_some_and(|a| a == "--message");
    let (word, paths) = match &args[usize::from(message)..] {
        [word, paths @ ..] if !word.is_empty() => (word, paths),
        _ => return refused(USAGE, 2),
    };
    let asked = Search::of(root).and_then(|s| {
        if message {
            s.said(word, paths)
        } else {
            s.origin(word, paths)
        }
    });
    match asked {
        Ok(Some(found)) => Reply {
            stdout: format!("{found}\n"),
            stderr: String::new(),
            code: 0,
        },
        Ok(None) if message => {
            refused(&format!("word-origin: no commit's message holds `{word}`\n"), 1)
        }
        Ok(None) => refused(&format!("word-origin: no commit outside a merge brought `{word}` into a file HEAD holds; one since taken out is found by IN=\"<the paths it stood in>\"\n"), 1),
        Err(why) => refused(&format!("word-origin: {why}\n"), 3),
    }
}

fn refused(why: &str, code: i32) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: why.to_owned(),
        code,
    }
}

#[cfg(test)]
mod tests;

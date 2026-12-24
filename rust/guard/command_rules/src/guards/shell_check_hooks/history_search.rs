// PROCESS: SHELL_COMMAND_CHECKED_FIRST
//
// A `git log` that searches the whole history is refused: `-S`, `-G` or `--grep` over no path, or over the whole tree. The first two
// compare every file of every commit, minutes of reading that every session on the machine waits for. The refusal gives `make
// word-origin` with the command's own word, which asks the files that hold the word alone, one search at a time.
//
// It is asked only in a tree whose Makefile has that target, so another repository's log, and one in a tree behind it, passes.
//
// Not read, each a limit: a string given to another shell (`bash -c '...'`), a script's own `git log`, and a tree held in a variable.

use std::path::Path;

use super::disk_walk::command_words;
use l7r_base::spelled;
use l7r_tree_walk::tree::{steps, Step};

const TARGET: &str = "\nword-origin:";

// The options of `git log` that search.
const SEARCHES: [&str; 3] = ["-S", "-G", "--grep"];

// What the words of a `git log` ask of the history.
#[derive(Default)]
struct Asked {
    // the first search option and its value
    search: Option<(&'static str, String)>,
    paths: Vec<String>,
}

// The words after `log`, run in `dir`. A word before `--` is a path where a file has its name, else a revision.
fn asked(words: &[String], dir: &Path) -> Asked {
    let mut out = Asked::default();
    let mut words = words.iter();
    while let Some(w) = words.next() {
        if w == "--" {
            out.paths.extend(words.by_ref().cloned());
        } else if let Some(option) = SEARCHES.into_iter().find(|o| w.starts_with(o)) {
            let glued = &w[option.len()..];
            let value = match glued.strip_prefix('=').filter(|_| option == "--grep") {
                Some(value) => value,
                None if glued.is_empty() => words.next().map_or("", String::as_str),
                None => glued,
            };
            out.search.get_or_insert((option, value.to_owned()));
        } else if !w.starts_with('-') && dir.join(w).exists() {
            out.paths.push(w.clone());
        }
    }
    out
}

// Whether the pathspec `p`, given in `dir`, is the whole of `tree`.
fn is_whole(p: &str, dir: &Path, tree: &Path) -> bool {
    if let Some(rest) = p.strip_prefix(":/").or(p.strip_prefix(":(top)")) {
        return matches!(rest, "" | "." | "*");
    }
    (dir == tree && matches!(p, "*" | ":")) || dir.join(p).canonicalize().is_ok_and(|at| at == tree)
}

// Whether `paths` narrow nothing: none, exclusions alone, or the whole tree among them.
fn unnarrowed(paths: &[String], dir: &Path, tree: &Path) -> bool {
    let excludes = |p: &str| [":!", ":^", ":(exclude"].iter().any(|x| p.starts_with(x));
    let named: Vec<&String> = paths.iter().filter(|p| !excludes(p)).collect();
    named.is_empty() || named.iter().any(|p| is_whole(p, dir, tree))
}

// `word` quoted for the shell: one with a `$` the shell is to fill in stays in double quotes.
fn quoted(word: &str) -> String {
    if word.contains('$') || !word.contains(['"', '`', '\\', '!']) {
        format!("\"{word}\"")
    } else {
        format!("'{}'", word.replace('\'', "'\\''"))
    }
}

// The refusal of a `git` whose words are `words`, run in `here`.
fn judged(words: &[String], here: &Path) -> Option<String> {
    let mut dir = here.to_path_buf();
    let mut words = words.iter();
    loop {
        match words.next()?.as_str() {
            "log" => break,
            "-C" => dir = dir.join(words.next()?),
            "-c" | "--git-dir" | "--work-tree" | "--namespace" => drop(words.next()),
            option if option.starts_with('-') => {}
            _ => return None,
        }
    }
    let dir = dir.canonicalize().ok()?;
    let given = asked(words.as_slice(), &dir);
    let (option, word) = given.search?;
    let tree = dir.ancestors().find(|a| a.join(".git").exists())?;
    let makefile = std::fs::read_to_string(tree.join("Makefile")).unwrap_or_default();
    if !makefile.contains(TARGET) || !unnarrowed(&given.paths, &dir, tree) {
        return None;
    }
    // `-C` where the shell stands outside the tree searched, or below its top, where there is no Makefile
    let at = if here.canonicalize().is_ok_and(|h| h == tree) {
        String::new()
    } else {
        format!(" -C {}", tree.display())
    };
    let run = format!("make{at} word-origin WORD={}", quoted(&word));
    Some(if option == "--grep" {
        format!(
            "BLOCKED: this `git log --grep` reads the whole history. Run `{run} MESSAGE=1`: the commits whose message holds WORD (plain \
text, no pattern), newest first; `IN=\"<paths>\"` narrows it. Escape: `<your command>  # SHELL_CHECK_OK: <reason, 2+ words>`"
        )
    } else {
        format!(
            "BLOCKED: this `git log {option}` reads the whole history from disk, for minutes, and slows every session. Run `{run}`: the \
commit that brought WORD in (plain text, no pattern), its date and subject. A word no file holds now needs `IN=\"<paths it stood in>\"`. \
Escape: `<your command>  # SHELL_CHECK_OK: <reason, 2+ words>`"
        )
    })
}

// The rule's problem with `cmd`, run from `base`, or None.
pub(super) fn whole_history(cmd: &str, base: &Path) -> Option<String> {
    if !cmd.contains("log") || !SEARCHES.iter().any(|o| cmd.contains(o)) {
        return None;
    }
    let mut dir = base.to_path_buf();
    // where the shell stood as each open subshell began, since a subshell's `cd` ends with it
    let mut outer = Vec::new();
    for step in steps(cmd) {
        match step {
            Step::Open => outer.push(dir.clone()),
            Step::Close => dir = outer.pop().unwrap_or(dir),
            Step::Run { text, .. } => {
                let command = command_words(&text);
                let name = command.first().map_or("", |w| spelled::name_of(w));
                let rest = command.get(1..).unwrap_or_default();
                if name == "cd" {
                    let to = rest.last().map(|to| dir.join(to));
                    dir = to.filter(|to| to.is_dir()).unwrap_or(dir);
                } else if name == "git" {
                    if let Some(refused) = judged(rest, &dir) {
                        return Some(refused);
                    }
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests;

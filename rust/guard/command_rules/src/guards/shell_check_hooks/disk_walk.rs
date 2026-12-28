// PROCESS: SHELL_COMMAND_CHECKED_FIRST.whole_disk
//
// A search over the whole container is refused: `find` or `bfs` from `/`, `du` of it, a recursive `grep` or an `rg` over it, and the
// same from `.` after a `cd /`. It reads the metadata of every file on the disk, so the kernel drops the programs the sessions run from
// memory to hold it, and every session slows while they are read back. The refusal names the folders that hold what the walks looked for
// (S2043, 240 of them read 2026-12-28): a test program or a tool's build, a log or state file, a task's output, an archived source.
//
// A `find` or an `rg` held to a depth of [`SHALLOW`] walks little and passes; `du -d 1` does not, since that shortens only its print.
// A `pkill -f` of a `find` is refused too: the shell of a session runs `find` as `bfs`, so the pattern stops nothing.
//
// Not read, each a limit: a string given to another shell (`bash -c '...'`), a place held in a variable, backquotes, and an `rg` that
// names no place after a `cd /`, which may be reading a pipe.

use std::path::Path;

use l7r_text::shape::shlex;
use l7r_text::spelled;
use l7r_tree_walk::tree::{steps, Step};

// PROCESS: GUESS - a knob: the deepest search from `/` that passes.
const SHALLOW: usize = 2;

// The words a command can stand behind in a script's own grammar.
pub(super) const KEYWORDS: [&str; 9] = [
    "if", "then", "elif", "else", "do", "while", "until", "!", "{",
];

// The long options of `grep`, `rg`, `du` and `pkill` that take the next word as their value where no `=` gives it.
const LONG_VALUED: [&str; 16] = [
    "--regexp",
    "--file",
    "--max-count",
    "--context",
    "--after-context",
    "--before-context",
    "--include",
    "--exclude",
    "--exclude-dir",
    "--glob",
    "--iglob",
    "--type",
    "--type-not",
    "--max-depth",
    "--threads",
    "--signal",
];

// The refusal of a walk by `program`.
fn walk_refusal(program: &str) -> String {
    format!(
        "BLOCKED: this `{program}` walks the whole container, which pushes every session's programs out of memory. Search the folder \
that holds the file:
- a test program `make rust-test` built: `ls -t ~/.cache/l7r-cargo-target/<tree>/debug/deps/<crate>-* | grep -v '[.]d$' | head -1`, <tree> the worktree's name
- a tool's build (`l7r-gate`, `l7r-guard`): `~/.cache/l7r-cargo-target/<tree>/{{tool,debug}}/`; the shared copies, `~/.cache/l7r-tools/good/`
- a log or state file (`lane.jsonl`, `builder-pool.log`, a plan review's): `find /diagram/.git/[bl]* -maxdepth 3 -name '<name>'`; the \
hooks', `~/.claude/guard-log/`
- a background task's or workflow's output: `ls /tmp/claude-*/*/*/tasks/<id>.output`, a workflow's there once it ends
- an archived source: `make archive-find KEY=<key>`; by its hash, `/diagram/.tooling/{{source-archive,page-cache}}/<its first 2>/<hash>`
- a project file: `find /diagram/.worktrees/<tree> -name '<name>'`
- folder unknown: `find / -maxdepth {SHALLOW}` passes; go down from there.
Escape: `<your command>  # SHELL_CHECK_OK: <reason: 2+ words, 8+ characters>`"
    )
}

const KILL_REFUSAL: &str = "BLOCKED: this shell runs `find` as `bfs`, so a `pkill -f` of `find ...` stops nothing. List them with \
`pgrep -af '^bfs '`, then `kill <pid>` your own. Escape: `<your command>  # SHELL_CHECK_OK: <reason: 2+ words, 8+ characters>`";

// A command's options, each with its value or "", and its operands.
#[derive(Default)]
struct Given {
    options: Vec<(String, String)>,
    operands: Vec<String>,
}

impl Given {
    // `words` read, `short` the one-letter options that take a value.
    fn of(words: &[String], short: &str) -> Given {
        let mut out = Given::default();
        let mut words = words.iter();
        while let Some(w) = words.next() {
            if w == "--" {
                out.operands.extend(words.by_ref().cloned());
            } else if w.starts_with("--") {
                let (name, value) = w.split_once('=').unwrap_or((w.as_str(), ""));
                let next = LONG_VALUED.contains(&w.as_str()).then(|| words.next());
                let value = next.flatten().map_or(value, String::as_str);
                out.options.push((name.to_owned(), value.to_owned()));
            } else if let Some(flags) = w.strip_prefix('-').filter(|f| !f.is_empty()) {
                // the letters before the first that takes a value; its value is the rest of the word, or else the next word
                let at = flags.find(|c| short.contains(c));
                let (plain, valued) = flags.split_at(at.unwrap_or(flags.len()));
                let bare = plain.chars().map(|c| (c.to_string(), String::new()));
                out.options.extend(bare);
                let mut valued = valued.chars();
                if let Some(c) = valued.next() {
                    let rest = Some(valued.as_str().to_owned()).filter(|r| !r.is_empty());
                    let value = rest.or_else(|| words.next().cloned()).unwrap_or_default();
                    out.options.push((c.to_string(), value));
                }
            } else {
                out.operands.push(w.clone());
            }
        }
        out
    }

    fn has(&self, names: &[&str]) -> bool {
        let named = |(n, _): &(String, String)| names.contains(&n.as_str());
        self.options.iter().any(named)
    }

    // The places a search command names: its operands past its pattern, where no option gave the pattern.
    fn places(&self) -> &[String] {
        let pattern = usize::from(!self.has(&["e", "f", "--regexp", "--file", "--files"]));
        self.operands.get(pattern..).unwrap_or_default()
    }
}

fn shallow(depth: &str) -> bool {
    depth.parse::<usize>().is_ok_and(|d| d <= SHALLOW)
}

// Whether `place` is the root or everything in it (`/`, `//`, `/.`, `/*`), `at_root` where the shell stands in `/`.
fn is_root(place: &str, at_root: bool) -> bool {
    let dir = place.strip_suffix('*').unwrap_or(place);
    dir.split('/').all(|part| matches!(part, "" | ".")) && (place.starts_with('/') || at_root)
}

// Whether any of `places` is the root; a command that names none searches where the shell stands.
fn any_root(places: &[String], at_root: bool) -> bool {
    if places.is_empty() {
        return at_root;
    }
    places.iter().any(|p| is_root(p, at_root))
}

// Whether a `find` with words `rest` walks the root: its places stand before its first test, past the options that come first.
fn find_walks(rest: &[String], at_root: bool) -> bool {
    let depth = rest.iter().skip_while(|w| *w != "-maxdepth").nth(1);
    if depth.is_some_and(|d| shallow(d)) {
        return false;
    }
    let first = |w: &&String| matches!(w.as_str(), "-H" | "-L" | "-P") || w.starts_with("-O");
    let test = |w: &&String| w.starts_with(['-', '(', '!']);
    let places = rest.iter().skip_while(first).take_while(|w| !test(w));
    any_root(&places.cloned().collect::<Vec<_>>(), at_root)
}

// Whether a `pkill` with words `rest` looks for a `find` by its command line.
fn kills_find(rest: &[String]) -> bool {
    let given = Given::of(rest, "gGPrstuUF");
    let of_find = |pattern: &String| {
        // `[f]ind` is the spelling that keeps a pattern from matching its own shell
        let plain = pattern.replace(['[', ']', '^'], "");
        let after = plain.strip_prefix("find");
        after.is_some_and(|a| a.is_empty() || a.starts_with([' ', '.', '\\', '$']))
    };
    given.has(&["f", "--full"]) && given.operands.iter().any(of_find)
}

// `words` with the redirects left out: `2>/dev/null`, or `>` and the file after it.
fn unredirected(words: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut words = words.iter();
    while let Some(w) = words.next() {
        let past = w.trim_start_matches(|c: char| c.is_ascii_digit() || c == '&');
        if !past.starts_with(['>', '<']) {
            out.push(w.clone());
        } else if past.ends_with(['>', '<']) {
            words.next();
        }
    }
    out
}

// The words of the command `text` from the program it runs: its redirects, a script's own words before it and its wrappers left out.
pub(super) fn command_words(text: &str) -> Vec<String> {
    let mut words = unredirected(&shlex(text).unwrap_or_default());
    let grammar = |w: &&String| KEYWORDS.contains(&w.as_str());
    words.drain(..words.iter().take_while(grammar).count());
    words.drain(..spelled::command_at(&words));
    words
}

// The refusal the program `name` with words `rest` earns.
fn judged(name: &str, rest: &[String], at_root: bool) -> Option<String> {
    let walks = match name {
        "find" | "bfs" => find_walks(rest, at_root),
        "du" => any_root(&Given::of(rest, "dBtX").operands, at_root),
        "grep" | "egrep" | "fgrep" => {
            let given = Given::of(rest, "efmABCdD");
            let recursive = given.has(&["r", "R", "--recursive", "--dereference-recursive"]);
            recursive && any_root(given.places(), at_root)
        }
        "rg" => {
            let given = Given::of(rest, "efmABCdgjMtTEr");
            let deep = |(n, v): &(String, String)| {
                !(matches!(n.as_str(), "d" | "--max-depth") && shallow(v))
            };
            given.options.iter().all(deep) && given.places().iter().any(|p| is_root(p, at_root))
        }
        "pkill" => return kills_find(rest).then(|| KILL_REFUSAL.to_owned()),
        _ => false,
    };
    walks.then(|| walk_refusal(name))
}

// The rule's problem with `cmd`, run from `base`, or None.
pub(super) fn whole_disk(cmd: &str, base: &Path) -> Option<String> {
    const PROGRAMS: [&str; 6] = ["find", "bfs", "du", "grep", "rg", "pkill"];
    if !PROGRAMS.iter().any(|p| cmd.contains(p)) {
        return None;
    }
    let mut at_root = base == Path::new("/");
    // where the shell stood as each open subshell began, since a subshell's `cd` ends with it
    let mut outer = Vec::new();
    for step in steps(cmd) {
        match step {
            Step::Open => outer.push(at_root),
            Step::Close => at_root = outer.pop().unwrap_or(at_root),
            Step::Run { text, .. } => {
                let command = command_words(&text);
                let name = command.first().map_or("", |w| spelled::name_of(w));
                let rest = command.get(1..).unwrap_or_default();
                if name == "cd" {
                    at_root = rest.last().is_some_and(|to| is_root(to, at_root));
                } else if let Some(refused) = judged(name, rest, at_root) {
                    return Some(refused);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests;

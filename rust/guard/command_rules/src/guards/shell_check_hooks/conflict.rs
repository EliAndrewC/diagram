// PROCESS: SHELL_COMMAND_CHECKED_FIRST.cut_conflict
// A merge's conflict is never cut from its output: a `git merge`, `git cherry-pick` or `git revert` piped into `head`, `tail` or `grep`
// (`egrep`, `fgrep`), straight or past other stages of its pipe, is refused, and the refusal names
// `git diff --name-only --diff-filter=U` as the check to run after it. The cut can drop the `CONFLICT` lines, and a pipe's exit status
// is its last command's, so the merge's failure is lost too and the work goes on over a conflict nobody saw.
//
// What passes: a command that runs `git diff ... --diff-filter=U` (a filter holding `U`) after the merge, since that check lists the
// conflicts whatever the cut hid; `--abort` and `--quit`, which merge nothing; `--ff-only`, which fast-forwards or fails and never
// leaves a conflict; a merge whose standard output goes to a file (`> log`), which sends the pipe nothing. A group's output is followed
// too (`(git merge x) | tail`, `{ git merge x; } | head`): `tree::fed_by` gives each command every command whose output its pipe carries.
// A compound's output is followed here, from its `if`, `for` or `case` to its `fi`, `done` or `esac` (`for b in x y; do git merge $b; done | tail`).

use super::disk_walk::KEYWORDS;
use super::GIT_VALUED;
use karo_text::spelled::{command_at, name_of, names};
use karo_tree_walk::tree::fed_by;

// The git commands that can stop on a conflict.
const VERBS: [&str; 3] = ["merge", "cherry-pick", "revert"];
// The programs that cut what they read.
const CUTTERS: [&str; 5] = ["head", "tail", "grep", "egrep", "fgrep"];
// The options with which such a command leaves no conflict.
const NO_CONFLICT: [&str; 3] = ["--abort", "--quit", "--ff-only"];
// The words that open a compound, and those that close one.
const OPENERS: [&str; 6] = ["if", "while", "until", "for", "select", "case"];
const CLOSERS: [&str; 3] = ["fi", "done", "esac"];

// A command's words: the walk has stood in for its quoted strings, so a split at spaces reads them.
fn words(seg: &str) -> Vec<String> {
    seg.split_whitespace().map(str::to_owned).collect()
}

// How many of the words lead the command in the script's own grammar (`then`, `do`, `else`).
fn grammar(words: &[String]) -> usize {
    words
        .iter()
        .take_while(|w| KEYWORDS.contains(&w.as_str()))
        .count()
}

// The words from the program a command runs, past the script's own words and its wrappers.
fn program(words: &[String]) -> &[String] {
    let own = &words[grammar(words)..];
    &own[command_at(own)..]
}

// How many compounds a command's first words open (`if`, `then for`).
fn opened(words: &[String]) -> usize {
    words
        .iter()
        .take(grammar(words) + 1)
        .filter(|w| OPENERS.contains(&w.as_str()))
        .count()
}

// A git command's subcommand and the words after it, past git's own options; None for another program.
fn git_verb(words: &[String]) -> Option<(&str, &[String])> {
    let words = program(words);
    if !names(words.first()?, "git") {
        return None;
    }
    let mut i = 1;
    while let Some(w) = words.get(i).filter(|w| w.starts_with('-')) {
        i += if GIT_VALUED.contains(&w.as_str()) {
            2
        } else {
            1
        };
    }
    let verb = words.get(i)?;
    Some((verb.as_str(), words.get(i + 1..).unwrap_or_default()))
}

// Whether a redirect word sends standard output to a file (`> f`, `>>f`, `1>f`, `&>f`), not to another stream (`2>&1`).
fn to_file(word: &str) -> bool {
    ["&>", "1>", ">"].iter().any(|p| word.starts_with(p)) && !word.contains(">&")
}

// The verb of a merge, cherry-pick or revert that can leave a conflict in the pipe's output, or None.
fn merging(words: &[String]) -> Option<&'static str> {
    let (verb, rest) = git_verb(words)?;
    let found = VERBS.iter().find(|v| **v == verb)?;
    let quiet = rest
        .iter()
        .any(|w| NO_CONFLICT.contains(&w.as_str()) || to_file(w));
    (!quiet).then_some(*found)
}

// The cutter a command runs, or None.
fn cutter(words: &[String]) -> Option<&'static str> {
    let name = name_of(program(words).first()?);
    CUTTERS.iter().find(|c| **c == name).copied()
}

// Whether a command is `git diff` listing the unmerged paths (`--diff-filter=U`, or the filter as the next word).
fn checks(words: &[String]) -> bool {
    let Some(("diff", rest)) = git_verb(words) else {
        return false;
    };
    rest.iter().enumerate().any(|(i, w)| {
        let filter = match w.strip_prefix("--diff-filter") {
            Some("") => rest.get(i + 1).map_or("", String::as_str),
            Some(v) => v.strip_prefix('=').unwrap_or(""),
            None => "",
        };
        filter.contains('U')
    })
}

// The rule's problem with `cmd`, or None.
pub(super) fn cut_conflict(cmd: &str) -> Option<String> {
    if !cmd.contains("git") {
        return None;
    }
    // bash's `|&` is `2>&1 |`, which the walk reads as a pipe; read as written, its `&` would end the command
    let segs: Vec<(Vec<String>, Vec<usize>)> = fed_by(&cmd.replace("|&", " 2>&1 |"))
        .into_iter()
        .map(|(seg, from)| (words(&seg), from))
        .collect();
    // each command's merge verb whose output it writes on: its own, or one a pipe carried to it, unless it sends it to a file
    let mut carries: Vec<Option<&str>> = Vec::with_capacity(segs.len());
    // where each open compound starts: its closing word writes what every command in it wrote
    let mut open: Vec<usize> = Vec::new();
    for (i, (w, from)) in segs.iter().enumerate() {
        open.extend(std::iter::repeat_n(i, opened(w)));
        let closes = w.first().is_some_and(|c| CLOSERS.contains(&c.as_str()));
        let held = closes.then(|| open.pop()).flatten();
        let fed = from
            .iter()
            .find_map(|&j| carries.get(j).copied().flatten())
            .or_else(|| carries[held.unwrap_or(i)..].iter().find_map(|c| *c));
        if let (Some(verb), Some(cut)) = (fed, cutter(w)) {
            if !segs[i + 1..].iter().any(|(later, _)| checks(later)) {
                return Some(format!("BLOCKED: a `git {verb}` piped into `{cut}` can hide its CONFLICT lines, and the pipe's exit status is `{cut}`'s. Run it unpiped or into a log file, then `git diff --name-only --diff-filter=U` (that check after the {verb} in the same command passes). Escape: `<your command>  # SHELL_CHECK_OK: <reason: 2+ words, 8+ characters>`"));
            }
        }
        let sent_away = w.iter().any(|word| to_file(word));
        carries.push(if sent_away { None } else { merging(w).or(fed) });
    }
    None
}

#[cfg(test)]
mod tests;

// What a helper of the coordinating session's desk may not run: a command that deletes what nothing brings back. Nobody watches a helper, and
// on 2026-12-26 one lowered the disk sweep's age by a day and 28 GB of kept scratch was gone. Its own scratch it may delete, known by its
// name ([`OWN`]). A discard of a tree's changes is the guard's own to judge, for a helper as for any session.
//
// NOT READ: a file written over, a process ended, and a program that deletes by another name than those here.
//
// PROCESS: `COORDINATOR_KEPT_AWAKE.desk_deletes_nothing`

use std::path::Path;

use l7r_hooks::guards::conflict_marker_hooks::{each_command, git_call, LEADING};
use l7r_text::spelled::{command_at, names};

use super::{git_at, read};

// What a helper's own scratch is named by, and the place under it for a file it put out of the way, which stays.
const OWN: &str = "/tmp/desk-";
const KEPT: &str = "/tmp/desk-kept";
// The programs that delete the paths they are given.
const DELETERS: [&str; 3] = ["rm", "shred", "unlink"];
// The programs that read a script, and the calls in one that delete.
const SCRIPTED: [&str; 3] = ["python3", "python", "perl"];
const CALLS: [&str; 4] = ["rmtree(", "os.remove(", "os.unlink(", ".unlink("];

// The first thing that `cmd`, run at `base`, would delete and no one could bring back, as the command names it.
pub(super) fn deletes(cmd: &str, base: &str) -> Option<String> {
    let mut what = None;
    each_command(cmd, base, |words, here| {
        if what.is_none() {
            what = by_git(words, here).or_else(|| by_program(cmd, words, here));
        }
    });
    what
}

// The program among a simple command's words, past the shell's keywords, assignments and wrappers, and its arguments.
fn program(words: &[String]) -> Option<(&String, &[String])> {
    let mut at = command_at(words);
    while words.get(at).is_some_and(|w| LEADING.contains(&w.as_str())) {
        at += 1 + command_at(&words[at + 1..]);
    }
    Some((words.get(at)?, &words[at + 1..]))
}

fn by_program(cmd: &str, words: &[String], here: &str) -> Option<String> {
    let (name, args) = program(words)?;
    let is = |all: &[&str]| all.iter().any(|p| names(name, p));
    let deleter = |w: &String| DELETERS.iter().any(|p| names(w, p));
    if is(&DELETERS) {
        let mut paths = args.iter().filter(|a| !a.starts_with('-')).peekable();
        // none: an `xargs` hands them to it, which is read as a wrapper
        if paths.peek().is_none() {
            return Some(format!("{name} of what it is handed"));
        }
        let other = paths.find(|p| !own(p, here));
        return other.map(|p| format!("{name} {p}"));
    }
    if is(&["find"]) && args.iter().any(|a| a == "-delete" || deleter(a)) {
        return Some("what find finds".to_owned());
    }
    if is(&SCRIPTED) {
        let call = CALLS.iter().find(|c| cmd.contains(**c));
        return call.map(|c| format!("{c}...) in a script"));
    }
    let has = |w: &str| args.iter().any(|a| a == w);
    let sweeps = (has("disk-sweep") && has("DRY=0")) || (has("--scratch-sweep") && has("act"));
    (sweeps && cmd.contains("L7R_SWEEP_")).then(|| "a sweep at ages of your own".to_owned())
}

// Whether the path `p`, read from `here`, is a helper's own scratch. One that only the shell knows is not known to be.
fn own(p: &str, here: &str) -> bool {
    let at = Path::new(here).join(p).to_string_lossy().into_owned();
    let hidden = at.contains(['$', '`']) || at.split('/').any(|c| c == "..");
    at.starts_with(OWN) && !at.starts_with(KEPT) && !hidden
}

// The git command that deletes a branch, a ref, a worktree, a stash, untracked files, a tree's changes or the log that would find them.
fn by_git(words: &[String], here: &str) -> Option<String> {
    let call = git_call(&words[git_at(words)? + 1..], here)?;
    let args = read(call.args, &[], &[]);
    let first = args.free.first().copied().unwrap_or_default();
    let lost = match call.sub {
        "branch" | "tag" => args.has(&["-d", "-D", "--delete"]),
        "update-ref" => args.has(&["-d"]),
        "push" => {
            args.has(&["-d", "--delete", "--mirror", "--prune"])
                || args.free.iter().any(|a| a.starts_with(':'))
        }
        "worktree" => ["remove", "prune"].contains(&first),
        "stash" => ["drop", "clear"].contains(&first),
        "clean" => !args.has(&["-n", "--dry-run"]),
        "reset" => args.has(&["--hard"]),
        "reflog" => ["expire", "delete"].contains(&first),
        "gc" => args.has(&["--prune"]),
        _ => false,
    };
    lost.then(|| format!("git {} {}", call.sub, call.args.join(" ")))
}

// The refusal of `what`.
pub(super) fn refusal(what: &str) -> String {
    let what: String = what.chars().take(120).collect();
    format!(
        "BLOCKED (discard): a helper of the desk deletes nothing that cannot be brought back: {what}\n\n\
Say it in a `SESSION:` line: what it would free or mend, and what is in it. A file in the way: `mv` it into {KEPT}/ and leave it there.\n\
Your own scratch passes, named in full as {OWN}<name>, not by a variable the shell alone knows."
    )
}

#[cfg(test)]
mod tests;

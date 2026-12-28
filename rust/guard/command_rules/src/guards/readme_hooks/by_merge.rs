// PROCESS: README_WRITTEN_BY_GM.readme_refused
// The README that git brings into the tree from a commit, a patch or a stash, whose files the command does not name: git is asked for them
// before the command runs.
//
// A commit that an integration branch holds brings the GM's own text, or one already let in, and passes. A name git does not know yet (one
// a variable holds, or the same command makes) passes unseen, as most bring no README; a patch no file or heredoc of the command holds
// is told after it (`after.rs`).

use std::path::Path;
use std::time::Duration;

use l7r_hooks::after_script::said;
use l7r_hooks::brought::{files, stash};
use l7r_os::tool::{ask, ask_within};
use l7r_text::spelled::name_of;
use l7r_tree_walk::tree::written::{git_args, git_operands, git_writes};
use l7r_tree_walk::tree::{normpath, GitRun};

use super::named;

// The branches that integrate the project's work, here and as each remote has them.
const INTEGRATION: [&str; 6] = [
    "refs/heads/main",
    "refs/heads/develop",
    "refs/heads/staging",
    "refs/remotes/*/main",
    "refs/remotes/*/develop",
    "refs/remotes/*/staging",
];
// The options of a merge, a pull and a pick whose value is the next word. A `-s` is a merge's strategy and a pick's bare sign-off.
const VALUED: [&str; 9] = [
    "-m",
    "-X",
    "-F",
    "--file",
    "--strategy",
    "--strategy-option",
    "--into-name",
    "--mainline",
    "-s",
];

// PROCESS: GUESS
// How long git is given to read the history between two commits (a GUESS, as `by_tree`'s): past it the call is judged by what git said so
// far, since all the guards of a call share one time limit.
const LIMIT: Duration = Duration::from_secs(10);

// Where git writes for a command that lands in `at`: itself, or the work tree of the git directory that a `--git-dir` or a `GIT_DIR` names.
fn work_tree(at: &str) -> String {
    let linked = std::fs::read_to_string(format!("{at}/gitdir"));
    let dir = linked.as_deref().map_or(at, str::trim);
    dir.strip_suffix("/.git").unwrap_or(dir).to_owned()
}

// The README of the tree that a git command of `cmd` brings, with the way to bring the rest, or None.
pub(super) fn hit(
    cmd: &str,
    (standing, home): (&str, &str),
    gits: &[GitRun],
    tree: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let found = |at: &str, sub: &str, brought: &dyn Fn(&str, &str) -> Vec<String>| {
        let at = &work_tree(at);
        // git is asked only in the tree
        if !tree(&format!("{at}/README")) {
            return None;
        }
        let top = ask(Path::new(at), "git", &["rev-parse", "--show-toplevel"], "").out;
        let file = brought(at, &top)
            .iter()
            .filter(|f| named(f))
            .map(|f| normpath(&format!("{top}/{f}")))
            .find(|f| tree(f))?;
        let rest = match sub {
            "stash" => "`git checkout <stash> -- <other files with no edits of yours>`",
            "apply" | "am" => "add `--exclude=<its path as the patch names it>`",
            _ => "`git checkout <commit> -- <other files only that side changed>`",
        };
        Some(format!(
            "{file}, which git {sub} brings; for the rest, {rest}"
        ))
    };
    let by_run = gits.iter().enumerate().find_map(|(k, run)| {
        // a HEAD moved earlier in the command is not the one git is asked of now
        let moved = gits[..k]
            .iter()
            .any(|g| ["checkout", "switch", "reset"].contains(&g.sub.as_str()));
        let at = run.at.as_deref()?;
        match run.sub.as_str() {
            "merge" | "pull" | "cherry-pick" | "revert" => {
                found(at, &run.sub, &|at, _| commits(run, at, moved))
            }
            "apply" | "am" => found(at, &run.sub, &|at, top| patch(run, cmd, (at, top))),
            _ => None,
        }
    });
    by_run.or_else(|| {
        if !gits.iter().any(|run| run.sub == "stash") {
            return None;
        }
        git_writes(cmd, standing, home)
            .iter()
            .filter(|w| w.sub == "stash")
            .find_map(|w| found(&w.at, "stash", &|_, top| stash(w, top).unwrap_or_default()))
    })
}

// The files that the commits `run` brings change, each from the repository's top. Of a merge or a pull these are the commits that neither
// HEAD nor an integration branch holds, less a file they leave as they found it or as one of those has it; of a pick, the commits it names; of a revert, those too,
// an integration branch's among them, since it takes the GM's text away, and so does a merge by the strategy `ours`, which keeps none of
// what it merges. Where HEAD is `moved` before the merge, what it holds now is not counted.
fn commits(run: &GitRun, at: &str, moved: bool) -> Vec<String> {
    let merges = matches!(run.sub.as_str(), "merge" | "pull");
    let valued = &VALUED[..VALUED.len() - usize::from(!merges)];
    let (ops, flags) = git_operands(&run.args, valued);
    let ends = ["--abort", "--continue", "--quit", "--skip"];
    if flags.iter().any(|f| ends.contains(f)) {
        return Vec::new();
    }
    let revs: Vec<String> = match (run.sub.as_str(), &ops[..]) {
        ("merge", []) | ("pull", [] | [_]) => vec!["@{upstream}".to_owned()],
        // a remote's branch as it was last fetched
        ("pull", [remote, names @ ..]) => names
            .iter()
            .map(|n| format!("{remote}/{}", n.split(':').next().unwrap_or(n)))
            .collect(),
        ("merge", ops) => ops.iter().map(|&o| o.to_owned()).collect(),
        (_, ops) => ops
            .iter()
            .map(|o| {
                if o.contains("..") {
                    (*o).to_owned()
                } else {
                    format!("{o}^!")
                }
            })
            .collect(),
    };
    let git = |args: &[&str]| ask_within(Path::new(at), "git", args, LIMIT);
    let ours = run
        .args
        .windows(2)
        .any(|w| ["-s", "--strategy"].contains(&w[0].as_str()) && w[1] == "ours")
        || run
            .args
            .iter()
            .any(|a| a == "-sours" || a == "--strategy=ours");
    let mut but = Vec::new();
    if run.sub != "revert" && !(merges && ours) {
        let list = [&["for-each-ref", "--format=^%(refname)"], &INTEGRATION[..]].concat();
        but.extend(git(&list).out.lines().map(str::to_owned));
    }
    if merges && !moved {
        but.push("^HEAD".to_owned());
    }
    // a merge among them counts for what no parent holds, and a picked one for what it changed of its first
    let how = if merges {
        "-c"
    } else {
        "--diff-merges=first-parent"
    };
    let brought = |rev: &String| {
        let mut log = vec![
            "log",
            "--format=",
            "--name-only",
            "-z",
            "--no-renames",
            how,
            rev,
        ];
        log.extend(but.iter().map(String::as_str));
        log.push("--");
        let log = git(&log).out;
        let mut held: Vec<String> = log
            .split('\0')
            .filter(|f| named(f))
            .map(str::to_owned)
            .collect();
        if merges && !held.is_empty() {
            let range = format!("HEAD...{rev}");
            let left = files(git(&[
                "diff",
                "--name-only",
                "-z",
                "--no-renames",
                &range,
                "--",
            ]));
            let text =
                |of: &str, f: &str| git(&["rev-parse", "-q", "--verify", &format!("{of}:{f}")]).out;
            held.retain(|f| {
                let now = text(rev, f);
                let put_back = || !now.is_empty() && but.iter().any(|b| text(&b[1..], f) == now);
                (moved || left.as_ref().is_none_or(|l| l.contains(f))) && !put_back()
            });
        }
        held
    };
    revs.iter().flat_map(brought).collect()
}

// The files a patch changes, removes or renames, each from the repository's top, by git's own reading of the patch files `run` names, and
// of the command's words and the files these name where the patch is on its stdin or in its own heredoc.
fn patch(run: &GitRun, cmd: &str, (at, top): (&str, &str)) -> Vec<String> {
    let reads = ["--check", "--stat", "--numstat", "--summary"];
    let has = |flag: &str| run.args.iter().any(|a| a == flag);
    if reads.iter().any(|f| has(f)) && !has("--apply") {
        return Vec::new();
    }
    let valued = ["-p", "--directory", "--include", "--exclude"];
    let (mut how, mut patches) = (vec!["apply", "--numstat", "-z"], Vec::new());
    let mut words = run.args.iter().map(String::as_str);
    while let Some(w) = words.next() {
        if valued.contains(&w) {
            how.push(w);
            how.extend(words.next());
        } else if valued.iter().any(|v| w.starts_with(v)) {
            how.push(w);
        } else if !w.starts_with('-') {
            patches.push(if w.starts_with('/') {
                w.to_owned()
            } else {
                format!("{at}/{w}")
            });
        }
    }
    // an `apply` in a directory leaves out what lies outside it, and an `am` does not
    let from = Path::new(if run.sub == "am" { top } else { at });
    // both ways round, since git gives a renamed file its new name alone
    let ask_both = |named: &[&str], text: &str| {
        let both = [&["-R"][..], &[]]
            .map(|back| ask(from, "git", &[&how, back, named].concat(), text).out);
        both.join("\0")
    };
    let mut told = ask_both(
        &patches.iter().map(String::as_str).collect::<Vec<_>>(),
        &said(cmd, Path::new(at)),
    );
    if !patches.is_empty() && cmd.contains("\n+++ ") {
        told = format!("{told}\0{}", ask_both(&[], cmd));
    }
    // each the lines added and removed, then the path, a tab between
    told.split('\0')
        .filter_map(|l| l.splitn(3, '\t').nth(2))
        .map(str::to_owned)
        .collect()
}

// Whether a command applies a patch, by git or by `patch` itself, so that what it changed is looked at after it.
pub(super) fn patches(cmd: &str) -> bool {
    ["git", "patch"].iter().any(|w| cmd.contains(w))
        && cmd.split([';', '&', '|', '\n', '(', ')', '`']).any(|part| {
            let by_git = git_args(part).is_some_and(|(sub, _)| sub == "apply" || sub == "am");
            by_git
                || part
                    .split_whitespace()
                    .next()
                    .is_some_and(|w| name_of(w) == "patch")
        })
}

#[cfg(test)]
mod tests;

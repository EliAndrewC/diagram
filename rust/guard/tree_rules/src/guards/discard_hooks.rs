// PROCESS: `UNCOMMITTED_WORK_NOT_DISCARDED`
//
// `discard-hooks`: A GIT COMMAND THAT WOULD DISCARD UNCOMMITTED WORK DOES NOT RUN UNANNOUNCED. A `git checkout -- <file>` typed into a
// command as a note is run by the shell all the same, and the file's uncommitted changes are gone. Judged are a checkout or restore
// whose target is a PATH, and only a path git says is actually modified; a clean file, a branch switch and a `--staged`-only restore
// pass. While `MERGE_HEAD` exists `--ours`/`--theirs` is conflict resolution, not a discard. A `git worktree remove` of a tree holding
// modified or untracked files is refused too, forced or not; a clean tree, or one holding only ignored files, passes. `DISCARD_OK` with a
// reason is the escape.

use std::path::Path;
use std::time::Duration;

use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::log;
use l7r_base::session::Session;
pub(crate) use l7r_base::shape::shlex;
use l7r_base::spelled::names;
use l7r_base::state::field;
use l7r_base::tool::{ask, ask_within};
use l7r_hooks::protocol::{Answer, Event, Guard};

// The guard.
pub const GUARD: Guard = Guard {
    name: "discard-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

fn is_hash(s: &str) -> bool {
    (7..=40).contains(&s.len()) && s.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.merge_side_passes
fn in_merge(repo: &str) -> bool {
    let gitdir = ask(
        Path::new("."),
        "git",
        &["-C", repo, "rev-parse", "--git-dir"],
        "",
    )
    .out;
    !gitdir.is_empty() && Path::new(repo).join(gitdir).join("MERGE_HEAD").exists()
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.any_spelling_read
// One piece's git invocation: the tree it runs in (`-C`, else `cwd`) and its subcommand with that subcommand's arguments.
fn invocation(piece: &str, cwd: &str) -> Option<(String, Vec<String>)> {
    let toks =
        shlex(piece).unwrap_or_else(|| piece.split_whitespace().map(str::to_owned).collect());
    let g = toks.iter().position(|t| names(t, "git"))?;
    let mut rest = &toks[g + 1..];
    let mut repo = cwd.to_owned();
    while rest.len() >= 2 && (rest[0] == "-C" || rest[0] == "-c") {
        if rest[0] == "-C" {
            repo.clone_from(&rest[1]);
        }
        rest = &rest[2..];
    }
    (!rest.is_empty()).then(|| (repo, rest.to_vec()))
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.tree_removal_refused
// The worktree a `git worktree remove [--force] <tree>` deletes, as git resolves it (against `-C` or the cwd). Forced, git deletes its
// modified and untracked files with it and keeps no copy; unforced, git refuses a tree that holds them, so the guard loses nothing by
// refusing both alike and need not read the force.
fn removed_tree(repo: &str, sub: &str, args: &[String]) -> Option<String> {
    if sub != "worktree" || args.first().map(String::as_str) != Some("remove") {
        return None;
    }
    let tree = args[1..].iter().find(|a| !a.starts_with('-'))?;
    Some(Path::new(repo).join(tree).to_string_lossy().into_owned())
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.tree_removal_refused
// The uncommitted files - modified, staged or untracked; ignored ones (a build cache) are not work - of the worktree at `tree`, each
// named under the tree. Nothing when `tree` is no worktree's top (gone, or a plain directory git would refuse to remove).
fn tree_dirt(tree: &str) -> Vec<String> {
    let top = ask(
        Path::new("."),
        "git",
        &["-C", tree, "rev-parse", "--show-toplevel"],
        "",
    )
    .out;
    let same = |p: &str| std::fs::canonicalize(p).ok();
    if top.is_empty() || same(top.trim()) != same(tree) {
        return Vec::new();
    }
    let said = ask_within(
        Path::new("."),
        "git",
        &["-C", tree, "status", "--porcelain"],
        Duration::from_secs(5),
    );
    said.out
        .lines()
        .filter_map(|l| l.get(3..))
        .map(|f| format!("{}/{f}", tree.trim_end_matches('/')))
        .collect()
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused
// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.lossless_passes
// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.merge_side_passes
// The paths this one git invocation would overwrite in the worktree, with the tree it names.
fn targets(repo: &str, sub: &str, args: &[String]) -> Vec<(String, String)> {
    let repo = repo.to_owned();
    let has = |names: &[&str]| args.iter().any(|a| names.contains(&a.as_str()));
    let checkout = sub == "checkout";
    if !(checkout || sub == "restore")
        || (checkout && has(&["-b", "-B", "--branch", "--orphan"]))
        || (!checkout && has(&["--staged"]) && !has(&["--worktree", "-W"]))
        || (has(&["--ours", "--theirs"]) && in_merge(&repo))
    {
        return Vec::new();
    }
    let (mut paths, mut dashes) = (Vec::new(), false);
    for a in args {
        if a == "--" {
            dashes = true;
        } else if dashes || !a.starts_with('-') {
            paths.push(a.as_str());
        }
    }
    if checkout && !dashes {
        // `git checkout X`: a branch or ref switch is fine; a PATH discards
        if paths.len() == 1 && !paths[0].contains('/') && !paths[0].contains('.') && paths[0] != "*"
        {
            return Vec::new();
        }
        if paths.first().is_some_and(|p| *p == "HEAD" || is_hash(p)) {
            paths.remove(0); // `git checkout HEAD -- path` without the dashes
        }
    }
    paths
        .into_iter()
        .map(|p| (repo.clone(), p.to_owned()))
        .collect()
}

// The modified files the command's checkouts and restores would discard. Test-only: the guard itself reads `discards` whole, so outside
// the tests this would be dead code.
#[cfg(test)]
pub(crate) fn dirty(cmd: &str, base: &str) -> Vec<String> {
    discards(cmd, base).0
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused
// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.tree_removal_refused
// What the command would discard: the modified files its checkouts and restores overwrite, and the uncommitted files of the worktrees
// it removes, each worktree with its files.
fn discards(cmd: &str, base: &str) -> (Vec<String>, Vec<(String, Vec<String>)>) {
    let mut out: Vec<String> = Vec::new();
    let mut trees: Vec<(String, Vec<String>)> = Vec::new();
    for piece in cmd
        .split("&&")
        .flat_map(|p| p.split("||"))
        .flat_map(|p| p.split([';', '|']))
    {
        let Some((repo, rest)) = invocation(piece, base) else {
            continue;
        };
        let (sub, args) = (&rest[0], &rest[1..]);
        if let Some(tree) = removed_tree(&repo, sub, args) {
            let files = tree_dirt(&tree);
            if !files.is_empty() {
                trees.push((tree, files));
            }
        }
        for (repo, path) in targets(&repo, sub, args) {
            let said = ask_within(
                Path::new("."),
                "git",
                &["-C", &repo, "status", "--porcelain", "--", &path],
                Duration::from_secs(5),
            );
            for line in said
                .out
                .lines()
                .filter(|l| !l.get(..2).unwrap_or("").trim().is_empty() && l.get(..2) != Some("??"))
            {
                let name = line.get(3..).unwrap_or("").to_owned();
                if !out.contains(&name) {
                    out.push(name);
                }
            }
        }
    }
    (out, trees)
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let cwd = std::env::current_dir().unwrap_or_default();
    judge(event, session, &cwd.to_string_lossy())
}

pub(crate) fn judge(event: &Event, session: &Session, base: &str) -> Vec<Answer> {
    let cmd = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    if cmd.is_empty() {
        return Vec::new();
    }
    let shown: String = cmd.chars().take(200).collect();
    // PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.escape_with_reason
    match escape_or_refuse(cmd, "DISCARD_OK") {
        Escape::Escaped(why) => {
            log::fire(
                "discard",
                "escaped",
                &why,
                "discard-ok",
                &event.input,
                session,
            );
            return Vec::new();
        }
        Escape::Refused(text) => {
            log::fire(
                "discard",
                "blocked",
                &shown,
                "DISCARD_OK-no-reason",
                &event.input,
                session,
            );
            return vec![Answer::Refuse(text)];
        }
        Escape::None => {}
    }
    if !["git checkout", "git restore", "git -C", "worktree remove"]
        .iter()
        .any(|g| cmd.contains(g))
    {
        return Vec::new();
    }
    let (found, trees) = discards(cmd, base);
    if found.is_empty() && trees.is_empty() {
        return Vec::new();
    }
    log::fire(
        "discard",
        "blocked",
        &shown,
        "would-discard-dirty",
        &event.input,
        session,
    );
    let text = match (found.is_empty(), trees.is_empty()) {
        (false, true) => refusal(&found),
        (true, false) => tree_refusal(&trees),
        _ => format!("{}\n\n{}", refusal(&found), tree_refusal(&trees)),
    };
    vec![Answer::Refuse(text)]
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.tree_removal_refused
// The refusal of a worktree removal: each unclean tree with its first few files, and the commit that keeps them, named.
// PROCESS: GUARD_MESSAGE_TERSE.list_capped
#[must_use]
pub fn tree_refusal(trees: &[(String, Vec<String>)]) -> String {
    let each: Vec<String> = trees
        .iter()
        .map(|(tree, files)| {
            let listed = l7r_base::listed::capped(
                &files.iter().map(|p| format!("  {p}")).collect::<Vec<_>>(),
                "  ",
                &format!("git -C {tree} status --short"),
            );
            format!(
                "{listed}\n  keep it: git -C {tree} add -A && git -C {tree} commit -m \"<what it holds>\""
            )
        })
        .collect();
    format!(
        "BLOCKED (discard): this worktree removal would delete UNCOMMITTED work (unrecoverable) - modified and untracked files:\n{}\n\n\
To discard instead: put DISCARD_OK=\"<why, two words or more>\" in the command.",
        each.join("\n")
    )
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused
// The refusal: the files it would discard - the first few and `git status --short` for the rest, since a `git checkout .` names every
// modified file of the tree - and the two ways on.
// PROCESS: GUARD_MESSAGE_TERSE.list_capped
#[must_use]
pub fn refusal(found: &[String]) -> String {
    let listed = l7r_base::listed::capped(
        &found.iter().map(|p| format!("  {p}")).collect::<Vec<_>>(),
        "  ",
        "git status --short",
    );
    format!(
        "BLOCKED (discard): this command would throw away UNCOMMITTED work in:\n{listed}\n\n\
A checkout or restore of a modified file cannot be undone - git keeps no copy of what it\n\
overwrites.\n\n\
If you mean it: commit first (mid-task commits inside your clone are always fine), or put\n\
DISCARD_OK in the command with a note saying why. If you did not mean it, the command was carrying\n\
text the shell read as an instruction - rewrite it without the checkout."
    )
}

#[cfg(test)]
mod tests;

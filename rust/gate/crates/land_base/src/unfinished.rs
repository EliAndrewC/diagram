// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.unfinished_refused
//
// An unfinished carry-over lands nothing. A `git cherry-pick` stopped on a conflict in tasks.md leaves the code staged and
// uncommitted, and a pick paused between two commits leaves the rest unpicked under a clean status: what is pushed then lacks the
// task's code.
//
// So before its first pass writes anything, the tree is asked three things, each refusal printing the command that finishes it: (a) is
// a cherry-pick, merge, revert, rebase or mailbox apply in progress, a pick of several commits paused between two of them
// (`sequencer/todo`) included; its marker stands in the tree's own git directory, and a linked worktree's `.git` is a file, so the
// directory is `git rev-parse --absolute-git-dir`'s; (b) is any path unmerged; (c) do staged changes stand uncommitted. `karo-gate land
// --unfinished <tree>` asks the same for `scripts/sync-with-main.sh`'s push and `scripts/land-tooling.sh`, and `make carry`
// (`rust/gate/crates/land_carry/src/carry.rs`) starts and ends with it.
//
// It comes first and apart from the first pass's other refusals because a landing may commit on its way, and a `git commit` while a
// cherry-pick or merge stands concludes it with whatever is staged. Nothing else is asked of a tree in this state.
//
// Staged changes with nothing in progress are refused too: the project's own commands stage and commit in one step, and a builder is
// told never to stage, so a staged change is a commit somebody began.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::index_lock::past_lock;

// How many paths a refusal's prose names; its commands take every one.
const SHOWN: usize = 6;

// An operation git leaves standing in a tree's git directory: its marker there, its name, and git's verb for it.
struct Op {
    marker: &'static str,
    name: &'static str,
    verb: &'static str,
}

// The operations a `*_HEAD` names, in the order they are named.
const HEADS: [Op; 3] = [
    Op {
        marker: "CHERRY_PICK_HEAD",
        name: "cherry-pick",
        verb: "cherry-pick",
    },
    Op {
        marker: "MERGE_HEAD",
        name: "merge",
        verb: "merge",
    },
    Op {
        marker: "REVERT_HEAD",
        name: "revert",
        verb: "revert",
    },
];
// A pick or revert of several commits paused between two of them: no `*_HEAD` stands (the one it stopped on was committed by hand), the
// status is clean, and the commits still to come are this file's lines, `pick <sha> ...` or `revert <sha> ...`. Unread, a landing would
// go through without the rest of the task's code.
const SEQUENCER: &str = "sequencer/todo";
// A rebase's two directories; the second is also a mailbox apply's (`git am`), which its `applying` file tells apart.
const REBASE: [&str; 2] = ["rebase-merge", "rebase-apply"];

// PROCESS: HISTORY_NEVER_REWRITTEN.rebase_abort_passes
// The operations standing in the git directory `dir`: each one's marker, its name, the git arguments that finish it (a continue) or, for
// a rebase or an apply, take it back, and whether they continue it. A rebase is never continued: this project rewrites no history, and
// `--abort` is the one form of `git rebase` the history guard lets through
// (`rust/guard/tree_rules/src/guards/repo_safety_hooks.rs`).
fn standing(dir: &Path) -> Vec<(String, String, String, bool)> {
    let mut out: Vec<(String, String, String, bool)> = HEADS
        .iter()
        .filter(|op| dir.join(op.marker).exists())
        .map(|op| {
            (
                op.marker.to_owned(),
                op.name.to_owned(),
                format!("-c core.editor=true {} --continue", op.verb),
                true,
            )
        })
        .collect();
    if let Ok(todo) = std::fs::read_to_string(dir.join(SEQUENCER)) {
        let verb = if todo.trim_start().starts_with("revert") {
            "revert"
        } else {
            "cherry-pick"
        };
        if !out.iter().any(|op| op.1 == verb) {
            out.push((
                SEQUENCER.to_owned(),
                format!("{verb} of several commits"),
                format!("-c core.editor=true {verb} --continue"),
                true,
            ));
        }
    }
    if dir.join(REBASE[1]).join("applying").exists() {
        out.push((
            REBASE[1].to_owned(),
            "mailbox apply (git am)".to_owned(),
            "am --abort".to_owned(),
            false,
        ));
    } else if let Some(marker) = REBASE.iter().find(|m| dir.join(m).exists()) {
        out.push((
            (*marker).to_owned(),
            "rebase".to_owned(),
            "rebase --abort".to_owned(),
            false,
        ));
    }
    out
}

#[cfg(any(test, feature = "testkit"))]
thread_local! {
    // Every git command this thread asked while [`asked`] records them, for a test that counts the questions asked of a tree.
    static ASKED: std::cell::RefCell<Option<Vec<Vec<String>>>> = const { std::cell::RefCell::new(None) };
}

#[cfg(any(test, feature = "testkit"))]
thread_local! {
    // The git subcommand whose start this thread's [`program`] makes fail while [`unstartable`] names it.
    static UNSTARTABLE: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

// The program git subcommand `sub` is started as: `git`, or a path that cannot start while [`unstartable`] names `sub`.
#[cfg_attr(not(feature = "testkit"), allow(unused_variables))]
#[must_use]
pub fn program(sub: &str) -> &'static str {
    #[cfg(any(test, feature = "testkit"))]
    if UNSTARTABLE.with(|u| u.borrow().as_deref() == Some(sub)) {
        return "/nonexistent/karo-git";
    }
    "git"
}

// What `run` returned, every start of git subcommand `sub` on this thread failing while it ran: a start's failure mid-step, which no
// real git gives on demand.
#[cfg(any(test, feature = "testkit"))]
pub fn unstartable<T>(sub: &str, run: impl FnOnce() -> T) -> T {
    UNSTARTABLE.with(|u| *u.borrow_mut() = Some(sub.to_owned()));
    let out = run();
    UNSTARTABLE.with(|u| *u.borrow_mut() = None);
    out
}

// What `run` returned, and every git command [`git`] asked on this thread while it ran, each its arguments after `-C <root>`.
#[cfg(any(test, feature = "testkit"))]
pub fn asked<T>(run: impl FnOnce() -> T) -> (T, Vec<Vec<String>>) {
    ASKED.with(|a| *a.borrow_mut() = Some(Vec::new()));
    let out = run();
    (
        out,
        ASKED.with(|a| a.borrow_mut().take().unwrap_or_default()),
    )
}

// `git -C <root> <args>`: its exit code, and its stdout then its stderr.
pub fn git(root: &Path, args: &[&str]) -> Result<(i32, String), String> {
    git_apart(root, args).map(|(rc, out, err)| (rc, out + &err))
}

// [`git`], its stdout and its stderr apart: for an output that is read as data, which a merge driver's words on stderr would spoil.
pub fn git_apart(root: &Path, args: &[&str]) -> Result<(i32, String, String), String> {
    #[cfg(any(test, feature = "testkit"))]
    ASKED.with(|a| {
        if let Some(all) = a.borrow_mut().as_mut() {
            all.push(args.iter().map(|s| (*s).to_owned()).collect());
        }
    });
    past_lock(|| {
        // a start that failed for a passing reason is made again
        karo_gate_core::spawn::output(
            Command::new(program(args.first().copied().unwrap_or_default()))
                .arg("-C")
                .arg(root)
                .args(args),
        )
        .map_err(|e| format!("git: {e}"))
    })
}

// What `git merge-tree` made of two commits.
pub struct Merge {
    // 0 where nothing conflicted, 1 where something did, anything else where git failed.
    pub rc: i32,
    // The tree it wrote.
    pub tree: String,
    // Each conflicted path's stages, `<mode> <blob> <stage>\t<path>` a line.
    pub stages: String,
    // What git and the merge drivers said, which is no part of the answer.
    pub said: String,
}

// `ours` and `theirs` merged over `base`, or over their own merge base, with the settings `config`. It touches no work tree, but a merge
// driver's files stand in `at` while it runs.
pub fn merge_tree(
    at: &Path,
    config: &[&str],
    base: Option<&str>,
    [ours, theirs]: [&str; 2],
) -> Result<Merge, String> {
    let base = base.map(|b| format!("--merge-base={b}"));
    let mut args: Vec<&str> = config.iter().flat_map(|c| ["-c", c]).collect();
    args.extend(["merge-tree", "--write-tree", "--no-messages"]);
    args.extend(base.as_deref());
    args.extend([ours, theirs]);
    let (rc, out, said) = git_apart(at, &args)?;
    let (tree, stages) = out.split_once('\n').unwrap_or((&out, ""));
    Ok(Merge {
        rc,
        tree: tree.trim().to_owned(),
        stages: stages.to_owned(),
        said,
    })
}

// The lines of what a git command printed, each trimmed, the empty ones dropped.
pub fn lines(out: &str) -> Vec<String> {
    out.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}

// The tree's own git directory: a linked worktree's `<common>/worktrees/<name>`, where its operations' markers stand. Read from
// its `.git` where that settles it, else asked of git.
pub fn git_dir(root: &Path) -> Result<PathBuf, String> {
    if let Some(dir) = karo_text::layout::settled_git_dir(root) {
        return Ok(dir);
    }
    let (rc, out) = git(root, &["rev-parse", "--absolute-git-dir"])?;
    if rc != 0 {
        return Err(format!("{} is no git tree: {}", root.display(), out.trim()));
    }
    Ok(PathBuf::from(out.trim()))
}

// The first [`SHOWN`] of `paths`, and how many more: for the prose alone, since a command holding the count does not run.
fn shown(paths: &[String]) -> String {
    let mut out = paths
        .iter()
        .take(SHOWN)
        .cloned()
        .collect::<Vec<_>>()
        .join(" ");
    if paths.len() > SHOWN {
        let _ = write!(out, " and {} more", paths.len() - SHOWN);
    }
    out
}

// Every one of `paths`, as git's listing names them, as the arguments of a command bash runs: a name with a space or a sign the shell
// reads is quoted, and one git wrote in its own quotes (`"d\305\215ba.json"`) becomes bash's `$'...'`, which reads the same escapes.
#[must_use]
pub fn as_arguments(paths: &[String]) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "_./@%+=:,-".contains(c);
    let quoted = |path: &String| match path.strip_prefix('"').and_then(|p| p.strip_suffix('"')) {
        Some(escaped) => format!("$'{}'", escaped.replace('\'', "\\'")),
        None if path.chars().all(plain) => path.clone(),
        None => format!("'{}'", path.replace('\'', "'\\''")),
    };
    paths.iter().map(quoted).collect::<Vec<_>>().join(" ")
}

// What stands unfinished in `root`, one line a refusal, each ending in the command that finishes it; empty where nothing does.
//
// # Errors
//
// Where `root` is no git tree, or git cannot be run.
pub fn refusals(root: &Path) -> Result<Vec<String>, String> {
    Ok(asked_of(root)?.0)
}

// The index's unmerged paths and its other staged ones, by one question of the index against HEAD. `diff --cached` reads no working tree
// and names an unmerged path once, `U`; `diff --diff-filter=U` would stat every tracked file, about a tenth of a second and more on a
// tree of this size. No rename pairing: a staged rename is its two paths, each staged.
pub fn index_paths(root: &Path) -> Result<(Vec<String>, Vec<String>), String> {
    let (mut unmerged, mut staged) = (Vec::new(), Vec::new());
    for line in lines(&git(root, &["diff", "--cached", "--name-status", "--no-renames"])?.1) {
        let (status, path) = line.split_once('\t').unwrap_or(("", &line));
        if status == "U" {
            &mut unmerged
        } else {
            &mut staged
        }
        .push(path.to_owned());
    }
    Ok((unmerged, staged))
}

// [`refusals`], and the unmerged paths it read, for a caller that needs both from one question.
pub fn asked_of(root: &Path) -> Result<(Vec<String>, Vec<String>), String> {
    asked_sparing(root, &|_| false)
}

// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.filing_spares_tick
// [`refusals`], but a staged path `spared` names is no commit somebody began, for `make file-staged`, which commits the tick's own
// archive writes with its message. Spared paths still count in an in-progress operation's line.
pub fn refusals_sparing(root: &Path, spared: &dyn Fn(&str) -> bool) -> Result<Vec<String>, String> {
    Ok(asked_sparing(root, spared)?.0)
}

fn asked_sparing(
    root: &Path,
    spared: &dyn Fn(&str) -> bool,
) -> Result<(Vec<String>, Vec<String>), String> {
    let dir = git_dir(root)?;
    let tree = root.display();
    let (unmerged, staged) = index_paths(root)?;
    // PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.finishing_command
    // what a stopped operation is owed before its command: each unmerged path resolved and added
    let resolve = if unmerged.is_empty() {
        String::new()
    } else {
        format!(
            "resolve {} unmerged path(s) ({names}), `git -C {tree} add -- {every}`, then ",
            unmerged.len(),
            names = shown(&unmerged),
            every = as_arguments(&unmerged)
        )
    };
    // PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.landing_step
    // each refusal is pushed onto `stops`: the audit register's check counts those calls in this file (`REFUSALS` in
    // `rust/gate/crates/checks/src/checks/audit_register/detect.rs`), so a refusal added here owes its entry
    let mut stops = Vec::new();
    for (marker, name, finish, continued) in standing(&dir) {
        let held = if staged.is_empty() {
            String::new()
        } else {
            format!(", {} staged path(s) uncommitted", staged.len())
        };
        if continued {
            let verb = finish.split(' ').nth(2).unwrap_or_default();
            stops.push(format!(
                "a {name} is in progress in {tree} ({marker}{held}) - finish it: {resolve}`git -C {tree} {finish}` (or take it back: `git -C {tree} {verb} --abort`)"
            ));
        } else {
            stops.push(format!(
                "a {name} is in progress in {tree} ({marker}{held}) - this project rewrites no history, take it back: `git -C {tree} {finish}`"
            ));
        }
    }
    if !stops.is_empty() {
        return Ok((stops, unmerged));
    }
    if !unmerged.is_empty() {
        stops.push(format!(
            "{} path(s) unmerged in {tree} ({names}) - resolve each, then `git -C {tree} add -- {every}` and commit",
            unmerged.len(),
            names = shown(&unmerged),
            every = as_arguments(&unmerged)
        ));
    }
    let staged: Vec<String> = staged.into_iter().filter(|p| !spared(p)).collect();
    if !staged.is_empty() {
        stops.push(format!(
            "{} staged path(s) stand uncommitted in {tree} ({names}) - commit them: `git -C {tree} commit -m \"<what they are>\"` (or unstage them: `git -C {tree} restore --staged -- {every}`)",
            staged.len(),
            names = shown(&staged),
            every = as_arguments(&staged)
        ));
    }
    Ok((stops, unmerged))
}

// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.asked_first
// `karo-gate land --unfinished [<tree>]`: each refusal on stderr, exit 2; silent, exit 0, where nothing stands unfinished. What
// `scripts/sync-with-main.sh`'s push and `scripts/land-tooling.sh` ask before anything else.
#[must_use]
pub fn cli(root: &Path) -> crate::Reply {
    let (stderr, code) = match refusals(root) {
        Ok(stops) if stops.is_empty() => (String::new(), 0),
        Ok(stops) => (format!("unfinished: {}\n", stops.join("\nunfinished: ")), 2),
        Err(why) => (format!("unfinished: {why}\n"), 2),
    };
    crate::Reply {
        stdout: String::new(),
        stderr,
        code,
    }
}

#[cfg(test)]
pub mod tests;

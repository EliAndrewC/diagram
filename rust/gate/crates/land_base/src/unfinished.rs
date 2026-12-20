// PROCESS: `UNFINISHED_CARRY_LANDS_NOTHING`
//
// AN UNFINISHED CARRY-OVER LANDS NOTHING (feature 451 T292). WHY: on 2026-11-26 the coordinating session ran `git cherry-pick` of a
// builder worktree's commit (558d9af6ea) and `make land F=451 T=T270` in one shell command. The cherry-pick stopped on a tasks.md
// conflict - `CHERRY_PICK_HEAD` present, the code staged and uncommitted, one path unmerged - and the landing went through: a dirty
// clone then sent the landing to `scripts/land-alone.sh` (451 T88; retired by 461 T30), which landed the clone's HEAD apart from the
// uncommitted work, so it committed T270's plan section and tasks.md lines, ticked T270 and pushed (0526d8b7df) WITHOUT the code
// (repaired by 83f65718d7). It was the third landing over an unfinished carry-over, after 451 T235 and T262.
//
// So, before its first pass writes anything, the tree is asked three things, each
// refusal printing the command that finishes it: (a) is a cherry-pick, merge, revert, rebase or mailbox apply in progress, a pick of several commits paused between two
// of them (`sequencer/todo`) among them (its marker in the tree's
// OWN git directory - a linked worktree's `.git` is a file, 451 T267, so the directory is `git rev-parse --absolute-git-dir`'s);
// (b) is any path unmerged; (c) do staged changes stand uncommitted. `l7r-gate land --unfinished <tree>` asks the same of
// `scripts/sync-with-main.sh`'s push and `scripts/land-tooling.sh`, and `make carry` ([`super::carry`]) starts and ends with it.
//
// WHY FIRST AND APART from the first pass's other refusals (this builder, 2026-11-26): that pass COMMITS on its way (the ledger rows,
// the make-targets page, the escape records), and a `git commit` while a cherry-pick or merge stands concludes it with whatever is
// staged. Nothing else is asked of a tree in this state.
//
// Staged changes with nothing in progress are refused too: the landing and its ticks stage and commit in one step and put back what
// fails ([`super::writers`], 451 T242), a builder is told never to stage, so a staged change is a commit somebody began.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

// How many paths a refusal names.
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
// A pick or revert of SEVERAL commits paused between two of them: no `*_HEAD` stands (the one it stopped on was committed by hand),
// the status is clean, and the commits still to come are this file's lines - `pick <sha> ...` or `revert <sha> ...`. Unread, a
// landing would tick a task without the rest of its code (the plan review's measurement, 2026-11-26).
const SEQUENCER: &str = "sequencer/todo";
// A rebase's two directories; the second is also a mailbox apply's (`git am`), which its `applying` file tells apart.
const REBASE: [&str; 2] = ["rebase-merge", "rebase-apply"];

// The operations standing in the git directory `dir`: each one's marker, its name, and the git arguments that finish it (a
// continue) or - a rebase, an apply - take it back. A rebase is never continued: this project rewrites no history, and its
// `--abort` is the one form of `git rebase` the history guard lets through (`repo_safety_hooks.rs`).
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
    // Every git command this thread asked while [`asked`] records them: a test's count of the tree-wide questions (462 T594).
    static ASKED: std::cell::RefCell<Option<Vec<Vec<String>>>> = const { std::cell::RefCell::new(None) };
}

#[cfg(any(test, feature = "testkit"))]
thread_local! {
    // The git subcommand whose start this thread's [`program`] makes fail while [`unstartable`] names it.
    static UNSTARTABLE: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

// The program git subcommand `sub` is started as: `git`.
#[cfg(not(any(test, feature = "testkit")))]
#[must_use]
pub fn program(_sub: &str) -> &'static str {
    "git"
}

// The program git subcommand `sub` is started as: `git`, or a path that cannot start while [`unstartable`] names `sub`.
#[cfg(any(test, feature = "testkit"))]
#[must_use]
pub fn program(sub: &str) -> &'static str {
    if UNSTARTABLE.with(|u| u.borrow().as_deref() == Some(sub)) {
        "/nonexistent/l7r-git"
    } else {
        "git"
    }
}

// What `run` returned, every start of git subcommand `sub` on this thread failing while it ran (468 r203: a start's failure
// mid-step, which no real git gives on demand).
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
    #[cfg(any(test, feature = "testkit"))]
    ASKED.with(|a| {
        if let Some(all) = a.borrow_mut().as_mut() {
            all.push(args.iter().map(|s| (*s).to_owned()).collect());
        }
    });
    // a start that failed for a passing reason is made again (462 T638)
    let out = l7r_gate_core::spawn::output(
        Command::new(program(args.first().copied().unwrap_or_default()))
            .arg("-C")
            .arg(root)
            .args(args),
    )
    .map_err(|e| format!("git: {e}"))?;
    Ok((
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr),
    ))
}

// The lines of what a git command printed, each trimmed, the empty ones dropped.
pub fn lines(out: &str) -> Vec<String> {
    out.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}

// The tree's own git directory: a linked worktree's `<common>/worktrees/<name>`, where its operations' markers stand.
pub fn git_dir(root: &Path) -> Result<PathBuf, String> {
    let (rc, out) = git(root, &["rev-parse", "--absolute-git-dir"])?;
    if rc != 0 {
        return Err(format!("{} is no git tree: {}", root.display(), out.trim()));
    }
    Ok(PathBuf::from(out.trim()))
}

// The first [`SHOWN`] of `paths`, and how many more.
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

// What stands unfinished in `root`, one line a refusal, each ending in the command that finishes it; empty where nothing does.
//
// # Errors
//
// Where `root` is no git tree, or git cannot be run.
pub fn refusals(root: &Path) -> Result<Vec<String>, String> {
    Ok(asked_of(root)?.0)
}

// The index's unmerged paths and its other staged ones, by ONE question of the index against HEAD (462 T594): `diff --cached`
// reads no working tree, and names an unmerged path once, `U` - where `diff --diff-filter=U` and `diff --cached` were two, the
// first a stat of every tracked file (85 to 221 ms each over a 21,668-file tree, measured 2026-11-29 by `GIT_TRACE2_EVENT`).
// No rename pairing: a staged rename is its two paths, each staged.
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

// [`refusals`], and the unmerged paths it read: what the no-commit form's verified end asks of both at once (462 T594).
pub fn asked_of(root: &Path) -> Result<(Vec<String>, Vec<String>), String> {
    asked_sparing(root, &|_| false)
}

// [`refusals`], but a staged path `spared` names is no commit somebody began: what `make file-staged` commits with its MSG, the
// tick's own archive writes (464 T95; [`super::file_staged`]). Spared paths still count in an in-progress operation's line.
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
    // what a stopped operation is owed before its command: each unmerged path resolved and added
    let resolve = if unmerged.is_empty() {
        String::new()
    } else {
        format!(
            "resolve {} unmerged path(s) ({names}), `git -C {tree} add -- {names}`, then ",
            unmerged.len(),
            names = shown(&unmerged)
        )
    };
    // each refusal is pushed onto `stops`: the audit register's check counts those calls in this file (`audit_register/detect.rs`'s
    // `REFUSALS`), so a refusal added here owes its entry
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
            "{} path(s) unmerged in {tree} ({names}) - resolve each, then `git -C {tree} add -- {names}` and commit",
            unmerged.len(),
            names = shown(&unmerged)
        ));
    }
    let staged: Vec<String> = staged.into_iter().filter(|p| !spared(p)).collect();
    if !staged.is_empty() {
        stops.push(format!(
            "{} staged path(s) stand uncommitted in {tree} ({names}) - commit them: `git -C {tree} commit -m \"<what they are>\"` (or unstage them: `git -C {tree} restore --staged -- {names}`)",
            staged.len(),
            names = shown(&staged)
        ));
    }
    Ok((stops, unmerged))
}

// `l7r-gate land --unfinished [<tree>]`: each refusal on stderr, exit 2; silent, exit 0, where nothing stands unfinished. What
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

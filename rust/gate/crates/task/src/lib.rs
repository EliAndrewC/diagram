// The task gate (feature 449 T131, `ask:449-phase3-remainder` Q2 task A, one cut with no door, FR-003): `l7r-gate tick` - `make tick`,
// and `make land`'s first pass and its ticks, which ask [`tick::land_check`] and [`tick::tick`] in process where they ran
// `scripts/tick-task.py` by path; `l7r-gate task-start` (`make task-start`, `scripts/task_start.py` with `gates/plan_hold.py`); and
// `l7r-gate phase-read` (`make phase-read`, `gates/phase_sources.py`). `gates/wording.py`, the wording-only check the tick asks, is
// [`wording`]. What the Python reached through `scripts/plan_door.py`, the closing check, the reviews' checkpoint and the work budget's
// sources by command is asked in process, each the function its command runs. `l7r-gate task-add` (`make task-add`, [`task_add`]) and
// `l7r-gate set-down` (`make set-down`, [`set_down`]) are `scripts/task-add.py` and `set-down.py`, ported whole by T135. `l7r-gate builder-tree` ([`builder_tree`], 451 T285) is the builder
// pool, and `l7r-gate builder-brief` ([`builder_brief`], 451 T334) the standing block of a builder's brief, sized, on a pool tree.
// `l7r-gate task-withdraw` ([`task_withdraw`]) and `l7r-gate task-unstart` ([`task_unstart`]) are the two ways back out of a task (451
// T359): a filed task closed as withdrawn, and a start undone. `l7r-gate queue`, `queue-add` and `builder-next` ([`builder_queue`], 451
// T313) list the builders' queue with each entry's state computed, append an entry and name the next task to hand out. `l7r-gate closing-split`
// ([`closing_split`], 451 T311) splits the clone's uncommitted files between `make closing-checks T=`'s task and another's; `l7r-gate own-split`
// ([`own_split`], 461 T36) names a bundle's own, for `make verify`'s review commit.

pub mod builder_brief;
pub mod builder_done;
pub mod builder_queue;
pub mod builder_tree;
pub mod closing_split;
pub mod lacked;
pub mod open_tasks;
pub mod own_split;
pub mod paperwork_tree;
pub mod phase_sources;
mod plan_hold;
pub mod pool_hold;
pub mod set_down;
pub mod task_add;
pub mod task_start;
pub mod task_tag;
pub mod task_unstart;
pub mod task_withdraw;
pub mod tick;
pub mod wording;

use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_base::py_text::strip;
use l7r_gate_core::Reply;

// `l7r-gate tick|task-start|task-unstart|task-withdraw|task-add|task-tag|set-down|phase-read|builder-tree|builder-brief|builder-done|queue|queue-add|builder-next|closing-split|own-split|pool-hold|pool-pause|pool-resume <args>` from `cwd`, as the binary dispatches them.
#[must_use]
pub fn cli(verb: &str, args: &[String], cwd: &Path) -> Reply {
    match verb {
        "builder-brief" => builder_brief::cli(args, cwd),
        "builder-done" => builder_done::cli(args, cwd),
        "builder-tree" => builder_tree::cli(args, cwd),
        "closing-split" => closing_split::cli(args),
        "own-split" => own_split::cli(args),
        // 477 T656: a paperwork dispatch's own tree, made off staging's tip and dropped when it reports
        "paperwork-tree" => paperwork_tree::cli(args, cwd),
        "queue" | "queue-add" | "builder-next" => builder_queue::cli(verb, args, cwd),
        "tick" => tick::cli(args, cwd),
        "task-start" => task_start::cli(args, cwd),
        "task-unstart" => task_unstart::cli(args, cwd),
        "task-withdraw" => {
            task_withdraw::cli(args, cwd, &std::env::var("TASK_WHY").unwrap_or_default())
        }
        "task-tag" => task_tag::cli(args, cwd),
        // 489 T05: a closing feature's open tasks carried into its successors
        "task-move" => task_add::task_move::cli(args, cwd),
        "task-add" => task_add::cli(args, cwd, &std::env::var("TASK_TITLE").unwrap_or_default()),
        "set-down" => set_down::cli(args, cwd),
        // 468 T130: the picks held for the GM's go, which the scheduling policy passes over
        "pool-hold" => pool_hold::cli(cwd),
        // 468 T140: the pool's pause, under which the pool-idle Stop names no handout and each filing is held as it is filed
        "pool-pause" => pool_hold::pause_cli(cwd),
        "pool-resume" => pool_hold::resume(cwd),
        // 477 T344: the run list, an allow-list the scheduling policy offers alone, in its order
        "pool-run" => pool_hold::run::cli(cwd),
        // 477 T436: a task put first on the run list, what it waits on pulled ahead of it
        "prioritize" => pool_hold::run::prioritize::cli(cwd),
        _ => phase_sources::cli(args, cwd),
    }
}

// A file as `read_text(encoding="utf-8")` reads it: strictly UTF-8, its newlines universal; the error what the Python raised.
fn read_strict(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let text = String::from_utf8(bytes)
        .map_err(|e| format!("UnicodeDecodeError: {}: {e}", path.display()))?;
    Ok(text.replace("\r\n", "\n").replace('\r', "\n"))
}

// THE GIT PROGRAM, GIVEN on this thread in place of `git` (475 T06): a test names a program that cannot start, so the crate's
// git-did-not-start and could-not-name-the-git-directory paths are reached without breaking the host's git.
thread_local! {
    static GIT: std::cell::RefCell<Option<std::ffi::OsString>> = const { std::cell::RefCell::new(None) };
}

// A `git` command, unstarted: the program given on this thread ([`with_git`]), else `git`. Every git this crate starts is made here.
pub(crate) fn git_command() -> Command {
    Command::new(
        GIT.with(|g| g.borrow().clone())
            .unwrap_or_else(|| "git".into()),
    )
}

// `f` run with `program` as this thread's git ([`git_command`]); the program given before is restored after.
#[cfg(test)]
pub(crate) fn with_git<R>(program: impl Into<std::ffi::OsString>, f: impl FnOnce() -> R) -> R {
    let prior = GIT.with(|g| g.borrow_mut().replace(program.into()));
    let out = f();
    GIT.with(|g| *g.borrow_mut() = prior);
    out
}

// `git <args>` in `root`, a start that failed for a passing reason made again (`l7r_gate_core::spawn`, 462 T640): its output, or why
// it did not start - an error, never an empty answer.
pub(crate) fn git_out(root: &Path, args: &[&str]) -> std::io::Result<std::process::Output> {
    l7r_gate_core::spawn::output(git_command().arg("-C").arg(root).args(args))
}

// `git <args>` in `root` ([`git_out`]): its exit code (`None` when git could not start, its tries spent) and its stdout as text.
fn git(root: &Path, args: &[&str]) -> (Option<i32>, Vec<u8>) {
    git_out(root, args).map_or((None, Vec::new()), |o| (o.status.code(), o.stdout))
}

// `path` written with `data`; the error what the Python's write raised.
fn write_file(path: &Path, data: &[u8]) -> Result<(), String> {
    std::fs::write(path, data).map_err(|e| format!("{}: {e}", path.display()))
}

// `git rev-parse <args>` in `root`, its messages in git's own words (`LC_ALL=C`), its start through the shared retry ([`git_out`]'s
// `l7r_gate_core::spawn`): its stdout stripped, or "" where git's own word is that `root` is in no repository ("not a git
// repository", or "cannot change to" a directory gone; exit 128) - 462 T641's split (`lane::runner::clone_of`).
//
// # Errors
//
// Any other failure (463 T96): the tree, git's exit status and its stderr, or why git did not start - never the "" or "." a relative
// path was built from.
fn rev_parse(root: &Path, args: &[&str]) -> Result<String, String> {
    let asked = format!("git rev-parse {} in {}", args.join(" "), root.display());
    let o = unstarted(
        l7r_gate_core::spawn::output(
            crate::git_command()
                .env("LC_ALL", "C")
                .arg("-C")
                .arg(root)
                .arg("rev-parse")
                .args(args),
        ),
        &format!("{asked} did not start: "),
    )?;
    let err = String::from_utf8_lossy(&o.stderr);
    match o.status.code() {
        Some(0) => Ok(strip(&String::from_utf8_lossy(&o.stdout)).to_owned()),
        Some(128) if err.contains("not a git repository") || err.contains("cannot change to") => {
            Ok(String::new())
        }
        code => Err(format!(
            "{asked} failed (exit {}): {}",
            exit_words(code),
            strip(&err)
        )),
    }
}

// `r`, a program's start, its error said after `before` (`<what> did not start: `) - one place, so the start no test can fail
// is said by a line a test reaches (lane-74's fix-up r118).
fn unstarted(
    r: std::io::Result<std::process::Output>,
    before: &str,
) -> Result<std::process::Output, String> {
    r.map_err(|e| format!("{before}{e}"))
}

use l7r_records::features::lookup;

// The directory of the one feature `key` names in the tree at `root`, in either layout (498 T04: the one lookup); why not, as the
// lookup says it, where it stands nowhere or twice.
//
// # Errors
//
// The lookup's [`lookup::Missed`], said.
pub(crate) fn feature_at(root: &Path, key: &str) -> Result<PathBuf, String> {
    lookup::feature(lookup::At::Tree(root), key)
        .map(|f| root.join(f.path))
        .map_err(|m| m.to_string())
}

// The path from the root of the feature `key` names at revision `rev` of the repository `root` stands in; none where it stands
// nowhere or twice.
pub(crate) fn feature_path_at(root: &Path, rev: &str, key: &str) -> Option<String> {
    lookup::feature(lookup::At::Rev(root, rev), key)
        .ok()
        .map(|f| f.path)
}

// An exit code's words: the code, or "by a signal" where a signal ended the program.
fn exit_words(code: Option<i32>) -> String {
    code.map_or_else(|| "by a signal".to_owned(), |c| c.to_string())
}

// The git common directory as `rev-parse --path-format=absolute --git-common-dir` prints it, stripped ("" outside a repository), from
// `root`.
//
// # Errors
//
// A git that failed otherwise ([`rev_parse`]): what it said.
pub(crate) fn common_text(root: &Path) -> Result<String, String> {
    rev_parse(root, &["--path-format=absolute", "--git-common-dir"])
}

// `git rev-parse --show-toplevel` in the working directory, stripped, as `Path(...)` reads it ("" - no repository - is `.`).
//
// # Errors
//
// A git that failed otherwise ([`rev_parse`]): what it said.
fn toplevel_or_dot(cwd: &Path) -> Result<PathBuf, String> {
    let text = rev_parse(cwd, &["--show-toplevel"])?;
    Ok(if text.is_empty() {
        PathBuf::from(".")
    } else {
        PathBuf::from(text)
    })
}

// The time now, as seconds since the epoch.
fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

// `%Y-%m-%dT%H:%M:%SZ` of a UTC time.
#[expect(clippy::many_single_char_names, reason = "the fields of a date")]
pub(crate) fn utc_text(secs: u64) -> String {
    let (y, m, d, h, mi, s) = l7r_base::log::civil(secs);
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// A raise: what was printed before it, then its message after a `Traceback` line, exit 1, as the Python's uncaught exception ended.
fn raised(tool: &str, stdout: String, stderr: &str, why: &str) -> Reply {
    reply(
        stdout,
        format!("{stderr}Traceback (most recent call last):\n  l7r-gate {tool}\n{why}\n"),
        1,
    )
}

#[cfg(test)]
mod tests;

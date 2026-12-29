// One `make done` at a time in a tree, and whether a make runs in this tree (`own-make`). Two gates on one tree write the same pool
// maps, coverage data and failure markers and fail together. `<git dir>/gate.lock` names the `make` process that owns the gate; an
// owner that died is no owner, so there is never a stale lock to clear by hand.
//
// `own-make` is what a waiter means by `pgrep -f "make done"`, limited to the tree that asks: a waiter that matches another tree's gate
// goes on waiting after its own has ended. Only a make process counts, because the shell that launched the run and waits for it has
// the same words on its command line, and a waiter that counted it would wait for itself.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use karo_base::make::running_goals;
use serde_json::{json, Value};

use crate::Reply;

const LOCK: &str = "gate.lock";

fn cmdline(process: &Path) -> Vec<u8> {
    std::fs::read(process.join("cmdline")).unwrap_or_default()
}

// Whether `pid` is alive and still a make running the gate (a reused pid is some other program, or a make of another goal).
fn running_gate(proc_root: &Path, pid: u64) -> bool {
    running_goals(&cmdline(&proc_root.join(pid.to_string())))
        .is_some_and(|goals| goals.iter().any(|g| g == "done"))
}

fn read_lock(git_dir: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(git_dir.join(LOCK)).unwrap_or_default())
        .unwrap_or(Value::Null)
}

// Own the tree's gate for `pid`, or say who already does.
fn acquire(git_dir: &Path, pid: u64, proc_root: &Path, now: f64) -> String {
    let held = read_lock(git_dir);
    let other = held["pid"].as_u64().unwrap_or(0);
    if other != 0 && other != pid && running_gate(proc_root, other) {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a whole second since the epoch"
        )]
        let (_, _, _, h, mi, s) = karo_os::log::civil(held["t"].as_f64().unwrap_or(0.0) as u64);
        return format!("a `make done` is already running in this clone (pid {other}, started {h:02}:{mi:02}:{s:02}): two gates on one tree write the same maps and coverage files and fail together (feature 375 follow-up). Wait for its notification, or stop it first.");
    }
    let _ = std::fs::write(
        git_dir.join(LOCK),
        json!({"pid": pid, "t": now}).to_string(),
    );
    String::new()
}

// Whether a live gate owns the tree: nothing may merge into a tree while its gate runs.
fn held(git_dir: &Path, proc_root: &Path) -> bool {
    holder(git_dir, proc_root).is_some()
}

// The pid of the live gate that owns the tree of `git_dir`, where one does. The lane's runner waits for it to end.
#[must_use]
pub fn holder(git_dir: &Path, proc_root: &Path) -> Option<u64> {
    let pid = read_lock(git_dir)["pid"].as_u64().unwrap_or(0);
    (pid != 0 && running_gate(proc_root, pid)).then_some(pid)
}

fn reply(stderr: String, code: i32) -> Reply {
    Reply {
        stdout: String::new(),
        stderr,
        code,
    }
}

// What a make runs, as `own-make` is asked for it: `make <goals> <VAR=value ...>`, once from each of its goals on and once from its
// variables alone, whatever order and flags it was typed with. A value that holds a space is text, never an ask, and is left out.
fn runs_as(raw: &[u8]) -> Vec<String> {
    let Some(goals) = running_goals(raw) else {
        return Vec::new();
    };
    let line = String::from_utf8_lossy(raw);
    let vars: Vec<&str> = line
        .split('\0')
        .skip(1)
        .filter(|w| w.contains('=') && !w.starts_with('-') && !w.contains(char::is_whitespace))
        .collect();
    (0..=goals.len())
        .map(|from| {
            let mut words: Vec<&str> = goals[from..].iter().map(String::as_str).collect();
            words.extend(&vars);
            format!("make {}", words.join(" "))
        })
        .collect()
}

// Is a process under `proc_root` a make of this target, working inside `top`? An empty target is any make.
// PROCESS: `NO_POLLING.make_waits_scoped`
fn own_make(proc_root: &Path, top: &Path, target: &str) -> bool {
    let Ok(pattern) = karo_text::regex::build(&format!("^make (?:{target})")) else {
        return false;
    };
    let pids = std::fs::read_dir(proc_root).into_iter().flatten().flatten();
    pids.map(|e| e.path()).any(|dir| {
        let asked = |run: &String| pattern.is_match(run).unwrap_or(false);
        runs_as(&cmdline(&dir)).iter().any(asked)
            && std::fs::read_link(dir.join("cwd")).is_ok_and(|cwd| cwd.starts_with(top))
    })
}

fn top_of(cwd: &Path) -> PathBuf {
    crate::stamp::toplevel()
        .or(std::fs::canonicalize(cwd).ok())
        .unwrap_or_default()
}

// `karo-gate own-make <target words...>`: exit 0 while a `make <target>` runs in this working tree, 1 otherwise.
#[must_use]
pub fn own_make_cli(args: &[String], proc_root: &Path) -> Reply {
    if args.is_empty() {
        return reply("usage: own-make <make target>\n".to_owned(), 2);
    }
    let found = own_make(proc_root, &top_of(Path::new(".")), &args.join(" "));
    reply(String::new(), i32::from(!found))
}

// `karo-gate lock acquire <git dir> <make pid> | held <git dir>`.
pub fn cli(args: &[String], proc_root: &Path) -> Reply {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["held", dir] => reply(String::new(), i32::from(!held(Path::new(dir), proc_root))),
        ["acquire", dir, pid] => {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0.0, |d| d.as_secs_f64());
            let why = acquire(Path::new(dir), pid.parse().unwrap_or(0), proc_root, now);
            if why.is_empty() {
                reply(String::new(), 0)
            } else {
                reply(format!("\nGATE REFUSED: {why}\n"), 1)
            }
        }
        _ => reply(
            "usage: lock acquire <git dir> <make pid> | held <git dir>\n".to_owned(),
            2,
        ),
    }
}

#[cfg(test)]
mod tests;

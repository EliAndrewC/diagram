//! THE BACKUP PUSH OF THE TWO BRANCHES (feature 461 T145, plan D16's "The backup push"; the GM 2026-11-28 evening: the staged
//! branches pushed as backups only when work is stuck, "once every hour" or so). `staging` and `develop` stand only in the clone's
//! repository; while work flows to main nothing is pushed. After each swap of either ref ([`super::branches::advance`], the one
//! function that moves them) [`after_swap`] asks [`due`] whether the branch has STOOD AHEAD of `origin/main` (as last fetched -
//! nothing here fetches) past a bound: the oldest commit of `origin/main..<branch>` older than [`STAGE_BACKUP_S`], or more than
//! [`STAGE_BACKUP_COMMITS`] commits in that range, whichever first. Past it, `l7r-gate backup-push <branch>` is started as a DETACHED
//! child (`setsid`, its streams null) and the swap returns at once, so no hand-in and no tier waits on the network.
//!
//! The child ([`push`]) takes `l7r-lane/backup-push.lock` of the git common directory WITHOUT WAITING past [`LOCK_WAIT_S`] (a second
//! child that finds it held exits: the holder pushes a tip at least as new) and never `.clones/.sync.lock`, main's push lock; asks
//! [`due`] again under it; pushes `git push origin <sha>:refs/heads/<branch>` - never forced, so origin refuses anything but a
//! fast-forward; keeps the push's time and commit in `l7r-lane/backup-push.json`; and writes one `backup-push` line on the lane's log
//! (`branch`, `commit`, `ok`, `seconds`, and on a failure `last`, the push's last line). A failed push is that bound's push like any
//! other: the next comes after another bound's worth - [`STAGE_BACKUP_S`] since it, or more than [`STAGE_BACKUP_COMMITS`] commits
//! added since its commit. It holds no hand-in and no tier and wakes nobody. The entry is cleared once `origin/main` holds the
//! branch; origin's copy is left standing, an ancestor of main.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use l7r_gate_core::Reply;
use l7r_shared::lane_log::write;
use l7r_shared::lane_wake::DIR;
use serde_json::{json, Map, Value};

use super::branches::{tip, MAIN};
use super::unfinished::git;

/// A branch that has stood ahead of main this long is pushed (a GUESS knob, `dev/audits/backup-push.md`: seeded from the GM's
/// "once every hour or something", 2026-11-28).
pub const STAGE_BACKUP_S: u64 = 3600;
/// ... or one that holds more than this many commits main lacks, whichever first (a GUESS knob, `dev/audits/backup-push.md`:
/// about three hours of hand-ins at the 126 in 21.5 hours the pool's log showed, 2026-11-28, so the time fires as a rule and the
/// count only in a burst).
pub const STAGE_BACKUP_COMMITS: usize = 20;
/// The pushes kept, one entry a branch: `{"<branch>": {"at": <unix s>, "commit": "<sha>"}}`.
pub const STATE: &str = "backup-push.json";
/// The child's lock, taken without waiting past [`LOCK_WAIT_S`].
pub const LOCK: &str = "backup-push.lock";
/// The child waits this long for the lock before it reads it as another child's (a GUESS knob, 464 T22): a lock's open file is held
/// a moment past its holder's drop by any process another thread forked before its exec, and a `flock` child that could not be
/// started reads as held, so a single try read `Busy` on a lock no one held (check-40, 2026-11-29, load average 50 on 22 cores). A
/// real holder pushes for longer, and [`due`] is asked again under the lock, so a child that waits and then takes it pushes nothing
/// twice.
pub const LOCK_WAIT_S: f64 = 1.0;

/// The two branches by their short names, as `l7r-gate backup-push` takes them.
const BRANCHES: [&str; 2] = ["staging", "develop"];

/// What a child's run came to.
#[derive(Debug, Clone, PartialEq)]
pub enum Pushed {
    /// Another child holds the lock.
    Busy,
    /// Under the bound, or main holds the branch.
    NotDue,
    /// Pushed (`ok`) or failed, the commit and the push's seconds.
    Tried {
        /// The commit pushed.
        commit: String,
        /// Whether origin took it.
        ok: bool,
        /// The push's seconds.
        seconds: f64,
    },
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn common(root: &Path) -> Result<PathBuf, String> {
    let (rc, out) = git(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?;
    if rc != 0 {
        return Err(format!("no git repository at {}", root.display()));
    }
    Ok(PathBuf::from(out.trim()))
}

fn short_name(name: &str) -> &str {
    name.strip_prefix("refs/heads/").unwrap_or(name)
}

fn read_state(common: &Path) -> Map<String, Value> {
    std::fs::read_to_string(common.join(DIR).join(STATE))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn write_state(common: &Path, state: &Map<String, Value>) -> Result<(), String> {
    let dir = common.join(DIR);
    let file = dir.join(STATE);
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&file, format!("{}\n", Value::Object(state.clone()))))
        .map_err(|e| format!("backup-push: {}: {e}", file.display()))
}

/// The lock held without waiting: none where another holds it; a lock that could not be taken (its file unopenable, its `flock`
/// child never started) is the error, never read as another's (464 T30).
fn try_lock(common: &Path) -> Result<Option<std::fs::File>, String> {
    lock_within(common, 0.0)
}

/// The lock held within `wait` seconds: none where another holds it that long; a lock file that could not be opened is an error,
/// never read as another child's.
fn lock_within(common: &Path, wait: f64) -> Result<Option<std::fs::File>, String> {
    let file = common.join(DIR).join(LOCK);
    l7r_shared::tool::flock_within(&file, wait)
        .map_err(|e| format!("backup-push: {}: {e}", file.display()))
}

/// The branch's tip where `name` (`refs/heads/staging` or `staging`) has stood ahead of `origin/main` past a bound at `now`
/// (unix seconds) - from its kept push where one is kept, else from the oldest commit main lacks; none under it, where main holds
/// the branch (its kept entry then cleared, where the lock is free) or where either names nothing.
///
/// # Errors
///
/// git that could not be run, the state file that could not be written, or the lock its cleanup asks that could not be taken.
pub fn due(root: &Path, name: &str, now: u64) -> Result<Option<String>, String> {
    let branch = short_name(name);
    let full = format!("refs/heads/{branch}");
    let (Some(at), Some(_)) = (tip(root, &full)?, tip(root, MAIN)?) else {
        return Ok(None);
    };
    let (rc, out) = git(root, &["log", "--format=%ct", &format!("{MAIN}..{full}")])?;
    if rc != 0 {
        return Ok(None);
    }
    let times: Vec<u64> = out.lines().filter_map(|l| l.trim().parse().ok()).collect();
    let common = common(root)?;
    let mut state = read_state(&common);
    if times.is_empty() {
        if state.contains_key(branch) {
            if let Some(_held) = try_lock(&common)? {
                let mut now_state = read_state(&common);
                now_state.remove(branch);
                write_state(&common, &now_state)?;
            }
        }
        return Ok(None);
    }
    let past = |since: u64, count: usize| {
        now.saturating_sub(since) >= STAGE_BACKUP_S || count > STAGE_BACKUP_COMMITS
    };
    let fire = match state.remove(branch) {
        Some(kept) => {
            let since = kept["at"].as_u64().unwrap_or(0);
            let commit = kept["commit"].as_str().unwrap_or_default();
            let (rc, out) = git(root, &["rev-list", "--count", &format!("{commit}..{full}")])?;
            // a kept commit git no longer knows counts the whole range
            let added = if rc == 0 {
                out.trim().parse().unwrap_or(times.len())
            } else {
                times.len()
            };
            past(since, added)
        }
        None => past(times.iter().copied().min().unwrap_or(now), times.len()),
    };
    Ok(fire.then_some(at))
}

/// After a swap of `name`: the detached child started where [`due`] says the branch is past its bound. Never fails the swap - a
/// check that could not be made, or a child that could not start, is no push, and the next swap asks again.
pub fn after_swap(root: &Path, name: &str) {
    after_swap_with(root, name, unix_now(), &start_child);
}

/// [`after_swap`] at `now`, the child started by `start` (the tree, the branch's short name): its tip where one was started.
pub fn after_swap_with(
    root: &Path,
    name: &str,
    now: u64,
    start: &dyn Fn(&Path, &str),
) -> Option<String> {
    let at = due(root, name, now).ok().flatten()?;
    start(root, short_name(name));
    Some(at)
}

/// `setsid <this binary> backup-push <branch>` in `root`, its streams null, not waited for.
fn start_child(root: &Path, branch: &str) {
    start_from(&std::env::current_exe().unwrap_or_default(), root, branch);
}

/// [`start_child`] with the binary `exe` - started only where it is `l7r-gate`, so a test binary that swaps a ref starts nothing.
fn start_from(exe: &Path, root: &Path, branch: &str) -> bool {
    if exe.file_name().is_none_or(|n| n != "l7r-gate") {
        return false;
    }
    Command::new("setsid")
        .arg(exe)
        .args(["backup-push", branch])
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

/// The child's run for `branch` at `now` (unix seconds; `utc` the log line's stamp): the module's doc.
///
/// # Errors
///
/// git that could not be run, or the state or the log that could not be written.
pub fn push(root: &Path, branch: &str, now: u64, utc: &str) -> Result<Pushed, String> {
    let common = common(root)?;
    let Some(_held) = lock_within(&common, LOCK_WAIT_S)? else {
        return Ok(Pushed::Busy);
    };
    let Some(commit) = due(root, branch, now)? else {
        return Ok(Pushed::NotDue);
    };
    let began = Instant::now();
    let (rc, out) = git(
        root,
        &[
            "push",
            "-q",
            "origin",
            &format!("{commit}:refs/heads/{branch}"),
        ],
    )?;
    let seconds = (began.elapsed().as_secs_f64() * 100.0).round() / 100.0;
    let ok = rc == 0;
    let mut state = read_state(&common);
    state.insert(branch.to_owned(), json!({"at": now, "commit": commit}));
    write_state(&common, &state)?;
    let mut fields = json!({"branch": branch, "commit": commit, "ok": ok, "seconds": seconds});
    if !ok {
        let last = out
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("");
        fields["last"] = Value::from(last.trim());
    }
    write::append(&common, utc, "backup-push", &fields)?;
    Ok(Pushed::Tried {
        commit,
        ok,
        seconds,
    })
}

/// `l7r-gate backup-push <staging|develop>`, the detached child, from any tree of the clone.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    let reply = |stdout: String, stderr: String, code| Reply {
        stdout,
        stderr,
        code,
    };
    let [branch] = args else {
        return reply(
            String::new(),
            "usage: l7r-gate backup-push <staging|develop>\n".into(),
            2,
        );
    };
    if !BRANCHES.contains(&branch.as_str()) {
        return reply(
            String::new(),
            format!("backup-push: no branch {branch} - staging or develop\n"),
            2,
        );
    }
    match push(cwd, branch, unix_now(), &l7r_shared::consulted::now()) {
        Ok(Pushed::Busy) => reply(
            format!("backup-push: {branch}: another push holds the lock\n"),
            String::new(),
            0,
        ),
        Ok(Pushed::NotDue) => reply(
            format!("backup-push: {branch}: under the bound - nothing pushed\n"),
            String::new(),
            0,
        ),
        Ok(Pushed::Tried {
            commit,
            ok,
            seconds,
        }) => reply(
            format!(
                "backup-push: {branch} {} {} in {seconds} s\n",
                super::branches::short(&commit),
                if ok { "pushed" } else { "NOT pushed" }
            ),
            String::new(),
            0,
        ),
        Err(why) => reply(String::new(), format!("backup-push: {why}\n"), 2),
    }
}

#[cfg(test)]
mod tests;

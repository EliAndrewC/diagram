// PROCESS: UNLANDED_WORK_BACKED_UP.staged_pushed_when_stuck
// PROCESS: UNLANDED_WORK_BACKED_UP.staged_push_holds_nothing
// The backup push of `staging` and `develop`. The two branches stand only in the clone's repository, so work stuck on them would be
// lost with the disk; while work flows to main nothing is pushed. After each swap of either ref ([`super::branches::advance`], the
// one function that moves them) [`after_swap`] asks [`due`] whether the branch has stood ahead of `origin/main` (as last fetched:
// nothing here fetches) past a bound: the oldest commit of `origin/main..<branch>` is [`STAGE_BACKUP_S`] old, or the range holds more
// than [`STAGE_BACKUP_COMMITS`] commits. Past it, `karo-gate backup-push <branch>` is started as a detached child (`setsid`, its
// streams null, in the clone's main tree, [`lasting`]) and the swap returns at once, so no hand-in and no tier waits on the network.
//
// The child ([`push`]) takes `karo-lane/backup-push.lock` of the git common directory, never main's push lock
// (`.worktrees/.sync.lock`). A child that finds it held past [`LOCK_WAIT_S`] exits, and a later swap asks again. Under the lock it
// asks [`due`] again and runs `git push origin <sha>:refs/heads/<branch>`, never forced, so origin refuses anything but a
// fast-forward. It keeps the push's time and commit in `karo-lane/backup-push.json` and writes one `backup-push` line on the lane's
// log (`branch`, `commit`, `ok`, `seconds`, and on a failure `last`, the line of the push's output that names its cause,
// [`cause_line`]). The next push of that branch, after a failed one too, comes only after another bound's worth: [`STAGE_BACKUP_S`]
// since this one, or more than [`STAGE_BACKUP_COMMITS`] commits added since its commit. The entry is cleared once `origin/main` holds
// the branch; origin's copy is left standing, an ancestor of main.
//
// The push's credential: an https `origin` is pushed with the project's token (`karo-gate github-token`, the secrets file's
// `[github] codebuild_pat`), handed to git through `scripts/git-askpass-token.sh` and the environment, never on a command line, and
// with the `github-credentials` file of the tree's git directory, or else of the clone's, as a credential store. The container's own
// credential helper is not enough: it reads only the tree's own git directory, so a push from a tree without the file there fails.
// Where neither credential is found nothing is pushed, and the log line's `last` says so and how to give one. A local `origin` (a
// fixture's) needs none.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use karo_gate_core::program::{answering, is_gate, LAND};
use karo_gate_core::Reply;
use karo_lane::lane_log::write;
use karo_text::names::LANE_DIR;
use serde_json::{json, Map, Value};

use super::branches::{tip, MAIN};
use super::unfinished::git;

// PROCESS: UNLANDED_WORK_BACKED_UP.staged_pushed_when_stuck
// A branch that has stood ahead of main this long is pushed (a GUESS knob, `docs/process/audits/backup-push.md`).
pub const STAGE_BACKUP_S: u64 = 3600;
// PROCESS: UNLANDED_WORK_BACKED_UP.staged_pushed_when_stuck
// ... or one that holds more than this many commits main lacks, whichever comes first (a GUESS knob,
// `docs/process/audits/backup-push.md`). It was about three hours of hand-ins when it was set (2026-11-28); at the
// pace of 2026-12-24 it fires before the time does (the decision's history.md).
pub const STAGE_BACKUP_COMMITS: usize = 20;
// The pushes kept, one entry a branch: `{"<branch>": {"at": <unix s>, "commit": "<sha>"}}`.
pub const STATE: &str = "backup-push.json";
// The child's lock, taken without waiting past [`LOCK_WAIT_S`].
pub const LOCK: &str = "backup-push.lock";
// PROCESS: UNLANDED_WORK_BACKED_UP.staged_push_holds_nothing
// The child waits this long for the lock before it reads it as another child's (a GUESS knob). A lock can read as held a moment after
// its holder let it go, since any process another thread forked keeps its open file until its exec; a single try would then read
// `Busy` on a lock no one holds. A real holder pushes for longer, and [`due`] is asked again under the lock, so a child that waits
// and then takes it pushes nothing twice.
pub const LOCK_WAIT_S: f64 = 1.0;

// The two branches by their short names, as `karo-gate backup-push` takes them.
const BRANCHES: [&str; 2] = ["staging", "develop"];
// git's askpass helper, the tree's own or the running build's, answering from `GITHUB_TOKEN` (`sync-with-main.sh`'s).
const ASKPASS: &str = "scripts/git-askpass-token.sh";
// The credential store the container's helper reads in a git directory (`builder_tree::credentials`'s file).
const CREDENTIALS: &str = "github-credentials";

// What a child's run came to.
#[derive(Debug, Clone, PartialEq)]
pub enum Pushed {
    // Another child holds the lock.
    Busy,
    // Under the bound, or main holds the branch.
    NotDue,
    // Due, but an https `origin` and no credential to push it with: not tried, the commit named.
    NoCredential {
        // The commit that was due.
        commit: String,
    },
    // Pushed (`ok`) or failed, the commit and the push's seconds.
    Tried {
        // The commit pushed.
        commit: String,
        // Whether origin took it.
        ok: bool,
        // The push's seconds.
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
    std::fs::read_to_string(common.join(LANE_DIR).join(STATE))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn write_state(common: &Path, state: &Map<String, Value>) -> Result<(), String> {
    let dir = common.join(LANE_DIR);
    let file = dir.join(STATE);
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&file, format!("{}\n", Value::Object(state.clone()))))
        .map_err(|e| format!("backup-push: {}: {e}", file.display()))
}

// The lock held within `wait` seconds; none where another holds it that long. A lock that could not be taken (its file unopenable, its
// `flock` child never started) is an error, never read as another child's. It is let go by an unlock, never by the closing alone: a
// child another thread is starting holds a copy of the open file until its exec, and on a busy machine that copy outlasted
// [`LOCK_WAIT_S`], so the next child read `Busy` on a lock no one held (check-3812, 2026-12-24).
fn lock_within(common: &Path, wait: f64) -> Result<Option<karo_os::tool::Held>, String> {
    let file = common.join(LANE_DIR).join(LOCK);
    karo_os::tool::flock_within(&file, wait)
        .map(|lock| lock.map(karo_os::tool::Held))
        .map_err(|e| format!("backup-push: {}: {e}", file.display()))
}

// The branch's tip where `name` (`refs/heads/staging` or `staging`) has stood ahead of `origin/main` past a bound at `now`
// (unix seconds) - from its kept push where one is kept, else from the oldest commit main lacks; none under it, where main holds
// the branch (its kept entry then cleared, where the lock is free within [`LOCK_WAIT_S`]) or where either names nothing.
//
// # Errors
//
// git that could not be run, the state file that could not be written, or the lock its cleanup asks that could not be taken.
pub fn due(root: &Path, name: &str, now: u64) -> Result<Option<String>, String> {
    due_as(root, name, now, Some(LOCK_WAIT_S))
}

// [`due`], its cleanup's lock waited for `wait` seconds; None where the caller holds the lock already (the child, [`push_with`]). The
// cleanup then takes none: it would read the child's own hold as another's and never clear the entry.
fn due_as(root: &Path, name: &str, now: u64, wait: Option<f64>) -> Result<Option<String>, String> {
    let branch = short_name(name);
    let full = format!("refs/heads/{branch}");
    let (Some(at), Some(_)) = (tip(root, &full)?, tip(root, MAIN)?) else {
        return Ok(None);
    };
    // one commit past the count bound settles it whatever the rest are, and `staging` stands thousands ahead of main
    let most = format!("-n{}", STAGE_BACKUP_COMMITS + 1);
    let ahead = format!("{MAIN}..{full}");
    let (rc, out) = git(root, &["log", &most, "--format=%ct", &ahead])?;
    if rc != 0 {
        return Ok(None);
    }
    let times: Vec<u64> = out.lines().filter_map(|l| l.trim().parse().ok()).collect();
    let common = common(root)?;
    let mut state = read_state(&common);
    if times.is_empty() {
        if state.contains_key(branch) {
            let lock = match wait.map(|s| lock_within(&common, s)).transpose()? {
                Some(None) => return Ok(None),
                taken => taken,
            };
            let mut now_state = read_state(&common);
            now_state.remove(branch);
            write_state(&common, &now_state)?;
            drop(lock);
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

// PROCESS: UNLANDED_WORK_BACKED_UP.staged_push_holds_nothing
// After a swap of `name`: the detached child started where [`due`] says the branch is past its bound. It never fails the swap: a check
// that could not be made, or a child that could not start, pushes nothing, and the next swap asks again.
pub fn after_swap(root: &Path, name: &str) {
    after_swap_with(root, name, unix_now(), &start_child);
}

// [`after_swap`] at `now`, the child started by `start` (the tree, the branch's short name): its tip where one was started.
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

// `setsid <the gate's land program> backup-push <branch>` in `root`, its streams null, not waited for.
fn start_child(root: &Path, branch: &str) {
    let exe = std::env::current_exe().unwrap_or_default();
    start_from(&exe, &answering(&exe, LAND), root, branch);
}

// [`start_child`] for a process running as `exe`, in [`lasting`]'s tree. It starts only where `exe` is the gate or an area's program of
// it, so a test binary that swaps a ref starts nothing; and it starts `gate`, the program that has `backup-push`, since the swap may
// have been made by one that does not.
fn start_from(exe: &Path, gate: &Path, root: &Path, branch: &str) -> bool {
    if !is_gate(exe) {
        return false;
    }
    Command::new("setsid")
        .arg(gate)
        .args(["backup-push", branch])
        .current_dir(lasting(root))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

// The tree the child runs in: the clone's main working tree (`git worktree list`'s first), else `root`. A filing swaps the ref from a
// scratch tree it removes at its end, and a child started there would lose its working directory mid-push and fail.
fn lasting(root: &Path) -> PathBuf {
    git(root, &["worktree", "list", "--porcelain"])
        .ok()
        .filter(|(rc, _)| *rc == 0)
        .and_then(|(_, out)| {
            out.lines()
                .next()
                .and_then(|l| l.strip_prefix("worktree "))
                .map(PathBuf::from)
        })
        .filter(|tree| tree.is_dir())
        .unwrap_or_else(|| root.to_path_buf())
}

// The child's run for `branch` at `now` (unix seconds; `utc` the log line's stamp), as the file's opening comment tells it.
//
// # Errors
//
// git that could not be run, or the state or the log that could not be written.
pub fn push(root: &Path, branch: &str, now: u64, utc: &str) -> Result<Pushed, String> {
    push_with(root, branch, now, utc, &github_token, LOCK_WAIT_S)
}

// The project's push token, as `karo-gate github-token` prints it; empty where the tree has no secrets file.
fn github_token(root: &Path) -> String {
    karo_gate_ci::ci::config::load_secrets(root)
        .map(|s| s.github_pat.trim().to_owned())
        .unwrap_or_default()
}

// The `github-credentials` file the push may read as a credential store: the tree's own git directory's, else the clone's; a
// non-empty one only (`test -s`), its text never read.
fn credentials_file(root: &Path, common: &Path) -> Option<PathBuf> {
    let (rc, out) = git(root, &["rev-parse", "--absolute-git-dir"]).ok()?;
    let own = (rc == 0).then(|| PathBuf::from(out.trim()));
    own.into_iter()
        .chain(std::iter::once(common.to_path_buf()))
        .map(|d| d.join(CREDENTIALS))
        .find(|f| std::fs::metadata(f).is_ok_and(|m| m.is_file() && m.len() > 0))
}

// The push's environment. Never a terminal prompt, so a missing credential fails at once with its words rather than hanging on a tty;
// with a `token`, git's askpass answers from it, as in `scripts/sync-with-main.sh`.
// PROCESS: SECRET_NEVER_COMMITTED.token_through_environment
#[must_use]
pub fn push_env(root: &Path, token: &str) -> Vec<(String, String)> {
    let mut env = vec![("GIT_TERMINAL_PROMPT".to_owned(), "0".to_owned())];
    if !token.is_empty() {
        env.push((
            "GIT_ASKPASS".to_owned(),
            karo_os::kept_build::script(root, ASKPASS)
                .to_string_lossy()
                .into_owned(),
        ));
        env.push(("GITHUB_TOKEN".to_owned(), token.to_owned()));
    }
    env
}

// Why the push's git did not start.
#[expect(
    clippy::needless_pass_by_value,
    reason = "map_err hands the error over by value"
)]
fn spawn_failed(e: std::io::Error) -> String {
    format!("git: {e}")
}

// The `last` of a push not tried for want of a credential: what to give it.
pub const NO_CREDENTIAL: &str = "no GitHub credential - nothing pushed: fill [github] codebuild_pat in development-secrets.ini (the \
     clone's or its mirror's; `karo-gate github-token` prints it), or put a non-empty github-credentials in the clone's git directory";

// [`push`] with the token read by `token` (the tree), asked only where `origin` is https, and the lock waited for `wait` seconds.
//
// # Errors
//
// As [`push`].
pub fn push_with(
    root: &Path,
    branch: &str,
    now: u64,
    utc: &str,
    token: &dyn Fn(&Path) -> String,
    wait: f64,
) -> Result<Pushed, String> {
    let common = common(root)?;
    let Some(_held) = lock_within(&common, wait)? else {
        return Ok(Pushed::Busy);
    };
    let Some(commit) = due_as(root, branch, now, None)? else {
        return Ok(Pushed::NotDue);
    };
    let (rc, url) = git(root, &["remote", "get-url", "--push", "origin"])?;
    let https = rc == 0 && url.trim().starts_with("https://");
    let (token, store) = if https {
        (token(root), credentials_file(root, &common))
    } else {
        (String::new(), None)
    };
    let mut state = read_state(&common);
    state.insert(branch.to_owned(), json!({"at": now, "commit": commit}));
    if https && token.is_empty() && store.is_none() {
        write_state(&common, &state)?;
        let fields = json!({"branch": branch, "commit": commit, "ok": false, "seconds": 0.0, "last": NO_CREDENTIAL});
        write::append(&common, utc, "backup-push", &fields)?;
        return Ok(Pushed::NoCredential { commit });
    }
    let began = Instant::now();
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(root);
    if let Some(file) = &store {
        cmd.arg("-c").arg(format!(
            "credential.helper=store --file='{}'",
            file.display()
        ));
    }
    cmd.args(["push", "-q", "origin"])
        .arg(format!("{commit}:refs/heads/{branch}"))
        .envs(push_env(root, &token));
    let out = karo_os::spawn::output(&mut cmd).map_err(spawn_failed)?;
    let seconds = (began.elapsed().as_secs_f64() * 100.0).round() / 100.0;
    let ok = out.status.success();
    let out =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    write_state(&common, &state)?;
    let mut fields = json!({"branch": branch, "commit": commit, "ok": ok, "seconds": seconds});
    if !ok {
        fields["last"] = Value::from(cause_line(&out, &token));
    }
    write::append(&common, utc, "backup-push", &fields)?;
    Ok(Pushed::Tried {
        commit,
        ok,
        seconds,
    })
}

// The line of a failed push's output `out` that names its cause, for the log line's `last`. Git's last line is "error: failed to push
// some refs to ..." whatever the cause, so it cannot tell one failure from another. The first `! [rejected]` or `! [remote rejected]`
// line, else the first `fatal:` line, else the first `remote:` line with words after it, else the last non-empty line; a URL's
// `user:secret@` and the push's `token` are masked in it.
#[must_use]
pub fn cause_line(out: &str, token: &str) -> String {
    let lines: Vec<&str> = out
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let first = |pick: &dyn Fn(&str) -> bool| lines.iter().copied().find(|l| pick(l));
    let line = first(&|l| l.starts_with("! [rejected]") || l.starts_with("! [remote rejected]"))
        .or_else(|| first(&|l| l.starts_with("fatal:")))
        .or_else(|| {
            first(&|l| {
                l.strip_prefix("remote:")
                    .is_some_and(|r| !r.trim().is_empty())
            })
        })
        .or_else(|| lines.last().copied())
        .unwrap_or("");
    masked(line, token)
}

// `line` with every URL's `user:secret@` written `***@` and `token`, where one is given, written `***`.
fn masked(line: &str, token: &str) -> String {
    let mut text = if token.is_empty() {
        line.to_owned()
    } else {
        line.replace(token, "***")
    };
    let mut from = 0;
    while let Some(at) = text[from..].find("://").map(|i| from + i + 3) {
        let host_end = text[at..]
            .find(|c: char| c.is_whitespace() || c == '/' || c == '\'' || c == '"')
            .map_or(text.len(), |i| at + i);
        if let Some(i) = text[at..host_end].rfind('@') {
            text.replace_range(at..at + i, "***");
        }
        from = at;
    }
    text
}

// `karo-gate backup-push <staging|develop>`, the detached child, from any tree of the clone.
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
            "usage: karo-gate backup-push <staging|develop>\n".into(),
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
    said(
        branch,
        push(
            cwd,
            branch,
            unix_now(),
            &karo_os::iso::utc(unix_now()).replace('Z', "+00:00"),
        ),
    )
}

// What `karo-gate backup-push <branch>` says of its run `got`.
fn said(branch: &str, got: Result<Pushed, String>) -> Reply {
    let reply = |stdout: String, stderr: String, code| Reply {
        stdout,
        stderr,
        code,
    };
    match got {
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
        Ok(Pushed::NoCredential { commit }) => reply(
            format!(
                "backup-push: {branch} {} NOT pushed: {NO_CREDENTIAL}\n",
                super::branches::short(&commit)
            ),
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

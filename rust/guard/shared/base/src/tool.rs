// Asking a tool the guards consult (plan T006 decision (a)): a program run in a directory, its stdin given, its exit code and its
// stdout and stderr kept - the shell's `$(...)`, which strips the trailing newlines, and its `$?`. A program that cannot start
// answers -1 with nothing, as a guard's `2>/dev/null || true` did; `ask_started` says why it could not (451 T268).

use std::fs::File;
use std::io::{Read, Write};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

// What a tool answered.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Said {
    pub code: i32,
    pub out: String,
    pub err: String,
}

impl Said {
    // Its exit was 0.
    #[must_use]
    pub fn ok(&self) -> bool {
        self.code == 0
    }

    // The gate launcher had no binary to run for a hook's query and built none ([`UNBUILT`]): the guard asking skips its check.
    #[must_use]
    pub fn unbuilt(&self) -> bool {
        self.code == UNBUILT
    }
}

// The exit of `scripts/gates/l7r-gate.sh` for a hook's query (`L7R_GATE_HOOK`) with no binary of its own and no kept good build
// matching its sources: it compiled nothing, started one detached build where no compile ran, and answered at once (489 T01).
// PROCESS: NONE (a code the launcher and its askers agree on, EX_TEMPFAIL's number, no rule's setting)
pub const UNBUILT: i32 = 75;

// A HOOK'S GATE QUERY NEVER COMPILES (489 T01; the GM 2026-12-17: "skip the hook if it's not compiled while then checking to see if
// a compile is in process, and then if it's not, then we can kick one off"): every gate asker here is a guard's, run inside a hook,
// so each runs the binary there is, stale or not (`L7R_GATE_STALE_OK`, `L7R_GATE_NO_BUILD`, 477 T180's), and with none answers
// [`UNBUILT`] (`L7R_GATE_HOOK`), the launcher starting one detached build. WHY: in a fresh container a PreToolUse hook on an Agent
// dispatch ran from 18:27:57Z to its cancel at 18:33:50Z (2026-12-17), compiling /diagram's `l7r-gate` in the foreground for
// `review_round_hooks`' and `check_bundle_hooks`' queries through [`ask_gate`], which built a missing or stale gate.
fn hook_query(bash: &mut Command) {
    bash.env("L7R_GATE_STALE_OK", "1")
        .env("L7R_GATE_NO_BUILD", "1")
        .env("L7R_GATE_HOOK", "1");
}

// `program`, as every asker here starts it: with `GIT_OPTIONAL_LOCKS=0`, so that a `git status` a guard asks - and one the script
// or gate it asks runs in turn - only READS the index. WHY (451 T304): `git status` takes `<git dir>/index.lock` for as long as it
// refreshes the index, to write the refreshed stat data back, and a `git add` or `git commit` that meets the lock dies ("Unable
// to create ... index.lock: File exists"). The guards ask `git -C <the session clone> status --porcelain` from every agent's calls
// (`clone_sync_hooks`' `dirty`, on each Bash call naming `make`), so three builders' hooks met the session's own commits three
// times on 2026-11-26; in a clone of this repository, three loops of that status beside 200 rounds of add and commit refused 190
// of them, and 0 with the variable. A lock a command NEEDS (an add, a commit, a merge) is still taken: the variable names only
// the optional ones. NOT covered: `git diff` against the work tree, which in git 2.53 writes its refresh back whatever the
// variable says, where a file's stat data is stale and its content unchanged (142 of 200 rounds refused with it, 154 without),
// and `git add --dry-run`, which takes the lock on every call and dies where it is held: those reads go through
// [`ask_git_private`] (451 T446). The guards' direct `Command::new("git")` calls refresh no index (`rev-parse`, `for-each-ref`, a
// tree-to-tree diff).
fn command(program: &str) -> Command {
    let mut asked = Command::new(program);
    asked.env("GIT_OPTIONAL_LOCKS", "0");
    asked
}

// Run `program args` in `dir`, `stdin` written to it.
#[must_use]
pub fn ask(dir: &Path, program: &str, args: &[&str], stdin: &str) -> Said {
    ask_started(dir, program, args, stdin).unwrap_or(Said {
        code: -1,
        ..Said::default()
    })
}

// `git -C <repo> <args>` run from `dir` on a private copy of the repository's index (`GIT_INDEX_FILE`), so the read takes no
// `index.lock` of the tree's own and leaves its index as it was; the answer is the plain call's. WHY (451 T446): a work-tree
// `git diff` writes its refresh back whatever `GIT_OPTIONAL_LOCKS` says where a file's stat data is stale, and `git add
// --dry-run` takes the lock on every call and dies where another holds it (measured 2026-11-27 in a scratch repository: both
// wrote or refused, `diff.autoRefreshIndex=false`, `diff-index` and `diff-files` each listed the stale file, and the copy's
// answers matched the plain ones for a stale, a modified, a staged, a deleted and an untracked file in a linked worktree). The
// copy keeps the index's mtime, which git's racy-entry test reads. Where no index can be copied (none yet, no repository) the
// plain call answers: there is then no lock of the tree's for it to meet. A copy of the session clone's 3.7 MB index cost
// 8.5 ms (20 copies, 2026-11-27).
#[must_use]
pub fn ask_git_private(dir: &Path, repo: &str, args: &[&str]) -> Said {
    let index = ask(
        dir,
        "git",
        &[
            "-C",
            repo,
            "rev-parse",
            "--path-format=absolute",
            "--git-path",
            "index",
        ],
        "",
    )
    .out;
    let scratch = crate::tempdir::TempDir::new("private-index");
    let copy = scratch.path().join("index");
    let mut all = vec!["-C", repo];
    all.extend_from_slice(args);
    let mut git = command("git");
    if copied(Path::new(&index), &copy) {
        git.env("GIT_INDEX_FILE", &copy);
    }
    asked(git, dir, &all, "").unwrap_or(Said {
        code: -1,
        ..Said::default()
    })
}

// `from` copied to `to` with its mtime kept; false where any step failed.
fn copied(from: &Path, to: &Path) -> bool {
    let kept = std::fs::metadata(from).and_then(|m| m.modified());
    kept.and_then(|t| {
        std::fs::copy(from, to)?;
        File::options().write(true).open(to)?.set_modified(t)
    })
    .is_ok()
}

// [`ask`], for a caller that tells a program that could not START from one that ran and failed (451 T268): `ask` answers both -1
// with nothing, so the clone-sync notice of a sync script the kernel refused to run ("Text file busy", T263) ended `FAILED: ` with
// no reason after it. A code of -1 with no output is not the test for it: a program a signal killed answers the same.
//
// # Errors
//
// The program could not be started: what the spawn said (a missing file, one not executable, one open for writing).
pub fn ask_started(dir: &Path, program: &str, args: &[&str], stdin: &str) -> std::io::Result<Said> {
    asked(command(program), dir, args, stdin)
}

thread_local! {
    // The gate launcher whose call in this process exited 0, and the binary it runs (451 T494).
    static GATE_FRESH: std::cell::RefCell<Option<(std::path::PathBuf, std::path::PathBuf)>> = const { std::cell::RefCell::new(None) };
}

// `bash <script> <args>`: a tree's gate launcher (`scripts/gates/l7r-gate.sh`) run by `bash`, not by its `#!/usr/bin/env bash`,
// whose `env` start cost 2.5 ms a call (451 T494, as 451 T456 took it out of `l7r-hook`). AND ITS SOURCE WALK ONCE A PROCESS: the
// launcher's `stale()` find over `rust/gate` and `rust/guard` (1,859 paths, 17.5 ms a call in T388's sandbox) runs before every
// call. A call of a plain subcommand that exited 0 means the launcher ran its binary, so that binary was fresh then or was built:
// its every failure to build exits 1 before the `exec`, and a stale binary it runs anyway (`L7R_GATE_STALE_OK`, an
// `L7R_GATE_FRESH` already exported) runs for the later call too, under the same environment. So a later call through the same
// launcher in this process passes `L7R_GATE_FRESH=<that binary>` (449 T205's seam), which the launcher honors only where it names
// its own binary and that binary is executable - a binary named wrongly here walks as before. The first call always walks. Not a
// kept stamp (`l7r-guard.sh`'s 451 T439 note says why none can stand for a walk): the proof lasts one hook process, tens of ms, so
// a source edited inside that window is missed by the later call as it would be by a call started that much earlier. A variant
// (`rust`, `browser`, `embed`, `mode-a`, `hamlet`) runs another binary from other sources and is neither proof nor proved.
// A HOOK'S QUERY (489 T01, [`hook_query`]): it builds nothing, so the binary a 0 proved ran may be stale, and the later call that
// skips the walk runs the same binary the walk would have let it run.
#[must_use]
pub fn ask_gate(dir: &Path, script: &Path, args: &[&str], stdin: &str) -> Said {
    gate_asked(script, args, |bash, all| {
        asked(bash, dir, all, stdin).unwrap_or(Said {
            code: -1,
            ..Said::default()
        })
    })
}

// [`ask_gate`] for a hook's state query (`own-make`, `lock held`), which runs the binary there is, stale or not, and never builds
// one (`L7R_GATE_STALE_OK`, `L7R_GATE_NO_BUILD`): with none it answers [`UNBUILT`] at once (489 T01, [`hook_query`]: 1 before, and
// no build started). WHY (477 T180): the prompt's `lock held` query of the
// coordinator's launcher, its `l7r-gate` stale after develop moved, rebuilt it in the foreground behind a build slot every builder
// held, and the `UserPromptSubmit` hook ran past its 60 s timeout (2026-12-08 12:43:58Z and 12:44:58Z, each killed at 60.0 s, the
// coordinator's gate rebuilt only at 12:47:09Z). A stale binary answers these queries as well as a fresh one. Its call proves no
// freshness (`GATE_FRESH`): the binary it ran may be stale.
// GUARD_EDIT_OK: 477 T180 - adding an operation: a hook's gate query that never builds, nothing loosened
#[must_use]
pub fn ask_gate_built(dir: &Path, script: &Path, args: &[&str]) -> Said {
    let mut bash = command("bash");
    hook_query(&mut bash);
    let s = script.to_string_lossy();
    let all: Vec<&str> = std::iter::once(s.as_ref())
        .chain(args.iter().copied())
        .collect();
    asked(bash, dir, &all, "").unwrap_or(Said {
        code: -1,
        ..Said::default()
    })
}

// [`ask_gate`] with no stdin and a limit, as [`ask_within`] asks a program (451 T500: the gate-write guard's tree check). A call
// killed at its limit answers -1 and proves nothing.
#[must_use]
pub fn ask_gate_within(dir: &Path, script: &Path, args: &[&str], limit: Duration) -> Said {
    gate_asked(script, args, |bash, all| said_within(bash, dir, all, limit))
}

// The gate launcher's call made by `run` (the `bash` command and its arguments), its freshness proof passed and kept as
// [`ask_gate`] says.
fn gate_asked(script: &Path, args: &[&str], run: impl FnOnce(Command, &[&str]) -> Said) -> Said {
    let plain = !matches!(
        args.first().copied(),
        Some("rust" | "browser" | "embed" | "mode-a" | "hamlet")
    );
    let mut bash = command("bash");
    hook_query(&mut bash);
    let exported = !crate::env::opt("L7R_GATE_FRESH")
        .unwrap_or_default()
        .is_empty();
    let known = GATE_FRESH.with(|f| f.borrow().clone());
    if let Some((_, bin)) = known.filter(|(s, _)| plain && !exported && s == script) {
        bash.env("L7R_GATE_FRESH", bin);
    }
    let s = script.to_string_lossy();
    let all: Vec<&str> = std::iter::once(s.as_ref())
        .chain(args.iter().copied())
        .collect();
    let said = run(bash, &all);
    if let Some(bin) = gate_binary(script).filter(|_| plain && said.ok()) {
        GATE_FRESH.with(|f| *f.borrow_mut() = Some((script.to_path_buf(), bin)));
    }
    said
}

// The binary `script`, a tree's `scripts/gates/l7r-gate.sh` named by its absolute path, runs for a plain subcommand, as the launcher
// names it: `${L7R_GATE_TARGET:-<the account's home in /etc/passwd>/.cache/l7r-cargo-target/<the tree's name>}/tool/l7r-gate`.
fn gate_binary(script: &Path) -> Option<std::path::PathBuf> {
    gate_binary_in(script, crate::env::opt("L7R_GATE_TARGET"))
}

// [`gate_binary`] with `L7R_GATE_TARGET` as its caller's environment holds it (477 T174, review f388: the step-back's read of the
// judged tree's own build, a test's target its own).
#[must_use]
pub fn gate_binary_in(script: &Path, target: Option<String>) -> Option<std::path::PathBuf> {
    let tree = script
        .parent()?
        .parent()?
        .parent()
        .filter(|_| script.is_absolute())?;
    let target = match target.filter(|t| !t.is_empty()) {
        Some(t) => std::path::PathBuf::from(t),
        None => account_home()?
            .join(".cache/l7r-cargo-target")
            .join(tree.file_name()?),
    };
    Some(target.join("tool/l7r-gate"))
}

// The account's home as `/etc/passwd` holds it for this process's user, which the launcher reads in place of `HOME` (a fixture may
// set that).
fn account_home() -> Option<std::path::PathBuf> {
    use std::os::unix::fs::MetadataExt;
    let uid = std::fs::metadata("/proc/self").ok()?.uid().to_string();
    let passwd = std::fs::read_to_string("/etc/passwd").ok()?;
    let row = passwd
        .lines()
        .map(|l| l.split(':').collect::<Vec<_>>())
        .find(|f| f.get(2) == Some(&uid.as_str()))?;
    row.get(5).map(std::path::PathBuf::from)
}

// What a test's thread answers in place of a program (491 T58): `git` from the repositories it holds in memory
// ([`crate::testkit::git`]), a launcher it stands in for ([`crate::testkit::launcher`]). None for any other, which is started.
#[cfg(any(test, feature = "test-env"))]
fn in_memory(program: &Command, dir: &Path, args: &[&str]) -> Option<Said> {
    match program.get_program().to_str()? {
        "git" => crate::testkit::git::answer(dir, args),
        "bash" => crate::testkit::launched(args),
        _ => None,
    }
}

// [`ask_started`] for a command already made, its environment set; its start retried where it failed for a passing reason
// ([`crate::spawn`], 462 T647: under T638's shim failing every 300th git start, 8 of 8 runs of this crate's tests went red, the
// fixtures' `ask(.., "git", ["init"])` among them, observed 2026-12-02).
fn asked(mut program: Command, dir: &Path, args: &[&str], stdin: &str) -> std::io::Result<Said> {
    #[cfg(any(test, feature = "test-env"))]
    if let Some(said) = in_memory(&program, dir, args) {
        return Ok(said);
    }
    let mut child = crate::spawn::spawn(
        program
            .args(args)
            .current_dir(dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped()),
    )?;
    if let Some(mut pipe) = child.stdin.take() {
        let _ = pipe.write_all(stdin.as_bytes());
    }
    let text = |b: &[u8]| String::from_utf8_lossy(b).trim_end_matches('\n').to_owned();
    Ok(child.wait_with_output().map_or(
        Said {
            code: -1,
            ..Said::default()
        },
        |done| Said {
            code: done.status.code().unwrap_or(-1),
            out: text(&done.stdout),
            err: text(&done.stderr),
        },
    ))
}

// Whether `program args`, run quiet in `dir`, exits 0 within `limit` - `timeout <limit> program args >/dev/null 2>&1`, its own
// process group sent TERM at the limit as `timeout` sends it, without `timeout`'s own start (106 ms a call against 1 ms, measured
// 2026-11-08 on `sh -c 'exit 1'`, five runs each; T013).
#[must_use]
pub fn within(dir: &Path, program: &str, args: &[&str], limit: Duration) -> bool {
    let Ok(mut child) = crate::spawn::spawn(
        command(program)
            .args(args)
            .current_dir(dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0),
    ) else {
        return false;
    };
    let start = Instant::now();
    loop {
        if let Ok(Some(done)) = child.try_wait() {
            return done.success();
        }
        if start.elapsed() >= limit {
            // the group it leads, by kill(2): no `kill` program to fail at the process limit, never group 0 or 1 (468 T190)
            crate::signal::send(
                crate::signal::Target::Group(child.id()),
                crate::signal::SIGTERM,
            );
            let _ = child.wait();
            return false;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

// [`ask`] with no stdin and a limit, past which the program is killed and what it said so far is its answer, its code -1
// (`subprocess.run(timeout=)`'s use here, without coreutils `timeout`'s 100 ms a call, measured in T013).
#[must_use]
pub fn ask_within(dir: &Path, program: &str, args: &[&str], limit: Duration) -> Said {
    said_within(command(program), dir, args, limit)
}

// [`ask_within`] for a command already made, its environment set.
fn said_within(mut program: Command, dir: &Path, args: &[&str], limit: Duration) -> Said {
    #[cfg(any(test, feature = "test-env"))]
    if let Some(said) = in_memory(&program, dir, args) {
        return said;
    }
    let Ok(mut child) = crate::spawn::spawn(
        program
            .args(args)
            .current_dir(dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped()),
    ) else {
        return Said {
            code: -1,
            ..Said::default()
        };
    };
    let out = collect(child.stdout.take());
    let err = collect(child.stderr.take());
    let start = Instant::now();
    let code = loop {
        if let Ok(Some(done)) = child.try_wait() {
            break done.code().unwrap_or(-1);
        }
        if start.elapsed() >= limit {
            let _ = child.kill();
            let _ = child.wait();
            break -1;
        }
        std::thread::sleep(Duration::from_millis(1));
    };
    Said {
        code,
        out: out.join().unwrap_or_default(),
        err: err.join().unwrap_or_default(),
    }
}

// A pipe read to its end on a thread of its own, so that a full pipe cannot stall the wait on its writer.
fn collect<P: Read + Send + 'static>(pipe: Option<P>) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut out = Vec::new();
        if let Some(mut p) = pipe {
            let _ = p.read_to_end(&mut out);
        }
        String::from_utf8_lossy(&out)
            .trim_end_matches('\n')
            .to_owned()
    })
}

// `flock <mode> 0` on an open file handed over as stdin: the lock belongs to that open file, which the caller holds, as a shell's
// fd 9 did (`File::try_lock` is past this toolchain, T014 decision (b)). False both where another holds it and where no `flock` could
// be started: [`flock_within`] tells the two apart.
#[must_use]
pub fn flock(lock: &File, mode: &str) -> bool {
    taken("flock", lock, mode).unwrap_or(false)
}

// `program <mode> 0` on `lock`: whether it was taken (`flock(1)` exits 1 where another holds it), or the error where no answer came -
// the descriptor not cloned or the child not started (EAGAIN, EMFILE under load: 464 T26, behind T22's check-40 Busy), or the child
// ending by a signal or a code other than 0 or 1 (`flock(1)`'s usage and OS errors).
// Its start goes through the retried spawn ([`crate::spawn`], 462 T649): a start that failed for a passing reason is made again
// before it is the error.
fn taken(program: &str, lock: &File, mode: &str) -> std::io::Result<bool> {
    let mut cmd = Command::new(program);
    cmd.args([mode, "0"])
        .stdin(lock.try_clone()?)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // GUARD_EDIT_OK: feature 491 T36 - a test's answer in the child's place, none in any other run
    let status = match crate::spawn::answered(&cmd, "") {
        Some(given) => given.status,
        None => crate::spawn::spawn(&mut cmd)?.wait()?,
    };
    match status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(std::io::Error::other(format!("{program} {mode}: {status}"))),
    }
}

// `flock` on the lock file at `path`, waited for a second at a time so a hung holder is a refusal rather than a hang: the open file holding it
// (the lock lasts as long as it does), or none when `timeout` seconds passed first. Its directory is made, the file opened `0o644`, as
// `claim-feature.py`'s, `reserve-prefix.py`'s and `sources.py`'s locks did; moved here from the gate's `core::record::repo` by feature
// 449 T145, so the attempts log the blocked-fetch guard writes in process takes the same lock (one copy, FR-003).
//
// # Errors
//
// The directory cannot be made or the file opened: what the Python's `mkdir` or `os.open` raised; or, at the deadline, no `flock`
// could be asked (not started, or no answer of taken or held: 464 T26) - never read as the lock held.
pub fn flock_within(path: &Path, timeout: f64) -> std::io::Result<Option<File>> {
    within_by("flock", path, timeout)
}

// [`flock_within`] by `program`, so a test can name one that cannot be started.
fn within_by(program: &str, path: &Path, timeout: f64) -> std::io::Result<Option<File>> {
    use std::os::unix::fs::OpenOptionsExt as _;
    use std::time::Instant;
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o644)
        .open(path)?;
    // `time.monotonic() + timeout`: a negative timeout a deadline already passed; NaN, or one past what an `Instant` holds (infinity), a
    // deadline the Python's comparison never reached
    let deadline = if timeout.is_nan() {
        None
    } else {
        Duration::try_from_secs_f64(timeout.max(0.0))
            .ok()
            .and_then(|d| Instant::now().checked_add(d))
    };
    // a child that could not be started is asked again to the deadline (a load spike passes), then is the error, never a lock held
    // GUARD_EDIT_OK: feature 502 T38 - the wait stands in `flock --timeout`, a second at most each, where it asked `-n` every 20 ms: the
    // lane's look at its processes (`lane_batch/src/lock_wait.rs`) sees a wait that stands, and met such a poll by chance alone
    let mut mode = "-n".to_owned();
    loop {
        let got = taken(program, &file, &mode);
        if matches!(got, Ok(true)) {
            break;
        }
        let left = deadline.map_or(1.0, |d| (d - Instant::now()).as_secs_f64().min(1.0));
        if left <= 0.0 {
            return got.map(|_| None);
        }
        if got.is_ok() {
            mode = format!("--timeout={left:.3}");
        } else {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    Ok(Some(file))
}

// `file`'s mtime moved to 2001 with its content kept, so the index's stat data for it goes stale: the case in which a work-tree
// `git diff` writes its refresh back (451 T446's fixtures).
//
// # Panics
//
// Where `file` cannot be opened or its mtime set: the fixture would prove nothing.
#[cfg(any(test, feature = "test-env"))]
pub fn stale(file: &Path) {
    let old = std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    let set = File::options()
        .write(true)
        .open(file)
        .and_then(|f| f.set_modified(old));
    assert!(set.is_ok(), "{} could not be made stale", file.display());
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::path::Path;
    use std::process::Command;
    use std::time::Duration;

    use super::{
        ask, ask_gate, ask_gate_built, ask_gate_within, ask_git_private, ask_started, ask_within,
        flock, flock_within, gate_binary, stale, within, within_by, UNBUILT,
    };

    #[test]
    fn a_flock_that_cannot_be_started_is_an_error_not_a_lock_held() {
        let dir = crate::tempdir::TempDir::new("tool-flock-unstarted");
        let lock = dir.path().join("sub/lock");
        // no such program: the spawn fails as EAGAIN or EMFILE would, and no one holds the lock
        let got = within_by("/nonexistent/t26-no-flock", &lock, 0.0);
        assert!(got.is_err(), "read as held: {got:?}");
        // the same within a wait: polled to the deadline, then the error, not a timeout
        assert!(within_by("/nonexistent/t26-no-flock", &lock, 0.05).is_err());
        // a lock really held is still none, and a free one taken
        let held = within_by("flock", &lock, 0.0).unwrap().unwrap();
        assert!(within_by("flock", &lock, 0.0).unwrap().is_none());
        // let go by `flock -u`, not by the drop alone: a copy of the descriptor in a child another test's thread forked before its
        // exec keeps the lock a moment past the drop, so a zero-wait take read it held (18 of 48 whole-crate runs, 8 at once)
        let unlocked = Command::new("flock")
            .args(["-u", "0"])
            .stdin(held.try_clone().unwrap())
            .status();
        assert!(unlocked.is_ok_and(|s| s.success()));
        drop(held);
        assert!(within_by("flock", &lock, 0.0).unwrap().is_some());
        // a child that answers neither taken (0) nor held (1) - `expr -n 0` exits 2 - is the error too
        assert!(within_by("expr", &lock, 0.0).is_err());
    }

    // 502 T38: a wait stands in one `flock` a second at a time, after a first ask that waits for nothing: a poll's child was gone at
    // almost every look of the lane's watch. It ends at its deadline where the lock stays held, and takes one let go meanwhile.
    #[test]
    fn a_wait_for_a_held_lock_stands_in_flock_and_takes_it_once_let_go() {
        let dir = crate::tempdir::TempDir::new("tool-flock-stands");
        let (lock, asks) = (dir.path().join("lock"), dir.path().join("asks"));
        let by = dir.path().join("flock-said");
        let log = asks.display();
        let text = format!("#!/bin/sh\nprintf '%s\\n' \"$1\" >> '{log}'\nexec flock \"$@\"\n");
        crate::testkit::write_executable(&by, &text);
        let held = within_by("flock", &lock, 0.0).unwrap().unwrap();
        assert!(within_by(&by.to_string_lossy(), &lock, 0.3)
            .unwrap()
            .is_none());
        let said = std::fs::read_to_string(&asks).unwrap();
        let said: Vec<&str> = said.lines().collect();
        assert_eq!(said[0], "-n");
        assert!(said[1].starts_with("--timeout=0."), "{said:?}");
        // a poll every 20 ms would have asked some fifteen times
        assert!(said.len() < 8, "{said:?}");
        let free = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            assert!(flock(&held, "-u"));
        });
        assert!(within_by("flock", &lock, 30.0).unwrap().is_some());
        free.join().unwrap();
    }

    #[test]
    fn a_git_read_on_a_private_index_leaves_the_index_and_meets_no_lock() {
        let dir = crate::tempdir::TempDir::new("tool-private-index");
        let repo = dir.path();
        let at = repo.to_string_lossy();
        let index = || std::fs::read(repo.join(".git/index")).unwrap();
        let git = |args: &[&str]| ask(repo, "git", args, "");
        assert!(git(&["init", "-q"]).ok());
        std::fs::write(repo.join("a"), "a\n").unwrap();
        // no index yet: the plain call answers
        assert_eq!(
            ask_git_private(repo, &at, &["status", "--porcelain"]).out,
            "?? a"
        );
        std::fs::write(repo.join("b"), "b\n").unwrap();
        assert!(git(&["add", "a", "b"]).ok());
        std::fs::write(repo.join("b"), "b2\n").unwrap();
        stale(&repo.join("a"));
        let before = index();
        let dry = ["add", "--dry-run", "--ignore-missing", "."];
        std::fs::write(repo.join(".git/index.lock"), "").unwrap();
        assert_eq!(git(&dry).code, 128);
        assert_eq!(ask_git_private(repo, &at, &dry).out, "add 'b'");
        std::fs::remove_file(repo.join(".git/index.lock")).unwrap();
        assert_eq!(
            ask_git_private(repo, &at, &["diff", "--name-only"]).out,
            "b"
        );
        assert!(index() == before, "a private read rewrote the index");
        // the fixture does go stale: the plain diff rewrites this index
        assert_eq!(git(&["diff", "--name-only"]).out, "b");
        assert!(index() != before, "the fixture's index was never stale");
        assert_ne!(
            ask_git_private(Path::new("/"), "/no/such/repo", &["status"]).code,
            0
        );
    }

    // RED FIRST (451 T304): with a bare `Command::new`, each asker's `git status` rewrites the index it refreshed - under
    // `index.lock`, which a commit beside it dies on. The file is rewritten with its own content and another mtime, so the index's
    // stat data for it is stale and a status that may lock writes it back.
    #[test]
    fn a_git_asked_takes_no_optional_lock_so_a_status_leaves_the_index_as_it_was() {
        let dir = crate::tempdir::TempDir::new("tool-optional-locks");
        let repo = dir.path();
        let limit = Duration::from_secs(30);
        let index = || std::fs::read(repo.join(".git/index")).unwrap();
        assert!(ask(repo, "git", &["init", "-q"], "").ok());
        std::fs::write(repo.join("a"), "a\n").unwrap();
        assert!(ask(repo, "git", &["add", "a"], "").ok());
        let before = index();
        let old = std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
        std::fs::File::options()
            .write(true)
            .open(repo.join("a"))
            .unwrap()
            .set_modified(old)
            .unwrap();
        let status = ["status", "--porcelain"];
        assert_eq!(ask(repo, "git", &status, "").out, "A  a");
        assert_eq!(ask_within(repo, "git", &status, limit).out, "A  a");
        assert!(within(repo, "git", &status, limit));
        assert!(index() == before, "a status asked here rewrote the index");
        // the fixture does go stale: a status that may lock rewrites this index
        let bare = crate::spawn::output(
            std::process::Command::new("git")
                .args(status)
                .current_dir(repo)
                .env_remove("GIT_OPTIONAL_LOCKS"),
        )
        .unwrap();
        assert!(bare.status.success());
        assert!(index() != before, "the fixture's index was never stale");
    }

    #[test]
    fn a_tool_asked_within_a_limit_answers_or_is_killed() {
        let limit = Duration::from_secs(5);
        let said = ask_within(
            Path::new("/"),
            "sh",
            &["-c", "echo out; echo err >&2; exit 3"],
            limit,
        );
        assert_eq!(
            (said.code, said.out.as_str(), said.err.as_str()),
            (3, "out", "err")
        );
        assert_eq!(
            ask_within(Path::new("/"), "/no/such/program", &[], limit).code,
            -1
        );
        assert_eq!(
            ask_within(Path::new("/"), "sleep", &["5"], Duration::from_millis(5)).code,
            -1
        );
    }

    #[test]
    fn a_quiet_tool_is_given_its_limit_and_no_more() {
        let limit = Duration::from_secs(5);
        assert!(within(Path::new("/"), "true", &[], limit));
        assert!(!within(Path::new("/"), "false", &[], limit));
        assert!(!within(Path::new("/"), "/no/such/program", &[], limit));
        assert!(!within(
            Path::new("/"),
            "sleep",
            &["5"],
            Duration::from_millis(20)
        ));
    }

    #[test]
    fn a_tool_answers_its_code_and_output_and_one_that_cannot_start_answers_nothing() {
        let said = ask(
            Path::new("/"),
            "sh",
            &["-c", "cat; echo err >&2; exit 3"],
            "in\n\n",
        );
        assert_eq!(
            (said.code, said.out.as_str(), said.err.as_str(), said.ok()),
            (3, "in", "err", false)
        );
        assert!(ask(Path::new("/"), "true", &[], "").ok());
        assert_eq!(ask(Path::new("/"), "/no/such/program", &[], "").code, -1);
    }

    #[test]
    fn a_tool_that_cannot_start_says_why_and_one_that_ran_answers_as_asked() {
        let why = ask_started(Path::new("/"), "/no/such/program", &[], "").unwrap_err();
        assert_eq!(why.to_string(), "No such file or directory (os error 2)");
        // not executable: the refusal is the exec's, as "Text file busy" is
        assert_eq!(
            ask_started(Path::new("/"), "/etc/hostname", &[], "")
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::PermissionDenied
        );
        let ran = ask_started(Path::new("/"), "sh", &["-c", "cat; exit 3"], "in").unwrap();
        assert_eq!((ran.code, ran.out.as_str()), (3, "in"));
    }

    // A tree's gate launcher stub at `<d>/<tree>/scripts/gates/l7r-gate.sh` saying the `L7R_GATE_FRESH` it was given and its
    // first word, and failing on `fail`; not executable, as `bash` needs it not to be.
    fn stub_gate(d: &Path, tree: &str) -> std::path::PathBuf {
        let script = d.join(tree).join("scripts/gates/l7r-gate.sh");
        std::fs::create_dir_all(script.parent().unwrap()).unwrap();
        std::fs::write(
            &script,
            "echo \"fresh=${L7R_GATE_FRESH:-} $1\"; [ \"$1\" != fail ]\n",
        )
        .unwrap();
        script
    }

    // 451 T494: the launcher is run by bash, and after a plain call through it exits 0 the later calls in this process are told
    // its binary is fresh; a variant, another launcher, a failed call and an exported `L7R_GATE_FRESH` are not.
    #[test]
    fn a_gate_call_after_one_that_exited_0_skips_the_launcher_s_walk() {
        let d = crate::tempdir::TempDir::new("ask-gate");
        let (a, b) = (stub_gate(d.path(), "a"), stub_gate(d.path(), "b"));
        crate::env::set("L7R_GATE_TARGET", "/t");
        let base = std::env::var("L7R_GATE_FRESH").unwrap_or_default();
        let said = |s: &Path, w: &str| ask_gate(d.path(), s, &[w, "x"], "").out;
        assert_eq!(said(&b, "fail"), format!("fresh={base} fail"));
        assert_eq!(said(&b, "plan"), format!("fresh={base} plan"));
        assert_eq!(said(&b, "plan"), "fresh=/t/tool/l7r-gate plan");
        assert_eq!(said(&b, "rust"), format!("fresh={base} rust"));
        assert_eq!(said(&b, "fail"), "fresh=/t/tool/l7r-gate fail");
        assert_eq!(said(&a, "plan"), format!("fresh={base} plan"));
        assert_eq!(said(&a, "plan"), "fresh=/t/tool/l7r-gate plan");
        assert_eq!(said(&b, "plan"), format!("fresh={base} plan"));
        crate::env::set("L7R_GATE_FRESH", "/elsewhere");
        assert_eq!(said(&b, "plan"), format!("fresh={base} plan"));
        crate::env::unset("L7R_GATE_FRESH");
        assert_eq!(
            ask_gate(d.path(), Path::new("/no/such.sh"), &["plan"], "").code,
            127
        );
    }

    // 451 T500: the bounded asker runs the launcher by bash and shares the same proof both ways; a call killed at its limit
    // answers -1, a script that cannot start 127.
    #[test]
    fn a_bounded_gate_call_shares_the_walk_and_stops_at_its_limit() {
        let d = crate::tempdir::TempDir::new("ask-gate-within");
        let a = stub_gate(d.path(), "a");
        std::fs::write(
            &a,
            "[ \"$1\" = sleep ] && exec sleep 5; echo \"fresh=${L7R_GATE_FRESH:-} $1\"\n",
        )
        .unwrap();
        crate::env::set("L7R_GATE_TARGET", "/t");
        let base = std::env::var("L7R_GATE_FRESH").unwrap_or_default();
        let limit = Duration::from_secs(5);
        let within = |w: &str, l: Duration| ask_gate_within(d.path(), &a, &[w], l);
        let slept = within("sleep", Duration::from_millis(100));
        assert_eq!((slept.code, slept.out.as_str()), (-1, ""));
        assert_eq!(within("plan", limit).out, format!("fresh={base} plan"));
        assert_eq!(within("plan", limit).out, "fresh=/t/tool/l7r-gate plan");
        assert_eq!(
            ask_gate(d.path(), &a, &["plan"], "").out,
            "fresh=/t/tool/l7r-gate plan"
        );
        assert_eq!(
            ask_gate_within(d.path(), Path::new("/no/such.sh"), &["plan"], limit).code,
            127
        );
    }

    // The binary named is the launcher's: its `L7R_GATE_PRINT_FRESH` answer under a target, its own text for the default target, and
    // none for a launcher named by a relative path (the launcher resolves that, and a name it would not give is never wrong, only
    // slower).
    #[test]
    fn the_gate_binary_named_is_the_one_the_launcher_runs() {
        let d = crate::tempdir::TempDir::new("gate-binary");
        let launcher = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../scripts/gates/l7r-gate.sh")
            .canonicalize()
            .unwrap();
        let bin = d.path().join("tool/l7r-gate");
        std::fs::create_dir_all(bin.parent().unwrap()).unwrap();
        std::fs::write(&bin, "").unwrap();
        let later = std::time::SystemTime::now() + Duration::from_secs(86_400);
        File::options()
            .write(true)
            .open(&bin)
            .unwrap()
            .set_modified(later)
            .unwrap();
        std::fs::set_permissions(&bin, std::os::unix::fs::PermissionsExt::from_mode(0o755))
            .unwrap();
        crate::env::set("L7R_GATE_TARGET", d.path());
        let printed = Command::new("bash")
            .arg(&launcher)
            .env("L7R_GATE_TARGET", d.path())
            .env("L7R_GATE_PRINT_FRESH", "1")
            .env("L7R_GATE_CARGO", "/bin/false")
            .env_remove("L7R_GATE_FRESH")
            .output()
            .unwrap();
        let printed = String::from_utf8_lossy(&printed.stdout).trim().to_owned();
        assert_eq!(
            gate_binary(&launcher),
            Some(std::path::PathBuf::from(printed))
        );
        crate::env::unset("L7R_GATE_TARGET");
        let text = std::fs::read_to_string(&launcher).unwrap();
        assert!(
            text.contains("TARGET=${L7R_GATE_TARGET:-$real/.cache/l7r-cargo-target/${TREE##*/}}")
                && text.contains("BIN=\"$TARGET/tool/l7r-gate\"")
        );
        let home = ask(
            Path::new("/"),
            "sh",
            &["-c", "getent passwd \"$(id -u)\" | cut -d: -f6"],
            "",
        )
        .out;
        let tree = launcher
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let default = Path::new(&home)
            .join(".cache/l7r-cargo-target")
            .join(tree.file_name().unwrap())
            .join("tool/l7r-gate");
        assert_eq!(gate_binary(&launcher), Some(default));
        assert_eq!(gate_binary(Path::new("scripts/gates/l7r-gate.sh")), None);
    }

    // 477 T180: a hook's state query through the real launcher, its binary stale (older than every source), runs that binary and
    // builds nothing - the cargo seam is never called; with no binary at all it answers 1 at once, never building one from nothing.
    // The binary is the area program the launcher maps `lock` and `own-make` to, `l7r-gate-rest` (499 T38's split, repair r680).
    #[test]
    fn a_hooks_gate_query_runs_the_stale_binary_and_builds_nothing() {
        let d = crate::tempdir::TempDir::new("ask-gate-built");
        let launcher = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../scripts/gates/l7r-gate.sh")
            .canonicalize()
            .unwrap();
        let (bin, cargo, built) = (
            d.path().join("tool/l7r-gate-rest"),
            d.path().join("cargo"),
            d.path().join("built"),
        );
        std::fs::create_dir_all(bin.parent().unwrap()).unwrap();
        std::fs::write(&bin, "#!/bin/sh\necho \"ran $*\"\n").unwrap();
        std::fs::write(
            &cargo,
            format!("#!/bin/sh\necho x >> {}\n", built.display()),
        )
        .unwrap();
        for f in [&bin, &cargo] {
            std::fs::set_permissions(f, std::os::unix::fs::PermissionsExt::from_mode(0o755))
                .unwrap();
        }
        File::options()
            .write(true)
            .open(&bin)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH + Duration::from_secs(86_400))
            .unwrap();
        // the seams reach the launcher, a child process, by a wrapper: `crate::env` is the test thread's map alone
        let wrap = d.path().join("l7r-gate.sh");
        std::fs::write(
            &wrap,
            format!(
                "unset L7R_GATE_FRESH L7R_GATE_FRESH_ALL L7R_TOOLS_DIR\nL7R_GATE_TARGET={} L7R_GATE_CARGO={} exec bash {} \"$@\"\n",
                d.path().display(),
                cargo.display(),
                launcher.display()
            ),
        )
        .unwrap();
        let said = ask_gate_built(d.path(), &wrap, &["lock", "held", "/g"]);
        assert_eq!((said.code, said.out.as_str()), (0, "ran lock held /g"));
        assert!(!built.exists());
        std::fs::remove_file(&bin).unwrap();
        // with none, while a compile holds the tool profile (cargo's lock): skipped, and no build started beside it (489 T01)
        let held = within_by("flock", &d.path().join("tool/.cargo-lock"), 0.0)
            .unwrap()
            .unwrap();
        let none = ask_gate_built(d.path(), &wrap, &["own-make", ""]);
        assert_eq!((none.code, built.exists()), (UNBUILT, false));
        assert!(none.unbuilt() && none.err.contains("a compile holds the tool profile"));
        drop(held);
    }

    // RED FIRST (489 T01): a hook's query through the real launcher with no binary compiles nothing in its own call - it answers
    // `UNBUILT` at once and starts one detached build; a second query while that build runs starts none; the call after it ends
    // runs what it built. The old asker built in the foreground (the cargo seam's 5 s wait, then `ran plan x`). `plan` is the rest
    // area's verb, so the binary built and run is `l7r-gate-rest` (499 T38's split, repair r680).
    #[test]
    fn a_hooks_gate_query_with_no_binary_skips_and_starts_one_detached_build() {
        let d = crate::tempdir::TempDir::new("ask-gate-unbuilt");
        let launcher = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../scripts/gates/l7r-gate.sh")
            .canonicalize()
            .unwrap();
        let (bin, cargo, built, go) = (
            d.path().join("tool/l7r-gate-rest"),
            d.path().join("cargo"),
            d.path().join("built"),
            d.path().join("go"),
        );
        std::fs::write(
            &cargo,
            format!(
                "#!/bin/sh\necho x >> {b}\nn=0; while [ ! -e {g} ] && [ $n -lt 100 ]; do sleep 0.05; n=$((n+1)); done\n\
                 mkdir -p {t}\nprintf '#!/bin/sh\\necho \"ran $*\"\\n' > {bin}\nchmod +x {bin}\n",
                b = built.display(),
                g = go.display(),
                t = d.path().join("tool").display(),
                bin = bin.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&cargo, std::os::unix::fs::PermissionsExt::from_mode(0o755))
            .unwrap();
        let wrap = d.path().join("l7r-gate.sh");
        std::fs::write(
            &wrap,
            format!(
                "unset L7R_GATE_FRESH L7R_GATE_FRESH_ALL L7R_TOOLS_DIR\nL7R_GATE_TARGET={} L7R_GATE_CARGO={} exec bash {} \"$@\"\n",
                d.path().display(),
                cargo.display(),
                launcher.display()
            ),
        )
        .unwrap();
        let first = ask_gate(d.path(), &wrap, &["plan", "x"], "");
        assert_eq!((first.code, bin.exists()), (UNBUILT, false), "{first:?}");
        assert!(first.err.contains("started detached"), "{first:?}");
        let second = ask_gate_within(d.path(), &wrap, &["plan", "x"], Duration::from_secs(20));
        assert!(second.unbuilt() && second.err.contains("a detached build of it runs"));
        std::fs::write(&go, "").unwrap();
        let kick = d.path().join("tool/.gate-detached.lock");
        let start = std::time::Instant::now();
        while !(bin.exists() && within_by("flock", &kick, 0.0).unwrap().is_some()) {
            assert!(start.elapsed() < Duration::from_secs(60));
            std::thread::sleep(Duration::from_millis(50));
        }
        assert_eq!(std::fs::read_to_string(&built).unwrap(), "x\n");
        let ran = ask_gate(d.path(), &wrap, &["plan", "x"], "");
        assert_eq!((ran.code, ran.out.as_str()), (0, "ran plan x"));
    }

    #[test]
    fn a_lock_held_is_refused_to_another_open_file_and_waited_for_no_longer_than_asked() {
        let dir = crate::tempdir::TempDir::new("tool-flock-held");
        let path = dir.path().join("sub/lock");
        // a timeout that is no number is no deadline: a free lock is taken at once
        let held = flock_within(&path, f64::NAN).unwrap().unwrap();
        assert!(flock_within(&path, 0.0).unwrap().is_none());
        let other = File::open(&path).unwrap();
        assert!(!flock(&other, "-n"));
        // let go by `flock -u`, as above
        assert!(flock(&held, "-u"));
        assert!(flock(&other, "-n"));
    }
}

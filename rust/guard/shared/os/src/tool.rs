// Asking a tool the guards consult: a program run in a directory, its stdin given, its exit code and its stdout and stderr kept, the
// trailing newlines stripped as the shell's `$(...)` strips them. A program that cannot start answers -1 with nothing; `ask_started`
// says why it could not, and `ask_command` strips nothing.

use std::fs::File;
use std::io::{Read, Write};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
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

    // The gate launcher had no binary to run for a hook's query and built none itself ([`UNBUILT`]): the guard asking skips its check.
    #[must_use]
    pub fn unbuilt(&self) -> bool {
        self.code == UNBUILT
    }
}

// The exit of `scripts/gates/karo-gate.sh` for a hook's query (`KARO_GATE_HOOK`) where it has no binary to run. It has compiled nothing in
// the call: where the tree builds its own tools and no compile runs, it has started one detached build, and it answers at once.
// PROCESS: NONE (a code the launcher and its askers agree on, EX_TEMPFAIL's number, no rule's setting)
pub const UNBUILT: i32 = 75;

// A hook's gate query never compiles. Every gate asker here is a guard's, run inside a hook, where a build of the gate would hold the
// call for minutes. So each runs the binary there is, stale or not (`KARO_GATE_STALE_OK`, `KARO_GATE_NO_BUILD`), and with none it answers
// [`UNBUILT`] (`KARO_GATE_HOOK`), which says when the launcher starts a detached build.
// PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.hook_never_compiles
pub fn hook_query(bash: &mut Command) {
    bash.env("KARO_GATE_STALE_OK", "1")
        .env("KARO_GATE_NO_BUILD", "1")
        .env("KARO_GATE_HOOK", "1");
}

// `program`, as the askers here start it: with `GIT_OPTIONAL_LOCKS=0`, so that a `git status` a guard asks - and one that the script or
// gate it asks runs in turn - only reads the index. Without it, `git status` takes `<git dir>/index.lock` while it refreshes the index,
// to write the refreshed stat data back, and a `git add` or `git commit` that meets the lock dies ("Unable to create ... index.lock:
// File exists"). The guards ask for the status of the session's clone from every agent's calls, so they would often meet the session's
// own commits.
//
// A lock that a command needs (an add, a commit, a merge) is still taken: the variable names only the optional ones. It does not cover
// two reads, which go through [`ask_git_private`]: a `git diff` against the work tree, which in git 2.53 writes its refresh back
// whatever the variable says, where a file's stat data is stale and its content unchanged; and `git add --dry-run`, which takes the lock
// on every call and dies where it is held. The guards' direct `Command::new("git")` calls refresh no index (`rev-parse`, `for-each-ref`,
// a tree-to-tree diff).
//
// Git is told to print a file name as it is ([`crate::spawn::unquoted`]).
#[must_use]
pub fn command(program: &str) -> Command {
    let mut asked = Command::new(program);
    asked.env("GIT_OPTIONAL_LOCKS", "0");
    crate::spawn::unquoted(&mut asked);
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
// `index.lock` of the tree's own and leaves its index as it was; the answer is the plain call's. It is for the two reads that
// `GIT_OPTIONAL_LOCKS` does not cover ([`command`]). The options that look as if they would do instead do not:
// `diff.autoRefreshIndex=false`, `diff-index` and `diff-files` each list a file whose stat data alone is stale.
//
// The copy keeps the index's mtime, which git's racy-entry test reads. Where no index can be copied (none yet, no repository) the plain
// call answers: there is then no lock of the tree's for it to meet. Copying an index of 3.7 MB takes about 8.5 ms.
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
    asked(git, dir, &all, "", stripped).unwrap_or(Said {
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

// [`ask`], for a caller that tells a program that could not start from one that ran and failed: `ask` answers both -1 with nothing, so a
// notice of the failure would give no reason. A code of -1 with no output is not the test for it, since a program that a signal killed
// answers the same.
//
// # Errors
//
// The program could not be started: what the spawn said (a missing file, one not executable, one open for writing).
pub fn ask_started(dir: &Path, program: &str, args: &[&str], stdin: &str) -> std::io::Result<Said> {
    asked(command(program), dir, args, stdin, stripped)
}

// `program`, a command its caller made, run in `dir`, with the output and the errors byte for byte, for a caller that hands them on: a
// shell's `while read` loses a last line that has no newline (F532.T24).
//
// # Errors
//
// As [`ask_started`]'s.
pub fn ask_command(
    program: Command,
    dir: &Path,
    args: &[&str],
    stdin: &str,
) -> std::io::Result<Said> {
    asked(program, dir, args, stdin, whole)
}

// What a program printed, its trailing newlines stripped.
fn stripped(printed: &[u8]) -> String {
    whole(printed).trim_end_matches('\n').to_owned()
}

// What a program printed, all of it.
fn whole(printed: &[u8]) -> String {
    String::from_utf8_lossy(printed).into_owned()
}

// `bash`, to run a gate launcher for a hook's query ([`hook_query`]) that its asker waits for: it ends with the asker
// ([`crate::signal::ends_with_asker`]).
// PROCESS: GATE_PREFLIGHT_FIRST.write_held_while_gated
fn gate_command() -> Command {
    let mut bash = command("bash");
    hook_query(&mut bash);
    crate::signal::ends_with_asker(&mut bash);
    bash
}

thread_local! {
    // The gate launcher whose call in this process exited 0, and the binary it is taken to run.
    static GATE_FRESH: std::cell::RefCell<Option<(std::path::PathBuf, std::path::PathBuf)>> = const { std::cell::RefCell::new(None) };
}

// `bash <script> <args>`: a hook's query ([`hook_query`]) of a tree's gate launcher, `scripts/gates/karo-gate.sh`. It is run by `bash`,
// not by its `#!/usr/bin/env bash`, whose `env` costs 2.5 ms a call.
//
// After a call that exited 0, a later call through the same launcher in this process passes `KARO_GATE_FRESH=<the tree's karo-gate>`,
// which tells the launcher not to walk its sources for that binary. The launcher honors it only where it names the very binary the call
// would run, so for a verb of an area's program (`karo-gate-<area>`), or for a binary named wrongly here, it changes nothing. The binary
// may be stale; that is no harm, since a hook's query runs a stale binary in any case (`KARO_GATE_STALE_OK`), and so makes no walk where
// the binary stands. A variant (`rust`, `browser`, `embed`, `building-maps`, `hamlet`) runs another binary from other sources, so its call
// neither keeps the name nor is given it.
#[must_use]
pub fn ask_gate(dir: &Path, script: &Path, args: &[&str], stdin: &str) -> Said {
    gate_asked(script, args, |bash, all| {
        asked(bash, dir, all, stdin, stripped).unwrap_or(Said {
            code: -1,
            ..Said::default()
        })
    })
}

// [`ask_gate`] of the launcher that serves `tree` (`kept_build::launcher`): its own, else the running build's, which answers for it.
#[must_use]
pub fn ask_gate_of(dir: &Path, tree: &Path, args: &[&str], stdin: &str) -> Said {
    gate_asked(&crate::kept_build::launcher(tree), args, |mut bash, all| {
        crate::kept_build::serve(&mut bash, tree);
        asked(bash, dir, all, stdin, stripped).unwrap_or(Said {
            code: -1,
            ..Said::default()
        })
    })
}

// [`ask_gate`] for a hook's query that a stale binary answers as well as a fresh one (`own-make`, `lock held`, `reviews ledger-owed`),
// with no stdin, asked of the launcher that serves `tree` ([`ask_gate_of`]), and neither passing nor keeping `GATE_FRESH`. Building a binary here
// instead would hold the hook behind a build slot until its timeout killed it.
#[must_use]
pub fn ask_gate_built(dir: &Path, tree: &Path, args: &[&str]) -> Said {
    let mut bash = gate_command();
    crate::kept_build::serve(&mut bash, tree);
    let script = crate::kept_build::launcher(tree);
    let s = script.to_string_lossy();
    let all: Vec<&str> = std::iter::once(s.as_ref())
        .chain(args.iter().copied())
        .collect();
    asked(bash, dir, &all, "", stripped).unwrap_or(Said {
        code: -1,
        ..Said::default()
    })
}

// [`ask_gate_of`] with no stdin and a limit, as [`ask_within`] asks a program. A call killed at its limit answers -1 and keeps nothing.
#[must_use]
pub fn ask_gate_within(dir: &Path, tree: &Path, args: &[&str], limit: Duration) -> Said {
    gate_asked(&crate::kept_build::launcher(tree), args, |mut bash, all| {
        crate::kept_build::serve(&mut bash, tree);
        said_within(bash, dir, all, limit)
    })
}

// The gate launcher's call made by `run` (the `bash` command and its arguments), `KARO_GATE_FRESH` passed and kept as [`ask_gate`] says.
fn gate_asked(script: &Path, args: &[&str], run: impl FnOnce(Command, &[&str]) -> Said) -> Said {
    let plain = !matches!(
        args.first().copied(),
        Some("rust" | "browser" | "embed" | "building-maps" | "hamlet")
    );
    let mut bash = gate_command();
    let exported = !karo_text::env::opt("KARO_GATE_FRESH")
        .unwrap_or_default()
        .is_empty();
    let known = GATE_FRESH.with(|f| f.borrow().clone());
    if let Some((_, bin)) = known.filter(|(s, _)| plain && !exported && s == script) {
        bash.env("KARO_GATE_FRESH", bin);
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

// The `karo-gate` of the tree whose launcher `script` is, named by its absolute path, as the launcher itself names it:
// `${KARO_GATE_TARGET:-<the account's home in /etc/passwd>/.cache/l7r-cargo-target/<the tree's name>}/tool/karo-gate`. The launcher runs a
// subcommand that belongs to an area's own program (`karo-gate-<area>`) from beside it.
fn gate_binary(script: &Path) -> Option<std::path::PathBuf> {
    gate_binary_in(script, karo_text::env::opt("KARO_GATE_TARGET"))
}

// [`gate_binary`] with `KARO_GATE_TARGET` as its caller has it: for a caller that asks about another tree than its own, or whose
// environment is not this process's.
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
    Some(target.join("tool/karo-gate"))
}

// The account's home as `/etc/passwd` holds it for this process's user, which the launcher reads in place of `HOME` (a fixture may
// set that).
pub(crate) fn account_home() -> Option<std::path::PathBuf> {
    use std::os::unix::fs::MetadataExt;
    let uid = std::fs::metadata("/proc/self").ok()?.uid().to_string();
    let passwd = std::fs::read_to_string("/etc/passwd").ok()?;
    let row = passwd
        .lines()
        .map(|l| l.split(':').collect::<Vec<_>>())
        .find(|f| f.get(2) == Some(&uid.as_str()))?;
    row.get(5).map(std::path::PathBuf::from)
}

// What a test's thread answers in place of a program: `git` from the repositories it holds in memory ([`crate::testkit::git`]), a
// launcher it stands in for ([`crate::testkit::launcher`]). None for any other, which is started.
#[cfg(any(test, feature = "testkit"))]
#[must_use]
pub fn in_memory(program: &Command, dir: &Path, args: &[&str]) -> Option<Said> {
    let name = program.get_program().to_str()?;
    let known = match name {
        "git" => crate::testkit::git::answer(program, dir, args),
        "bash" => crate::testkit::launched(args),
        _ => None,
    };
    known.or_else(|| crate::testkit::programmed(name, dir, args))
}

// [`ask_started`] for a command already made, its environment set, `text` reading what it printed; its start is made again where it failed for a passing reason
// ([`crate::spawn`]).
fn asked(
    mut program: Command,
    dir: &Path,
    args: &[&str],
    stdin: &str,
    text: fn(&[u8]) -> String,
) -> std::io::Result<Said> {
    #[cfg(any(test, feature = "testkit"))]
    if let Some(said) = in_memory(&program, dir, args) {
        return Ok(said);
    }
    let read = |done: std::process::Output| Said {
        code: done.status.code().unwrap_or(-1),
        out: text(&done.stdout),
        err: text(&done.stderr),
    };
    program.args(args).current_dir(dir);
    // a gate crate's test, built without `in_memory`, gives its answers here
    if let Some(given) = crate::spawn::answered(&program, stdin) {
        return Ok(read(given));
    }
    let mut child = crate::spawn::spawn(
        program
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped()),
    )?;
    // the input goes in on a thread of its own, so that a program that answers before it has read it all stalls neither; none is closed here
    let pipe = child.stdin.take().filter(|_| !stdin.is_empty());
    let done = std::thread::scope(|threads| {
        if let Some(mut pipe) = pipe {
            threads.spawn(move || {
                let _ = pipe.write_all(stdin.as_bytes());
            });
        }
        child.wait_with_output()
    });
    Ok(done.map_or(
        Said {
            code: -1,
            ..Said::default()
        },
        read,
    ))
}

// How long past its limit a program is still waited for: to end on its TERM ([`within`]), or its output to close ([`ask_within`]).
// PROCESS: NONE (a guess, long enough for git to take its lock files away on TERM and short beside every limit asked)
const GRACE: Duration = Duration::from_millis(500);

// Whether `program args`, run quiet in `dir`, exits 0 within `limit`. At the limit its own process group is sent TERM, as `timeout`
// would send it, and KILL where the program still runs [`GRACE`] later, so one that ignores TERM cannot hold the caller. `timeout`
// itself is not used, since starting it costs about 100 ms a call.
//
// Unlike [`ask_within`]'s, the program runs on where the caller is killed: this is asked of a tool that changes the tree (the sync-in's
// merge), and one ended halfway, its own children running on, would leave the tree between two states.
#[must_use]
pub fn within(dir: &Path, program: &str, args: &[&str], limit: Duration) -> bool {
    #[cfg(any(test, feature = "testkit"))]
    if let Some(said) = in_memory(&command(program), dir, args) {
        return said.ok();
    }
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
    if let Some(done) = ended(&mut child, limit) {
        return done.success();
    }
    // the group it leads, by kill(2): no `kill` program to fail at the process limit, never group 0 or 1
    let group = crate::signal::Target::Group(child.id());
    crate::signal::send(group, crate::signal::SIGTERM);
    if ended(&mut child, GRACE).is_none() {
        // not yet waited for, so its pid, and the group's, is still its own
        crate::signal::send(group, crate::signal::SIGKILL);
        let _ = child.wait();
    }
    false
}

// How `child` ended, looked at every millisecond for `limit`; none where it still runs then.
fn ended(child: &mut Child, limit: Duration) -> Option<std::process::ExitStatus> {
    let start = Instant::now();
    loop {
        if let Ok(Some(done)) = child.try_wait() {
            return Some(done);
        }
        if start.elapsed() >= limit {
            return None;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

// [`ask`] with no stdin and a limit, past which the program is killed and what it said so far is its answer, its code -1. `timeout` is
// not used, for the reason [`within`] gives. A process the program left behind with its output open is waited for to the limit and
// [`GRACE`] at most, and not killed: the answer is then what was said by that time, under the program's own code where it had ended.
// A caller killed before the limit takes the program with it ([`crate::signal::ends_with_asker`]).
#[must_use]
pub fn ask_within(dir: &Path, program: &str, args: &[&str], limit: Duration) -> Said {
    let mut asked = command(program);
    crate::signal::ends_with_asker(&mut asked);
    said_within(asked, dir, args, limit)
}

// [`ask_within`] for a command already made, its environment set.
fn said_within(mut program: Command, dir: &Path, args: &[&str], limit: Duration) -> Said {
    #[cfg(any(test, feature = "testkit"))]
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
    let code = ended(&mut child, limit).map_or_else(
        || {
            let _ = child.kill();
            let _ = child.wait();
            -1
        },
        |done| done.code().unwrap_or(-1),
    );
    let left = limit.saturating_sub(start.elapsed()) + GRACE;
    let closing = Instant::now();
    Said {
        code,
        out: out.text(closing, left),
        err: err.text(closing, left),
    }
}

// A pipe being read on a thread of its own, and what it has given so far.
struct Collected {
    said: Arc<Mutex<Vec<u8>>>,
    reader: std::thread::JoinHandle<()>,
}

impl Collected {
    // What the pipe gave, once it is read to its end or `left` has passed since `from`, whichever is first.
    fn text(self, from: Instant, left: Duration) -> String {
        while !self.reader.is_finished() && from.elapsed() < left {
            std::thread::sleep(Duration::from_millis(1));
        }
        let said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&said)
            .trim_end_matches('\n')
            .to_owned()
    }
}

// A pipe read to its end on a thread of its own, so that a full pipe cannot stall the wait on its writer.
fn collect<P: Read + Send + 'static>(pipe: Option<P>) -> Collected {
    let said = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&said);
    let reader = std::thread::spawn(move || {
        let mut chunk = [0; 8192];
        if let Some(mut p) = pipe {
            loop {
                let read = p.read(&mut chunk);
                let again = matches!(&read, Err(e) if e.kind() == std::io::ErrorKind::Interrupted);
                let n = read.unwrap_or(0);
                let mut kept = kept.lock().unwrap_or_else(PoisonError::into_inner);
                kept.extend_from_slice(&chunk[..n]);
                if n == 0 && !again {
                    break;
                }
            }
        }
    });
    Collected { said, reader }
}

// `flock(1)`'s `mode` on an open file: the lock belongs to that open file, which the caller holds. It is asked in this process, and a
// `flock` is started only to wait for a lock another holds ([`taken`]). False both where another holds the lock and where no answer
// came: [`flock_within`] tells the two apart.
#[must_use]
pub fn flock(lock: &File, mode: &str) -> bool {
    taken("flock", lock, mode).unwrap_or(false)
}

// Whether `mode` was done on `lock`. It is looked at once in this process by flock(2) ([`crate::os_lock`]), which answers every mode
// that does not wait, and a waiting one whose lock is free. A wait for a held lock stands in `program <mode> 0`, the lock handed over as
// its stdin: the lane looks at its processes to see what a step waits on (`rust/gate/crates/lane_batch/src/lock_wait.rs`).
//
// The error where no answer came: the file not one that can be locked, the descriptor not cloned, the child not started (EAGAIN, EMFILE
// under load), or the child ended by a signal or by a code other than 0 (taken) or 1 (held; the others are `flock(1)`'s usage and OS
// errors). A start that failed for a passing reason is made again before it is the error ([`crate::spawn`]).
fn taken(program: &str, lock: &File, mode: &str) -> std::io::Result<bool> {
    let mut cmd = Command::new(program);
    cmd.args([mode, "0"]);
    // a test's answer stands in for the kernel's and the child's; no other run has one
    let status = if let Some(given) = crate::spawn::answered(&cmd, "") {
        given.status
    } else {
        let (op, waits) = look(mode);
        if crate::os_lock::asked(lock, op)? {
            return Ok(true);
        }
        if !waits {
            return Ok(false);
        }
        cmd.stdin(lock.try_clone()?)
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        crate::spawn::spawn(&mut cmd)?.wait()?
    };
    match status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(std::io::Error::other(format!("{program} {mode}: {status}"))),
    }
}

// The flock(2) operation that asks for `mode` without waiting, and whether `mode` waits where that finds the lock held. The modes are the
// ones this repository's callers use: `-u` or `--unlock`, `-n`, `-sn`, and the waits `-x`, `-w<seconds>` and `--timeout=<seconds>`.
fn look(mode: &str) -> (i32, bool) {
    use crate::os_lock::{LOCK_EX, LOCK_NB, LOCK_SH, LOCK_UN};
    match mode {
        "-u" | "--unlock" => (LOCK_UN, false),
        "-n" => (LOCK_EX | LOCK_NB, false),
        "-sn" => (LOCK_SH | LOCK_NB, false),
        _ => (LOCK_EX | LOCK_NB, true),
    }
}

// `flock` on the lock file at `path`, waited for up to `timeout` seconds, so that a hung holder is a refusal and not a hang: the open
// file holding the lock, which lasts as long as it does, or None where the time passed first. The file's directory is made where it is
// missing.
//
// # Errors
//
// The directory cannot be made or the file opened; or, at the deadline, the file could not be locked at all, which is never read as
// the lock held.
pub fn flock_within(path: &Path, timeout: f64) -> std::io::Result<Option<File>> {
    within_by("flock", path, timeout)
}

// The lock [`flock_within`] gave, let go at once for every copy of its open file. Closing the file alone leaves it held while a child
// another thread is starting still has the copy it inherited.
pub fn flock_released(lock: &File) {
    let _ = taken("flock", lock, "--unlock");
}

// A lock [`flock_within`] gave, let go by [`flock_released`] when this is dropped, so that the next taker finds it free at once.
pub struct Held(pub File);

impl Drop for Held {
    fn drop(&mut self) {
        flock_released(&self.0);
    }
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
    // a negative timeout is a deadline already passed; NaN, or a timeout past what an `Instant` holds (infinity), is no deadline
    let deadline = if timeout.is_nan() {
        None
    } else {
        Duration::try_from_secs_f64(timeout.max(0.0))
            .ok()
            .and_then(|d| Instant::now().checked_add(d))
    };
    // The wait stands in `flock --timeout`, a second at most each time, where the lane's look ([`taken`]) would seldom meet the child of
    // a short poll. A child that could not be started is asked again after a new look, until the deadline, since a load spike passes: the
    // look then says whether the lock is held.
    let mut mode = "-n".to_owned();
    loop {
        let got = taken(program, &file, &mode);
        if matches!(got, Ok(true)) {
            break;
        }
        let left = deadline.map_or(1.0, |d| (d - Instant::now()).as_secs_f64().min(1.0));
        // past the deadline a look answers, never a child that could not be started: its error would hide that the lock is held
        if left <= 0.0 && (got.is_ok() || mode == "-n") {
            return got.map(|_| None);
        }
        if got.is_ok() {
            mode = format!("--timeout={left:.3}");
        } else {
            "-n".clone_into(&mut mode);
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    Ok(Some(file))
}

// `file`'s mtime moved to 2001 with its content kept, so the index's stat data for it goes stale: the case in which a work-tree `git
// diff` writes its refresh back.
//
// # Panics
//
// Where `file` cannot be opened or its mtime set: the fixture would prove nothing.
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
        ask, ask_gate, ask_gate_built, ask_gate_of, ask_gate_within, ask_git_private, ask_started,
        ask_within, flock, flock_released, flock_within, gate_binary, stale, taken, within,
        within_by, Held, UNBUILT,
    };

    // Catches a program that answers before it has read all its input, which would wait for its reader while we wait for it
    // (a pipe holds 64 KiB, up to 1 MiB where `cat` widens it).
    #[test]
    fn a_long_input_and_a_long_answer_pass_each_other() {
        let long = "a line\n".repeat(1_000_000);
        let said = ask(Path::new("/"), "cat", &[], &long);
        assert_eq!((said.code, said.out.len()), (0, long.len() - 1));
    }

    // Catches a program started for a look, for a free lock or for a lock let go: the one named here cannot be started, as under EAGAIN or
    // EMFILE, and only a wait for a held lock names it.
    #[test]
    fn a_program_is_started_for_a_wait_alone() {
        let none = "/nonexistent/t97-no-flock";
        let dir = crate::tempdir::TempDir::new("tool-flock-unstarted");
        let lock = dir.path().join("sub/lock");
        let held = within_by(none, &lock, 0.0).unwrap().unwrap();
        assert!(within_by(none, &lock, 0.0).unwrap().is_none());
        let other = File::open(&lock).unwrap();
        for look in ["-n", "-sn"] {
            assert!(!taken(none, &other, look).unwrap());
        }
        for wait in ["-x", "-w1", "--timeout=0.1"] {
            assert!(taken(none, &other, wait).is_err());
        }
        // a wait with no program to stand in looks again to its deadline, and what it then says is the lock's own answer
        assert!(within_by(none, &lock, 0.05).unwrap().is_none());
        // a child that answers neither taken (0) nor held (1) - `expr -x 0` exits 2 - is an error
        assert!(taken("expr", &other, "-x").is_err());
        // let go by name, not by the drop alone: a child another test's thread has forked but not yet exec'd holds a copy of the
        // descriptor, which keeps the lock a moment past the drop, and a take that waits for nothing would then read it as held
        assert!(taken(none, &held, "--unlock").unwrap());
        // a shared lock passes a shared look and refuses one that asks for it alone
        assert!(taken(none, &held, "-sn").unwrap() && taken(none, &other, "-sn").unwrap());
        assert!(within_by(none, &lock, 0.0).unwrap().is_none());
        flock_released(&held);
        flock_released(&other);
        assert!(taken(none, &other, "-x").unwrap());
    }

    // Catches a lock let go by its file's closing alone: a child being started has a copy of the open file, which would keep it.
    #[test]
    fn a_held_lock_dropped_is_free_though_a_copy_of_its_file_is_open() {
        let dir = crate::tempdir::TempDir::new("tool-flock-held");
        let lock = dir.path().join("lock");
        let held = Held(flock_within(&lock, 0.0).unwrap().unwrap());
        let _copy = held.0.try_clone().unwrap();
        assert!(flock_within(&lock, 0.0).unwrap().is_none());
        drop(held);
        assert!(flock_within(&lock, 0.0).unwrap().is_some());
    }

    // A wait stands in one `flock` a second at a time, after a look that starts none, so that the lane's watch can see it. It
    // ends at its deadline where the lock stays held, and takes one let go meanwhile.
    #[test]
    fn a_wait_for_a_held_lock_stands_in_flock_and_takes_it_once_let_go() {
        let dir = crate::tempdir::TempDir::new("tool-flock-stands");
        let (lock, asks) = (dir.path().join("lock"), dir.path().join("asks"));
        let by = dir.path().join("flock-said");
        let log = asks.display();
        let text = format!("#!/bin/sh\nprintf '%s\\n' \"$1\" >> '{log}'\nexec flock \"$@\"\n");
        crate::testkit::write_executable(&by, &text);
        let held = within_by("flock", &lock, 0.0).unwrap().unwrap();
        // on a loaded host the first look alone can outlast a short wait: a longer one is then given
        let waited = |secs: f64| {
            let _ = std::fs::remove_file(&asks);
            let got = within_by(&by.to_string_lossy(), &lock, secs).unwrap();
            assert!(got.is_none());
            std::fs::read_to_string(&asks).unwrap_or_default()
        };
        let mut waits = [0.3, 1.5, 6.0].into_iter().map(waited);
        let said = waits.find(|said| !said.is_empty()).unwrap();
        let said: Vec<&str> = said.lines().collect();
        assert!(said[0].starts_with("--timeout="), "{said:?}");
        // a poll every 20 ms would have asked some fifteen times in the shortest wait
        assert!(said.len() < 10, "{said:?}");
        let free = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            assert!(flock(&held, "-u"));
        });
        assert!(within_by("flock", &lock, 30.0).unwrap().is_some());
        free.join().unwrap();
    }

    // What the real git does to a repository's index and its lock is the question, so no repository in memory stands in for it.
    mod e2e {
        use super::*;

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

        // With a bare `Command::new`, each asker's `git status` would rewrite the index it refreshed, under `index.lock`, which a commit
        // beside it dies on. The file is given another mtime with its content kept, so the index's stat data for it is stale and a status
        // that may lock writes it back.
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

    // Catches a hook held for as long as its program runs, where the program ignores the TERM it is sent at its limit.
    #[test]
    fn a_quiet_tool_that_ignores_term_is_killed_after_the_grace() {
        let d = crate::tempdir::TempDir::new("ignores-term");
        let script = "trap '' TERM; : > trapped; sleep 8; : > lived";
        let start = std::time::Instant::now();
        // a limit a loaded host's `sh` sets its trap well within
        assert!(!within(
            d.path(),
            "sh",
            &["-c", script],
            Duration::from_secs(2)
        ));
        assert!(start.elapsed() < Duration::from_secs(6));
        assert!(d.path().join("trapped").exists() && !d.path().join("lived").exists());
    }

    // Catches a hook held by a process its program left behind with the output pipe open: past the limit what was said is the answer,
    // whether the program was killed there or had ended by itself.
    #[test]
    fn a_tool_whose_child_keeps_its_output_open_is_waited_for_no_longer_than_its_limit() {
        let d = crate::tempdir::TempDir::new("output-open");
        for (last, code) in [("wait", -1), ("exit 3", 3)] {
            let script = format!("sleep 8 & echo $! > left; echo out; {last}");
            let start = std::time::Instant::now();
            let said = ask_within(d.path(), "sh", &["-c", &script], Duration::from_secs(2));
            let took = start.elapsed();
            let left = std::fs::read_to_string(d.path().join("left")).unwrap();
            let left = crate::signal::Target::Process(left.trim().parse().unwrap());
            // still running: neither its end nor a kill of it is what closed the wait
            assert!(crate::signal::send(left, crate::signal::SIGKILL));
            assert!(took < Duration::from_secs(6));
            assert_eq!((said.code, said.out.as_str()), (code, "out"));
        }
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

    // A tree's gate launcher stub at `<d>/<tree>/scripts/gates/karo-gate.sh` saying the `KARO_GATE_FRESH` it was given and its first word,
    // and failing on `fail`; not executable, since `bash <script>` does not need it to be.
    fn stub_gate(d: &Path, tree: &str) -> std::path::PathBuf {
        let script = d.join(tree).join("scripts/gates/karo-gate.sh");
        std::fs::create_dir_all(script.parent().unwrap()).unwrap();
        std::fs::write(
            &script,
            "echo \"fresh=${KARO_GATE_FRESH:-} $1\"; [ \"$1\" != fail ]\n",
        )
        .unwrap();
        script
    }

    // The launcher is run by bash, and after a plain call through it exits 0 the later calls in this process are told its binary is
    // fresh; a variant, another launcher, a failed call and an exported `KARO_GATE_FRESH` are not.
    #[test]
    fn a_gate_call_after_one_that_exited_0_skips_the_launcher_s_walk() {
        let d = crate::tempdir::TempDir::new("ask-gate");
        let (a, b) = (stub_gate(d.path(), "a"), stub_gate(d.path(), "b"));
        karo_text::env::set("KARO_GATE_TARGET", "/t");
        let base = std::env::var("KARO_GATE_FRESH").unwrap_or_default();
        let said = |s: &Path, w: &str| ask_gate(d.path(), s, &[w, "x"], "").out;
        assert_eq!(said(&b, "fail"), format!("fresh={base} fail"));
        assert_eq!(said(&b, "plan"), format!("fresh={base} plan"));
        assert_eq!(said(&b, "plan"), "fresh=/t/tool/karo-gate plan");
        assert_eq!(said(&b, "rust"), format!("fresh={base} rust"));
        assert_eq!(said(&b, "fail"), "fresh=/t/tool/karo-gate fail");
        assert_eq!(said(&a, "plan"), format!("fresh={base} plan"));
        assert_eq!(said(&a, "plan"), "fresh=/t/tool/karo-gate plan");
        assert_eq!(said(&b, "plan"), format!("fresh={base} plan"));
        karo_text::env::set("KARO_GATE_FRESH", "/elsewhere");
        assert_eq!(said(&b, "plan"), format!("fresh={base} plan"));
        karo_text::env::unset("KARO_GATE_FRESH");
        assert_eq!(
            ask_gate(d.path(), Path::new("/no/such.sh"), &["plan"], "").code,
            127
        );
    }

    // A tree with no launcher is asked about through the running build's, told that tree; a call that cannot start answers -1.
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    #[test]
    fn a_tree_s_question_goes_to_the_launcher_that_serves_it() {
        let d = crate::tempdir::TempDir::new("ask-gate-of");
        let tree = d.path().join("project");
        std::fs::write(
            stub_gate(d.path(), "project"),
            "echo \"$KARO_PROJECT_TREE $1\"\n",
        )
        .unwrap();
        crate::testkit::tools_elsewhere(&tree, &d.path().join("kept"));
        let said = ask_gate_of(d.path(), &tree, &["plan"], "");
        assert_eq!(said.out, format!("{} plan", tree.display()));
        // the bounded asker and the one that never builds ask it alike
        let within = ask_gate_within(d.path(), &tree, &["plan"], Duration::from_secs(20));
        let built = ask_gate_built(d.path(), &tree, &["plan"]);
        assert_eq!((&within.out, &built.out), (&said.out, &said.out));
        let nowhere = d.path().join("gone");
        assert_eq!(ask_gate_of(&nowhere, &tree, &["plan"], "").code, -1);
    }

    // The bounded asker runs the launcher by bash and shares the kept binary's name both ways; a call killed at its limit answers -1, a
    // script that cannot start 127.
    #[test]
    fn a_bounded_gate_call_shares_the_walk_and_stops_at_its_limit() {
        let d = crate::tempdir::TempDir::new("ask-gate-within");
        let a = stub_gate(d.path(), "a");
        std::fs::write(
            &a,
            "[ \"$1\" = sleep ] && exec sleep 5; echo \"fresh=${KARO_GATE_FRESH:-} $1\"\n",
        )
        .unwrap();
        karo_text::env::set("KARO_GATE_TARGET", "/t");
        let base = std::env::var("KARO_GATE_FRESH").unwrap_or_default();
        let limit = Duration::from_secs(5);
        let within = |w: &str, l: Duration| ask_gate_within(d.path(), &d.path().join("a"), &[w], l);
        let slept = within("sleep", Duration::from_millis(100));
        assert_eq!((slept.code, slept.out.as_str()), (-1, ""));
        assert_eq!(within("plan", limit).out, format!("fresh={base} plan"));
        assert_eq!(within("plan", limit).out, "fresh=/t/tool/karo-gate plan");
        assert_eq!(
            ask_gate(d.path(), &a, &["plan"], "").out,
            "fresh=/t/tool/karo-gate plan"
        );
        assert_eq!(
            ask_gate_within(d.path(), Path::new("/no/such"), &["plan"], limit).code,
            127
        );
    }

    // The askers whose child must end with them, by number: each runs the launcher of the tree `dir`.
    fn asked_by(way: &str, dir: &Path) {
        let a = dir.join(crate::kept_build::LAUNCHER);
        let (script, limit) = (a.to_string_lossy(), Duration::from_secs(60));
        match way {
            "0" => drop(ask_gate_within(dir, dir, &[], limit)),
            "1" => drop(ask_gate(dir, &a, &[], "")),
            "2" => drop(ask_gate_built(dir, dir, &[])),
            "3" => drop(ask_within(dir, "bash", &[&script], limit)),
            _ => (),
        }
    }

    // The asker that the test below starts as a process of its own, told by its environment how to ask and where: told nothing, as in every
    // other run, it asks nothing. A test apart, so that no asker can start another.
    #[test]
    fn an_asker_asks_as_it_is_told() {
        let told = |name: &str| std::env::var(name).unwrap_or_default();
        asked_by(
            &told("KARO_TEST_ASKS"),
            Path::new(&told("KARO_TEST_ASKS_IN")),
        );
    }

    // Catches a limit that only its asker keeps: a guard killed while the gate answered it left the gate's process running, 77 of them
    // after one replay (S2821). The asker, the test above in a process of its own, is killed by its own pid while its program sleeps, and the
    // program, which leaves its own pid, must end long before its minute is out.
    #[test]
    fn what_a_killed_asker_asked_ends_with_it() {
        let d = crate::tempdir::TempDir::new("asker-killed");
        let (pid, nap) = (d.path().join("pid"), d.path().join("nap"));
        let script = "echo $$ > pid.new; mv pid.new pid; exec sleep \"$(cat nap)\"\n";
        std::fs::create_dir_all(d.path().join("scripts/gates")).unwrap();
        std::fs::write(d.path().join(crate::kept_build::LAUNCHER), script).unwrap();
        let until = |done: &dyn Fn() -> bool| {
            let start = std::time::Instant::now();
            while !done() {
                assert!(start.elapsed() < Duration::from_secs(30));
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        for way in ["0", "1", "2", "3"] {
            // an asker that lives gets its answer
            std::fs::write(&nap, "0").unwrap();
            asked_by(way, d.path());
            std::fs::remove_file(&pid).unwrap();
            std::fs::write(&nap, "60").unwrap();
            let mut asker = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "tool::tests::an_asker_asks_as_it_is_told"])
                .env("KARO_TEST_ASKS", way)
                .env("KARO_TEST_ASKS_IN", d.path())
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap();
            until(&|| pid.exists());
            let asked = std::fs::read_to_string(&pid).unwrap();
            let stat = format!("/proc/{}/stat", asked.trim());
            // ended: gone, or a zombie that the process it was left to has not waited for
            let ended = || std::fs::read_to_string(&stat).map_or(true, |s| s.contains(") Z "));
            assert!(!ended(), "way {way}");
            asker.kill().unwrap();
            asker.wait().unwrap();
            until(&ended);
            std::fs::remove_file(&pid).unwrap();
        }
    }

    // The binary named is the launcher's: its `KARO_GATE_PRINT_FRESH` answer under a target, its own text for the default target. None
    // for a launcher named by a relative path, which this does not resolve; the caller then only goes without the name.
    #[test]
    fn the_gate_binary_named_is_the_one_the_launcher_runs() {
        let d = crate::tempdir::TempDir::new("gate-binary");
        let launcher = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../scripts/gates/karo-gate.sh")
            .canonicalize()
            .unwrap();
        let bin = d.path().join("tool/karo-gate");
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
        karo_text::env::set("KARO_GATE_TARGET", d.path());
        let printed = Command::new("bash")
            .arg(&launcher)
            .env("KARO_GATE_TARGET", d.path())
            .env("KARO_GATE_PRINT_FRESH", "1")
            .env("KARO_GATE_CARGO", "/bin/false")
            .env_remove("KARO_GATE_FRESH")
            .output()
            .unwrap();
        let printed = String::from_utf8_lossy(&printed.stdout).trim().to_owned();
        assert_eq!(
            gate_binary(&launcher),
            Some(std::path::PathBuf::from(printed))
        );
        karo_text::env::unset("KARO_GATE_TARGET");
        let text = std::fs::read_to_string(&launcher).unwrap();
        assert!(
            text.contains("TARGET=${KARO_GATE_TARGET:-$real/.cache/l7r-cargo-target/${TREE##*/}}")
                && text.contains("BIN=\"$TARGET/tool/karo-gate\"")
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
            .join("tool/karo-gate");
        assert_eq!(gate_binary(&launcher), Some(default));
        assert_eq!(gate_binary(Path::new("scripts/gates/karo-gate.sh")), None);
    }

    // A hook's state query through the real launcher, its binary stale (older than every source), runs that binary and builds nothing:
    // the stand-in cargo is never called. With no binary at all it answers `UNBUILT` at once. The binary is `karo-gate-rest`, the area
    // program the launcher runs for `lock` and `own-make`.
    // Asserts TOOL_BUILD_SHARED_BY_CONTENT.hook_never_compiles.
    #[test]
    fn a_hooks_gate_query_runs_the_stale_binary_and_builds_nothing() {
        let d = crate::tempdir::TempDir::new("ask-gate-built");
        let launcher = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../scripts/gates/karo-gate.sh")
            .canonicalize()
            .unwrap();
        let (bin, cargo, built) = (
            d.path().join("tool/karo-gate-rest"),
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
        // the seams reach the launcher, a child process, by a wrapper: `karo_text::env` is the test thread's map alone
        let wrap = stub_gate(d.path(), "wrap");
        let tree = d.path().join("wrap");
        std::fs::write(
            &wrap,
            format!(
                "unset KARO_GATE_FRESH KARO_GATE_FRESH_ALL KARO_TOOLS_DIR\nKARO_GATE_TARGET={} KARO_GATE_CARGO={} exec bash {} \"$@\"\n",
                d.path().display(),
                cargo.display(),
                launcher.display()
            ),
        )
        .unwrap();
        let said = ask_gate_built(d.path(), &tree, &["lock", "held", "/g"]);
        assert_eq!((said.code, said.out.as_str()), (0, "ran lock held /g"));
        assert!(!built.exists());
        std::fs::remove_file(&bin).unwrap();
        // with none, while a compile holds the tool profile (cargo's lock): skipped, and no build started beside it
        let held = within_by("flock", &d.path().join("tool/.cargo-lock"), 0.0)
            .unwrap()
            .unwrap();
        let none = ask_gate_built(d.path(), &tree, &["own-make", ""]);
        assert_eq!((none.code, built.exists()), (UNBUILT, false));
        assert!(none.unbuilt() && none.err.contains("a compile holds the tool profile"));
        drop(held);
    }

    // A hook's query through the real launcher with no binary compiles nothing in its own call: it answers `UNBUILT` at once and starts
    // one detached build. A second query while that build runs starts none, and a call after it ends runs what it built. The binary
    // built and run is `karo-gate-rest`, since `plan` is one of that area program's subcommands.
    // Asserts TOOL_BUILD_SHARED_BY_CONTENT.hook_never_compiles.
    #[test]
    fn a_hooks_gate_query_with_no_binary_skips_and_starts_one_detached_build() {
        let d = crate::tempdir::TempDir::new("ask-gate-unbuilt");
        let launcher = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../scripts/gates/karo-gate.sh")
            .canonicalize()
            .unwrap();
        let (bin, cargo, built, go) = (
            d.path().join("tool/karo-gate-rest"),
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
        let wrap = stub_gate(d.path(), "wrap");
        let tree = d.path().join("wrap");
        std::fs::write(
            &wrap,
            format!(
                "unset KARO_GATE_FRESH KARO_GATE_FRESH_ALL KARO_TOOLS_DIR\nKARO_GATE_TARGET={} KARO_GATE_CARGO={} exec bash {} \"$@\"\n",
                d.path().display(),
                cargo.display(),
                launcher.display()
            ),
        )
        .unwrap();
        let first = ask_gate(d.path(), &wrap, &["plan", "x"], "");
        assert_eq!((first.code, bin.exists()), (UNBUILT, false), "{first:?}");
        assert!(first.err.contains("started detached"), "{first:?}");
        let second = ask_gate_within(d.path(), &tree, &["plan", "x"], Duration::from_secs(20));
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

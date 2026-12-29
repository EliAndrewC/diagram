// A `make` run in a tree for the lane: the environment taken off it, its outcome, and the round arbiter's ask, which both the
// lane's batches and the correctness tier make.

use std::fs::File;
use std::io::{Seek as _, SeekFrom, Write as _};
use std::os::fd::AsRawFd as _;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};

use karo_gate_land_base::branches;

use crate::{drive, tripwire};

// What `make` in the lane's tree never inherits from whoever started the runner. A runner is often started by a hand-in, so it
// carries `make builder-done`'s own variables, and `MAKEFLAGS` would hand those given on that command line to every `make` below.
// `KARO_FEATURE_DIRECTORY` would file the attempt's event lines under another feature, where the attribution never looks.
pub const STRIPPED: &[&str] = &[
    "MSG",
    "GUARD",
    "T",
    "F",
    "KARO_GATE_TREE",
    "MAKEFLAGS",
    "MAKEOVERRIDES",
    "MFLAGS",
    "MAKELEVEL",
    "KARO_FEATURE_DIRECTORY",
    // the caller's own goal and its ask for a fresh run, which [`needed`]'s `KARO_` would keep
    "KARO_MAKE_GOAL",
    "KARO_RUST_FRESH",
    crate::locks::LOCK_FD,
    // an attempt's own mark and its fix-up's: only the runner sets them
    ATTEMPT,
    ACROSS,
    // the mark of a build on the critical path: the lane and the correctness tier set it on their own `make`s, and one inherited
    // would give a builder's or a tool's build the same priority
    karo_gate_rustc_base::BUILD_CRITICAL,
];

// The names [`needed`] keeps whole: the shell's and the machine's own, the push's credentials, and the lane's one setting with no
// prefix of its own.
const NEEDED: [&str; 25] = [
    "AI_AGENT",
    "BASH_ENV",
    "COLORTERM",
    "COLUMNS",
    "GH_TOKEN",
    "GITHUB_TOKEN",
    "HOME",
    "HOSTNAME",
    "INVOCATION_ID",
    "LANG",
    "LANGUAGE",
    "LD_LIBRARY_PATH",
    "LINES",
    "LOGNAME",
    "NODE_EXTRA_CA_CERTS",
    "OLDPWD",
    "PATH",
    "PWD",
    "SHELL",
    "SHLVL",
    "SSL_CERT_FILE",
    "TERM",
    "TMPDIR",
    "TZ",
    "USER",
];

// The openings and the endings it keeps: this project's settings, the programs a runner starts, and a knob in seconds or a
// directory (`DELIBERATE_STOP_REMIND_S`, `GUARD_LOG_DIR`).
const NEEDED_OPENINGS: [&str; 18] = [
    "ANTHROPIC_",
    "BUN_",
    "CARGO_",
    "CLAUDE",
    "COREPACK_",
    "DEBUGINFOD_",
    "KARO_",
    "GIT_",
    "KARO_",
    "LANE_",
    "LC_",
    "NPM_",
    "RUSTC",
    "RUSTFLAGS",
    "RUSTUP_",
    "RUST_BACKTRACE",
    "SSH_",
    "XDG_",
];
const NEEDED_ENDINGS: [&str; 3] = ["_S", "_DIR", "_PROXY"];

// Whether a runner needs the variable `k` of its caller's. A `make` target of ours takes its words in capitals and hands them down
// in the environment (`PROCEDURE`, `TASK_KIND`, `SPECIFY_FEATURE`, an escape's `COORDINATOR_EDIT_OK`), where a builder's own `make`
// would take them for its own. So a name in capitals is kept only by the lists above, and a target's new variable needs no line
// here; a new setting of a runner's does, unless it opens with `KARO_` or `LANE_`. A name with a small letter is no target's.
fn needed(k: &str) -> bool {
    !STRIPPED.contains(&k)
        && (k.contains(|c: char| c.is_ascii_lowercase())
            || NEEDED.contains(&k)
            || NEEDED_OPENINGS.iter().any(|o| k.starts_with(o))
            || NEEDED_ENDINGS.iter().any(|e| k.ends_with(e)))
}

// `c` with none of what its caller's `make` took: [`STRIPPED`], and what of this process's environment is not [`needed`]. Asked of
// a runner's start and its own replacement, and of each `make`, brief and builder it starts. What the command sets for itself is
// set after it.
pub fn no_caller_words(c: &mut Command) {
    no_words_of(c, std::env::vars_os().map(|(k, _)| k));
}

// [`no_caller_words`] of a caller whose environment holds `names`.
pub fn no_words_of(c: &mut Command, names: impl Iterator<Item = std::ffi::OsString>) {
    for &k in STRIPPED {
        c.env_remove(k);
    }
    for k in names.filter(|k| !needed(&k.to_string_lossy())) {
        c.env_remove(k);
    }
}

// `c` with none of its caller's builder settings (502 T28): a runner started from a builder's shell serves the
// pool's default tokens. Asked at the runner's start and its own replacement, so nothing it runs inherits them.
pub fn no_builder_settings(c: &mut Command) {
    c.env_remove(karo_gate_rustc_base::BUILD_TOKENS);
    // a base handed to the check or the landing that started this is not its work's
    c.env_remove(karo_gate_core::delta_base::VAR);
}

// The attempts' directory, in the lane's directory.
pub const ATTEMPTS: &str = "attempts";

// A `make` in the lane's tree, without its caller's words ([`no_caller_words`]) and with those of `env`.
#[must_use]
pub fn in_tree(tree: &Path, args: &[&str], env: &[(&str, &str)]) -> Command {
    program_in(tree, Path::new("make"), args, env)
}

// [`in_tree`] of another program than `make`, such as the tree's gate launcher.
#[must_use]
pub fn program_in(tree: &Path, program: &Path, args: &[&str], env: &[(&str, &str)]) -> Command {
    let mut c = Command::new(program);
    c.args(args).current_dir(tree).stdin(Stdio::null());
    no_caller_words(&mut c);
    // `make static` then lints only the crates changed since main, not the whole workspace
    c.env("LINT_OWN", branches::MAIN);
    // PROCESS: WORK_COMPARED_WITH_DEVELOP.landing_from_main
    // ...and every check reads its delta from main, as an empty base says: what the lane tests lands there
    c.env(karo_gate_core::delta_base::VAR, "");
    // the lane waits on these builds, so they take the build slot and the job tokens kept for the critical path
    c.env(karo_gate_rustc_base::BUILD_CRITICAL, "1");
    c.envs(env.iter().copied());
    c
}

// A command's exit, stdout and stderr; one that could not start is exit -1, its error the stderr.
#[must_use]
pub fn outcome(o: std::io::Result<std::process::Output>) -> (i32, String, String) {
    match o {
        Ok(o) => (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        ),
        Err(e) => (-1, String::new(), e.to_string()),
    }
}

// `run` run to its end, its output on `out` and `err`: its exit, -1 where it has none or could not start. An answer given in its place
// (`karo_os::spawn::answering`) is written there the same, so that a test says what a `make` of the lane's tree would.
#[must_use]
pub fn ended(run: Command, kept: (File, File)) -> i32 {
    ran(run, kept, |mut c| c.wait()).map_or(-1, |s| s.code().unwrap_or(-1))
}

// [`ended`], and once more where the external drive went away under the run: for a run whose caller reads its exit and its output and no
// more. What the first run wrote is taken off the files.
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red
#[must_use]
pub fn settled(run: impl Fn() -> Command, (out, err): (File, File)) -> i32 {
    let handles = || Some((out.try_clone().ok()?, err.try_clone().ok()?));
    let began = [&out, &err].map(|f| f.metadata().map_or(0, |m| m.len()));
    let once = || handles().map_or(-1, |kept| ended(run(), kept));
    let code = once();
    let gone = || {
        [&out, &err]
            .iter()
            .any(|f| drive::refusal(&text_of(f)).is_some())
    };
    if code == 0 || !gone() {
        return code;
    }
    for (mut f, at) in [&out, &err].into_iter().zip(began) {
        let _ = f.set_len(at).and_then(|()| f.seek(SeekFrom::Start(at)));
    }
    once()
}

// What the file open as `f` holds, whichever way it was opened; empty where it cannot be read.
fn text_of(f: &File) -> String {
    let held = std::fs::read(format!("/proc/self/fd/{}", f.as_raw_fd()));
    String::from_utf8_lossy(&held.unwrap_or_default()).into_owned()
}

// [`ended`]'s run, its child waited for by `wait`, which an answer given in its place has none for. The build folder of a runner's tree is
// put where the settings say first, and a red run that the external drive went away under gets the line that says so ([`drive`]).
//
// # Errors
//
// The start's, `wait`'s, or the answer's that could not be written.
pub fn ran(
    mut run: Command,
    (mut out, mut err): (File, File),
    wait: impl FnOnce(Child) -> std::io::Result<ExitStatus>,
) -> std::io::Result<ExitStatus> {
    if let Some(given) = karo_os::spawn::given(&run, "") {
        let kept = out.write_all(&given.stdout);
        return kept
            .and_then(|()| err.write_all(&given.stderr))
            .map(|()| given.status);
    }
    let (folder, said) = run.get_current_dir().map(drive::begun).unwrap_or_default();
    let _ = err.write_all(said.as_bytes());
    let Some((folder, mut after)) = folder.zip(err.try_clone().ok()) else {
        return run.stdout(out).stderr(err).spawn().and_then(wait);
    };
    let both = [out.try_clone(), err.try_clone()];
    let status = run.stdout(out).stderr(err).spawn().and_then(wait)?;
    if !status.success() {
        let text: String = both.iter().flatten().map(text_of).collect();
        if let Some(line) = folder.lost(&text) {
            after.write_all(line.as_bytes())?;
        }
    }
    Ok(status)
}

// `make arbiter-ask SUBJECT= WHY= FILES=` run in `tree` under the spec directory `spec`, its output kept beside `attempt`
// (`.arbiter.log`). Returns what an owed line says of it: the bundle to dispatch the round arbiter on, or the ask to make by hand
// where it failed.
pub fn ask_in(
    tree: &Path,
    spec: &str,
    subject: &str,
    why: &str,
    files: &str,
    attempt: &str,
) -> String {
    let spec_dir = karo_gate_core::spec_dir::rel(tree, spec);
    let env = [
        ("SPECIFY_FEATURE", spec),
        ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
    ];
    let words = [
        "--no-print-directory".to_owned(),
        "arbiter-ask".to_owned(),
        format!("SUBJECT={subject}"),
        format!("WHY={why}"),
        format!("FILES={files}"),
    ];
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let (code, out, err) = outcome(in_tree(tree, &words, &env).output());
    let kept = format!("{attempt}.arbiter.log");
    let _ = std::fs::write(&kept, format!("{out}{err}"));
    match (code, tripwire::manifest(&out)) {
        (0, Some(m)) => format!("dispatch round-arbiter on {m}"),
        (0, None) => format!("dispatch round-arbiter on the bundle its output names ({kept})"),
        _ => format!(
            "make arbiter-ask SUBJECT={subject} FILES=\"{files}\" failed (exit {code}: {}), its output {kept}: ask it by hand, then dispatch round-arbiter on its bundle",
            err.lines().next().unwrap_or_default().trim()
        ),
    }
}

// The variable every attempt's `make land` is told its own attempt in: `<batch>-<n>`.
pub const ATTEMPT: &str = "KARO_LANE_ATTEMPT";
// The variable a fix-up's attempt is told what it keeps in: `<the fix-up's sha> <batch>-<red attempt> <check,check>`.
pub const ACROSS: &str = "KARO_KEPT_ACROSS";

#[cfg(test)]
mod tests;

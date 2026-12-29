// The gate program that answers another area's verb. `karo-gate` is one program an area (`karo-gate-task`, `karo-gate-land`, ...), so code
// that runs its own executable (`std::env::current_exe`) with a verb of another area is answered `no subcommand land`, and what it
// asked for is not done. So a call that runs the gate names the area whose verb it asks. A program that runs ITSELF again with a verb
// of its own (the sampler's worker, the page queue, the lane's runner) needs none of this.

use std::path::{Path, PathBuf};

// The area of `land`, `tick` and `backup-push`; `rust/gate/src/tests.rs` holds each name here to its program and the verbs asked of it.
pub const LAND: &str = "land";
// The area of `measure`.
pub const MEASURE: &str = "measure";

// A BUILDER'S OWN PROGRAM IS BUILT FROM ITS TREE'S TEST BUILD, `testkit` on (`scripts/gates/karo-gate.sh`, S134), so that it compiles the
// edited crates and links, and not every crate again for one feature. What a test must not take from the process it runs in - the
// environment, a session's bundles, the whole registry - a program must, and [`real`] tells the two apart at run time. So no code asks it
// of the compiler: `check tree-scans` refuses `cfg(not(any(test, feature = "testkit")))` anywhere but here.
#[cfg(any(test, feature = "testkit"))]
static STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(any(test, feature = "testkit"))]
thread_local! {
    static AS_PROGRAM: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

// Said first by the `main` of every program of the gate: this process is one, and no test. The guard's shared crates are told too.
pub fn started() {
    karo_text::env::started();
    #[cfg(any(test, feature = "testkit"))]
    STARTED.store(true, std::sync::atomic::Ordering::Relaxed);
}

// Whether this process is a program of the gate, and no test.
#[cfg(not(any(test, feature = "testkit")))]
#[must_use]
pub fn real() -> bool {
    true
}

#[cfg(any(test, feature = "testkit"))]
#[must_use]
pub fn real() -> bool {
    STARTED.load(std::sync::atomic::Ordering::Relaxed) || AS_PROGRAM.with(std::cell::Cell::get)
}

// `f` run as a program runs it, on this thread only.
#[cfg(any(test, feature = "testkit"))]
pub fn as_program<R>(f: impl FnOnce() -> R) -> R {
    AS_PROGRAM.with(|a| a.set(true));
    let out = f();
    AS_PROGRAM.with(|a| a.set(false));
    out
}

// The process's variable `name`; none in a test, which names what it reads on its own thread.
#[must_use]
pub fn env(name: &str) -> Option<String> {
    real().then(|| std::env::var(name).ok()).flatten()
}

// The program that answers `area`'s verbs, for this process running as `exe`: `exe` where it is `karo-gate`, which answers every verb,
// or `area`'s own program; the launcher of the tree it was started from (`KARO_GATE_TREE`, which the launcher sets on every exec; the
// working directory where unset) where it is another area's, or a gate whose file a newer build replaced. Any other program (a test's
// harness or stand-in) is itself.
#[must_use]
pub fn answering(exe: &Path, area: &str) -> PathBuf {
    let here = || std::env::current_dir().unwrap_or_default();
    let tree = std::env::var_os(crate::build::TREE).map_or_else(here, PathBuf::from);
    answering_in(exe, area, &tree)
}

// [`answering`], the launcher that of `tree`: a caller that holds its environment as a value reads the tree from it.
#[must_use]
pub fn answering_in(exe: &Path, area: &str, tree: &Path) -> PathBuf {
    if is_gate(exe) && !answers(exe, area) {
        return karo_os::kept_build::launcher(tree);
    }
    exe.to_path_buf()
}

// Whether `exe` is `karo-gate` or an area's program of it, its name as the kernel gives it (`karo-gate-task (deleted)` once a newer build
// took its place). A test harness's name holds underscores (`karo_gate_core-<hash>`), so it is none.
#[must_use]
pub fn is_gate(exe: &Path) -> bool {
    let name = name(exe);
    let name = name.strip_suffix(" (deleted)").unwrap_or(&name);
    name == "karo-gate" || name.starts_with("karo-gate-")
}

fn answers(exe: &Path, area: &str) -> bool {
    let name = name(exe);
    name == "karo-gate" || name.strip_prefix("karo-gate-") == Some(area)
}

fn name(exe: &Path) -> String {
    exe.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

// The tools' `scripts/` a command for `tree` starts: the tree's own where it holds the gates, else those kept beside the running
// program `exe` - another project's tree holds none (S2838). With neither, the tree's, so the failure names it.
// PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
#[must_use]
pub fn scripts_for(tree: &Path, exe: Option<&Path>) -> PathBuf {
    let own = tree.join("scripts");
    let kept = exe.and_then(Path::parent).map(|d| d.join("scripts"));
    match kept {
        Some(kept) if !own.join("gates").is_dir() && kept.join("gates").is_dir() => kept,
        _ => own,
    }
}

#[cfg(test)]
mod tests;

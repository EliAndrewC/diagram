// THE RUNS OF THE CHECKS' PROGRAMS: a program run to its exit (`run_in`; its pipes read by `drain.rs`), watched past its bound where a
// test run asks (`run_seen`, `alive.rs`), every cargo call's words, environment and build slot (`cargo_call`, `cargo_in`,
// `cargo_small`), a crate's watched `cargo test` (`tested`), and the leak check on a test run's `TMPDIR` (`leak_checked`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use karo_gate_rustc_base::why;
use karo_os::tempdir::TempDir;

use super::tmpfs::{self, Tmpfs};
use super::{
    again, alive, drain, git_starts, left, only, own, own_writes, shown, slot, spent, test_args,
    World,
};

pub(super) struct Ran {
    pub(super) code: i32,
    pub(super) stdout: String,
    pub(super) stderr: String,
}

pub(super) fn run(program: &str, args: &[String], env: &BTreeMap<String, String>) -> Ran {
    run_in(None, program, args, env)
}

// `run`, from `dir` when one is given: cargo reads `.cargo/config.toml` (which names the linker) from its working directory up, so
// every cargo call runs from the tree's root, whatever directory started `karo-gate rust`.
pub(super) fn run_in(
    dir: Option<&Path>,
    program: &str,
    args: &[String],
    env: &BTreeMap<String, String>,
) -> Ran {
    run_seen(dir, program, args, env, None).0
}

// `run_in`, watched where a `bound` is given (a test run, `alive.rs`), with the path of the record of a run past its bound. A run past
// its ceiling is killed and red.
pub(super) fn run_seen(
    dir: Option<&Path>,
    program: &str,
    args: &[String],
    env: &BTreeMap<String, String>,
    bound: Option<&alive::Bound>,
) -> (Ran, Option<PathBuf>) {
    // a test's fake program answers here, nothing started; no other build asks
    #[cfg(test)]
    if let Some(ran) = super::tests::fakes::answer(dir, program, args, env, "") {
        return (ran, None);
    }
    #[cfg(test)]
    super::tests::fakes::started(env);
    // a run whose TMPDIR is a tmpfs mount point starts through the namespaces' wrap (`tmpfs.rs`)
    let at = env
        .get(tmpfs::WRAP)
        .and(env.get("TMPDIR"))
        .map(PathBuf::from);
    let (exe, words) = match &at {
        Some(at) => tmpfs::wrapped(at, program, args),
        None => (program.to_owned(), args.to_vec()),
    };
    let mut command = Command::new(exe);
    if let Some(dir) = dir {
        command.current_dir(dir);
    }
    // `KARO_GATE_TREE`, taken out below, names this run's tree, and a crate's own tests would read it as theirs. The run ends at the
    // program's exit, not at its pipes' end, which a process it left behind can hold open (`drain.rs`).
    // Cargo can run for minutes, so this process's freed memory is given back to the system before the wait.
    karo_os::arena::settle();
    command.args(words).envs(env);
    let started = command
        .env_remove("KARO_GATE_TREE")
        .env_remove(tmpfs::WRAP)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    match started {
        Ok(mut child) => {
            let out =
                drain::Reader::start(child.stdout.take().unwrap_or_else(|| unreachable!("piped")));
            let err =
                drain::Reader::start(child.stderr.take().unwrap_or_else(|| unreachable!("piped")));
            let watch = bound.map(|b| b.watch(child.id(), program, out.seen()));
            spent::ended(child.id());
            let status = child.wait();
            let caught = watch.map(alive::Watch::ended).unwrap_or_default();
            let (mut stdout, mut stderr) = drain::ended(program, &out, &err);
            let mut code = status.ok().and_then(|s| s.code()).unwrap_or(1);
            // a run past its bound names what it stood in, in the check's output
            if let Some(line) = caught.slow {
                stderr.push_str(&line);
            }
            // a run killed at its ceiling is red, its line last, where a shown tail keeps it
            if let Some(line) = caught.ceiling {
                code = 1;
                stderr.push_str(&line);
            }
            if env.contains_key(why::ASK.0) {
                (stdout, stderr) = why::taken(stdout, &stderr);
            }
            let ran = Ran {
                code,
                stdout,
                stderr,
            };
            (ran, caught.record)
        }
        Err(e) => (
            Ran {
                code: 127,
                stdout: String::new(),
                stderr: format!("cannot start {program}: {e}\n"),
            },
            None,
        ),
    }
}

pub(super) fn cargo(world: &World, args: &[&str], manifest: &Path, after: &[&str]) -> Ran {
    cargo_in(world, args, manifest, after, None)
}

// A cargo call's words and its environment, as every cargo call of the checks has them: the manifest named, the tree's own target
// directory, its tests' `TMPDIR` set to `tmp` where one is given. One function makes both, so that each call finds the
// last one's build fresh: with a word or a variable apart cargo would build the crate twice.
pub(super) fn cargo_call(
    world: &World,
    args: &[&str],
    manifest: &Path,
    after: &[&str],
    tmp: Option<&Path>,
) -> (Vec<String>, BTreeMap<String, String>) {
    let mut all = own(args);
    all.push("--manifest-path".to_owned());
    all.push(manifest.display().to_string());
    if !after.is_empty() {
        all.push("--".to_owned());
        all.extend(own(after));
    }
    let target = world
        .target_override
        .clone()
        .unwrap_or_else(|| world.target.display().to_string());
    let mut env = BTreeMap::from([("CARGO_TARGET_DIR".to_owned(), target)]);
    if let Some(tmp) = tmp {
        tests_tmp(&mut env, tmp);
    }
    why::ask(&all, &mut env);
    (all, env)
}

// A test run's own environment: its `TMPDIR`, and git told not to fsync (`core.fsync=none`, through `GIT_CONFIG_*`), since the
// throwaway repositories its fixtures make there are never read after a crash. WHY: on a loaded machine git in the tests' directories
// made most of the container's wait on the disk though it wrote little, and without the fsyncs a loop of fixtures forces about a tenth
// of the journal commits (`F462/measurements/2026-11-28/t563-fsync-tmpfs/`). Every test runner sets it (`cargo_call`,
// `side.rs`, `cover.rs`, `times.rs`); a test of git's own durability would set its own. A `tmp` that is a tmpfs mount point
// (`Tmpfs::dir`) marks the run for the namespaces' wrap, which `run_seen` takes.
pub(super) fn tests_tmp(env: &mut BTreeMap<String, String>, tmp: &Path) {
    env.insert("TMPDIR".to_owned(), tmp.display().to_string());
    if tmpfs::listing(tmp).exists() {
        env.insert(tmpfs::WRAP.to_owned(), "1".to_owned());
    }
    for (k, v) in UNSYNCED_GIT {
        env.insert(k.to_owned(), v.to_owned());
    }
}

// The environment entries that turn git's fsyncs off (`tests_tmp`).
pub(super) const UNSYNCED_GIT: [(&str, &str); 3] = [
    ("GIT_CONFIG_COUNT", "1"),
    ("GIT_CONFIG_KEY_0", "core.fsync"),
    ("GIT_CONFIG_VALUE_0", "none"),
];

// `cargo`, its tests' `TMPDIR` set to `tmp` where one is given (`leak_checked`).
pub(super) fn cargo_in(
    world: &World,
    args: &[&str],
    manifest: &Path,
    after: &[&str],
    tmp: Option<&Path>,
) -> Ran {
    // every cargo call that compiles holds a build slot for its length; `cargo fmt` compiles nothing
    let compiles = args.first() != Some(&"fmt");
    let call = cargo_call(world, args, manifest, after, tmp);
    cargo_seen(world, call, None, compiles).0
}

// A `call` of cargo ([`cargo_call`]), watched where a `bound` is given (`run_seen`); a build slot held for its length where it `compiles`.
fn cargo_seen(
    world: &World,
    (all, mut env): (Vec<String>, BTreeMap<String, String>),
    bound: Option<&alive::Bound>,
    compiles: bool,
) -> (Ran, Option<PathBuf>) {
    let _slot = compiles.then(|| {
        let slot = slot::around(world, &all, &mut env);
        world.shared.wrap(world, &all, &mut env);
        slot
    });
    run_seen(Some(&world.root), &world.cargo, &all, &env, bound)
}

// The word that names a crate's test targets to `cargo test`, in a build and in its run alike, so that cargo looks for no doctest: none can
// stand, since one lives in a `///` or `//!` comment and this repository allows only plain `//`. A build without it compiles the crate's own
// library beside its test program, for those doctests alone.
// PROCESS: CODE_COMMENT_SAYS_WHY.no_doctest
pub(super) const TESTS: &str = "--tests";

// A crate's `cargo test`, watched (`alive.rs`): its result, the record of a run past its bound, and how many real `git` its tests started,
// red where a module holds too many that do (`git_starts.rs`): promotion asks `develop` by such a run whether it fails a test too.
//
// THE SLOT ONLY WHILE CARGO COMPILES: where its test build is already `built` (`stepped` asks it first, under the slot, or the binary
// key's build did) the run compiles nothing, so it runs without a slot; held through such runs, the slots spent about a sixth of their
// time on tests while other trees waited to compile. A run whose build was not asked first (`built` false, as `check` in `rustc.rs`
// calls it) compiles, so it holds the slot for its length. The run names its test targets ([`TESTS`]).
pub(super) fn tested(
    world: &World,
    cmd: &str,
    manifest: &Path,
    built: bool,
) -> (Ran, Option<PathBuf>, usize) {
    let mut words = test_args(cmd, manifest, false);
    words.insert(1, TESTS.to_owned());
    // promotion runs every program of the crate, so that each failed test is named and may be run again (`again.rs`)
    if again::asked(world) {
        words.insert(1, "--no-fail-fast".to_owned());
    }
    let args: Vec<&str> = words.iter().map(String::as_str).collect();
    // a filtered run's words after cargo's `--`, to every test binary (`only.rs`), and libtest's pretty lines, one as each test ends,
    // so that a run past its bound names the tests still running in full (`alive/unended.rs`): stable words, unlike the per-test
    // times', and taken back out of the output the checks read
    let mut only: Vec<&str> = world.only_of(manifest).iter().map(String::as_str).collect();
    only.extend(PRETTY);
    let bound = alive::Bound::of(world, manifest);
    let told = TempDir::new("rust-git-starts");
    let git = told.path().join("git");
    let seen = |after: &[&str], tmp: &Path, compiles: bool| {
        let (all, mut env) = cargo_call(world, &args, manifest, after, Some(tmp));
        env.insert(git_starts::TO.to_owned(), git.display().to_string());
        cargo_seen(world, (all, env), Some(&bound), compiles)
    };
    let mut caught = None;
    let mut ran = leak_checked(&world.tmpfs, manifest, |tmp| {
        let (ran, got) = seen(&only, tmp, !built);
        caught = got;
        ran
    });
    ran.stdout = only::read_of(world.only_of(manifest), &ran.stdout).0;
    let mut ran = again::once(world, manifest, ran, |names| {
        let mut names: Vec<&str> = names.iter().map(String::as_str).collect();
        names.extend(PRETTY);
        let mut ran = leak_checked(&world.tmpfs, manifest, |tmp| seen(&names, tmp, false).0);
        ran.stdout = alive::split(&ran.stdout).0;
        ran
    });
    let starts = git_starts::judged(world, manifest, &git, &mut ran);
    (ran, caught, starts)
}

// libtest's pretty format, after cargo's `--quiet` (which hands the harness `-q`): the last format named stands.
const PRETTY: [&str; 2] = ["--format", "pretty"];

// `cargo`, for a test build told to compile its crate alone and for any lint pass with something to compile (`kept/alone.rs`): the
// small lane, or a wide slot free at that instant where the lane is held (`slot.rs`'s `around_small`), never a place in the wide queue.
pub(super) fn cargo_small(world: &World, args: &[&str], manifest: &Path, after: &[&str]) -> Ran {
    let (all, mut env) = cargo_call(world, args, manifest, after, None);
    let _slot = slot::around_small(world, manifest, &all, &mut env);
    world.shared.wrap(world, &all, &mut env);
    run_in(Some(&world.root), &world.cargo, &all, &env)
}

// [`cargo_small`] for a pass that rewrites its crate (clippy's `--fix`): the slot is taken first, so that the code the rewrite is
// vouched for is read after the wait for it, not before (`own_writes.rs`). `held` is called once the slot is, before the pass begins.
pub(super) fn cargo_fix(
    world: &World,
    args: &[&str],
    manifest: &Path,
    after: &[&str],
    held: &mut dyn FnMut(),
) -> Ran {
    let (all, mut env) = cargo_call(world, args, manifest, after, None);
    let _slot = slot::around_small(world, manifest, &all, &mut env);
    world.shared.one_path(world, &all, &mut env);
    held();
    own_writes::own_in(world, &[shown(world, manifest)], || {
        run_in(Some(&world.root), &world.cargo, &all, &env)
    })
}

// `cargo`, for a build told it has nothing to compile (`kept/alone.rs`): no slot and no token of the pool, so it never waits behind a
// compile. It runs at `-j 1`, so that a wrong telling starts one rustc past the pool's count and no more.
pub(super) fn cargo_current(world: &World, args: &[&str], manifest: &Path, after: &[&str]) -> Ran {
    let (all, mut env) = cargo_call(world, args, manifest, after, None);
    slot::jobs::set(&mut env, slot::jobs::ALONE);
    world.shared.one_path(world, &all, &mut env);
    run_in(Some(&world.root), &world.cargo, &all, &env)
}

// Whether the entry `n` of the tests' TMPDIR is one they left. Two are not: the one directory a whole test process shares
// (`beside_binary`), which nothing in the process outlives to remove, and the subdirectory the tests' `TempDir`s are made in, whose
// entries are named each by itself. Both go with the run's directory. A function, not a closure of `leak_checked`: that is generic over
// its run, so a closure in it is one function a caller, and coverage would count each caller whose run left nothing as a line no test
// reaches.
fn leaked(n: &String) -> bool {
    let subdir = karo_os::tempdir::SUBDIR;
    match n.split_once('/') {
        None => n != karo_os::tempdir::SHARED && n != subdir,
        Some((first, _)) => first == subdir,
    }
}

// THE LEAK PIN: a crate's tests run with their own `TMPDIR`, a fresh directory of this run, and anything a test leaves in it fails the
// crate, by name, with the fix. Unchecked, scratch directories that tests never remove fill the disk: they once came to over a hundred
// gigabytes.
//
// The directory is under the temp directory, in `TempDir`'s own subdirectory, so a fixture check that knows a test by its `/tmp/` path
// still does. A SIGKILL cannot be caught, so a killed test's `Drop` never runs: this runner holds the directory in a `TempDir` and
// removes it whole after every run, so a killed test's leftovers go too, and only a SIGKILL of the runner itself leaves its one
// directory. A process the tests left running, found by that `TMPDIR` in its environment, fails the crate too, named, and is ended
// (`left.rs`).
// PROCESS: `COMPILER_RUNS_SUPERVISED.leaks_named`
pub(super) fn leak_checked(tmpfs: &Tmpfs, manifest: &Path, go: impl FnOnce(&Path) -> Ran) -> Ran {
    let name = manifest
        .parent()
        .and_then(Path::file_name)
        .unwrap_or_default();
    let tmp = TempDir::new(&format!("rust-tests-{}", name.to_string_lossy()));
    // the tests' TMPDIR: the run's directory, or a tmpfs's mount point where the runs wrap, read through their listing
    let tests = tmpfs.dir(&tmp);
    let mut done = go(&tests);
    let left: Vec<String> = tmpfs::left(&tests).into_iter().filter(leaked).collect();
    // a process the tests left running, found by this run's TMPDIR in its environment, named and ended (`left.rs`)
    let procs = left::ended(&tests, tmpfs.grace);
    drop(tmp);
    if !procs.is_empty() {
        done.code = if done.code == 0 { 1 } else { done.code };
        let _ = writeln!(
            done.stderr,
            "rust-checks: the tests left {} process{} running after they ended, now killed: {}\n  fix: kill and wait what a test \
             starts (`child.kill()` then `child.wait()`, or a guard whose Drop does both), and a stand-in shell that starts a \
             background process waits on it before it exits",
            procs.len(),
            if procs.len() == 1 { "" } else { "es" },
            procs.join(", ")
        );
    }
    if !left.is_empty() {
        done.code = if done.code == 0 { 1 } else { done.code };
        let _ = writeln!(
            done.stderr,
            "rust-checks: the tests left {} entr{} in their TMPDIR, which they must remove: {}\n  fix: hold the directory in an \
             `karo_os::tempdir::TempDir` (`TempDir::new(tag)`, or `checks::scratch(tag)`) for as long as the test uses it, so \
             its Drop removes it on a return, a `?` or a panic",
            left.len(),
            if left.len() == 1 { "y" } else { "ies" },
            left.join(", ")
        );
    }
    done
}

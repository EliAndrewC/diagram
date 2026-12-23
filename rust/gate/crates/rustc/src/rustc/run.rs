// THE RUNS OF THE CHECKS' PROGRAMS (moved from `rustc.rs` by feature 451 T463, which took it past the 1,000-line bar): a program run to
// its exit (`run_in`; its pipes read to their end by `drain.rs`), watched past its bound where a test run asks (`run_seen`, `alive.rs`),
// every cargo call's words, environment and build slot (`cargo_call`, `cargo_in`, `cargo_small`), a crate's watched `cargo test`
// (`tested`), and the leak pin on a test run's `TMPDIR` (`leak_checked`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use l7r_base::tempdir::TempDir;

use super::tmpfs::{self, Tmpfs};
use super::{alive, drain, left, own, own_writes, shown, slot, test_args, World};

pub(super) struct Ran {
    pub(super) code: i32,
    pub(super) stdout: String,
    pub(super) stderr: String,
}

pub(super) fn run(program: &str, args: &[String], env: &BTreeMap<String, String>) -> Ran {
    run_in(None, program, args, env)
}

// `run`, from `dir` when one is given: cargo reads `.cargo/config.toml` (rust-lld, feature 449 T96) from its working directory up, so
// every cargo call runs from the tree's root, whatever directory started `l7r-gate rust`.
pub(super) fn run_in(
    dir: Option<&Path>,
    program: &str,
    args: &[String],
    env: &BTreeMap<String, String>,
) -> Ran {
    run_seen(dir, program, args, env, None).0
}

// `run_in`, watched where a `bound` is given (a test run, `alive.rs`, feature 451 T463): the record of a run past its bound, its path;
// a run past its ceiling killed and red (461 T107).
pub(super) fn run_seen(
    dir: Option<&Path>,
    program: &str,
    args: &[String],
    env: &BTreeMap<String, String>,
    bound: Option<&alive::Bound>,
) -> (Ran, Option<PathBuf>) {
    // a run whose TMPDIR is a tmpfs mount point starts through the namespaces' wrap (`tmpfs.rs`, 462 T565)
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
    // a crate's own tests read this tree-from-wrapper variable, and it is this run's, not theirs; the run ends at the program's exit,
    // not at its pipes' end, which a process it left behind can hold (451 T364, `drain.rs`)
    // cargo's minutes are waited out with this process's freed memory given back (502 T26)
    l7r_base::arena::settle();
    command.args(words).envs(env);
    // the caller's builder counts are no test's (502 T28): here once, for every crate's test run
    for k in l7r_gate_rustc_base::BUILDER_COUNTS {
        command.env_remove(k);
    }
    let started = command
        .env_remove("L7R_GATE_TREE")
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
            let status = child.wait();
            let caught = watch.map(alive::Watch::ended).unwrap_or_default();
            let (stdout, mut stderr) = drain::ended(program, &out, &err);
            let mut code = status.ok().and_then(|s| s.code()).unwrap_or(1);
            // a run past its bound names what it stood in, in the check's output (497 T10)
            if let Some(line) = caught.slow {
                stderr.push_str(&line);
            }
            // a run killed at its ceiling is red, its line last, where a shown tail keeps it (461 T107)
            if let Some(line) = caught.ceiling {
                code = 1;
                stderr.push_str(&line);
            }
            (
                Ran {
                    code,
                    stdout,
                    stderr,
                },
                caught.record,
            )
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
// directory, its tests' `TMPDIR` set to `tmp` where one is given. One builder of both (feature 451 T316), so the pre-warm's test build
// (`prewarm.rs`) is the build a real run then finds fresh: a word or a variable apart and cargo would build the crate twice.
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
    (all, env)
}

// A test run's own environment: its `TMPDIR`, and git told not to fsync (`core.fsync=none`, through `GIT_CONFIG_*`), for the
// throwaway repositories its fixtures make there are never read after a crash. WHY (462 T563): over 25 minutes at load about 30 git
// in the tests' TMPDIRs was 67% of the container's IO-wait time though it wrote 0.06 GB (462 T562's record); at load 30-84 with four
// copies of the shared, guard, lane and task suites at once their summed wall time went 56.8 s to 52.2 s, two windows each, a gain
// about the noise's size, and a 40-fixture loop alone forced 2-3 journal commits against 26-32 (T562), measured 2026-11-28 (`docs/records/measurements/2026-11-28/t563-fsync-tmpfs/`). Every test runner sets it (`cargo_call`, `side.rs`,
// `cover.rs`, `times.rs`); a test of git's own durability would set its own. A `tmp` that is a tmpfs mount point (`Tmpfs::dir`) marks
// the run for the namespaces' wrap, which `run_seen` takes (462 T565).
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
    // every cargo call that compiles holds a build slot for its length (feature 451 T284); `cargo fmt` compiles nothing
    let compiles = args.first() != Some(&"fmt");
    cargo_seen(world, args, manifest, after, tmp, None, compiles).0
}

// `cargo_in`, watched where a `bound` is given (`run_seen`); a build slot held for its length where it `compiles`.
pub(super) fn cargo_seen(
    world: &World,
    args: &[&str],
    manifest: &Path,
    after: &[&str],
    tmp: Option<&Path>,
    bound: Option<&alive::Bound>,
    compiles: bool,
) -> (Ran, Option<PathBuf>) {
    let (all, mut env) = cargo_call(world, args, manifest, after, tmp);
    let _slot = compiles.then(|| slot::around(world, &all, &mut env));
    run_seen(Some(&world.root), &world.cargo, &all, &env, bound)
}

// A crate's `cargo test`, watched (`alive.rs`, feature 451 T463): its result, and the record of a run past its bound.
//
// THE SLOT ONLY WHILE CARGO COMPILES (461 T252): where its test build is already `built` (`stepped` asks it first, under the slot,
// or the binary key's build did) the run compiles nothing, and holding a wide slot through it held 133.0 of 789.0 slot minutes
// 2026-11-30 04:43Z-11:43Z, 17% of them (461 T259, 979c462f30), while other trees waited 538.7 min (461 T249, `docs/records/measurements/2026-11-30/build-slots/`),
// so it runs without one. The run names its test targets (`--tests`), so cargo runs no doctest (477 T574): none can stand, as no doc
// comment does since the one comment form's sweep (477 T580). A run with no build before it (`check`) compiles, so it holds the slot
// for its length as before.
pub(super) fn tested(
    world: &World,
    cmd: &str,
    manifest: &Path,
    built: bool,
) -> (Ran, Option<PathBuf>) {
    let mut words = test_args(cmd, manifest, false);
    words.insert(1, "--tests".to_owned());
    let args: Vec<&str> = words.iter().map(String::as_str).collect();
    // a filtered run's words after cargo's `--`, to every test binary (`only.rs`, feature 451 T435)
    // and libtest's pretty lines, a test's as it ends, so a run past its bound names the tests still running in full (497 T10,
    // `alive/unended.rs`): stable words, unlike the per-test times', and taken back out of the output the checks read
    let mut only: Vec<&str> = world.only_of(manifest).iter().map(String::as_str).collect();
    only.extend(PRETTY);
    let bound = alive::Bound::of(world, manifest);
    let mut caught = None;
    let mut ran = leak_checked(&world.tmpfs, manifest, |tmp| {
        let (ran, got) = cargo_seen(
            world,
            &args,
            manifest,
            &only,
            Some(tmp),
            Some(&bound),
            !built,
        );
        caught = got;
        ran
    });
    ran.stdout = alive::split(&ran.stdout).0;
    (ran, caught)
}

// libtest's pretty format, after cargo's `--quiet` (which hands the harness `-q`): the last format named stands.
const PRETTY: [&str; 2] = ["--format", "pretty"];

// `cargo`, for a test build or a lint pass told to compile its crate alone (feature 451 T347 and T355, `kept/alone.rs`): the small
// lane, or a wide slot free at that instant where the lane is held (feature 451 T425, `slot.rs`'s `around_small`), never a place
// in the wide queue.
pub(super) fn cargo_small(world: &World, args: &[&str], manifest: &Path, after: &[&str]) -> Ran {
    let (all, mut env) = cargo_call(world, args, manifest, after, None);
    let _slot = slot::around_small(world, manifest, &all, &mut env);
    run_in(Some(&world.root), &world.cargo, &all, &env)
}

// [`cargo_small`] for a pass that rewrites its crate (clippy's `--fix`): the slot taken first, so the code the rewrite is vouched for
// is read after the wait for it, not before (494 T72, `own_writes.rs`).
pub(super) fn cargo_fix(world: &World, args: &[&str], manifest: &Path, after: &[&str]) -> Ran {
    let (all, mut env) = cargo_call(world, args, manifest, after, None);
    let _slot = slot::around_small(world, manifest, &all, &mut env);
    own_writes::own_in(world, &[shown(world, manifest)], || {
        run_in(Some(&world.root), &world.cargo, &all, &env)
    })
}

// `cargo`, for a build told it has nothing to compile (489 T47, `kept/alone.rs`): no slot and no token of the pool, so it never
// waits behind a compile; at -j 1, so a wrong telling starts one rustc past the pool's count and no more.
pub(super) fn cargo_current(world: &World, args: &[&str], manifest: &Path, after: &[&str]) -> Ran {
    let (all, mut env) = cargo_call(world, args, manifest, after, None);
    slot::jobs::set(&mut env, slot::jobs::ALONE);
    run_in(Some(&world.root), &world.cargo, &all, &env)
}

// Whether the entry `n` of the tests' TMPDIR is one they left: not the one directory a whole test process shares (`beside_binary`),
// which nothing in the process outlives to remove, nor the tests' `TempDir`s' own subdirectory (462 T371), each named by what is
// inside it - both go with the run's directory. A function, not a closure of `leak_checked`: that is generic over its run, so a
// closure in it is one function a caller, and coverage counts each caller whose run left nothing as a line no test reaches
// (462 T565, batch 462-12's gate).
fn leaked(n: &String) -> bool {
    let subdir = l7r_base::tempdir::SUBDIR;
    match n.split_once('/') {
        None => n != l7r_base::tempdir::SHARED && n != subdir,
        Some((first, _)) => first == subdir,
    }
}

// THE LEAK PIN (feature 449 T101): a crate's tests run with their own `TMPDIR`, a fresh directory of this run, and anything a test
// leaves in it fails the crate, by name, with the fix. The checks and tests that never removed their scratch directories left about
// 329,000 of them, roughly 126 GB, in the GM's `/tmp` (2026-11-11).
//
// The directory is under the temp directory (in `TempDir`'s own subdirectory since 462 T371), so a fixture check that knows a test by
// its `/tmp/` path still does. A SIGKILL cannot be caught, so a killed test's `Drop` never runs: this runner holds the directory in a
// `TempDir` and removes it whole after
// every run, so a killed test's leftovers go too (only a SIGKILL of the runner itself leaves its one directory). A process the tests
// left running, found by that `TMPDIR` in its environment, fails the crate too, named, and is ended (`left.rs`, 451 T363).
// PROCESS: `COMPILER_RUNS_SUPERVISED.leaks_named`
pub(super) fn leak_checked(tmpfs: &Tmpfs, manifest: &Path, go: impl FnOnce(&Path) -> Ran) -> Ran {
    let name = manifest
        .parent()
        .and_then(Path::file_name)
        .unwrap_or_default();
    let tmp = TempDir::new(&format!("rust-tests-{}", name.to_string_lossy()));
    // the tests' TMPDIR: the run's directory, a tmpfs's mount point where the runs wrap, read through their listing (462 T565)
    let tests = tmpfs.dir(&tmp);
    let mut done = go(&tests);
    let left: Vec<String> = tmpfs::left(&tests).into_iter().filter(leaked).collect();
    // a process the tests left running, found by this run's TMPDIR in its environment, named and ended (`left.rs`, 451 T363)
    let procs = left::ended(&tests);
    drop(tmp);
    if !procs.is_empty() {
        done.code = 1;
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
        done.code = 1;
        let _ = writeln!(
            done.stderr,
            "rust-checks: the tests left {} entr{} in their TMPDIR, which they must remove: {}\n  fix: hold the directory in an \
             `l7r_base::tempdir::TempDir` (`TempDir::new(tag)`, or `checks::scratch(tag)`) for as long as the test uses it, so \
             its Drop removes it on a return, a `?` or a panic",
            left.len(),
            if left.len() == 1 { "y" } else { "ies" },
            left.join(", ")
        );
    }
    done
}

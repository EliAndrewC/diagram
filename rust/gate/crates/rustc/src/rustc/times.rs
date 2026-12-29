// `make test-times CRATE=<dir>`: times every test of a crate by itself and lists those that take a tenth of a second or longer, with the
// crate's declared end-to-end tests marked as such.
//
// Every test is meant to run under that bar, except a crate's one end-to-end test against the real command. Each is measured the same
// way: alone (`--exact`), best of three, with a fresh `TMPDIR` for each run, timed around the process. This reports and never refuses on
// a time, because time is never a gate here. It exits 0 whatever it measured, 1 where a crate's tests did not build, and 2 on a
// malformed command line.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;
use std::time::Instant;

use karo_gate_comments::comment_form;
use karo_os::tempdir::TempDir;

use super::cover::package_name;
use super::kept::test_targets;
use super::run::TESTS;
use super::tmpfs::Tmpfs;
use super::{cargo_in, crates, own, run_in, rust_sources, tests_tmp, Ran, World};
use crate::Reply;

// The bar, in seconds: a test that takes this long or longer is listed as over it.
pub(super) const BAR: f64 = 0.1;
// How many times each test is run, the best time kept.
pub(super) const RUNS: usize = 3;
// The words that open the comment declaring a test to be its crate's one end-to-end test, in any comment form.
pub(super) const END_TO_END: &str = "FR-008's one end-to-end test (ask:449-T167-realtree):";

// One test's time: its name, the best of its runs, whether its last run passed.
struct Timed {
    name: String,
    best: f64,
    passed: bool,
}

// The names of the functions the crate's sources declare end-to-end: the first `fn` after each marker line.
fn end_to_end(dir: &Path) -> BTreeSet<String> {
    let mut files = Vec::new();
    rust_sources(&dir.join("src"), &mut files);
    rust_sources(&dir.join("tests"), &mut files);
    let mut out = BTreeSet::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let mut marked = false;
        for line in text.lines().map(str::trim) {
            if comment_form::text(line).is_some_and(|t| t.starts_with(END_TO_END)) {
                marked = true;
            } else if let Some(rest) = line.strip_prefix("fn ").filter(|_| marked) {
                out.insert(rest.split(['(', '<']).next().unwrap_or_default().to_owned());
                marked = false;
            }
        }
    }
    out
}

// What a test binary runs with: cargo's variables, as `cargo test` and `side.rs`'s `run_built` give them, and `PATH` with cargo's own
// bin directory first. Each run adds its own `TMPDIR`.
fn test_env(world: &World, manifest: &Path) -> BTreeMap<String, String> {
    let dir = manifest.parent().unwrap_or(Path::new("."));
    let target = world
        .target_override
        .clone()
        .unwrap_or_else(|| world.target.display().to_string());
    BTreeMap::from([
        (
            "PATH".to_owned(),
            format!(
                "{}:{}",
                world.path_dir.display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        ),
        ("CARGO_TARGET_DIR".to_owned(), target),
        ("CARGO".to_owned(), world.cargo.clone()),
        ("CARGO_MANIFEST_DIR".to_owned(), dir.display().to_string()),
        (
            "CARGO_PKG_NAME".to_owned(),
            package_name(manifest).unwrap_or_default(),
        ),
    ])
}

// One timed run of `exe` with `args`: its seconds and whether it passed. It gets a fresh `TMPDIR`, on a tmpfs where the runs wrap, as
// every test runner here gives (`tmpfs.rs`), and that directory is removed however the run ended.
fn timed_run(
    tmpfs: &Tmpfs,
    dir: Option<&Path>,
    exe: &str,
    args: &[String],
    env: &BTreeMap<String, String>,
) -> (f64, bool) {
    let tmp = TempDir::new("test-times");
    let mut env = env.clone();
    let at = tmpfs.dir(&tmp);
    tests_tmp(&mut env, &at);
    let start = Instant::now();
    let ran = run_in(dir, exe, args, &env);
    let took = start.elapsed().as_secs_f64();
    let _ = super::tmpfs::left(&at);
    (took, ran.code == 0)
}

// How many wrapped `true`s time the wrap's cost, the best kept. A GUESS knob. It is more than `RUNS` because a best of three reads high
// under load, and taking too much off would hide a test over the bar; each `true` takes only about 16 ms.
pub(super) const CALIBRATE: usize = 15;

// What the tmpfs wrap alone costs a run: the best of `CALIBRATE` wrapped `true`s, or 0 where the runs do not wrap. It is taken off each
// test's best time.
//
// A test timed alone starts its own namespaces, where a crate's run starts them once a binary for all its tests. At about 16 ms against
// a bar of 0.1 s, a cost left in would flag tests that the checks run well under the bar. It is subtracted, rather than avoided by
// timing on the disk, so that the time is still the one the checks' runs see: an fsync on a tmpfs does not wait for the disk's journal.
fn wrap_cost(tmpfs: &Tmpfs, env: &BTreeMap<String, String>) -> f64 {
    if !tmpfs.on() {
        return 0.0;
    }
    (0..CALIBRATE)
        .map(|_| timed_run(tmpfs, None, "true", &[], env).0)
        .fold(f64::INFINITY, f64::min)
}

// Each test of one binary, timed alone `runs` times, the best kept less the wrap's `cost`.
fn time_binary(
    tmpfs: &Tmpfs,
    dir: &Path,
    exe: &str,
    env: &BTreeMap<String, String>,
    (runs, cost): (usize, f64),
) -> Vec<Timed> {
    let listed = run_in(Some(dir), exe, &own(&["--list", "--format", "terse"]), env);
    let names: Vec<String> = listed
        .stdout
        .lines()
        .filter_map(|l| l.strip_suffix(": test"))
        .map(str::to_owned)
        .collect();
    names
        .into_iter()
        .map(|name| {
            let (mut best, mut passed) = (f64::INFINITY, false);
            let args = own(&["--exact", &name, "-q", "--test-threads=1"]);
            for _ in 0..runs.max(1) {
                let (took, ok) = timed_run(tmpfs, Some(dir), exe, &args, env);
                (best, passed) = (best.min(took), ok);
            }
            let best = (best - cost).max(0.0);
            Timed { name, best, passed }
        })
        .collect()
}

// One crate: its tests built, listed and timed, with the wrap's cost taken off each; the build's failure as a `Ran`.
fn time_crate(world: &World, manifest: &Path, runs: usize) -> Result<(Vec<Timed>, f64), Ran> {
    let args = [
        "test",
        "--no-run",
        "--message-format=json",
        "--quiet",
        TESTS,
    ];
    let built = cargo_in(world, &args, manifest, &[], None);
    if built.code != 0 {
        return Err(built);
    }
    let dir = manifest.parent().unwrap_or(Path::new("."));
    let env = test_env(world, manifest);
    let cost = wrap_cost(&world.tmpfs, &env);
    let timed = test_targets(&built.stdout)
        .iter()
        .flat_map(|exe| time_binary(&world.tmpfs, dir, exe, &env, (runs, cost)))
        .collect();
    Ok((timed, cost))
}

fn shown(root: &Path, manifest: &Path) -> String {
    let dir = manifest.parent().unwrap_or(root);
    dir.strip_prefix(root).unwrap_or(dir).display().to_string()
}

// One crate's report: every test over `bar` (the declared end-to-end ones marked), the slowest under it, and the counts.
fn report(
    out: &mut String,
    crate_dir: &str,
    mut timed: Vec<Timed>,
    e2e: &BTreeSet<String>,
    (bar, runs, cost): (f64, usize, f64),
) {
    // slowest first, a tie in name order (the sort is stable)
    timed.sort_by(|a, b| a.name.cmp(&b.name));
    timed.sort_by(|a, b| b.best.total_cmp(&a.best));
    let is_e2e = |t: &Timed| e2e.contains(t.name.rsplit("::").next().unwrap_or_default());
    let over: Vec<&Timed> = timed.iter().filter(|t| t.best >= bar).collect();
    let _ = writeln!(
        out,
        "test-times: {crate_dir}: {} test(s), each alone (--exact), best of {runs}, a fresh TMPDIR each run, timed around the process; FR-008's bar {bar:.3} s",
        timed.len()
    );
    if cost > 0.0 {
        let _ = writeln!(out, "  each on its tmpfs, the wrap's own {cost:.3} s (a wrapped `true`, best of {CALIBRATE}) taken off");
    }
    for t in &over {
        let mark = if is_e2e(t) {
            "  (declared end-to-end, ask:449-T167-realtree - FR-008 exempts it)"
        } else {
            ""
        };
        let _ = writeln!(out, "  OVER {:.3} s  {}{mark}", t.best, t.name);
    }
    for t in timed.iter().filter(|t| t.best < bar).take(3) {
        let _ = writeln!(out, "       {:.3} s  {}", t.best, t.name);
    }
    for t in timed.iter().filter(|t| !t.passed) {
        let _ = writeln!(
            out,
            "  FAILED {} - its time is listed; whether it passes is `make rust-test`'s to say",
            t.name
        );
    }
    let declared = over.iter().filter(|t| is_e2e(t)).count();
    let _ = writeln!(
        out,
        "test-times: {crate_dir}: {} over the bar, {declared} of them declared end-to-end; {} under",
        over.len(),
        timed.len() - over.len()
    );
}

// `karo-gate rust test-times --crate DIR...`, timed against `bar` with `runs` runs a test: the report on stdout; exit 0 whatever the
// times, 1 when a crate's tests did not build, 2 with no crate named.
pub(super) fn test_times(world: &World, named: &[String], bar: f64, runs: usize) -> Reply {
    if named.is_empty() {
        return Reply {
            stdout: String::new(),
            stderr: "usage: make test-times CRATE=<crate dir> (karo-gate rust test-times --crate DIR...): each test of the crate timed alone, best of three\n".to_owned(),
            code: 2,
        };
    }
    let (mut stdout, mut stderr, mut code) = (String::new(), String::new(), 0);
    for manifest in crates(&world.root, named) {
        let crate_dir = shown(&world.root, &manifest);
        match time_crate(world, &manifest, runs) {
            Ok((timed, cost)) => {
                let e2e = end_to_end(manifest.parent().unwrap_or(Path::new(".")));
                report(&mut stdout, &crate_dir, timed, &e2e, (bar, runs, cost));
            }
            Err(built) => {
                code = 1;
                let _ = writeln!(
                    stderr,
                    "test-times: {crate_dir}: the tests did not build, so nothing was timed - fix what cargo names:\n{}{}",
                    built.stdout, built.stderr
                );
            }
        }
    }
    Reply {
        stdout,
        stderr,
        code,
    }
}

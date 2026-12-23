// The coverage run (feature 444 T17; feature 449 T92, T100, T105, T108): 100% of a crate's lines by its own tests, `cargo llvm-cov`.
// The owed crates' test binaries are built in one cargo call a family, and every crate's tests and report then run side by side,
// each in a report directory of its own.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::kept::{Covered, Kept};
use super::{
    alive, crates, family, lcov_missed, leak_checked, own, re, run_in, run_seen, shown, stale,
    tests_tmp, Ran, World,
};

mod red;
use red::Step;

// The flags `show-env` adds to RUSTFLAGS for coverage, every crate built with them. Only the last run's profiles are cleared and only
// the tests' binary is built: `llvm-cov clean` rebuilt the crate from scratch on every run (the GM 2026-11-07: "Are we recompiling
// EVERYTHING every time?").
const COVERAGE_FLAGS: [&str; 3] = [
    "-C instrument-coverage",
    "--cfg=coverage",
    "--cfg=trybuild_no_target",
];

// COVERAGE INSTRUMENTS THE WORKSPACE'S OWN CRATES ONLY (feature 449 T100): `show-env`'s RUSTFLAGS instrumented every crate the build
// compiles, `fancy-regex` and `serde` too, though the report counts only the workspace's lines - and the checks crate's tests, which
// scan the tree with regexes, took 23 s under coverage against 0.6 s plain (2026-11-11). The coverage flags move out of RUSTFLAGS
// into a `RUSTC_WORKSPACE_WRAPPER` that adds them, which cargo calls for the workspace's crates alone, the rest of RUSTFLAGS (rust-lld,
// T96) left to every crate. `script` is written each run with the same text, so its path and content never move a build's key.
pub(super) fn workspace_only(env: &mut BTreeMap<String, String>, script: &Path) {
    let Some(flags) = env.get("RUSTFLAGS").cloned() else {
        return;
    };
    let added: Vec<&str> = COVERAGE_FLAGS
        .iter()
        .copied()
        .filter(|f| flags.contains(f))
        .collect();
    let rest = COVERAGE_FLAGS.iter().fold(flags, |f, c| f.replace(c, ""));
    let rest: Vec<&str> = rest.split_whitespace().collect();
    let text = format!("#!/bin/sh\nexec \"$@\" {}\n", added.join(" "));
    if std::fs::read_to_string(script).ok().as_deref() != Some(text.as_str()) {
        let _ = std::fs::write(script, &text);
        let _ =
            std::fs::set_permissions(script, std::os::unix::fs::PermissionsExt::from_mode(0o755));
    }
    env.insert("RUSTFLAGS".to_owned(), rest.join(" "));
    env.insert(
        "RUSTC_WORKSPACE_WRAPPER".to_owned(),
        script.display().to_string(),
    );
}

// A crate's package name, from its manifest.
pub(super) fn package_name(manifest: &Path) -> Option<String> {
    let text = std::fs::read_to_string(manifest).unwrap_or_default();
    re(r#"(?m)^name\s*=\s*"([^"]+)""#)
        .captures(&text)
        .ok()
        .flatten()
        .map(|c| c[1].to_owned())
}

// The environment of a family's coverage build: its build directory, `show-env`'s coverage settings, and the coverage flags moved to
// the workspace's own crates (`workspace_only`). Asked once a family: each crate's run adds its own.
fn cover_env(world: &World, manifest: &Path, work: &Path) -> BTreeMap<String, String> {
    let manifest_arg = manifest.display().to_string();
    let target = work.join("target");
    let mut env = BTreeMap::from([
        (
            "PATH".to_owned(),
            format!(
                "{}:{}",
                world.path_dir.display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        ),
        ("CARGO_TARGET_DIR".to_owned(), target.display().to_string()),
    ]);
    // from the tree's root, as every cargo call: show-env folds `.cargo/config.toml`'s rustflags (rust-lld, T96) into the RUSTFLAGS it
    // prints, which replace the config's for the build below
    let shown = run_in(
        Some(&world.root),
        &world.cargo,
        &[
            own(&["llvm-cov", "show-env", "--manifest-path"]),
            vec![manifest_arg],
        ]
        .concat(),
        &env,
    );
    for line in shown.stdout.lines() {
        if let Some((k, v)) = line.split_once('=') {
            env.insert(
                k.trim_start_matches("export ").to_owned(),
                v.trim().trim_matches(['\'', '"']).to_owned(),
            );
        }
    }
    workspace_only(&mut env, &work.join("instrument.sh"));
    env
}

// THE COVERAGE BUILD A FIX-UP'S PRE-WARM ASKS (468 T229, `prewarm.rs`): one crate's instrumented test build, its words as [`build`]
// asks them - so the coverage run after it finds the build fresh (`--quiet`, `-j` and the JSON move no fingerprint) - at `-j`
// [`JOBS`] where it asks one whatever the group, a pre-warm compiling a crate's whole family cold as a workspace build does; else
// at the slot's (477 T628).
pub(super) fn warm_words(world: &World, manifest: &Path) -> Vec<String> {
    let mut args = own(&["test", "--no-run", "--lib", "--quiet"]);
    let jobs = knob(world, JOBS, JOBS_DEFAULT);
    if jobs > 0 {
        args.extend(["-j".to_owned(), jobs.to_string()]);
    }
    args.extend(
        package_name(manifest)
            .into_iter()
            .flat_map(|n| ["-p".to_owned(), n]),
    );
    args
}

// The environment of [`warm_words`]' build: its family's coverage build's ([`cover_env`]), in its cover directory, made first.
pub(super) fn warm_env(world: &World, manifest: &Path) -> BTreeMap<String, String> {
    let work = cover_dir(world, manifest);
    let _ = std::fs::create_dir_all(&work);
    cover_env(world, manifest, &work)
}

// THE JOINED FAMILIES (TRIAL, a knob: `L7R_COVER_JOINED`, family names apart by spaces; feature 472 T37, measured by 472 T25,
// `docs/records/measurements/2026-12-03/472-t25-cover-family-builds/results.md`): the five families were five cover directories and five
// cargo calls, 286.7 s of compile a five-family step at the median since 470 T76 against 31.5 s of slot wait, `l7r_shared` compiled
// instrumented in each of the five and four gate crates in both gate's and `mode_a`'s. The families named here share ONE cover
// directory (`cover-joined`), so `covered_each` groups their owed crates into one cargo call, one slot take; T25's guess is about
// 80 s a step saved. THE GUARD STAYS APART: its dev-dependencies name the shared crates with `test-env`, which resolver 2 would unify onto
// every joined crate's tests. Empty gives every family its own directory again (the build before T37). The trial's falsifier (the
// task line): the joined build's compile not under the four builds' summed median, a crate's coverage verdict or missed lines moving
// against separate builds of the same head, or a memory sample past 7.70 GiB with it live.
pub(super) const JOINED: &str = "L7R_COVER_JOINED";
const JOINED_DEFAULT: &str = "browser embed gate mode_a";

// The directory a crate's coverage build is kept in (a test shares one over its copies of a fixture): one a family of crates
// (`family`), so the gate's crates build their shared dependencies once - one for every family `L7R_COVER_JOINED` names ([`JOINED`]).
pub(super) fn cover_dir(world: &World, manifest: &Path) -> PathBuf {
    let family = family(manifest);
    let name = family.file_name().unwrap_or_default().to_string_lossy();
    let joined = world.root.opt(JOINED);
    let joined = joined.as_deref().unwrap_or(JOINED_DEFAULT);
    let dir = if joined.split_whitespace().any(|f| f == name) {
        "joined"
    } else {
        &name
    };
    world
        .cover_work
        .clone()
        .unwrap_or_else(|| world.target.join(format!("cover-{dir}")))
}

// THE WORKSPACE COVERAGE BUILD'S WEIGHT (feature 470 T48; measured by 470 T45, 2026-12-01..02, `docs/records/measurements/2026-12-02/
// 470-t45-holder-peaks/results.md`): a group of ten or more crates - the lane gate's 29-30, a coverage-repair builder's - is the one
// slot holder past a wide slot's 2.0 GiB, adding 3.3-4.7 GiB at the median and 4.85-5.23 at its peak at cargo's default -j 22
// (18-20 rustc, 0.24-0.29 GiB each), live in 7 of the 8 samples at or past memguard's 9.3 GiB; every other wide kind's p90 is
// 1.18-1.90 GiB and a group of 1-9 crates peaked at 1.86. So such a group runs at `-j` [`JOBS`], and T48 had it hold EVERY wide
// slot for its build (`slot::around_every`): priced at the 4.5 GiB base under the bursts + 10 rustc at 0.29 (2.9) + the small lane's
// 1.42 = 8.8 GiB. Declined there: both slots at -j 22 (11.2 GiB), -j 6 in one slot (10.3 at maxima). `0` is off for either knob.
// 470 T76 measured the -j 10 build as a wide build like the others and gave the second slot back ([`EVERY_SLOT`]).
//
// THE THRESHOLD (GUESS, a knob: `L7R_COVER_WIDE_CRATES`): ten. The measured groups split at it - 1-9 crates under 2.0 GiB, the
// workspace's 29-30 over it, nothing between measured; ten is the task's line.
pub(super) const WIDE_CRATES: &str = "L7R_COVER_WIDE_CRATES";
const WIDE_CRATES_DEFAULT: usize = 10;
// THE JOBS (GUESS, a knob: `L7R_COVER_JOBS`): ten rustc at once, 2.9 GiB at the measured 0.29 a rustc. Its wall time was
// measured by 470 T51 (2026-12-02, `docs/records/measurements/2026-12-02/470-t51-cover-jobs/results.md`) from the l7r-events
// `cover-build` Phase lines of 10+ crates compiling 20+. The lane gate's 9 builds at -j 10 had a median of 80.3 s. At -j 22 the
// lane's 62 had a median of 92.2 s, and every tree's 89 a median of 78.2 s. So -j 10 costs no wall time the logs can see. Its
// memory, with no other wide holder beside it, was at most 1.95 GiB (T45: 4.85-5.23 at -j 22), and no sample reached 8 GiB.
// Kept at 10 until 477 T628: since then every slot-taking cargo runs at its slot's own -j (`slot/jobs.rs`, a wide slot's 3), the
// workspace build's among them, so the default is `0`, no -j of its own; a number here asks one, past the slot's.
pub(super) const JOBS: &str = "L7R_COVER_JOBS";
// PROCESS: NONE
const JOBS_DEFAULT: usize = 0;
// EVERY WIDE SLOT OR ONE (MEASURED, a knob: `L7R_COVER_EVERY_SLOT`; feature 470 T76, 2026-12-03,
// `docs/records/measurements/2026-12-03/470-t76-one-wide-slot/results.md`): `0`, the default, a workspace build takes ONE wide slot as any
// build does; `1` gives back T48's hold of every one. At -j 10 it is a wide build like the others - after T48 it added 1.63 GiB
// at the median over its base with no other wide holder beside it (3.29 at most, 11 builds) - and a cold build of all 29 gate
// crates in one slot beside a `l7r-gate` tool build peaked at 7.70 GiB of the shared 9.3 (67 samples with both live). The second
// slot it idled held 177 of the 1,007 minutes of slot waits from 2026-12-02T11:00Z to 2026-12-03T00:12Z, inside 50 minutes of
// builds. Set it to 1 if a memguard kill falls with a workspace build and another wide holder live.
pub(super) const EVERY_SLOT: &str = "L7R_COVER_EVERY_SLOT";
const EVERY_SLOT_DEFAULT: usize = 0;

// A count knob of the run's environment: its default where unset or no number.
fn knob(world: &World, name: &str, default: usize) -> usize {
    world
        .root
        .opt(name)
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(default)
}

// A step's time, on the line the logs read.
fn took(step: &str, began: Instant) -> String {
    format!(
        "rust-checks: cover {step} {:.1} s\n",
        began.elapsed().as_secs_f64()
    )
}

fn remove(path: &Path) {
    let _ = std::fs::remove_dir_all(path);
}

// The test binary a cargo build's JSON messages name for each package, by its manifest.
fn test_binaries(stdout: &str) -> BTreeMap<PathBuf, PathBuf> {
    stdout
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| {
            let exe = v.get("executable")?.as_str()?;
            let manifest = v.get("manifest_path")?.as_str()?;
            Some((canon(Path::new(manifest)), PathBuf::from(exe)))
        })
        .collect()
}

fn canon(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_default()
}

// A built crate's test binary, or why there is none.
type Built = Result<PathBuf, Ran>;

// THE COVERAGE BUILDS TOGETHER (feature 449 T105; the GM 2026-11-11): each crate's coverage run built its instrumented test binary
// alone, one crate after another in the family's one build directory, which cargo locks - after a core edit 17 builds and 14.6 s of
// `make static`'s 54.0 s (2026-11-11), on a machine of 22 cores. The family's owed crates are built in one cargo call, which compiles
// them side by side, and its JSON names each crate's test binary, so no crate's run builds again (T108: those builds were 6.0 s of a
// core edit's run after T105). A failed build of several is asked again a crate at a time, so the failure is the crate's that has it.
//
// A LINK ON A MIXED INCREMENTAL SESSION is healed once a family (feature 462 T206; observed 2026-11-23, `make crate-checks` on
// `rust/guard/shared` red at its cover step on `rust-lld: undefined hidden symbol` until the `l7r_shared-*` directories under the
// family's `target/debug/incremental/` were removed by hand): the test build's heal (`stale.rs`), over the family's build directory,
// under the build's slot, inside its `cover-build` line's span. `heal` is false for the crate-by-crate builds after a group's heal
// was tried, so a heal that did not link is never tried again a crate at a time.
fn build(
    world: &World,
    env: &BTreeMap<String, String>,
    (group, heal): (&[&PathBuf], bool),
    said: &mut String,
) -> Vec<(PathBuf, Built)> {
    let began = Instant::now();
    let mut args = own(&[
        "test",
        "--no-run",
        "--lib",
        "--quiet",
        "--message-format=json-render-diagnostics",
        "--manifest-path",
    ]);
    args.push(group[0].display().to_string());
    for name in group.iter().filter_map(|m| package_name(m)) {
        args.extend(["-p".to_owned(), name]);
    }
    let at_least = knob(world, WIDE_CRATES, WIDE_CRATES_DEFAULT);
    let workspace = at_least > 0 && group.len() >= at_least;
    let jobs = knob(world, JOBS, JOBS_DEFAULT);
    if workspace && jobs > 0 {
        args.extend(["-j".to_owned(), jobs.to_string()]);
    }
    // the coverage build is the compile the build slot was made for (feature 451 T284, `slot.rs`): taken before the phase's clock
    // starts, so a wait is its own line, and let go before a failed group is asked again a crate at a time; a workspace's holds
    // one wide slot, every one only under `L7R_COVER_EVERY_SLOT` (470 T48, T76, above)
    let every = workspace && knob(world, EVERY_SLOT, EVERY_SLOT_DEFAULT) > 0;
    let mut env = env.clone();
    let slot = if every {
        super::slot::around_every(world, "cover-build", group, &args, &mut env)
    } else {
        super::slot::around_as(world, "cover-build", group, &args, &mut env)
    };
    let at = std::time::SystemTime::now();
    let mut ask = || run_in(Some(&world.root), &world.cargo, &args, &env);
    let mut built = ask();
    let heal = heal && built.code != 0 && built.stderr.contains(stale::SIGN);
    if heal {
        let target = PathBuf::from(env.get("CARGO_TARGET_DIR").cloned().unwrap_or_default());
        let manifests: Vec<&Path> = group.iter().map(|m| m.as_path()).collect();
        // PROCESS: `COMPILER_RUNS_SUPERVISED.heal_lock_bounded`
        built = stale::healed_under(world, &target, &manifests, built, stale::LOCK_S, &mut ask);
        // said on the gate's stderr where it linked, as the test build's heal is (`stale::built`): a green build's words are kept nowhere
        if built.code == 0 {
            eprint!("{}", built.stderr);
        }
    }
    drop(slot);
    let count = super::phase::compiled(&built.stdout).filter(|_| built.code == 0);
    super::phase::wrote_compiled(world, "cover-build", group, (at, built.code), count);
    said.push_str(&took(&format!("build of {} crate(s)", group.len()), began));
    if built.code != 0 && group.len() > 1 {
        return group
            .iter()
            .flat_map(|m| build(world, &env, (&[m], !heal), said))
            .collect();
    }
    let binaries = test_binaries(&built.stdout);
    group
        .iter()
        .map(|m| {
            let found = binaries.get(&canon(m)).filter(|_| built.code == 0);
            let why = Ran {
                code: 1,
                stdout: String::new(),
                stderr: format!(
                    "{}rust-checks: the coverage build named no test binary for {}\n",
                    built.stderr,
                    m.display()
                ),
            };
            ((*m).clone(), found.cloned().ok_or(why))
        })
        .collect()
}

// THE CRATES' TESTS AND REPORTS SIDE BY SIDE (feature 449 T108; the GM 2026-11-11): one crate's tests and report, in a report
// directory of its own (`view`), which holds its test binary alone, linked in, and the profiles its tests write. The report reads
// every binary and every profile in its build directory, so in the family's one directory a crate's run moved every other crate's
// binary aside and cleared the last run's profiles (T92, T105), and the crates ran one after another - 17.2 s of a core edit's
// `make static`, one crate 8.9 s of it (2026-11-11). Each in its own, the runs share nothing. The tests run as `cargo test` runs them,
// from the crate's directory with cargo's variables, but directly. (`cargo test` was said to hold the build directory's lock while they
// run; two `cargo test`s' tests were seen to overlap, 19.4 s of crates' tests in an 11.1 s run - feature 449 T160, 2026-11-17.)
//
// The run and the step it ended at ([`Step`], 462 T584): the tests where they are red, else the report.
fn run_once(world: &World, job: &Job, lcov: &Path, tmp: &Path, said: &mut String) -> (Ran, Step) {
    let dir = job.manifest.parent().unwrap_or(Path::new("."));
    let tag = tag(&job.manifest);
    let view = job.work.join("view").join(kept_as(&job.manifest));
    remove(&view);
    let deps = view.join("debug/deps");
    let _ = std::fs::create_dir_all(&deps);
    let linked = deps.join(job.exe.file_name().unwrap_or_default());
    let _ =
        std::fs::hard_link(&job.exe, &linked).is_ok() || std::fs::copy(&job.exe, &linked).is_ok();
    let mut env = job.env.clone();
    tests_tmp(&mut env, tmp);
    for (k, v) in [
        (
            "LLVM_PROFILE_FILE",
            view.join("rust-%p-%22m.profraw").display().to_string(),
        ),
        ("CARGO", world.cargo.clone()),
        ("CARGO_MANIFEST_DIR", dir.display().to_string()),
        (
            "CARGO_PKG_NAME",
            package_name(&job.manifest).unwrap_or_default(),
        ),
    ] {
        env.insert(k.to_owned(), v);
    }
    let began = Instant::now();
    // watched as a crate's test run is: recorded past its bound, killed and red past its ceiling (`alive.rs`, 461 T107 - batch 461-4's
    // gate hung here 4 h 51 min); its record is in `alive/`, the `cover-run` line names none
    let bound = alive::Bound::of(world, &job.manifest);
    let exe = job.exe.display().to_string();
    let (tests, _) = run_seen(Some(dir), &exe, &own(&["-q"]), &env, Some(&bound));
    said.push_str(&took(&format!("tests {tag}"), began));
    if tests.code != 0 {
        remove(&view);
        return (tests, Step::Tests);
    }
    for k in ["CARGO_TARGET_DIR", "CARGO_LLVM_COV_TARGET_DIR"] {
        env.insert(k.to_owned(), view.display().to_string());
    }
    let began = Instant::now();
    let report = [
        own(&["llvm-cov", "report", "--lcov", "--output-path"]),
        vec![lcov.display().to_string()],
        vec![
            "--manifest-path".to_owned(),
            job.manifest.display().to_string(),
        ],
    ]
    .concat();
    let done = run_in(Some(&world.root), &world.cargo, &report, &env);
    said.push_str(&took(&format!("report {tag}"), began));
    remove(&view);
    (done, Step::Report)
}

// PROCESS: COVERAGE_FLOOR_FULL.cut_profile_rerun
// One crate's tests and report (`run_once`) - and both once more where every test passed and the report refused a profile cut short
// (462 T584, T575's case; why the whole run and not a report over the profiles left: `red.rs`). Inside the one `cover-run` span and
// the one leak pin of `run_job`, so the record holds one line for the crate, with the code it ended at: a red line beside a crate
// that passed would be a red unit for the landing lane to place.
fn run_one(world: &World, job: &Job, lcov: &Path, tmp: &Path, said: &mut String) -> (Ran, Step) {
    let (done, step) = run_once(world, job, lcov, tmp, said);
    let cut = red::cut_profiles(&done.stderr);
    if step != Step::Report || done.code == 0 || cut.is_empty() {
        return (done, step);
    }
    said.push_str(&red::again(&tag(&job.manifest), &cut));
    run_once(world, job, lcov, tmp, said)
}

// A crate whose test binary is built: where, its family's directory and environment.
struct Job {
    manifest: PathBuf,
    exe: PathBuf,
    work: PathBuf,
    env: BTreeMap<String, String>,
}

// A crate's files with the lines no test reaches.
pub(super) type Missed = BTreeMap<String, Vec<u32>>;

// `covered_each` for a caller with no verdict to carry a red run's words in (`uncovered --crate`, the tests): they go to stderr.
pub(super) fn uncovered_each(
    world: &World,
    owed: &[&PathBuf],
) -> (BTreeMap<PathBuf, Missed>, String) {
    let (got, said) = covered_each(world, owed, None);
    let mut each = BTreeMap::new();
    for (manifest, (missed, why)) in got {
        eprint!("{why}");
        each.insert(manifest, missed);
    }
    (each, said)
}

// PROCESS: COVERAGE_FLOOR_FULL.clean_result_stands
// Each owed crate's lines no test reaches, by manifest, and the timing lines to print: the binaries built together a family, then
// every crate's tests and report side by side (`run_one`). A crate whose run failed answers its directory and line 0, and what its
// red run says (`red::said`, 462 T584), empty for a run that passed. Given the run's kept inputs, a crate whose instrumented binary
// already passed coverage clean runs nothing and is clean, and a clean run keeps its binary's key ([`Covered`], 462 T574).
pub(super) fn covered_each(
    world: &World,
    owed: &[&PathBuf],
    kept: Option<&Kept>,
) -> (BTreeMap<PathBuf, (Missed, String)>, String) {
    let mut families: BTreeMap<PathBuf, Vec<&PathBuf>> = BTreeMap::new();
    for manifest in owed {
        families
            .entry(cover_dir(world, manifest))
            .or_default()
            .push(manifest);
    }
    let mut said = String::new();
    let mut jobs: Vec<Result<Job, (PathBuf, Ran)>> = Vec::new();
    let (mut skipped, mut covers) = (BTreeMap::new(), BTreeMap::new());
    for (work, group) in families {
        let _ = std::fs::create_dir_all(&work);
        let env = cover_env(world, group[0], &work);
        for (manifest, built) in build(world, &env, (&group, true), &mut said) {
            if let (Ok(exe), Some(k)) = (&built, kept) {
                let (covered, stands) = Covered::ask(world, &manifest, k, exe);
                if stands {
                    let _ = writeln!(said, "rust-checks: cover of {} stands - its instrumented test binary already passed coverage clean, so no test runs (462 T574)", tag(&manifest));
                    skipped.insert(manifest, (Missed::new(), String::new()));
                    continue;
                }
                covers.insert(manifest.clone(), covered);
            }
            jobs.push(match built {
                Ok(exe) => Ok(Job {
                    manifest,
                    exe,
                    work: work.clone(),
                    env: env.clone(),
                }),
                Err(why) => Err((manifest, why)),
            });
        }
    }
    let began = Instant::now();
    let count = jobs.len();
    let width = side_by_side(count);
    let queue = std::sync::Mutex::new(jobs.into_iter());
    let done = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..width {
            s.spawn(|| {
                while let Some(job) = next(&queue) {
                    let one = run_job(world, job);
                    done.lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .push(one);
                }
            });
        }
    });
    let ran = done
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    said.push_str(&took(
        &format!("tests and reports of {count} crate(s), {width} at a time"),
        began,
    ));
    let mut got = skipped;
    for (manifest, lcov, done, own_said, step) in ran {
        said.push_str(&own_said);
        let missed = missed(world, &manifest, &lcov, (&done, step));
        if let Some(covered) = covers.remove(&manifest).filter(|_| missed.0.is_empty()) {
            covered.keep();
        }
        got.insert(manifest, missed);
    }
    (got, said)
}

// HOW MANY AT ONCE (T108): a quarter of the cores, at least one. Every owed crate at once (17 after a core edit) took the load of 22
// cores to 31 and failed two crates' timing tests, a crop's 300 ms and a lock's 50 ms (2026-11-11); each crate's tests run on
// threads of their own already.
pub(super) fn side_by_side(count: usize) -> usize {
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    (cores / 4).clamp(1, count.max(1))
}

// The next job of a shared queue.
pub(super) fn next<T>(queue: &std::sync::Mutex<impl Iterator<Item = T>>) -> Option<T> {
    queue
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .next()
}

// THE NAME A CRATE'S REPORT DIRECTORY, REPORT AND RED LOG ARE KEPT UNDER: its path from its family's directory, the family's name
// first (`gate-crates-lane`, `gate-programs-lane`), since a coverage directory is shared by a family and by the joined ones. WHY: kept
// under the directory name alone, two crates of one name run side by side cleared each other's profiles and wrote one report -
// batch lane-648 (2026-12-22), the first with `rust/gate/programs/*` (499 T38), read every line of `crates/checks`, `lane`, `measure`
// and `reviews` as reached by no test.
fn kept_as(manifest: &Path) -> String {
    let dir = manifest.parent().unwrap_or(Path::new("."));
    let family = family(manifest);
    let under = family
        .parent()
        .and_then(|above| dir.strip_prefix(above).ok())
        .unwrap_or(dir);
    let parts: Vec<_> = under.iter().map(|p| p.to_string_lossy()).collect();
    parts.join("-")
}

// A crate's directory name, what its lines of time name it by.
fn tag(manifest: &Path) -> String {
    let dir = manifest
        .parent()
        .and_then(Path::file_name)
        .unwrap_or_default();
    dir.to_string_lossy().into_owned()
}

// What one crate's run gave: the manifest, its report, how the run went, its timing lines and the step a red one failed at.
type Done = (PathBuf, PathBuf, Ran, String, Step);

// One crate's run, or its failed build.
fn run_job(world: &World, job: Result<Job, (PathBuf, Ran)>) -> Done {
    match job {
        Ok(job) => {
            let lcov = job
                .work
                .join(format!("lcov-{}.info", kept_as(&job.manifest)));
            let mut said = String::new();
            let began = std::time::SystemTime::now();
            // a run green at its report and red after it is red by the leak pin alone
            let mut step = Step::Left;
            let done = leak_checked(&world.tmpfs, &job.manifest, |tmp| {
                let (done, at) = run_one(world, &job, &lcov, tmp, &mut said);
                if done.code != 0 {
                    step = at;
                }
                done
            });
            super::phase::wrote(world, "cover-run", &[&job.manifest], began, done.code);
            (job.manifest, lcov, done, said, step)
        }
        Err((manifest, why)) => (manifest, PathBuf::new(), why, String::new(), Step::Build),
    }
}

// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests
// One crate's lines no test reaches, from its report; a failed run names the crate, not a line, and says which step failed, with
// its whole output kept beside the family's reports (`red.rs`, 462 T584). A report that exited 0 and left nothing to read is the
// report's failure.
fn missed(
    world: &World,
    manifest: &Path,
    lcov: &Path,
    (done, step): (&Ran, Step),
) -> (Missed, String) {
    let parent = manifest.parent().unwrap_or(Path::new("."));
    let kept = cover_dir(world, manifest).join(format!("red-{}.log", kept_as(manifest)));
    let text = std::fs::read_to_string(lcov);
    let (Ok(text), 0) = (text, done.code) else {
        let step = if done.code == 0 { Step::Report } else { step };
        red::keep(&kept, Some(done));
        let names = (&*tag(manifest), &*shown(world, manifest));
        let why = red::said(step, names, done, &kept);
        let nothing = BTreeMap::from([(parent.display().to_string(), vec![0])]);
        return (nothing, why);
    };
    red::keep(&kept, None);
    let canon_dir = |p: &Path| format!("{}/", canon(p).display());
    let mine = canon_dir(parent);
    // a crate nested in this one's directory (the gate's `crates/*` under the binary's) owns its own lines: 100% of a crate's lines by
    // its own tests (feature 449 T92)
    let nested: Vec<String> = crates(&world.root, &[])
        .iter()
        .filter_map(|m| m.parent())
        .map(canon_dir)
        .filter(|d| d != &mine && d.starts_with(&mine))
        .collect();
    let missed = lcov_missed(&text)
        .into_iter()
        .filter(|(p, _)| {
            let at = canon(Path::new(p)).display().to_string();
            at.starts_with(&mine) && !nested.iter().any(|n| at.starts_with(n.as_str()))
        })
        .collect();
    (missed, String::new())
}

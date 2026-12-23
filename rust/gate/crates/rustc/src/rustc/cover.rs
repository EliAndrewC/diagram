// The coverage run: 100% of a crate's lines by its own tests, `cargo llvm-cov`. The owed crates' test binaries are built in one cargo
// call for each coverage directory, and every crate's tests and report then run side by side, each in a report directory of its own.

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

// The flags `show-env` adds to RUSTFLAGS for coverage. Every crate of the workspace is built with them, and that build is kept from run
// to run: `llvm-cov clean` would compile each crate from scratch every time.
const COVERAGE_FLAGS: [&str; 3] = [
    "-C instrument-coverage",
    "--cfg=coverage",
    "--cfg=trybuild_no_target",
];

// Coverage instruments the workspace's own crates only. `show-env`'s RUSTFLAGS would instrument every crate the build compiles, the
// outside ones too, though the report counts only the workspace's lines; and an instrumented regex engine makes the tests that scan the
// whole tree many times slower. So the coverage flags move out of RUSTFLAGS into a `RUSTC_WORKSPACE_WRAPPER` that adds them, which
// cargo calls for the workspace's crates alone, and the rest of RUSTFLAGS (the linker, rust-lld) is left to every crate. `script` is
// written only where its text would change, and always at the same path, so it never moves a build's key.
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

// The environment of a coverage directory's build: its build directory, `show-env`'s coverage settings, and the coverage flags moved to
// the workspace's own crates (`workspace_only`). Asked once for each directory: each crate's run adds its own.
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
    // run from the tree's root, as every cargo call is: show-env folds `.cargo/config.toml`'s rustflags (rust-lld) into the RUSTFLAGS it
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

// The coverage build that a fix-up's pre-warm asks (`prewarm.rs`): one crate's instrumented test build, asked in [`build`]'s words, so
// that the coverage run after it finds the build fresh (`--quiet`, `-j` and the JSON move no fingerprint). Where [`JOBS`] asks a `-j`
// it is given that whatever the number of crates, since a pre-warm compiles a crate's whole family from cold, as a workspace build
// does; else it runs at the slot's.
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

// The joined families: a TRIAL, on a knob (`L7R_COVER_JOINED`, family names apart by spaces). In a directory of its own, each family
// compiles the shared crates again for itself. The families named here share one coverage directory (`cover-joined`), so `covered_each`
// builds their owed crates in one cargo call under one slot, and each shared crate is compiled once. The guard stays apart: its
// dev-dependencies name the shared crates with the `test-env` feature, and cargo would turn that on for every joined crate's tests. An
// empty value gives every family its own directory again, which is right if the joined build proves no faster than the separate ones,
// moves a crate's verdict, or takes too much memory.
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

// How many crates make a build a workspace build (a GUESS knob: `L7R_COVER_WIDE_CRATES`). At cargo's default `-j` the coverage build of
// the whole gate took over twice the memory of any other build and stood behind most of the machine's highest readings, so a group this
// large can be given a `-j` of its own ([`JOBS`]) and every wide slot ([`EVERY_SLOT`]). The measured groups were either under ten
// crates and light or near thirty and heavy, with nothing between, so ten parts them. `0` turns the distinction off.
pub(super) const WIDE_CRATES: &str = "L7R_COVER_WIDE_CRATES";
const WIDE_CRATES_DEFAULT: usize = 10;
// The `-j` of a workspace build (a GUESS knob: `L7R_COVER_JOBS`). `0`, the default, asks none, and the build runs at its slot's own
// (`slot/jobs.rs`), as every cargo call that takes a slot does. A number asks that many instead, past the slot's.
pub(super) const JOBS: &str = "L7R_COVER_JOBS";
// PROCESS: NONE
const JOBS_DEFAULT: usize = 0;
// Whether a workspace build holds every wide slot or one (a knob: `L7R_COVER_EVERY_SLOT`). `0`, the default, takes one, as any build
// does: with fewer compilers at once such a build was measured to weigh no more than the others, and the second slot it had held
// idle kept other trees waiting. `1` takes every one: set it if the memory guard kills a build while a workspace build and another
// wide build are live. The figures are in `docs/process/audits/cover-one-wide-slot.md`.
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

// The coverage builds, together. Cargo locks a build directory, so crates built one call each would wait for one another; one call for
// all the owed crates of a directory compiles them side by side, and its JSON names each crate's test binary, so no crate's run
// builds again. A failed build of several is asked again a crate at a time, so that the failure is charged to the crate that has it.
//
// A link that fails because a killed build left its incremental state mixed (`rust-lld: undefined hidden symbol`) is healed once for the
// group, by the test build's own heal (`stale.rs`), over this build's directory, under the build's slot and inside its `cover-build`
// line's span. `heal` is false for the crate-by-crate builds after a group's heal was tried, so a heal that did not mend the link is
// never tried again for each crate.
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
    // the build slot (`slot.rs`) is taken before the phase's clock starts, so that a wait is a line of its own, and let go before a
    // failed group is asked again a crate at a time; a workspace build holds one wide slot, and every one only under
    // `L7R_COVER_EVERY_SLOT`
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

// One crate's tests and report, in a report directory of its own (`view`), which holds its test binary alone, linked in, and the profiles
// its tests write. The report reads every binary and every profile in its build directory, so crates that shared one would have to
// clear each other's away and run one after another; each in its own, they run side by side. The tests run as `cargo test` runs them,
// from the crate's directory with cargo's variables, but directly.
//
// It returns the run and the step it ended at ([`Step`]): the tests where they are red, else the report.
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
    // watched as a crate's test run is: recorded past its bound, killed and red past its ceiling (`alive.rs`); its record is in
    // `alive/`, and the `cover-run` line names none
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
// One crate's tests and report (`run_once`), and both once more where every test passed and the report refused a profile cut short (why
// the whole run, and not a report over the profiles left: `red.rs`). Both runs stand inside the one `cover-run` span and the one leak
// pin of `run_job`, so the record holds one line for the crate, with the code it ended at: a red line beside a crate that passed would
// be a red for the landing lane to place.
fn run_one(world: &World, job: &Job, lcov: &Path, tmp: &Path, said: &mut String) -> (Ran, Step) {
    let (done, step) = run_once(world, job, lcov, tmp, said);
    let cut = red::cut_profiles(&done.stderr);
    if step != Step::Report || done.code == 0 || cut.is_empty() {
        return (done, step);
    }
    said.push_str(&red::again(&tag(&job.manifest), &cut));
    run_once(world, job, lcov, tmp, said)
}

// A crate whose test binary is built: where, its coverage directory and environment.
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
// Each owed crate's lines that no test reaches, by manifest, and the timing lines to print: the binaries are built together for each
// coverage directory, then every crate's tests and report run side by side (`run_one`). A crate whose run failed answers its directory
// and line 0, with what its red run says (`red::said`), which is empty for a run that passed. Given the run's kept inputs, a crate
// whose instrumented binary already passed coverage clean runs nothing and is clean, and a clean run keeps its binary's key
// ([`Covered`]).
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

// How many crates run at once: a quarter of the cores, at least one. Each crate's tests run on threads of their own already, and with
// every owed crate at once the machine is loaded past its cores and tests that hold a step to a time fail.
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

// The name a crate's report directory, report and red log are kept under: its path from its family's directory, the family's name first
// (`gate-crates-lane`, `gate-programs-lane`). One coverage directory holds many crates, and two of them can end in the same name: kept
// under that alone, they would clear each other's profiles and write one report, and their lines would read as reached by no test.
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
// One crate's lines that no test reaches, from its report. A failed run names the crate, not a line, and says which step failed, with
// its whole output kept beside the reports (`red.rs`). A report that exited 0 and left nothing to read is the report's failure.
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
    // a crate nested in this one's directory (the gate's `crates/*` under the binary's) owns its own lines, for its own tests to reach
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

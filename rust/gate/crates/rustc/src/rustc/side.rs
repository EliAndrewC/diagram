// THE CRATES' TESTS SIDE BY SIDE: one `cargo test` after another overlaps no two crates' tests and adds cargo's freshness check to
// each. The key's own build already names each crate's test binaries (`kept::binary_key`), so they are run here directly, as the
// coverage pass runs its own, several crates at once. A crate whose binaries were not named - a fresh run asks no key, a build that
// failed names none - is not here: the first runs `cargo test` in `answer`'s loop, one crate at a time, and the second's failure is
// already told (`once.rs`).
//
// A PROMOTION'S TESTS BESIDE ITS BUILDS (516 T55). A critical run joins its builds a family (`kept/joined.rs`), `rust/gate`'s then
// `rust/guard`'s, and its tests used to start when the last had ended: 127 promotions stood 1,013 minutes between the two in two days
// (`docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-23/516-t51-promotion-tools/results.md`). So a family is built and its crates asked, and its tests
// then run while the next family builds. A crate's ask holds the tree's target lock, so all of a family's come before the next build.
// The builds stay one after another, so no more compile places or tokens are asked, and one set of workers runs every family's tests.
//
// WHAT STANDS BUILT IS TESTED BESIDE THE FIRST BUILD (525 T03). A crate with nothing to compile waited all the same for its family's build,
// or for the one before: a wrong table its tests read was told minutes after its snapshot, with its program there from the start. So the
// crates told nothing to compile are asked before any build, whatever their family, and their tests start then. Those asks hold the
// first build back by their own time, 1.3 s a run at the median and over half a minute in 1 of 93
// (`specs/open/features/525-faster-promotions/measurements/2026-12-27/t03-standing-programs/results.md`). A red there stops no build.
// PROCESS: GATE_PREFLIGHT_FIRST.promotion_cheap_first

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Mutex, PoisonError};

use super::cover::{next, package_name, side_by_side};
use super::kept::Verdict;
use super::once::{self, Built, Part};
use super::{
    again, alive, family, git_starts, leak_checked, only, own, run_seen, tests_tmp, Ran, World,
};

// A crate's test run as the workers are given it: its manifest, its built test binaries and its tree-reading tests (`Verdict`'s `exes`
// and `readers`), and whether the binaries are those that stand from an earlier run and may be old (`standing.rs`).
pub(super) struct Job {
    pub(super) manifest: PathBuf,
    pub(super) exes: Vec<String>,
    pub(super) readers: Vec<String>,
    pub(super) standing: bool,
}

impl Job {
    // Every test of the binaries `exes`, just built.
    pub(super) fn whole(manifest: &Path, exes: Vec<String>) -> Self {
        Self {
            manifest: manifest.to_path_buf(),
            exes,
            readers: Vec::new(),
            standing: false,
        }
    }
}
// What `family_by_family` gives: the tests' part, its runs with it, and the part compiled beside it, where there is one.
type Tested<'a> = (Built<'a>, Option<Built<'a>>);

// Each owed crate's test run, by manifest: the crates whose kept result does not stand and whose binaries the key's build named, run
// side by side.
pub(super) fn tests_side_by_side(
    world: &World,
    asked: &[(&PathBuf, Option<(Verdict, bool)>)],
) -> BTreeMap<PathBuf, Ran> {
    tests_beside(world, asked.len(), |start| start(asked)).1
}

// The tests of the crates `go` starts, by manifest, run while it goes on; `count` is the most it will start. A panic in `go` or in a
// worker is the caller's once every other test has ended.
pub(super) fn tests_beside<T>(
    world: &World,
    count: usize,
    go: impl FnOnce(&dyn Fn(&[(&PathBuf, Option<(Verdict, bool)>)])) -> T,
) -> (T, BTreeMap<PathBuf, Ran>) {
    beside(world, count, |start| {
        go(&|asked| {
            for (manifest, ask) in asked {
                if let Some((verdict, false)) = ask {
                    if !verdict.exes.is_empty() {
                        start(Job {
                            manifest: (*manifest).clone(),
                            exes: verdict.exes.clone(),
                            readers: verdict.readers.clone(),
                            standing: false,
                        });
                    }
                }
            }
        })
    })
}

// The test runs `go` starts, by manifest, as [`tests_beside`] says.
pub(super) fn beside<T>(
    world: &World,
    count: usize,
    go: impl FnOnce(&dyn Fn(Job)) -> T,
) -> (T, BTreeMap<PathBuf, Ran>) {
    let (jobs, queue) = mpsc::channel::<Job>();
    let queue = Mutex::new(queue.into_iter());
    let done = Mutex::new(BTreeMap::new());
    let went = std::thread::scope(|s| {
        for _ in 0..side_by_side(count) {
            s.spawn(|| {
                while let Some(job) = next(&queue) {
                    let ran = run_built(world, &job);
                    done.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .insert(job.manifest, ran);
                }
            });
        }
        // moved in, so it is dropped when `go` ends or panics: the workers stop at the queue's end
        let jobs = jobs;
        go(&|job| {
            let _ = jobs.send(job);
        })
    });
    let done = done.into_inner().unwrap_or_else(PoisonError::into_inner);
    (went, done)
}

// A critical `test` run: the crates with nothing to compile asked and their tests started, then each family of the rest built, asked and
// its tests started before the next is built, `compiled` made with the last. None for any other run, which builds first.
pub(super) fn family_by_family<'a>(
    world: &World,
    tests: Part<'a, '_>,
    compiled: Option<Part<'a, '_>>,
) -> Option<Tested<'a>> {
    if tests.cmd != "test" || world.critical.count == 0 {
        return None;
    }
    let (stand, mut owed) = once::parted(world, tests);
    let rest: Vec<PathBuf> = owed.iter().map(|(m, ..)| m.to_path_buf()).collect();
    // `crates` lists a family's crates together; a caller's own list out of that order costs a joined build more, never a crate
    let families = rest.chunk_by(|a, b| family(a) == family(b));
    let mut families: Vec<&[PathBuf]> = families.collect();
    let last = families.pop().unwrap_or_default();
    let ((all, beside), ran) = tests_beside(world, tests.found.len(), |start| {
        let part = |found| Part { found, ..tests };
        let first = once::standing(world, part(&stand));
        start(&first.asked);
        let mut all = vec![first];
        let mut family_of = |found, compiled| {
            let parts: Vec<Part> = std::iter::once(part(found)).chain(compiled).collect();
            let told = owed.drain(..parts[0].found.len()).collect();
            let mut each = once::built(world, &parts, Some(told)).into_iter();
            let built = each.next().unwrap_or_default();
            start(&built.asked);
            all.push(built);
            each.next()
        };
        for found in families {
            family_of(found, None);
        }
        let beside = family_of(last, compiled);
        (all, beside)
    });
    let mut all = placed(tests.found, all);
    all.done.extend(ran);
    let beside = compiled
        .zip(beside)
        .map(|(part, built)| placed(part.found, vec![built]));
    Some((all, beside))
}

// The crates of `found` asked in several goes, put together in its order.
fn placed<'a>(found: &'a [PathBuf], goes: Vec<Built<'_>>) -> Built<'a> {
    let mut all = Built::default();
    let mut asked = BTreeMap::new();
    for go in goes {
        asked.extend(go.asked);
        all.across.extend(go.across);
        all.done.extend(go.done);
    }
    let of = |m: &'a PathBuf| Some((m, asked.remove(m)?));
    all.asked = found.iter().filter_map(of).collect();
    all
}

// The variables `cargo test` gives the test binaries of the crate `manifest`, and the file `git` its tests tell of each real `git`
// they start (`git_starts.rs`).
fn cargo_s(world: &World, manifest: &Path, git: &Path) -> BTreeMap<String, String> {
    let dir = manifest.parent().unwrap_or(Path::new("."));
    let target = world
        .target_override
        .clone()
        .unwrap_or_else(|| world.target.display().to_string());
    // cargo's own bin directory first, as the coverage pass's runs have it (`cover_env`), so that a test that runs cargo finds it,
    // as it does under `cargo test`, whose toolchain proxy puts it there
    let path = format!(
        "{}:{}",
        world.path_dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    BTreeMap::from([
        ("PATH".to_owned(), path),
        // libtest's per-test times are unstable words (`alive::TIMES`), which a stable toolchain takes only under this variable
        ("RUSTC_BOOTSTRAP".to_owned(), "1".to_owned()),
        ("CARGO_TARGET_DIR".to_owned(), target),
        ("CARGO".to_owned(), world.cargo.clone()),
        ("CARGO_MANIFEST_DIR".to_owned(), dir.display().to_string()),
        (git_starts::TO.to_owned(), git.display().to_string()),
        (
            "CARGO_PKG_NAME".to_owned(),
            package_name(manifest).unwrap_or_default(),
        ),
    ])
}

// One crate's built test binaries run as `cargo test` runs them - from the crate's directory, with cargo's variables and the run's own
// `TMPDIR` (`leak_checked`) - in cargo's order, stopping at the first that fails as cargo does. No doctest runs, and none can stand,
// since a doctest lives in a `///` or `//!` comment and this repository allows only plain `//`. Its `test` phase line is the whole
// crate's run. In promotion a program's failed tests are run again at once (`again.rs`), and the crate's later programs run whatever
// comes of it, so that no batch goes on with a program of its own never run.
// PROCESS: CODE_COMMENT_SAYS_WHY.no_doctest
fn run_built(world: &World, job: &Job) -> Ran {
    run_told(world, job).0
}

// [`run_built`], and the real `git` its tests started, a line each (`git_starts.rs`).
pub(super) fn run_told(world: &World, job: &Job) -> (Ran, String) {
    let (manifest, exes, readers) = (job.manifest.as_path(), &job.exes, &job.readers);
    // a red of a program that may be old is no failure yet: its tests are not run again, nor is its output kept
    let again = again::asked(world) && !job.standing;
    let dir = manifest.parent().unwrap_or(Path::new("."));
    let began = karo_event_log::guards::event_log_hooks::began();
    let _held = super::phase::opened(world, "test", &[manifest], began);
    // each binary watched: a run past its bound is recorded while alive, and the first record is named on the line (`alive.rs`)
    let bound = alive::Bound::of(world, manifest);
    let mut caught = None;
    let told = karo_os::tempdir::TempDir::new("rust-git-starts");
    let git = told.path().join("git");
    let mut ran = leak_checked(&world.tmpfs, manifest, |tmp| {
        let env = cargo_s(world, manifest, &git);
        let mut all = Ran {
            code: 0,
            stdout: String::new(),
            stderr: String::new(),
        };
        // the per-test times' words, then a filtered run's (`only.rs`); a run past its bound has its times on the end of its record,
        // and the test lines are taken out of the output the checks read (`alive::split`)
        let mut words = own(&alive::TIMES);
        words.extend(world.only_of(manifest).iter().cloned());
        // a crate whose binaries passed whole runs its readers of the tree alone where only its reads moved (`kept/readers.rs`); a
        // builder's filter is its own, never widened by them
        if world.only_of(manifest).is_empty() {
            words.extend(readers.iter().cloned());
        }
        for exe in exes {
            let program = |tmp: &Path, words: &[String]| {
                let mut env = env.clone();
                tests_tmp(&mut env, tmp);
                run_seen(Some(dir), exe, words, &env, Some(&bound))
            };
            // what a program of promotion's leaves is its own failure's or its own red, told apart from the next program's
            let mut got = None;
            let mut ran = if again {
                leak_checked(&world.tmpfs, manifest, |tmp| {
                    let (ran, past) = program(tmp, &words);
                    got = past;
                    ran
                })
            } else {
                let (ran, past) = program(tmp, &words);
                got = past;
                ran
            };
            let (stdout, tests) = only::read_of(world.only_of(manifest), &ran.stdout);
            ran.stdout = stdout;
            if again {
                ran = again::once(world, manifest, ran, |names| {
                    let mut ran = leak_checked(&world.tmpfs, manifest, |tmp| {
                        program(tmp, &[&own(&alive::TIMES)[..], names].concat()).0
                    });
                    ran.stdout = alive::split(&ran.stdout).0;
                    ran
                });
            }
            all.stderr.push_str(&ran.stderr);
            // a run past its bound names its slowest tests in full after its `SLOW` line
            if let Some(at) = &got {
                alive::times(at, &tests);
                all.stderr.push_str(&alive::slowest(&tests));
            }
            caught = caught.take().or(got);
            // the tests a builder's change reaches, their modules counted whole (`git_starts.rs`)
            if ran.code == 0
                && !world.only_of(manifest).is_empty()
                && world.each.contains_key(manifest)
            {
                let of = super::shown(world, manifest);
                git_starts::others((&world.root, &of), &git, &tests, &|words| {
                    program(tmp, words).0
                });
            }
            all.stdout.push_str(&ran.stdout);
            if ran.code != 0 {
                all.code = ran.code;
                if !again {
                    return all;
                }
            }
        }
        all
    });
    let starts = std::fs::read_to_string(&git).unwrap_or_default();
    let git = git_starts::judged(world, manifest, &git, &mut ran);
    // a red run's output kept and named (`failed.rs`)
    let old = job.standing && ran.code != 0;
    let failed = (!old)
        .then(|| super::failed::keep(world, manifest, &mut ran))
        .flatten();
    super::phase::wrote_alive(
        world,
        if old { "test-standing" } else { "test" },
        &[manifest],
        (began, ran.code),
        (caught.as_deref(), failed.as_deref(), Some(git)),
    );
    (ran, starts)
}

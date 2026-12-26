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

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Mutex, PoisonError};

use super::cover::{next, package_name, side_by_side};
use super::kept::Verdict;
use super::once::{self, Built, Part};
use super::{again, alive, family, leak_checked, own, run_seen, tests_tmp, Ran, World};

// A crate's test run as the workers are given it: its manifest, its built test binaries and its tree-reading tests (`Verdict`'s `exes`
// and `readers`), and whether the binaries are those that stand from an earlier run and may be old (`standing.rs`).
pub(super) struct Job {
    pub(super) manifest: PathBuf,
    pub(super) exes: Vec<String>,
    pub(super) readers: Vec<String>,
    pub(super) standing: bool,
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

// A critical `test` run over two families or more: each family built, asked and its tests started before the next is built, `compiled`
// made with the last. The asks stand in `tests`' order; none for any other run, which builds first.
pub(super) fn family_by_family<'a>(
    world: &World,
    tests: Part<'a, '_>,
    compiled: Option<Part<'a, '_>>,
) -> Option<Tested<'a>> {
    if tests.cmd != "test" || world.critical.count == 0 {
        return None;
    }
    // `crates` lists a family's crates together; a caller's own list out of that order costs a joined build more, never a crate
    let families = tests.found.chunk_by(|a, b| family(a) == family(b));
    let mut families: Vec<&[PathBuf]> = families.collect();
    let last = families.pop().filter(|_| !families.is_empty())?;
    let ((mut all, beside), ran) = tests_beside(world, tests.found.len(), |start| {
        let mut all = Built::default();
        let mut family_of = |found, compiled| {
            let parts: Vec<Part> = std::iter::once(Part { found, ..tests })
                .chain(compiled)
                .collect();
            let mut each = once::built(world, &parts).into_iter();
            let built = each.next().unwrap_or_default();
            start(&built.asked);
            all.asked.extend(built.asked);
            all.across.extend(built.across);
            all.done.extend(built.done);
            each.next()
        };
        for found in families {
            family_of(found, None);
        }
        let beside = family_of(last, compiled);
        (all, beside)
    });
    all.done.extend(ran);
    Some((all, beside))
}

// One crate's built test binaries run as `cargo test` runs them - from the crate's directory, with cargo's variables and the run's own
// `TMPDIR` (`leak_checked`) - in cargo's order, stopping at the first that fails as cargo does. No doctest runs, and none can stand,
// since a doctest lives in a `///` or `//!` comment and this repository allows only plain `//`. Its `test` phase line is the whole
// crate's run. In promotion a program's failed tests are run again at once (`again.rs`), and the crate's later programs run whatever
// comes of it, so that no batch goes on with a program of its own never run.
// PROCESS: CODE_COMMENT_SAYS_WHY.no_doctest
fn run_built(world: &World, job: &Job) -> Ran {
    let (manifest, exes, readers) = (job.manifest.as_path(), &job.exes, &job.readers);
    // a red of a program that may be old is no failure yet: its tests are not run again, nor is its output kept
    let again = again::asked(world) && !job.standing;
    let dir = manifest.parent().unwrap_or(Path::new("."));
    let began = std::time::SystemTime::now();
    // each binary watched: a run past its bound is recorded while alive, and the first record is named on the line (`alive.rs`)
    let bound = alive::Bound::of(world, manifest);
    let mut caught = None;
    let mut ran = leak_checked(&world.tmpfs, manifest, |tmp| {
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
        let env = BTreeMap::from([
            ("PATH".to_owned(), path),
            // libtest's per-test times are unstable words (`alive::TIMES`), which a stable toolchain takes only under this variable
            ("RUSTC_BOOTSTRAP".to_owned(), "1".to_owned()),
            ("CARGO_TARGET_DIR".to_owned(), target),
            ("CARGO".to_owned(), world.cargo.clone()),
            ("CARGO_MANIFEST_DIR".to_owned(), dir.display().to_string()),
            (
                "CARGO_PKG_NAME".to_owned(),
                package_name(manifest).unwrap_or_default(),
            ),
        ]);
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
            let (stdout, tests) = alive::split(&ran.stdout);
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
        (caught.as_deref(), failed.as_deref()),
    );
    ran
}

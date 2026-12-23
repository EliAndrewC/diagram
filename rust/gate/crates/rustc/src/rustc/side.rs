// THE CRATES' TESTS SIDE BY SIDE (feature 449 T160; the GM 2026-11-16: "performance improvements to how things are compiled or how
// long unit tests take to run"): `make rust-test` ran each owed crate's `cargo test` one after another, so no two crates' tests
// overlapped. After a one-line edit of the `owed` crate the 12
// crates' tests took 9.8 s in a row for 5.3 s inside their binaries, cargo's freshness check and its doctest pass the rest (observed
// 2026-11-17, a timing shim on cargo, `make rust-test`). The key's own build already named each crate's test binaries
// (`kept::binary_key`), so they run here directly, as the coverage pass runs its own (T108), several crates at once. A crate whose
// binaries were not named - a fresh run asks no key, a build that failed names none - is not here: it runs `cargo test` in
// `answer`'s loop, one crate at a time as before, whose failure is cargo's to tell.
//
// A PROMOTION'S TESTS BESIDE ITS BUILDS (516 T55). A critical run joins its builds a family (`kept/joined.rs`), `rust/gate`'s then
// `rust/guard`'s, and its tests used to start when the last had ended: 127 promotions stood 1,013 minutes between the two in two days
// (`docs/records/measurements/2026-12-23/516-t51-promotion-tools/results.md`). So a family is built and its crates asked, and its tests
// then run while the next family builds. A crate's ask holds the tree's target lock, so all of a family's come before the next build.
// The builds stay one after another, so no more compile places or tokens are asked, and one set of workers runs every family's tests.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Mutex, PoisonError};

use super::cover::{next, package_name, side_by_side};
use super::kept::{Kept, Verdict};
use super::{
    alive, asked_each, family, leak_checked, own, run_seen, stood_across, tests_tmp, Asked, Ran,
    World,
};

// One owed crate's built test binaries and its tree-reading tests (`Verdict`'s `exes` and `readers`).
type Built<'a> = (&'a [String], &'a [String]);
// A crate's test run as the workers are given it: its manifest, and what `Built` borrows.
type Job = (PathBuf, Vec<String>, Vec<String>);
// What `family_by_family` gives: the crates asked, the lines of those kept across a fix-up, and the test runs, both by manifest.
type Tested<'a> = (Asked<'a>, BTreeMap<PathBuf, String>, BTreeMap<PathBuf, Ran>);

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
    let (jobs, queue) = mpsc::channel::<Job>();
    let queue = Mutex::new(queue.into_iter());
    let done = Mutex::new(BTreeMap::new());
    let went = std::thread::scope(|s| {
        for _ in 0..side_by_side(count) {
            s.spawn(|| {
                while let Some((manifest, exes, readers)) = next(&queue) {
                    let ran = run_built(world, &manifest, (&exes, &readers));
                    done.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .insert(manifest, ran);
                }
            });
        }
        // moved in, so it is dropped when `go` ends or panics: the workers stop at the queue's end
        let jobs = jobs;
        go(&|asked| {
            for (manifest, ask) in asked {
                if let Some((verdict, false)) = ask {
                    if !verdict.exes.is_empty() {
                        let (exes, readers) = (verdict.exes.clone(), verdict.readers.clone());
                        let _ = jobs.send(((*manifest).clone(), exes, readers));
                    }
                }
            }
        })
    });
    let done = done.into_inner().unwrap_or_else(PoisonError::into_inner);
    (went, done)
}

// A critical `test` run over two families or more: each family built, asked and its tests started before the next is built. The asks
// stand in `found`'s order; none for any other run, which builds first.
pub(super) fn family_by_family<'a>(
    world: &World,
    cmd: &str,
    found: &'a [PathBuf],
    inputs: Option<&Kept>,
) -> Option<Tested<'a>> {
    if cmd != "test" || world.critical.count == 0 {
        return None;
    }
    // `crates` lists a family's crates together; a caller's own list out of that order costs a joined build more, never a crate
    let families: Vec<&[PathBuf]> = found.chunk_by(|a, b| family(a) == family(b)).collect();
    if families.len() < 2 {
        return None;
    }
    let ((all, kept), ran) = tests_beside(world, found.len(), |start| {
        let (mut all, mut kept) = (Asked::new(), BTreeMap::new());
        for crates in families {
            let mut asked = asked_each(world, cmd, crates, inputs);
            kept.extend(stood_across(world, cmd, &mut asked, inputs));
            start(&asked);
            all.extend(asked);
        }
        (all, kept)
    });
    Some((all, kept, ran))
}

// One crate's built test binaries run as `cargo test` runs them - from the crate's directory, with cargo's variables and the run's own
// `TMPDIR` (`leak_checked`, T101) - in cargo's order, stopping at the first that fails as cargo does. No doctest runs (477 T574), and
// none can stand since the one comment form's sweep (477 T580). Its `test` phase line is the whole crate's run (feature 451 T05).
fn run_built(world: &World, manifest: &Path, (exes, readers): Built) -> Ran {
    let dir = manifest.parent().unwrap_or(Path::new("."));
    let began = std::time::SystemTime::now();
    // each binary watched: one run past its bound recorded alive, the first record named on the line (`alive.rs`, feature 451 T463)
    let bound = alive::Bound::of(world, manifest);
    let mut caught = None;
    let mut ran = leak_checked(&world.tmpfs, manifest, |tmp| {
        let target = world
            .target_override
            .clone()
            .unwrap_or_else(|| world.target.display().to_string());
        // cargo's own bin directory first, as the coverage pass's runs have it (`cover_env`): a test that runs cargo finds it, as it
        // did under `cargo test`, whose toolchain proxy puts it there
        let path = format!(
            "{}:{}",
            world.path_dir.display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let mut env = BTreeMap::from([
            ("PATH".to_owned(), path),
            // libtest's per-test times are unstable words (`alive::TIMES`, 451 T470)
            ("RUSTC_BOOTSTRAP".to_owned(), "1".to_owned()),
            ("CARGO_TARGET_DIR".to_owned(), target),
            ("CARGO".to_owned(), world.cargo.clone()),
            ("CARGO_MANIFEST_DIR".to_owned(), dir.display().to_string()),
            (
                "CARGO_PKG_NAME".to_owned(),
                package_name(manifest).unwrap_or_default(),
            ),
        ]);
        tests_tmp(&mut env, tmp);
        let mut all = Ran {
            code: 0,
            stdout: String::new(),
            stderr: String::new(),
        };
        // the per-test times' words, then a filtered run's (`only.rs`, feature 451 T435); a run past its bound has its times on the end
        // of its record, and the test lines are taken out of the output the checks read (`alive::split`, 451 T470)
        let mut words = own(&alive::TIMES);
        words.extend(world.only_of(manifest).iter().cloned());
        // a crate whose binaries passed whole runs its readers of the tree alone where only its reads moved (477 T122,
        // `kept/readers.rs`); a builder's filter is its own, never widened by them
        if world.only_of(manifest).is_empty() {
            words.extend(readers.iter().cloned());
        }
        for exe in exes {
            let (ran, got) = run_seen(Some(dir), exe, &words, &env, Some(&bound));
            let (stdout, tests) = alive::split(&ran.stdout);
            all.stderr.push_str(&ran.stderr);
            // a run past its bound names its slowest tests in full after its `SLOW` line (497 T10)
            if let Some(at) = &got {
                alive::times(at, &tests);
                all.stderr.push_str(&alive::slowest(&tests));
            }
            caught = caught.take().or(got);
            all.stdout.push_str(&stdout);
            if ran.code != 0 {
                all.code = ran.code;
                return all;
            }
        }
        all
    });
    // a red run's output kept and named (`failed.rs`, feature 469 T15)
    let failed = super::failed::keep(world, manifest, &mut ran);
    super::phase::wrote_alive(
        world,
        "test",
        &[manifest],
        (began, ran.code),
        (caught.as_deref(), failed.as_deref()),
    );
    ran
}

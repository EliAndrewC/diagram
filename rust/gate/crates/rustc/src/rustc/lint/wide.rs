// VALIDATION'S LINT IN ONE WIDE SLOT (468 T225; the GM's option 2, 2026-12-05, after 468 T213 declined folding the lint into the
// coverage build): `rust lint --wide`, which `make static` runs (`scripts/gates/static-run.sh`, so the lane's `make done` and
// `make land`), runs every owed crate's passes side by side under ONE wide build slot, where each pass took the small lane one at
// a time. The small lane stays the builders' (`make crate-checks`, `BUILDER_LINT=1`, `make lint-fix` and `make lint-changed` ask
// no `--wide`).
//
// WHY A WIDE SLOT HOLDS THEM ALL: a pass is serial - 1.2 threads mean, 3 at most, 0.30 GiB anonymous told wide (461 T249), 0.38-0.58
// GiB cold (461 T261) - so one at a time in the lane left 21 of 22 cores idle on the static group's critical path, and waited
// behind the builders' test builds there. `WIDTH` passes at once fit a wide slot's 2.0 GiB at the cold figure.
//
// A TARGET DIRECTORY A PLACE (`lint-wide-<i>` under the tree's): cargo holds its build directory's lock for the whole of a call, so
// two passes in one directory run one after the other whatever slot they hold. Each place keeps its own check units, warm from
// the passes it ran before, and the tree's own directory is left to the test builds `make done` runs beside the statics. The
// first wide lint in a tree compiles each place's dependencies cold; a dependency's change is checked again in each place, side by
// side. No place keeps a telling's key (`kept/alone.rs`): the keys tell of the tree's own directory, which these passes never build.
//
// A crate's answer is the lint's own (`super::linted`): its first red pass in order, else its last, its count summed; a pass queued
// after its crate's red one is not run (`linted_side_by_side`), though one already running beside it ends as it would.
// Its `lint` line is written as its last pass ends, its span from its first pass's start.
//
// OFF BY DEFAULT (468 T256): `WIDTH` is 0, so `--wide` keeps the small lane unless `L7R_LINT_WIDE` asks for a width.
//
// MEASURED (468 T231, 2026-12-06, `docs/records/measurements/2026-12-06/468-t231-lint-width/results.md`): interleaved in a pool tree, 4
// runs a side, `rust lint --own origin/main --wide` with every pass re-checking: wide (3) 154.1 s mean lint wall, 169.0 CPU-s, 84
// units compiled, the wide slot's wait 0-109 s; the lane 119.3 s, 60.0 CPU-s, 33 units. Wide at matched load was no faster: each
// place re-checks a changed dependency, and the passes run side by side each run longer than alone. In the lane's 15 validations
// since `LINT_OWN`, the static group's wall was `rust cover`'s in 14 (lint 61-223 s, cover 231-660 s, wide), so the width saved no
// wall and held a wide slot 1-4 minutes a validation. The cover build started a median 32 s after the static group wide, against
// 12 s in the lane. That is a reading, not a proof: the slot log has no end times. A width was 3 from 468 T225 until then.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use super::super::cover::next;
use super::super::{cargo_call, phase, run_in, slot, Ran, World};
use super::{named, passes, STRICT};

// The flag that asks for it, the lint's alone.
pub(in crate::rustc) const FLAG: &str = "--wide";
// The knob: how many passes at once; `0` is the small lane, as without the flag.
const KNOB: &str = "L7R_LINT_WIDE";
// THE WIDTH (a knob: `L7R_LINT_WIDE`): none, the small lane (468 T256, MEASURED by 468 T231, the module's note). Ask no width
// above 3: three cold passes are 1.74 GiB at the measured most (0.58 each, 461 T261), under a wide slot's
// 2.0. What would move it: `rust cover` off the static group's critical path, so the lint's wall would set the group's.
const WIDTH: usize = 0;

// How many passes a run of `args` runs at once: none (the lane) but a lint asked `--wide`, then the knob's, else `WIDTH`.
pub(in crate::rustc) fn width(world: &World, args: &[String]) -> usize {
    let asked = args.first().is_some_and(|c| c == "lint") && args.iter().any(|a| a == FLAG);
    if !asked {
        return 0;
    }
    world.root.var(KNOB).trim().parse().unwrap_or(WIDTH)
}

// One pass in the place `dir`, under the slot its caller holds: no slot taken, the mark set so nothing under it takes one, joined to
// the jobserver the hold joined (`carried`, 477 T700, `slot/pool.rs`): the passes beside it share its tokens.
fn pass(
    world: &World,
    words: &[&str],
    manifest: &Path,
    dir: &Path,
    carried: &[(String, String)],
) -> (Ran, Option<usize>) {
    let counted = [words, &[phase::JSON]].concat();
    let (all, mut env) = cargo_call(world, &counted, manifest, &STRICT, None);
    env.insert("CARGO_TARGET_DIR".to_owned(), dir.display().to_string());
    env.insert(slot::MARK.to_owned(), "1".to_owned());
    env.extend(carried.iter().cloned());
    phase::counted(run_in(Some(&world.root), &world.cargo, &all, &env))
}

// A crate's passes, as far as they have ended: its first start and each pass's outcome in order, `Some(None)` a pass not run
// after an earlier red one.
type Crate = (
    Option<SystemTime>,
    Vec<Option<Option<(Ran, Option<usize>)>>>,
);

// A crate's answer from its passes' outcomes, in order: the first red, else the last; the count summed, none where one gave none.
pub(in crate::rustc) fn joined(mut done: Vec<(Ran, Option<usize>)>) -> (Ran, Option<usize>) {
    let first = done.remove(0);
    done.into_iter().fold(first, |(ran, count), (next, more)| {
        if ran.code == 0 {
            (next, count.zip(more).map(|(a, b)| a + b))
        } else {
            (ran, count)
        }
    })
}

// The lint of every crate of `owed` side by side, `width` passes at once under one wide slot: each crate's answer, its `lint`
// line written.
//
// PASS BY PASS (468 T225, measured 2026-12-05 in a pool tree at load 21-26): every crate's first pass is queued before any crate's second, and a pass whose crate
// already has a red pass ended is not run, as the lint one pass at a time runs no pass after a red one. Queued crate by crate, a
// crate's red first pass and its second ran side by side, `lane`'s about 24 s each, and the wide run's lint span was 70.2 s against
// the lane's 76.8 s on the same six-crate change.
pub(in crate::rustc) fn linted_side_by_side(
    world: &World,
    owed: &[&PathBuf],
    width: usize,
) -> BTreeMap<PathBuf, Ran> {
    // nothing owed takes no slot and writes no mark, as the lint a crate at a time makes no cargo call (468 T233)
    if owed.is_empty() {
        return BTreeMap::new();
    }
    let mut jobs: Vec<(usize, usize, &[&str])> = owed
        .iter()
        .enumerate()
        .flat_map(|(c, m)| {
            passes(m)
                .into_iter()
                .enumerate()
                .map(move |(p, words)| (c, p, words))
        })
        .collect();
    jobs.sort_by_key(|&(_, p, _)| p);
    let places: Vec<PathBuf> = (0..width.min(jobs.len()))
        .map(|i| world.target.join(format!("lint-wide-{i}")))
        .collect();
    let mut env = BTreeMap::new();
    if let Some(first) = places.first() {
        env.insert("CARGO_TARGET_DIR".to_owned(), first.display().to_string());
    }
    let words = vec!["clippy".to_owned(), "--quiet".to_owned()];
    // held to the scope's end, the passes under it
    let _held = slot::around_as(world, "lint", owed, &words, &mut env);
    let crates: Mutex<Vec<Crate>> = Mutex::new(
        owed.iter()
            .map(|m| (None, (0..passes(m).len()).map(|_| None).collect()))
            .collect(),
    );
    let answers = Mutex::new(BTreeMap::new());
    let queue = Mutex::new(jobs.into_iter());
    // the jobserver the take joined (477 T700), shared among the passes
    let each = slot::jobs::carried(&env);
    std::thread::scope(|s| {
        for place in &places {
            let (crates, answers, queue, each) = (&crates, &answers, &queue, &each);
            s.spawn(move || {
                while let Some((c, p, words)) = next(queue) {
                    let began = SystemTime::now();
                    let red = {
                        let mut all = lock(crates);
                        all[c].0.get_or_insert(began);
                        all[c].1[..p]
                            .iter()
                            .flatten()
                            .flatten()
                            .any(|(r, _)| r.code != 0)
                    };
                    let done = (!red).then(|| pass(world, words, owed[c], place, each));
                    let mut all = lock(crates);
                    all[c].1[p] = Some(done);
                    if all[c].1.iter().any(Option::is_none) {
                        continue;
                    }
                    let (start, outcomes) = std::mem::take(&mut all[c]);
                    drop(all);
                    let (mut ran, count) =
                        joined(outcomes.into_iter().flatten().flatten().collect());
                    ran.stderr.push_str(&super::too_long(&ran));
                    // a red lint names its lints on its line (feature 462 T580, `lint::named`)
                    let lints = (ran.code != 0).then(|| named(&ran.stderr));
                    let span = (start.unwrap_or(began), ran.code);
                    phase::wrote_lint(world, owed[c], span, count, lints.as_ref());
                    lock(answers).insert(owed[c].clone(), ran);
                }
            });
        }
    });
    answers
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

// VALIDATION'S LINT IN ONE WIDE SLOT: `rust lint --wide`, which `make static` asks (`scripts/gates/static-run.sh`), can run every owed
// crate's passes side by side under ONE wide build slot, where each pass otherwise takes the small lane one at a time. It is OFF BY
// DEFAULT: `WIDTH` is 0, so `--wide` keeps the small lane unless `KARO_LINT_WIDE` asks for a width. The builders' lints (`make
// crate-checks`, `BUILDER_LINT=1`, `make lint-fix`, `make lint-changed`) ask no `--wide`.
//
// WHAT IT WAS FOR: a lint pass is nearly serial, so one at a time in the lane leaves most cores idle while validation waits on it, and
// queues behind the builders' test builds there. Three cold passes at once still fit a wide slot's 2.0 GiB.
//
// WHY IT IS OFF: measured, it was no faster (`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-06/468-t231-lint-width/results.md`). With every pass
// re-checking, three at once took 154 s of wall and 169 CPU-seconds against 119 s and 60 in the lane, because each place checks a
// changed dependency again and passes side by side each run longer than alone. Nor would a faster lint shorten validation much: the
// coverage run beside it was the longer in 14 of 15, so the width only held a wide slot for some minutes of each.
//
// A TARGET DIRECTORY A PLACE (`lint-wide-<i>` under the tree's): cargo holds its build directory's lock for the whole of a call, so two
// passes in one directory would run one after the other whatever slot they hold. Each place keeps its own check units, warm from the
// passes it ran before, and the tree's own directory is left to the test builds that run beside the lint. The first wide lint in a tree
// compiles each place's dependencies cold. No place keeps a telling's key (`kept/alone.rs`): the keys tell of the tree's own directory,
// which these passes never build.
//
// A crate's answer is the lint's own (`super::linted`): its first red pass in order, else its last, its count summed. A pass queued
// after its crate's red one is not run (`linted_side_by_side`), though one already running beside it ends as it would. A crate's `lint`
// line is written as its last pass ends, its span from its first pass's start.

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
const KNOB: &str = "KARO_LINT_WIDE";
// THE WIDTH (a knob: `KARO_LINT_WIDE`): none, the small lane (the file's opening comment has why). Ask no width above 3: three cold
// passes take 1.74 GiB at the most measured, 0.58 each, under a wide slot's 2.0. A width would be worth trying again once `rust cover`
// no longer decides how long `make static` takes.
const WIDTH: usize = 0;

// How many passes a run of `args` runs at once: none (the lane) unless it is a lint asked `--wide`, then the knob's number, else
// `WIDTH`.
pub(in crate::rustc) fn width(world: &World, args: &[String]) -> usize {
    let asked = args.first().is_some_and(|c| c == "lint") && args.iter().any(|a| a == FLAG);
    if !asked {
        return 0;
    }
    world.root.var(KNOB).trim().parse().unwrap_or(WIDTH)
}

// One pass in the place `dir`, under the slot its caller holds: it takes no slot, and the mark is set so that nothing under it takes
// one. It joins the jobserver the hold joined (`carried`, `slot/pool.rs`), so that it shares its tokens with the passes beside it.
fn pass(
    world: &World,
    words: &[&str],
    manifest: &Path,
    dir: &Path,
    carried: &[(String, String)],
) -> (Ran, phase::Compiled) {
    let counted = [words, &[phase::JSON]].concat();
    let (all, mut env) = cargo_call(world, &counted, manifest, &STRICT, None);
    env.insert("CARGO_TARGET_DIR".to_owned(), dir.display().to_string());
    env.insert(slot::MARK.to_owned(), "1".to_owned());
    env.extend(carried.iter().cloned());
    phase::counted(run_in(Some(&world.root), &world.cargo, &all, &env))
}

// A crate's passes, as far as they have ended: its first start, and each pass's outcome in order, where `Some(None)` is a pass not run
// after an earlier red one.
type Crate = (
    Option<SystemTime>,
    Vec<Option<Option<(Ran, phase::Compiled)>>>,
);

// A crate's answer from its passes' outcomes, in order: the first red, else the last; the count summed, none where one gave none.
pub(in crate::rustc) fn joined(mut done: Vec<(Ran, phase::Compiled)>) -> (Ran, phase::Compiled) {
    let first = done.remove(0);
    done.into_iter().fold(first, |(ran, count), (next, more)| {
        if ran.code == 0 {
            (next, count.and(more))
        } else {
            (ran, count)
        }
    })
}

// The lint of every crate of `owed` side by side, `width` passes at once under one wide slot: each crate's answer, its `lint` line
// written.
//
// PASS BY PASS: every crate's first pass is queued before any crate's second, and a pass whose crate already has a red pass ended is
// not run, as the lint one pass at a time runs no pass after a red one. Queued crate by crate, a crate's red first pass and its second
// would run side by side, and the second would be wasted.
pub(in crate::rustc) fn linted_side_by_side(
    world: &World,
    owed: &[&PathBuf],
    width: usize,
) -> BTreeMap<PathBuf, Ran> {
    // nothing owed takes no slot and writes no mark, as the lint a crate at a time then makes no cargo call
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
    // the jobserver the take joined, shared among the passes
    let each = slot::jobs::carried(&env);
    std::thread::scope(|s| {
        for place in &places {
            let (crates, answers, queue, each) = (&crates, &answers, &queue, &each);
            s.spawn(move || {
                while let Some((c, p, words)) = next(queue) {
                    let began = karo_event_log::guards::event_log_hooks::began();
                    let red = {
                        let mut all = lock(crates);
                        all[c].0.get_or_insert(began);
                        all[c].1[..p]
                            .iter()
                            .flatten()
                            .flatten()
                            .any(|(r, _)| r.code != 0)
                    };
                    let held = phase::opened(world, "lint", &[owed[c]], began);
                    let done = (!red).then(|| pass(world, words, owed[c], place, each));
                    drop(held);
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
                    // a red lint names its lints on its line (`lint::named`)
                    let lints = (ran.code != 0).then(|| named(&ran.stderr));
                    let span = (start.unwrap_or(began), ran.code);
                    phase::wrote_lint(world, owed[c], span, &count, lints.as_ref());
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

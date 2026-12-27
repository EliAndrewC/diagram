// THE BUILDS A RUN OWES, ALL MADE BEFORE ITS TESTS AND ON ONE PLACE. A run asks each crate's kept result first, and some can only say
// by a build. Made one after another, each took a place of its own and stood in line for a compiler again: twelve crates changed for
// one reason waited 46 of the 62 minutes their one `make builder-checks` took (`docs/process/audits/build-slot/part-7.md`, "A
// request's builds in one wait").
//
// So, while the run's stay is open (`slot/stay.rs`), in this order:
//
// 1. each family's joined build (`kept/joined.rs`), of the tests, then of the crates only compiled beside them (`World`'s `beside`);
// 2. the asks of the crates that still have something to compile: the one of a family with no other, and each of a family whose joined
//    build was red. Those told wide go first, since a short build's place serves short ones alone.
//
// A FEW SHORT BUILDS ARE NOT JOINED: where all the run owes is [`SHORT`] crates or fewer, each told alone, they compile in turn on one
// place in the short lane.
//
// A RUN OF ONE CRATE has nothing to join, so it is asked at once and told its lane by that ask alone.
//
// The stay is then closed, and every other crate is asked, which compiles nothing. A crate whose build is red is built once more, in
// cargo's own words and healed where its link needs it (`rebuilt`), on the same place: it is the run's answer for that crate.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::kept::joined::{self, Owed};
use super::kept::{Kept, Told, Verdict};
use super::{across, features, shown, stepped, test_built, Asked, Ran, World};

// How many crates, each told alone, a run builds in turn in the short lane before it joins them (GUESS, a knob). They hold a lane place
// no longer than a place each would, and a joined build would stand in the common line: four crates of 2 to 4 s each took 170 s joined,
// 134 of them waiting, and 11 s in turn. By the day's means (46 s of waiting in the lane and 29 of compiling a crate, 198 s in the
// common line) the two come out even at about nine; past that a row stands in the way of other trees' short builds.
// PROCESS: COMPILER_PLACES_SHARED.builds_joined_by_family
const SHORT: usize = 8;

// A run's crates of one command, and what it read of the tree for them.
#[derive(Clone, Copy)]
pub(super) struct Part<'a, 'k> {
    pub(super) cmd: &'k str,
    pub(super) found: &'a [PathBuf],
    pub(super) inputs: Option<&'k Kept>,
}

// A part's crates asked, in their order; the lines of those that stand on a fix-up's red attempt (`across.rs`); and what is already
// done: a red build, or a compile.
#[derive(Default)]
pub(super) struct Built<'a> {
    pub(super) asked: Asked<'a>,
    pub(super) across: BTreeMap<PathBuf, String>,
    pub(super) done: BTreeMap<PathBuf, Ran>,
}

// One crate's.
type One = (Option<(Verdict, bool)>, Option<String>, Option<Ran>);

// Whether the builds a run owes, each told `alone` or not, are made in turn in the short lane.
pub(super) fn few_short(alone: &[bool]) -> bool {
    alone.len() <= SHORT && alone.iter().all(|a| *a)
}

// Each of `parts` asked, its builds made. `told` is what the first owes, where [`parted`] has told it already.
pub(super) fn built<'a>(
    world: &World,
    parts: &[Part<'a, '_>],
    mut told: Option<Vec<Owed<'_>>>,
) -> Vec<Built<'a>> {
    let place = world.stay.open();
    let only_one = parts.iter().map(|p| p.found.len()).sum::<usize>() == 1;
    let owed: Vec<Vec<Owed<'_>>> = parts
        .iter()
        .map(|part| {
            let told = told.take().filter(|_| !only_one);
            let inputs = part.inputs.filter(|_| joined::joins(part.cmd) && !only_one);
            let owed = |k| joined::owed(world, part.cmd, part.found, k);
            told.unwrap_or_else(|| inputs.map_or_else(Vec::new, owed))
        })
        .collect();
    let alone: Vec<bool> = owed.iter().flatten().map(|(.., t)| t.alone()).collect();
    let few = world.critical.count == 0 && few_short(&alone);
    let mut left: Vec<(usize, PathBuf, bool)> = Vec::new();
    for (i, (part, owed)) in parts.iter().zip(owed).enumerate() {
        let own = if few {
            owed
        } else {
            joined::build(world, part.cmd, owed)
        };
        left.extend(own.iter().map(|(m, _, t)| (i, m.to_path_buf(), t.alone())));
    }
    if only_one {
        let all = parts.iter().enumerate();
        left.extend(all.flat_map(|(i, p)| p.found.iter().map(move |m| (i, m.clone(), true))));
    }
    left.sort_by_key(|(_, _, alone)| *alone);
    let mut early: BTreeMap<(usize, PathBuf), One> = BTreeMap::new();
    for (i, manifest, _) in left {
        let one = asked(world, &parts[i], &manifest, true);
        early.insert((i, manifest), one);
    }
    drop(place);
    parts
        .iter()
        .enumerate()
        .map(|(i, part)| {
            gathered(part, |manifest| {
                early
                    .remove(&(i, manifest.clone()))
                    .unwrap_or_else(|| asked(world, part, manifest, false))
            })
        })
        .collect()
}

// A part's crates in their order, each as `one` gives it.
fn gathered<'a>(part: &Part<'a, '_>, mut one: impl FnMut(&PathBuf) -> One) -> Built<'a> {
    let mut built = Built::default();
    for manifest in part.found {
        let (ask, line, done) = one(manifest);
        built.asked.push((manifest, ask));
        built.across.extend(line.map(|l| (manifest.clone(), l)));
        built.done.extend(done.map(|d| (manifest.clone(), d)));
    }
    built
}

// A part's crates parted: those with nothing to compile, whose result stands or whose test program does, and what the rest owe.
// A run that keeps no key tells nothing and its asks build nothing, so all of its crates are of the first.
pub(super) fn parted<'a>(world: &World, part: Part<'a, '_>) -> (Vec<PathBuf>, Vec<Owed<'a>>) {
    let owed = part
        .inputs
        .map_or_else(Vec::new, |k| joined::owed(world, part.cmd, part.found, k));
    let owes = |m: &&PathBuf| owed.iter().any(|(o, ..)| *o == m.as_path());
    let stand = part.found.iter().filter(|m| !owes(m)).cloned().collect();
    (stand, owed)
}

// The crates [`parted`] says have nothing to compile, asked: no place is taken and none kept.
pub(super) fn standing<'a>(world: &World, part: Part<'a, '_>) -> Built<'a> {
    gathered(&part, |manifest| asked(world, &part, manifest, false))
}

// A crate's kept result asked, its test binary built where only that can say. One that stands across a fix-up's attempts is marked as
// standing before anything runs. With `compile` a `check` is made here too.
fn asked(world: &World, part: &Part<'_, '_>, manifest: &Path, compile: bool) -> One {
    let (cmd, inputs) = (part.cmd, part.inputs);
    // The counting build is run only where there is one. A crate with no `counters` feature builds the same with `--all-features` as
    // without (the test-only feature some crates have, `testkit`, is on in the test build already), so its counting
    // build would be its default test build run a second time.
    if cmd == "test-counters" && !features(manifest).iter().any(|f| f == "counters") {
        return (None, None, None);
    }
    let (mut verdict, stands) = Verdict::ask(world, cmd, manifest, inputs);
    if stands {
        return (Some((verdict, true)), None, None);
    }
    let line = across::stands(world, cmd, manifest, &shown(world, manifest), inputs);
    if line.is_some() {
        return (Some((verdict, true)), line, None);
    }
    let done = if verdict.red() {
        rebuilt(world, cmd, manifest, &mut verdict)
    } else if compile && cmd == "check" {
        let lane = (false, &Told::wide());
        Some(stepped(world, cmd, manifest, false, lane, inputs))
    } else {
        None
    };
    (Some((verdict, false)), None, done)
}

// A red test build asked again, so that its failure reads as cargo's words and not as JSON, in the lane the first was told; none where
// it passed this time, healed (`stale.rs`), and the crate's tests are then to run.
fn rebuilt(world: &World, cmd: &str, manifest: &Path, verdict: &mut Verdict) -> Option<Ran> {
    let ran = test_built(world, cmd, manifest, &verdict.told);
    verdict.built = ran.code == 0;
    (!verdict.built).then_some(ran)
}

// The lints of `owed` for a critical run, in turn on one place, which the first pass that compiles takes and the last lets go: each
// crate's answer, its `lint` line written. `lint.rs`'s header has why.
// PROCESS: COMPILER_PLACES_SHARED.one_wait_a_run
pub(super) fn lints(
    world: &World,
    owed: &[&PathBuf],
    inputs: Option<&Kept>,
) -> BTreeMap<PathBuf, Ran> {
    let _place = world.stay.open();
    let lint = |m: &PathBuf| stepped(world, "lint", m, false, (false, &Told::wide()), inputs);
    owed.iter().map(|m| ((*m).clone(), lint(m))).collect()
}

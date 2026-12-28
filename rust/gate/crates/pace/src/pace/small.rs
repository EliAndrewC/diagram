// WHAT A SMALL CHANGE'S BUILDS COMPILED, BY WHY (S2227): the seconds of the crates that a task of 1 to 10 code lines had compiled, each crate
// in one part, so that what makes small changes dear is seen in every look. The scripts that S2213 counted them with are taken over here.
// No limit holds a part, since a change needs some of most; what is past need is `moved-s`'s and the others' of `.settings/pace.json`.
//
// Crates compile side by side, so a part's seconds are more than a builder waited for it.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::collections::{BTreeMap, BTreeSet};

use super::crates::Crates;
use super::lines::{Line, Unit};

// The tests of the crates the task changed, and those crates themselves.
pub const TESTS: &str = "small-own-tests-s";
pub const OWN: &str = "small-own-crate-s";
// The crates that stand on a changed one.
pub const ABOVE: &str = "small-above-s";
// The crates of ours that are neither: the base had moved them, or this tree had not made them yet.
pub const BASE: &str = "small-base-s";
// The libraries that no part of their build stood on: cargo makes them for doctests, of which there are none.
pub const UNUSED: &str = "small-unused-library-s";
// The crates that are not ours.
pub const OUTSIDE: &str = "small-outside-s";
pub const PARTS: [&str; 6] = [TESTS, OWN, ABOVE, BASE, UNUSED, OUTSIDE];

// The seconds of each part in the lines `mine` of a task that changed the crates `own`.
#[must_use]
pub fn of(mine: &[&Line], tree: &Crates, own: &BTreeSet<String>) -> BTreeMap<&'static str, f64> {
    let mut of = BTreeMap::from(PARTS.map(|p| (p, 0.0)));
    for l in mine.iter().filter(|l| l.is("build")) {
        let asked = tree.changed(&l.asked());
        // a build with no tests in it was asked for its libraries
        let tests = l.units().any(|(u, _)| u.tests());
        for (u, secs) in l.compiled() {
            let part = if tests && unused(u, tree, &asked) {
                UNUSED
            } else {
                why(u, tree, own)
            };
            *of.entry(part).or_default() += secs;
        }
    }
    of
}

// Whether `u` is the library of a crate of `asked`, those a build of tests was asked for, that no program and no crate asked for stands on.
fn unused(u: &Unit, tree: &Crates, asked: &BTreeSet<String>) -> bool {
    let name = u.name.as_str();
    let stands = |c: &String| tree.below(c, true).contains(name);
    u.library() && asked.contains(name) && !tree.has_program(name) && !asked.iter().any(stands)
}

fn why(u: &Unit, tree: &Crates, own: &BTreeSet<String>) -> &'static str {
    if own.contains(&u.name) {
        return if u.tests() { TESTS } else { OWN };
    }
    if !tree.ours(&u.name) {
        OUTSIDE
    } else if tree.stands_on(&u.name, u.tests(), own) {
        ABOVE
    } else {
        BASE
    }
}

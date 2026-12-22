// A PART'S RED THAT IS NOT THE WHOLE'S (501 T59; the round arbiter's tooling fix on `ask:501-tier-51ae244124-stuck`, 2026-12-21): a
// bisection asks of each prefix whether the WHOLE's red is there, and a prefix red in another test alone, one the whole passes, answers
// no - a later change cures that test, and the search goes on past it ([`another`]).
//
// WHY: check-3486 and check-3488 each ended on 51ae244124, a notes edit whose `land_carry` test a later change mended, while the
// snapshots failed other tests. The search read any red of `rust-changed` as its own, could neither eject nor revert that change, and
// held 142 changes about 7 hours.
//
// READ ONLY WHERE THE OUTPUTS SHOW IT: both runs red in failing cases ([`super::Case`]), and in no red unit without one. A crate that did
// not build, a lint, a first-pass row or a red the output does not name may hide the whole's test behind it, so such a prefix is red
// as before (the easier route: a build broken in a prefix and cured later still ends the search there).
//
// THE SAME CASE: a Rust test by its name (its panic may stand in a helper's file); any other case by its unit, the suite or the file of a
// check - a suite's case that moves is the correctness tier's `stray.rs`'s, and a finding's line shifts as its file is edited.

use super::{cases, Case};

// Whether two runs' cases are the same red (the module's doc).
fn same(a: &Case, b: &Case) -> bool {
    if a.is_test() && b.is_test() {
        a.name == b.name
    } else {
        a.place == b.place
    }
}

// Whether every one of `units` holds one of `read`, and some case was read.
fn cased(read: &[Case], units: &[String]) -> bool {
    !read.is_empty() && units.iter().all(|u| read.iter().any(|c| c.is_of(u)))
}

// Whether the part whose output is `now` is red in other failing cases than the `whole`'s alone (the module's doc): the whole's output
// and its red units, the part's `units` read only where its cases do not settle it.
#[must_use]
pub fn another(
    (whole, red): (&str, &[String]),
    now: &str,
    units: &dyn Fn() -> Vec<String>,
) -> bool {
    let (first, here) = (cases(whole), cases(now));
    cased(&first, red)
        && !here.iter().any(|h| first.iter().any(|f| same(f, h)))
        && cased(&here, &units())
}

// [`another`] of the one red unit `unit`, red in both: each output names a failing case of it, and none is the same.
#[must_use]
pub fn another_of(whole: &str, now: &str, unit: &str) -> bool {
    let of =
        |text: &str| -> Vec<Case> { cases(text).into_iter().filter(|c| c.is_of(unit)).collect() };
    let (first, here) = (of(whole), of(now));
    !first.is_empty() && !here.is_empty() && !here.iter().any(|h| first.iter().any(|f| same(f, h)))
}

// Whether `output` names failing Rust tests and no other case: the reading a gate that stops at its first red step can be asked by, its
// tests run whole (the landing tier's bisection).
#[must_use]
pub fn tests_alone(output: &str) -> bool {
    let read = cases(output);
    !read.is_empty() && read.iter().all(Case::is_test)
}

#[cfg(test)]
mod tests;

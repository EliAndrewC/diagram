// Whether a part of a set of changes is red in something else than the whole set is ([`another`]). A bisection asks of each
// prefix whether the whole's red is there. A prefix that is red only in a test the whole passes answers no: a later change cures
// that test, and the search goes on past it. Without this the search blames a change whose fault is already mended and never
// reaches the one at fault.
//
// It is read only where the outputs show it: both runs red in failing cases ([`super::Case`]), and no red unit without one. A
// crate that did not build, a lint, a first-pass row or a red the output does not name may hide the whole's test behind it, so a
// prefix with one of those counts as red, and a build broken in a prefix and cured later still ends the search there.
//
// Two cases are the same where they are Rust tests of one name, since a test's panic may stand in a helper's file. Any other case
// is known by its unit, the suite or the file of a check: a finding's line shifts as its file is edited, and a suite whose
// failing case moves is dealt with by the correctness tier (`rust/gate/crates/lane_tier/src/snapshot/red/stray.rs`).

use super::{cases, Case};

// Whether two runs' cases are the same red, as this file's opening comment defines it.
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

// Whether the part whose output is `now` is red only in failing cases the `whole` does not have. `red` is the whole's red units;
// the part's own are asked of `units` only where its cases do not settle it.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.cured_red_passed_over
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

// Whether the red one `unit` of the `whole` is there in a run without its changes, red with the output `now`: the two share a failing
// case of it, or `now` names no case at all, as where a crate does not build. Where the whole names no case of it (its own build
// is broken) and `now` names one, the crate builds without the changes and the red is theirs; so is a failing test's file that `now`
// never names, though its crate is red in another file's test.
#[must_use]
pub fn shown(whole: &str, now: &str, unit: &str) -> bool {
    let (first, here) = (cases(whole), cases(now));
    let mut of = first.iter().filter(|c| c.is_of(unit));
    here.is_empty() || of.any(|f| here.iter().any(|h| same(f, h)))
}

// Whether `output` names failing Rust tests and no other case. The landing tier's bisection reads [`another`] only of such a red:
// a gate stops at its first red step, so any other red of the whole could stand hidden behind the part's failing test.
#[must_use]
pub fn tests_alone(output: &str) -> bool {
    let read = cases(output);
    !read.is_empty() && read.iter().all(Case::is_test)
}

#[cfg(test)]
mod tests;

// Whether a run with one change left out shows less red than the whole one: only where each red unit names a case, since a unit with
// none may hide the case that is missing.

use super::{cases, fewer};

const UNIT: &str = "rust/gate/crates/checks test";

// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn a_run_shows_less_red_only_where_it_names_some_of_the_whole_s_cases_and_hides_none() {
    let said = |tests: &[&str]| {
        let lines = tests
            .iter()
            .map(|t| format!("thread '{t}' panicked at gate/crates/checks/src/x.rs:1:5:\n"));
        cases(&lines.collect::<String>())
    };
    let units = |of: &[&str]| -> Vec<String> { of.iter().map(|u| (*u).to_owned()).collect() };
    let whole = said(&["x::one", "x::two"]);
    let one = said(&["x::one"]);
    assert!(fewer(&whole, &one, &units(&[UNIT])));
    assert!(!fewer(&whole, &whole, &units(&[UNIT])), "none is missing");
    let new = said(&["x::new"]);
    assert!(!fewer(&whole, &new, &units(&[UNIT])), "another red");
    assert!(!fewer(&whole, &[], &[]), "no case named");
    let hidden = units(&[UNIT, "rust/gate/crates/lane test"]);
    assert!(!fewer(&whole, &one, &hidden), "a crate that does not build");
}

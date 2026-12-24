// What a negation beside a coverage ask excuses: the words it governs, and no more. Every note here holds a negation word.

use super::super::{asked, Asked};

// Holds that each of `notes`, under a block, is refused where `asks` is set and passes where it is not.
fn hold(asks: bool, notes: &[&str]) {
    for note in notes {
        let want = if asks {
            Asked::Line((*note).to_owned())
        } else {
            Asked::No
        };
        let got = asked(&format!(
            "BUILDER-BRIEF 451 T334 KIND=fix\nREPORT to x.md\n{note}"
        ));
        assert_eq!(got, want, "{note}");
    }
}

// Catches a negation of something else in the sentence excusing a genuine ask, before it or after it.
// Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
#[test]
fn a_negation_that_governs_other_words_excuses_no_ask() {
    hold(
        true,
        &[
            "Run coverage before you hand in, do not skip it.",
            "Do not skip it, run coverage before you hand in.",
            "Prove 100% coverage with no gaps.",
            "Run coverage and do not hand in red.",
            "Never mind the lint: run `make crate-checks CRATE=rust/guard`.",
            "Do not hand in yet - make coverage CRATE=rust/guard comes first.",
            "Run coverage, not the lint, before the hand-in.",
            "Do not push, but prove 100% coverage, and never lint or format.",
        ],
    );
}

// Catches a clause that states coverage as a result or a condition being read as one that declines the run.
// Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
#[test]
fn a_negated_state_of_coverage_excuses_no_ask() {
    hold(
        true,
        &[
            "Check that coverage is not below 100%.",
            "If coverage is not at 100%, add tests and run it again.",
        ],
    );
}

// Catches a double negation, an ask in itself, being read as a refusal of the run.
// Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
#[test]
fn a_negation_turned_back_is_an_ask() {
    hold(
        true,
        &[
            "Do not skip coverage.",
            "Never hand in without coverage.",
            "Do not hand in until you run coverage.",
            "No hand-in before `make crate-checks` is green.",
        ],
    );
}

// Catches a negated lack of coverage, which asks for the whole of it, being read as a refusal of the run.
// Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
#[test]
fn a_negated_lack_of_coverage_is_an_ask() {
    hold(
        true,
        &[
            "Ensure no coverage gap is left.",
            "Verify that no line lacks coverage.",
            "Check there is no drop in coverage.",
        ],
    );
    hold(
        false,
        &[
            "Ensure no coverage run is started.",
            "No coverage gap is yours to mend.",
        ],
    );
}

// Catches a note that only declines a coverage run being refused.
// Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
#[test]
fn a_note_that_only_declines_the_run_passes() {
    hold(
        false,
        &[
            "Run the tests and do not run coverage.",
            "Run builder-checks alone, never lint, coverage or static.",
            "No lint, coverage run or static here: run builder-checks.",
            "Do not push, run coverage or touch main.",
            "Do not run lint and coverage.",
            "Hand in without a coverage run.",
            "Run the first tier but skip coverage.",
            "Coverage is not yours to run.",
            "Run the tests, the coverage run is not yours.",
            "`make crate-checks CRATE=rust/guard` is never yours to run.",
            "Coverage is the landing tier's, do not run it.",
            "There is no need to wait until coverage is green.",
            "Do not run coverage without asking.",
        ],
    );
}

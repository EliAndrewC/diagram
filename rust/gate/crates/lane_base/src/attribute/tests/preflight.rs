// 477 T606: a preflight red no unit names is said by its failing check and first refusal line (`attribute::preflight`).

use crate::attribute::preflight::{red_in, refusals};

const FAILED: &str = "make[3]: *** [Makefile:1599: _quick] Error 1\npreflight: `make quick` failed - the gate stops here (feature 375 FR-004)\n\n\u{1b}[1mGATE FAILED: preflight\u{1b}[0m (fix it and re-run; nothing expensive has run)\n";

#[test]
fn units_read_are_said_as_before() {
    let units = ["rust/a test".to_owned(), "hooks x.sh".to_owned()];
    assert_eq!(red_in(&units, FAILED), "rust/a test, hooks x.sh");
}

#[test]
fn the_failing_check_s_first_line_of_its_own_run_is_its_refusal() {
    let output = format!("check-a: owed: a notice\ncheck-b: an earlier notice\nother\ncheck-b: x.md: refused here\ncheck-b: 1 file(s) refused\n{FAILED}");
    assert_eq!(
        red_in(&[], &output),
        "preflight check-b (x.md: refused here)"
    );
}

#[test]
fn a_last_line_naming_no_check_is_said_whole_and_a_long_one_cut() {
    let output = format!("\nsome tool failed badly\n{FAILED}");
    assert_eq!(red_in(&[], &output), "preflight (some tool failed badly)");
    let long = "y".repeat(300);
    let said = red_in(&[], &format!("check-c: {long}\n{FAILED}"));
    assert_eq!(said, format!("preflight check-c ({}...)", "y".repeat(240)));
}

#[test]
fn no_preflight_or_no_quick_failure_or_nothing_above_it_says_nothing() {
    assert_eq!(red_in(&[], "check-a: x\nGATE FAILED: hooks-test\n"), "");
    assert_eq!(red_in(&[], "check-a: x\nGATE FAILED: preflight\n"), "");
    assert_eq!(red_in(&[], FAILED), "");
}

// 497 T84: every refusal of the failing check, whole and in order, an earlier notice of its left out.
#[test]
fn the_failing_check_s_refusals_are_its_own_run_of_lines() {
    let long = "y".repeat(300);
    let output =
        format!("check-b: an earlier notice\nother\ncheck-b: x.md\ncheck-b: {long}\n{FAILED}");
    let want = ["check-b: x.md".to_owned(), format!("check-b: {long}")];
    assert_eq!(refusals(&output), want);
    assert_eq!(refusals(&format!("no check\n{FAILED}")), ["no check"]);
    assert!(refusals(FAILED).is_empty() && refusals("check-a: x\n").is_empty());
}

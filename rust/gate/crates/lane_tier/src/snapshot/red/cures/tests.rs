// Two runs of a prefix red for two reasons: which cases tell them apart, by what each kind of case is known.

use super::apart;

const TEST: &str = "gate/crates/checks/src/x.rs";

fn panicked(test: &str) -> String {
    format!("thread '{test}' panicked at {TEST}:1:5:\n")
}

#[test]
fn runs_that_name_other_tests_or_suite_cases_are_apart_and_a_shared_or_unnamed_one_is_not() {
    let unit = "rust/gate/crates/checks test";
    let (one, two) = (panicked("x::one"), panicked("x::two"));
    assert!(apart(&one, &two, unit));
    assert!(!apart(&one, &format!("{two}{one}"), unit), "one shared");
    assert!(!apart(&one, "", unit), "a red with no case");
    assert!(!apart("", &two, unit));
    assert!(!apart(&one, &two, "rust/gate/crates/other test"));
    let suite = |case: &str| {
        format!("HOOK TESTS FAILED: sync-with-main.sh (whole log kept: /x)\n  FAIL  {case}\n")
    };
    let unit = "hooks sync-with-main.sh";
    assert!(apart(&suite("a"), &suite("b"), unit));
    assert!(!apart(&suite("a"), &suite("a"), unit));
}

// A finding is known by its file alone: the cure's edit of that file moves the line.
#[test]
fn a_check_s_finding_whose_line_moved_is_the_same_red() {
    let at =
        |line: u32| format!("check-a: scripts/x.sh:{line}: too long\nhooks-test FAILED: check-a\n");
    let unit = "scripts/x.sh named by check-a";
    assert_eq!(crate::attribute::cases(&at(3)).len(), 1);
    assert!(!apart(&at(3), &at(9), unit));
}

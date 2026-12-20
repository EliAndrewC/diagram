// The failing cases of a red run's output (497 T61), and which red unit holds each.

use super::cases;

const OUTPUT: &str = "\u{1b}[1mHOOK TESTS FAILED: l7r-gate.sh.4 (whole log kept: /x)\u{1b}[0m\n  ok    one\n  FAIL  it waits, critical-0 never taken\n        wanted [a]\nHOOK TESTS FAILED: other-hooks.sh\nFAIL: it waits, critical-0 never taken\nFAIL: it waits, critical-0 never taken\nthread 'a::b' panicked at gate/crates/task/src/a.rs:19:5:\n";

#[test]
fn each_failing_case_is_read_once_under_its_suite_or_its_test_s_file() {
    let read = cases(OUTPUT);
    assert_eq!(read.len(), 3, "{read:?}");
    let under = |unit: &str| read.iter().map(|c| c.is_of(unit)).collect::<Vec<_>>();
    assert_eq!(under("hooks l7r-gate.sh"), [true, false, false]);
    assert_eq!(under("hooks other-hooks.sh"), [false, true, false]);
    assert_eq!(
        under("rust/gate/crates/task/src/a.rs test"),
        [false, false, true]
    );
    assert_eq!(
        under("rust/gate rust/gate/crates/task test"),
        [false, false, true]
    );
    // a directory whose name only opens the file's, another step and a check's target hold none
    for unit in [
        "rust/gate/crates/ta test",
        "rust/gate/crates/task lint",
        "hooks-changed",
    ] {
        assert_eq!(under(unit), [false, false, false], "{unit}");
    }
}

#[test]
fn a_case_line_under_no_red_suite_and_an_output_of_none_are_no_case() {
    assert!(cases("  FAIL  said before any suite's line\n").is_empty());
    assert!(cases("ran rust-test\n").is_empty());
}

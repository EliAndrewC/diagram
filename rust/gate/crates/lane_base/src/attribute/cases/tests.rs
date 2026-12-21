// The failing cases of a red run's output (497 T61), and which red unit holds each.

use super::cases;

const OUTPUT: &str = "\u{1b}[1mHOOK TESTS FAILED: l7r-gate.sh.4 (whole log kept: /x)\u{1b}[0m\n  ok    one\n  FAIL  it waits, critical-0 never taken\n        wanted [a]\nHOOK TESTS FAILED: other-hooks.sh\nFAIL: it waits, critical-0 never taken\nFAIL: it waits, critical-0 never taken\nthread 'a::b' panicked at gate/crates/task/src/a.rs:19:5:\n";

#[test]
fn each_failing_case_is_read_once_under_its_suite_or_its_test_s_file() {
    let read = cases(OUTPUT);
    assert_eq!(read.len(), 3, "{read:?}");
    assert_eq!(read[0].name(), "it waits, critical-0 never taken");
    assert_eq!(read[2].name(), "thread 'a::b");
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

// 497 T44: a red check's finding at a path and line is a case of its `named by` unit; its summary line, one of a check not red, and a
// path with no line are none.
#[test]
fn a_red_check_s_finding_at_a_file_and_line_is_a_case_of_its_unit() {
    let output = "pipe-race: scripts/hooks/lib/a.sh:600: x | grep -m1 y\npipe-race: scripts/hooks/lib/a.sh:600: x | grep -m1 y\npipe-race: scripts/hooks/lib/b.sh: no line\npipe-race: 1 line(s) pipe into grep (source tests/hooks/seen.sh)\ncheck-tool-signals: scripts/c.sh:3: kill\n\u{1b}[1mhooks-test FAILED: pipe-race\u{1b}[0m\n";
    let read = cases(output);
    assert_eq!(read.len(), 1, "{read:?}");
    assert!(read[0].is_of("scripts/hooks/lib/a.sh named by pipe-race"));
    assert!(!read[0].is_of("scripts/hooks/lib/b.sh named by pipe-race"));
    assert!(cases(&output.replace("FAILED: pipe-race", "FAILED: x.sh")).is_empty());
}

// 499 T04: the correctness tier asks which suites a prefix run was red in - each once, a shard's under its guard, one with no case too
#[test]
fn each_red_suite_is_read_once_as_its_unit() {
    assert_eq!(
        super::suites(OUTPUT),
        ["hooks l7r-gate.sh", "hooks other-hooks.sh"]
    );
    let twice = "HOOK TESTS FAILED: test-sync-with-main.sh\nHOOK TESTS FAILED: sync-with-main.sh.2 (whole log kept: /y)\n";
    assert_eq!(super::suites(twice), ["hooks sync-with-main.sh"]);
    assert!(super::suites("hooks-test FAILED: pipe-race\n").is_empty());
}

// The red suites a prefix names: only `hooks-changed` takes them, only a suite's unit is one, and the hook targets are told apart
// from the rest.

use super::{is_suite, runs_hooks, suites, target};

fn units(of: &[&str]) -> Vec<String> {
    of.iter().map(|u| (*u).to_owned()).collect()
}

// Asserts RED_BATCH_SEARCH.red_suite_run_on_prefix.
#[test]
fn hooks_changed_names_every_red_suite_and_nothing_else_does() {
    let red = units(&[
        "hooks sync-with-main.sh",
        "rust/gate/crates/task test",
        "hooks karo-gate.sh",
    ]);
    assert_eq!(suites(&red), ["sync-with-main.sh", "karo-gate.sh"]);
    assert_eq!(
        target("hooks-changed", &red),
        "hooks-changed HOOKS_NAMED=sync-with-main.sh,karo-gate.sh"
    );
    // the full run runs every suite already, and another target reads no HOOKS_NAMED
    assert_eq!(target("hooks-test", &red), "hooks-test");
    assert_eq!(target("rust-changed", &red), "rust-changed");
    // no suite red: the target as it stands
    let none = units(&["rust/gate/crates/task test"]);
    assert_eq!(target("hooks-changed", &none), "hooks-changed");
}

#[test]
fn a_suite_unit_and_a_hook_target_are_told_apart() {
    assert!(is_suite("hooks sync-with-main.sh"));
    assert!(!is_suite("hooks-changed"));
    assert!(!is_suite("guard-message k g refuse: why"));
    assert!(runs_hooks("hooks-changed"));
    assert!(runs_hooks("hooks-test HOOKS_ALL=1"));
    assert!(!runs_hooks("rust-changed"));
    assert!(!runs_hooks(""));
}

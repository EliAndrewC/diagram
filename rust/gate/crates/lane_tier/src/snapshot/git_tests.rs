// A CRATE WITH TOO MANY TESTS ON THE REAL GIT IS FILED, NOT RED. Promotion's test run says such a crate on a line of the attempt's file
// (`rust/gate/crates/rustc/src/rustc/git_starts.rs`), and goes on; the line is read and filed as every such finding is (`ruled.rs`).
// PROCESS: TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few

use karo_lane_facts::watch_filing::Filing;
use serde_json::Value;

use super::beside::Files;
use super::ruled::{self, Kind};

const TESTS: Kind = Kind {
    said: "rust-checks: GIT TESTS ",
    field: "crate",
};

// Leaves to be filed each crate that the batch `check-<nth>`, or the one before it, said.
//
// # Errors
// A filing that could not be kept.
pub(super) fn kept(t: &Files, nth: usize) -> Result<(), String> {
    ruled::kept(t, nth, &TESTS, &filing)
}

// The filing of the crate `krate`, as the batch `id` said it in `records`.
fn filing(krate: &str, id: &str, records: &[Value]) -> Filing {
    let modules = records.iter().filter_map(|r| r["modules"].as_array());
    let modules = modules.flatten();
    let said: Vec<String> = modules
        .map(|m| {
            let name = m[0].as_str().unwrap_or_default();
            format!("{} tests of `{name}` where {} may", m[1], m[2])
        })
        .collect();
    Filing {
        key: format!("git-tests {krate}"),
        mark: format!("git-tests {krate}"),
        title: format!("{krate} holds no more tests that start the real git than its modules may"),
        note: format!("in {id}, whole: {}", said.join(", ")),
        asks: format!("Hand the code its values, or hold the repository in memory (`karo_gate_core::ci::fixtures::held_repo`, in a guard `karo_os::testkit::git::run`). `make test-times CRATE={krate} GIT=1` counts them."),
        rule: "serves TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few".to_owned(),
        ..Filing::default()
    }
}

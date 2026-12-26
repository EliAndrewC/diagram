// Which of the Rust checks' commands ask whether make started them (`l7r_gate_core::via_make`).

use super::super::words::COMMANDS;

// The commands that ask nothing, each with why: the work budget's programs start `hamlet` themselves
// (`measure/src/measure/work_budget_review.rs`), and `uncovered` answers from the last coverage run.
const BARE: [&str; 2] = ["hamlet", "uncovered"];

// Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
#[test]
fn each_command_asks_for_make_or_says_why_not() {
    for cmd in COMMANDS {
        let words = format!("rust {cmd}");
        let asks = l7r_gate_core::via_make::OPERATIONS
            .iter()
            .any(|(w, _)| *w == words);
        assert_ne!(asks, BARE.contains(cmd), "{cmd}");
    }
}

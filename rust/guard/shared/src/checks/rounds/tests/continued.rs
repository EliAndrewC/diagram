//! A `continue` ruled on a round past its cap lets that round run (477 T520), split out of `rounds/tests.rs` at the 1,000-line bar.

use super::{clone_at, repeating_state, req, MANIFEST};
use crate::checks::rounds::dispatch;

/// Rounds that ran past the cap unheld (a wave's hand-launched reads) leave the count above it, so the `continue` on round 6 lifts
/// the cap to round 6, not one past the base cap (477 T520: 487's page session, rounds at 5, was refused round 6 against a cap of 3
/// after the round arbiter ruled `continue` on `round:source-reader|q:0360@6`).
#[test]
fn a_continue_on_a_round_past_the_cap_lets_that_round_run() {
    let ruled = clone_at("continued");
    std::fs::write(
        ruled.join("specs/999-x/arbiter.jsonl"),
        "{\"trigger\": \"round:quote-check|q:0105@6\", \"ruling\": \"continue\"}\n",
    )
    .unwrap();
    let ask = req("n", "quote-check", MANIFEST, Some(&ruled));
    assert_eq!(dispatch(&mut repeating_state(5, ""), &ask), "");
    let next = dispatch(&mut repeating_state(6, ""), &ask);
    assert!(
        next.contains("round 7 of `quote-check` on q:0105 passes its cap of 6"),
        "{next}"
    );
}

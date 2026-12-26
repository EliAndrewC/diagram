// A `continue` ruled on a round past its cap lets that round run.

use super::{clone_at, repeating_state, req, MANIFEST};
use crate::checks::rounds::dispatch;

// Rounds that ran past the cap unheld, such as a wave's reads launched by hand, leave the count above it, so the `continue` on round 6
// lifts the cap to round 6, not to one past the base cap.
#[test]
fn a_continue_on_a_round_past_the_cap_lets_that_round_run() {
    let ruled = clone_at("continued");
    std::fs::write(
        ruled.join("specs/open/features/999-x/arbiter.jsonl"),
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

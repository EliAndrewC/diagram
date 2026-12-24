// A HAND-IN READS THE TRANSCRIPTS OF THE HOME IT IS GIVEN. A check's pass, logged at 5 s, is priced again from its agent's
// transcript under `HOME`; a hand-in that took `HOME` from the process would look for it among the machine's own.

use l7r_gate_core::ci::fixtures::put;

use super::{handed, World, FEATURE, MSG, STAGING, WORK};

#[test]
fn a_hand_in_prices_its_plan_review_from_the_home_it_is_given() {
    let w = World::new("flow-own-home");
    w.review_t01();
    let home = w.home();
    let turn = |at: &str, message: serde_json::Value| {
        serde_json::json!({"requestId": "r", "type": "user", "timestamp": at, "message": message})
            .to_string()
    };
    let usage = serde_json::json!({"input_tokens": 1000, "output_tokens": 500});
    let said = [
        turn(
            "2026-12-13T10:00:00Z",
            serde_json::json!({"role": "user", "content": "go"}),
        ),
        turn(
            "2026-12-13T10:00:42Z",
            serde_json::json!({"usage": usage, "content": [{"type": "text", "text": "CLEAR"}]}),
        ),
    ];
    let at = ".claude/projects/p/s/subagents/agent-flow-t01.jsonl";
    put(&home, at, &said.join("\n"));
    put(&w.tree, WORK, "the flow's work\n");
    let var = |name: &str| match name {
        "MSG" => MSG.to_owned(),
        "HOME" => home.display().to_string(),
        _ => String::new(),
    };
    let args = ["T01".to_owned(), FEATURE.to_owned()];
    handed(&l7r_gate_land::hand_in_with(&args, &w.tree, &var));
    let dir = l7r_records::ledger::folder::DIR;
    let row = l7r_gate_core::ci::fixtures::git(&w.root, &["grep", "task T01", STAGING, "--", dir]);
    assert!(
        row.contains("| 42 s |") && !row.contains("| 5 s |"),
        "{row}"
    );
}

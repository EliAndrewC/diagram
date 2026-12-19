// A CAPPED ROUND THE ARBITER RULED OWES NO RULING (477 T684): the plan-round cap holds a dispatch as owed only where its trigger
// has no ruling - one ruling per trigger, so a round held as owed after its ruling could never be cleared.

use serde_json::json;

use super::tests::{ctx, refused, ruled, spec, world, NO_STALE};

// 477 T684: a capped round whose trigger the arbiter already ruled (an accept, not a continue) is not held as owed - the arbiter's
// dispatch, refused "already ruled", could never clear it (477 T648's round 3, 2026-12-17); the next round past it is held again.
#[test]
fn a_capped_round_the_arbiter_ruled_is_not_held_as_owed() {
    let d = world("plancap-ruled");
    let dir = d.join("specs/301-x");
    let c = ctx(
        &d,
        NO_STALE,
        &format!("echo '[\"{}\", \"T14\"]'", dir.display()),
    );
    let r = json!({"verdict": "BLOCKED", "blocks": ["### T14 D"]});
    let plan = "MODE 4: PLAN REVIEW of 2 block(s)";
    std::fs::write(
        dir.join("plan-review.json"),
        json!({"block_reviews": [r, r]}).to_string(),
    )
    .unwrap();
    ruled(&d, &["round:spec-fidelity|plan:301-x#T14@3:accept"]);
    assert_eq!(spec(plan, &d, &c).rule, "other-mode");
    std::fs::write(
        dir.join("plan-review.json"),
        json!({"block_reviews": [r, r, r]}).to_string(),
    )
    .unwrap();
    let o = spec(plan, &d, &c);
    assert!(o.rule == "plan-round-cap" && refused(&o, "round:spec-fidelity|plan:301-x#T14@4"));
}

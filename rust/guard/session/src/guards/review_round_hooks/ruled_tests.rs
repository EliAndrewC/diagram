// A CAPPED ROUND THE ARBITER RULED OWES NO RULING: the plan-round cap holds a dispatch as owed only where its trigger has no
// ruling. There is one ruling for each trigger, so a round held as owed after its ruling could never be cleared.

use serde_json::json;

use super::tests::{ctx, plain, refused, ruled, spec, world, NO_STALE};

// A capped round whose trigger the arbiter already ruled, here with an accept and not a continue, is not held as owed; the next
// round past it is held again.
#[test]
fn a_capped_round_the_arbiter_ruled_is_not_held_as_owed() {
    let d = world("plancap-ruled");
    let dir = d.join("specs/open/features/301-x");
    let c = ctx(&d, NO_STALE, &format!("[\"{}\", \"T14\"]", dir.display()));
    let r = json!({"verdict": "BLOCKED", "blocks": ["### T14 D"]});
    let plan = "MODE 4: PLAN REVIEW of 2 block(s)";
    karo_records::features::testkit::review(
        &dir,
        json!({"block_reviews": [r, r, r, r]}).to_string(),
    );
    ruled(&d, &["round:spec-fidelity|plan:301-x#T14@5:accept"]);
    assert_eq!(spec(plan, &d, &c).rule, "other-mode");
    karo_records::features::testkit::review(
        &dir,
        json!({"block_reviews": [r, r, r, r, r]}).to_string(),
    );
    let o = spec(plan, &d, &c);
    assert!(o.rule == "plan-round-cap" && refused(&o, "round:spec-fidelity|plan:301-x#T14@6"));
}

// Catches a standalone task's capped round refused with its `continue` recorded, while a feature is active: S1539's was, on 2026-12-25.
// The ruling is seen in the home's own file, and in the common directory's record where another tree holds that file.
#[test]
fn a_standalone_task_s_ruled_round_is_let_through() {
    let d = world("plancap-standalone");
    let c = plain(&d);
    ruled(&d, &[]);
    let home = d.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    let r = json!({"verdict": "BLOCKED", "blocks": ["### S1539 D"]});
    let four = json!({"block_reviews": [r, r, r, r]}).to_string();
    karo_records::features::testkit::review(&home, four);
    let plan = "MODE 4: PLAN REVIEW of feature standalone-tasks, task S1539";
    let trigger = "round:spec-fidelity|plan:standalone-tasks#S1539@5";
    let o = spec(plan, &d, &c);
    assert!(o.rule == "plan-round-cap" && refused(&o, trigger));
    let row = json!({"trigger": trigger, "ruling": "continue"}).to_string();
    std::fs::write(home.join("arbiter.jsonl"), row).unwrap();
    assert_eq!(spec(plan, &d, &c).rule, "other-mode");
    std::fs::remove_file(home.join("arbiter.jsonl")).unwrap();
    assert_eq!(spec(plan, &d, &c).rule, "plan-round-cap");
    let row = json!({"trigger": trigger, "feature": "standalone-tasks"}).to_string();
    std::fs::write(d.join(".git/arbiter-ruled.jsonl"), row).unwrap();
    assert_eq!(spec(plan, &d, &c).rule, "other-mode");
}

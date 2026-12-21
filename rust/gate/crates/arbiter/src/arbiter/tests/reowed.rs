// RED FIRST (477 T321): a ruling recorded in one tree clears its trigger in every tree. Observed 2026-12-09: 483 T07's builder ruled
// `round:spec-fidelity|plan:483-process-ident-format#T06@4` `accept` in its own pool tree at 17:11:10Z (a plan review's ruling stays
// in the tree that asked it, 468 T59); at 17:21:44Z the session's round-4 dispatch from a tree behind staging read that tree's
// rulings, which lacked it, and wrote the trigger owed again; and `make arbiter-ruled`, finding the ruling, refused a second one
// without popping the row, so nothing could clear it (the session dropped it from arbiter-owed.json by hand).

use serde_json::{json, Value};

use super::super::{record_batch, record_ruling};
use super::home::{accept, coordinator_and_check, owed_at, tasks, PLAN};
use super::{owe, own};

const ROUND: &str = "round:spec-fidelity|plan:463-layout#T06@3";
const UNIT: &str = "spec-fidelity|plan:463-layout#T06";

fn owed_row() -> Value {
    json!({"kind": "round", "unit": UNIT, "feature": "463-layout", "t": 1})
}

#[test]
fn a_plan_round_ruled_in_a_builder_s_tree_is_not_owed_again_from_another() {
    let (_held, m, coord, check) = coordinator_and_check("t321-reowed");
    for tree in [&coord, &check] {
        let d = tree.join("specs/463-layout");
        tasks(&d, "- [ ] T05 the bath\n- [ ] T06 the well\n");
        std::fs::write(d.join("plan.md"), PLAN).unwrap();
    }
    let common = m.join(".git");
    owe(&m, &json!({ ROUND: owed_row() }));
    record_ruling(&own(&check), ROUND, &accept(), "round-arbiter", None, false).unwrap();
    assert_eq!(owed_at(&common), json!({}));
    // the coordinator's tree, which lacks the builder's ruling, caps the same round again
    let again = l7r_check_rounds::checks::arbiter::try_trip_in(
        &coord,
        ROUND,
        "round",
        UNIT,
        "round 3 of spec-fidelity",
        &Value::Null,
        "",
        own(&coord).reader(),
    );
    assert_eq!(again, Ok(false));
    assert_eq!(owed_at(&common), json!({}));
    // the same trigger in another feature is its own and is still owed
    let other = l7r_check_rounds::checks::arbiter::try_trip_in(
        &coord,
        "cascade@1",
        "cascade",
        "",
        "d",
        &Value::Null,
        "",
        own(&coord).reader(),
    );
    assert_eq!(other, Ok(true));
}

#[test]
fn a_second_ruling_refused_still_clears_its_trigger_s_owed_row() {
    let (_held, m, coord, check) = coordinator_and_check("t321-second");
    let _ = coord;
    let d = check.join("specs/463-layout");
    tasks(&d, "- [ ] T05 the bath\n- [ ] T06 the well\n");
    std::fs::write(d.join("plan.md"), PLAN).unwrap();
    let common = m.join(".git");
    owe(&m, &json!({ ROUND: owed_row() }));
    record_ruling(&own(&check), ROUND, &accept(), "round-arbiter", None, false).unwrap();
    // written owed again by a tree that lacked the ruling (a guard of an older build, or a row from before 477 T321)
    owe(&m, &json!({ ROUND: owed_row() }));
    let said = record_ruling(&own(&check), ROUND, &accept(), "round-arbiter", None, false);
    assert!(format!("{said:?}").contains("already ruled"), "{said:?}");
    assert_eq!(owed_at(&common), json!({}));
    owe(&m, &json!({ ROUND: owed_row() }));
    let batch =
        json!({"ruling": "accept", "why": "fine", "reviewer": "upheld", "triggers": [ROUND]});
    let said = record_batch(&own(&check), &batch, "round-arbiter", None);
    assert!(format!("{said:?}").contains("already ruled"), "{said:?}");
    assert_eq!(owed_at(&common), json!({}));
}

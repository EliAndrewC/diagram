// A ruling recorded in one tree clears its trigger in every tree. A plan review's ruling may stand in a builder's tree alone, so it is
// noted in the common git directory too, and another tree that caps the same round does not owe it again. Where an older build's
// guard does write the row again, the refusal of a second ruling has to clear it, or nothing could.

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
        let d = tree.join("specs/open/features/463-layout");
        tasks(&d, "- [ ] T05 the bath\n- [ ] T06 the well\n");
        std::fs::write(d.join("plan.md"), PLAN).unwrap();
    }
    let common = m.join(".git");
    owe(&m, &json!({ ROUND: owed_row() }));
    record_ruling(&own(&check), ROUND, &accept(), "round-arbiter", None, false).unwrap();
    assert_eq!(owed_at(&common), json!({}));
    // the coordinator's tree, which lacks the builder's ruling, caps the same round again
    let again = karo_check_rounds::checks::arbiter::try_trip_in(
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
    // a trigger that was never ruled is still owed
    let other = karo_check_rounds::checks::arbiter::try_trip_in(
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
    let d = check.join("specs/open/features/463-layout");
    tasks(&d, "- [ ] T05 the bath\n- [ ] T06 the well\n");
    std::fs::write(d.join("plan.md"), PLAN).unwrap();
    let common = m.join(".git");
    owe(&m, &json!({ ROUND: owed_row() }));
    record_ruling(&own(&check), ROUND, &accept(), "round-arbiter", None, false).unwrap();
    // written owed again by a tree that lacked the ruling, as a guard of an older build does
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

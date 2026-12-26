// A red that names no unit (`red::whole`), on a lane with no repository: one integrate repair `why` `develop` on the whole
// candidate, its `whole` line, and the batch's end line, said with the preflight's refusal where the output holds one, its builder
// started or left to the session.

use super::*;

// Cargo failing to load the workspace is such a red.
// Asserts RED_BATCH_SEARCH.unnamed_red_not_split.
#[test]
fn a_red_that_names_no_unit_files_one_develop_repair_on_the_whole_candidate() {
    let b = bare("lane-red-whole");
    let l = b.lane();
    let h = hand_in(&sha("e"));
    let said = whole(&l, &snap(&b), &[&h], &red_of(&[]), &ALONE).unwrap();
    assert!(said.contains("red in no unit"), "{said}");
    assert!(
        said.contains("filed as ONE integrate repair r1 on the whole candidate, nothing ejected"),
        "{said}"
    );
    let entry = &crate::repairs::read(&b.common)[0];
    assert_eq!(
        (&entry["why"], &entry["kind"], &entry["batch"]),
        (
            &json!("develop"),
            &json!("integrate"),
            &json!("whole-lane-1")
        )
    );
    assert_eq!(
        (&entry["tasks"], &entry["ejected"]),
        (&json!([]), &json!([]))
    );
    let lines = b.lines();
    let end = lines.iter().find(|x| x["event"] == WHOLE).unwrap();
    assert_eq!((&end["batch"], &end["repair"]), (&json!(ID), &json!("r1")));
    assert_eq!(end["snapshot"], D);
}

// a preflight's red, no unit read: the line names its check and first refusal, and at `lane-dispatch=runner` with its
// builder not started, it is left to the session's line
// Asserts RED_BATCH_SEARCH.unnamed_red_not_split.
#[test]
fn a_preflight_red_s_repair_names_its_refusal_and_a_builder_not_started_is_the_session_s() {
    let b = bare("lane-red-whole-runner");
    runner_dispatches(&b);
    let l = b.lane();
    let h = hand_in(&sha("e"));
    let attempt = b.dir.path().join("lane-1-3.log");
    std::fs::write(&attempt, LANE_535).unwrap();
    let red = Redden {
        attempt: attempt.to_string_lossy().into_owned(),
        ..red_of(&[])
    };
    let said = whole(&l, &snap(&b), &[&h], &red, &UNSTARTED).unwrap();
    assert!(
        said.contains("red in preflight check-procedures ("),
        "{said}"
    );
    assert!(said.contains(APART), "{said}");
    let lines = b.lines();
    let owed = lines.iter().rev().find(|x| x["event"] == "owed").unwrap();
    assert_eq!(
        (&owed["repair"], &owed["why"]),
        (&json!("r1"), &json!("develop"))
    );
}

// Its builder started, the end says so.
// Asserts RED_BATCH_SEARCH.unnamed_red_not_split.
#[test]
fn a_whole_red_s_repair_whose_builder_started_says_it_did() {
    let b = bare("lane-red-whole-started");
    runner_dispatches(&b);
    let h = hand_in(&sha("e"));
    let said = whole(&b.lane(), &snap(&b), &[&h], &red_of(&[]), &BUILDS).unwrap();
    assert!(said.contains(STARTED) && !said.contains(APART), "{said}");
}

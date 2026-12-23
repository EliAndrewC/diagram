// A change ejected because it was asked for by hand. A snapshot batch can stop open on a first-pass row naming no change of it, and
// the round arbiter may then rule that one change be ejected. `make lane-eject` asks for it: the runner's next run of the batch
// holds the change out, files it as the ruling's repair, and lands the rest.

use super::*;

// A record gate's row: it names no change of the batch and no file, so the runner stops with the batch open.
const ROW: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  entry-gate.sh: RECORD GATE: the delta owes record checks that have no answer at the content being pushed. | record-owed: 4 unit(s) owed | translation-check:0018#wuhurec-wanchun-5
";

const TRIGGER: &str = "ask:lane-1-record-gate";

#[test]
fn a_change_asked_ejected_on_the_ruling_is_held_out_and_filed_as_its_repair_and_the_rest_lands() {
    let w = world("lane-asked");
    w.staged();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    std::fs::write(w.common.join("refuse"), ROW).unwrap();
    let l = lane_of(&w);
    let err = step(&l).unwrap_err();
    assert!(err.contains("the runner stopped, the batch open"), "{err}");
    assert!(log::batches(&w.lane()).pop().is_some_and(|b| b.open()));
    // the ruling, recorded uncommitted in the coordinator's tree, names the batch and the task to eject
    let ruled = json!({"trigger": TRIGGER, "kind": "ask", "asked": "Batch lane-1 was refused", "ruling": "continue", "what": "Eject 461 T02 to a repair."});
    let coordinator = l7r_base::layout::Layout::from_common(&w.common).coordinator();
    put(
        &coordinator,
        "specs/461-x/arbiter.jsonl",
        &format!("{ruled}\n"),
    );
    let reason = format!("the round arbiter ruled {TRIGGER}");
    let asked = l7r_gate_lane_batch::eject_ask::eject(
        &w.common,
        &w.clone,
        Some("lane-1"),
        Some(&two[..10]),
        Some(&reason),
    );
    assert_eq!(asked.code, 0, "{asked:?}");
    // the ruling's route: the record checks answered, the row gone
    std::fs::remove_file(w.common.join("refuse")).unwrap();
    // the runner's start resumes the open batch
    let b = log::batches(&w.lane()).pop().unwrap();
    assert_eq!(resume(&l, &b, &b.changes), Ok(()));
    let landed = w
        .lane()
        .into_iter()
        .rfind(|x| x["event"] == "landed")
        .unwrap();
    assert_eq!(landed["batch"], "lane-1");
    assert_eq!(landed["landed"], json!([one]));
    assert_eq!(landed["ejected"], json!([two]));
    let entry = &repairs::read(&w.common)[0];
    // develop holds the change, so the ruling's repair fixes it on top, nothing reverted - its attempt the trigger first
    assert_eq!(entry["why"], "on-top");
    assert!(
        entry["attempt"].as_str().unwrap().starts_with(TRIGGER),
        "{entry}"
    );
    assert_eq!(entry["tasks"], json!(["T02"]));
    assert_eq!(
        entry["units"],
        json!(["continue: Eject 461 T02 to a repair."])
    );
    let said = w.owed().join("\n");
    assert!(
        said.contains(&format!("on the round arbiter's ruling {TRIGGER}")),
        "{said}"
    );
    assert!(!said.contains("red in"), "{said}");
    // asked once: the eject is not made again
    let ejects = w.lane().iter().filter(|x| x["event"] == "eject").count();
    assert_eq!(ejects, 1);
    assert_eq!(w.origin_holds("a.txt"), "a");
    // staging keeps the change's code for its fix on top
    assert!(git(
        &w.clone,
        &["ls-tree", "--name-only", "-r", "refs/heads/staging"]
    )
    .contains("b.txt"));
}

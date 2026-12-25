// A build half's hand-in goes on with the lane at once. One whose message says it completes its task is a fix's hand-in; any other is told
// that its task stays open for its closing half, with that brief; and every done ref whose commit neither `staging` nor main holds is
// listed.

use serde_json::json;

use super::{world, SHA};

#[test]
fn a_build_half_that_says_it_completes_its_task_is_a_fix_s_hand_in() {
    let w = world("done-whole", "T01");
    let kind = |msg: &str| w.found("T01", msg).ok().unwrap().kind();
    w.log("brief", "9001 T01", &json!({"kind": "build-half"}));
    assert_eq!(kind("s").as_deref(), Some("build-half"));
    for whole in [
        "s\n\nCompletes: T01",
        "s\n\nDecisions:\n- the whole command fit in this half, no closing half needed",
        "s\n\nNo Closing Half: it all fit",
    ] {
        assert_eq!(kind(whole).as_deref(), Some("fix"), "{whole}");
    }
    // a measurement's `Completes:` line keeps its kind
    w.log("brief", "9001 T01", &json!({"kind": "measurement"}));
    let measured = kind("s\n\nCompletes: T01");
    assert_eq!(measured.as_deref(), Some("measurement"));
}

#[test]
fn a_build_half_is_handed_in_to_the_lane_and_told_that_its_task_stays_open_for_its_closing_half() {
    let w = world("done-half", "T01");
    w.log("brief", "9001 T01", &json!({"kind": "build-half"}));
    let f = w.found("T01", "the build half").ok().unwrap();
    let said = f.kept(SHA, Some("staged"));
    assert_eq!(said.code, 0);
    let lane = "handed in to the lane (make lane for its place)\nbuilder-done: this build half's code goes on with the lane now; the task stays open for its closing half - make builder-brief T=T01 F=9001 KIND=closing-half - ";
    assert!(said.stdout.contains(lane), "{}", said.stdout);
    // the check of the done refs staging lacks (`dones/whole.rs`) closes the reply
    assert!(said.stdout.ends_with("off staging\n"), "{}", said.stdout);
}

// The task program's verbs reach the task crate's door, and its lane is `karo-gate`'s, asked through the launcher - each step a verb owes
// asked, with its input, and no step asked where the lane would pass the reply on unchanged.

use std::path::Path;

use karo_gate_core::lane_steps::{answered, Asked};
use karo_gate_core::Reply;
use karo_gate_task::lane_door::LaneSteps as _;
use karo_os::tempdir::TempDir;

use super::{dispatch, dispatch_with, Remote, VERBS};

// The lane, each step asked of it answered with `reply` (none: left unanswered, as by a launcher that is not there), and what is asked.
fn lane(reply: Option<&'static str>) -> (Remote, Asked) {
    let launcher = "/no/such/karo-gate.sh".into();
    (Remote { launcher }, answered(reply))
}

// A step's reply, the lane's word on its stdout.
const LANE: &str = "{\"stdout\": \"lane\", \"stderr\": \"\", \"code\": 0}";

fn reply(code: i32) -> Reply {
    Reply {
        stdout: "done".to_owned(),
        stderr: String::new(),
        code,
    }
}

#[test]
fn each_step_a_verb_owes_is_asked_of_the_lane() {
    let d = TempDir::new("program-task-remote");
    let (lane, asked) = lane(Some(LANE));
    assert!(lane.before_next(&d), "another process may have written");
    assert_eq!(lane.task_add(&["a".to_owned()], &d).stdout, "lane");
    assert_eq!(lane.after_verb("pool-run", reply(0), &d).stdout, "lane");
    assert_eq!(
        *asked.borrow(),
        "before-next {}\ntask-add {\"args\":[\"a\"]}\nafter-verb {\"verb\":\"pool-run\",\"done\":{\"stdout\":\"done\",\"stderr\":\"\",\"code\":0}}\n"
    );
}

#[test]
fn a_step_the_lane_would_pass_on_is_not_asked() {
    let d = TempDir::new("program-task-unasked");
    let (lane, asked) = lane(Some(LANE));
    assert_eq!(lane.after_verb("queue", reply(0), &d), reply(0));
    assert_eq!(lane.after_verb("pool-run", reply(1), &d), reply(1));
    assert_eq!(*asked.borrow(), "");
}

#[test]
fn a_step_unanswered_is_said() {
    let d = TempDir::new("program-task-unanswered");
    let (lane, _asked) = lane(None);
    let _ = lane.before_next(&d);
    let r = lane.task_add(&[], &d);
    assert_eq!(r.code, 1);
    assert!(
        r.stderr
            .contains("the lane step task-add answered no reply"),
        "{}",
        r.stderr
    );
    let after = lane.after_verb("pool-run", reply(0), &d);
    assert_eq!((after.code, after.stdout.as_str()), (0, "done"));
    assert!(after.stderr.contains("after-verb answered no reply"));
}

#[test]
fn the_task_verbs_reach_the_task_crate_and_no_other() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    let d = TempDir::new("program-task-verbs");
    let (lane, asked) = lane(Some(LANE));
    let words = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    // a verb the task crate refuses for its usage, as `karo_gate_task::cli` answers it outside a repository
    let r = dispatch_with(&words(&["queue"]), &lane, &d).unwrap();
    assert_eq!(r.code, karo_gate_task::cli("queue", &[], &d).code);
    assert!(dispatch_with(&words(&["lane"]), &lane, &d).is_none());
    assert!(dispatch_with(&[], &lane, &d).is_none());
    assert!(dispatch(&words(&["land"])).is_none());
    assert_eq!(VERBS.len(), 24);
}

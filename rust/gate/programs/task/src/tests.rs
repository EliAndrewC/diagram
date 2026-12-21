// 499 T38: the task program's verbs reach the task crate's door, and its lane is `l7r-gate`'s, asked through the launcher - each step
// a verb owes asked, with its input, and no step asked where the lane would pass the reply on unchanged.

use std::path::Path;

use l7r_base::tempdir::TempDir;
use l7r_gate_core::Reply;
use l7r_gate_task::lane_door::LaneSteps as _;

use super::{dispatch, dispatch_with, Remote, VERBS};

// A launcher that records each step and its input under `d` and answers `{"stdout": "lane", "stderr": "", "code": 0}`.
fn recording(d: &Path) -> Remote {
    let launcher = d.join("l7r-gate.sh");
    std::fs::write(
        &launcher,
        format!(
            "echo \"$2 $(cat)\" >> {}\nprintf '{{\"stdout\": \"lane\", \"stderr\": \"\", \"code\": 0}}' > \"$3\"\n",
            d.join("asked").display()
        ),
    )
    .unwrap();
    Remote { launcher }
}

fn asked(d: &Path) -> String {
    std::fs::read_to_string(d.join("asked")).unwrap_or_default()
}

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
    let lane = recording(&d);
    lane.before_next(&d);
    assert_eq!(lane.task_add(&["a".to_owned()], &d).stdout, "lane");
    assert_eq!(lane.after_verb("pool-run", reply(0), &d).stdout, "lane");
    assert_eq!(
        asked(&d),
        "before-next {}\ntask-add {\"args\":[\"a\"]}\nafter-verb {\"verb\":\"pool-run\",\"done\":{\"stdout\":\"done\",\"stderr\":\"\",\"code\":0}}\n"
    );
}

#[test]
fn a_step_the_lane_would_pass_on_is_not_asked() {
    let d = TempDir::new("program-task-unasked");
    let lane = recording(&d);
    assert_eq!(lane.after_verb("queue", reply(0), &d), reply(0));
    assert_eq!(lane.after_verb("pool-run", reply(1), &d), reply(1));
    assert_eq!(asked(&d), "");
}

#[test]
fn a_step_unanswered_is_said() {
    let d = TempDir::new("program-task-unanswered");
    let lane = Remote {
        launcher: d.join("no-such-launcher.sh"),
    };
    lane.before_next(&d);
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
    let d = TempDir::new("program-task-verbs");
    let lane = recording(&d);
    let words = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    // a verb the task crate refuses for its usage, as `l7r_gate_task::cli` answers it outside a repository
    let r = dispatch_with(&words(&["queue"]), &lane, &d).unwrap();
    assert_eq!(r.code, l7r_gate_task::cli("queue", &[], &d).code);
    assert!(dispatch_with(&words(&["lane"]), &lane, &d).is_none());
    assert!(dispatch_with(&[], &lane, &d).is_none());
    assert!(dispatch(&words(&["land"])).is_none());
    assert_eq!(VERBS.len(), 22);
}

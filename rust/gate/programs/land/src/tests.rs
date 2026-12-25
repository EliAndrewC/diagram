// The land program's lane is asked through the launcher: a verb runs here, a landing is handed over whole, and each step after a
// hand-in, a filing or a tick is asked only where the lane would do something.

use std::path::Path;

use l7r_base::tempdir::TempDir;
use l7r_gate_core::lane_steps::{answered, Asked};
use l7r_gate_core::Reply;
use l7r_gate_land::lane_door::LaneSteps as _;
use l7r_gate_land_run::HandHold;

use super::{dispatch, dispatch_with, Remote, VERBS};

// The lane, each step asked of it answered with `reply` (none: left unanswered, as by a launcher that is not there), and what is asked.
fn lane(reply: Option<&'static str>) -> (Remote, Asked) {
    let launcher = "/no/such/l7r-gate.sh".into();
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

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

// The landing run here, its hold used.
fn land(a: &[String], _: &Path, hold: &dyn HandHold) -> Reply {
    hold.place("x");
    hold.lift();
    let moot = hold.moot("r1", "why");
    Reply {
        stdout: format!("{} {}", a.join(" "), moot.stdout),
        stderr: String::new(),
        code: 0,
    }
}

#[test]
fn a_verb_runs_here_its_moot_asked_of_the_lane() {
    let d = TempDir::new("program-land-verb");
    let (lane, asked) = lane(Some(LANE));
    let r = lane.held(&words(&["--carry", "x"]), &d, &land);
    assert_eq!(r.stdout, "--carry x lane");
    assert_eq!(
        *asked.borrow(),
        "moot {\"repair\":\"r1\",\"reason\":\"why\"}\n"
    );
}

#[test]
fn a_landing_is_handed_to_l7r_gate_whole() {
    let d = TempDir::new("program-land-landing");
    let (lane, asked) = lane(Some(LANE));
    assert_eq!(lane.held(&words(&["451"]), &d, &land).stdout, "lane");
    assert_eq!(*asked.borrow(), "land-held {\"args\":[\"451\"]}\n");
}

#[test]
fn each_step_after_a_hand_in_is_asked_where_the_lane_would_act() {
    let d = TempDir::new("program-land-after");
    let (lane, asked) = lane(Some(LANE));
    let hand_in = words(&["--hand-in", "a"]);
    assert_eq!(lane.on_hand_in(&hand_in, reply(0), false, &d), reply(0));
    assert_eq!(
        lane.on_hand_in(&words(&["--carry"]), reply(0), true, &d),
        reply(0)
    );
    assert_eq!(
        lane.on_hand_in_check_tier(&hand_in, reply(0), false, &d),
        reply(0)
    );
    assert_eq!(
        lane.on_hand_in_check_tier(&hand_in, reply(1), true, &d),
        reply(1)
    );
    assert_eq!(
        lane.on_hand_in_check_tier(&words(&["451"]), reply(0), true, &d),
        reply(0)
    );
    assert_eq!(*asked.borrow(), "");
    assert_eq!(lane.on_hand_in(&hand_in, reply(0), true, &d).stdout, "lane");
    assert_eq!(
        lane.on_hand_in_check_tier(&hand_in, reply(0), true, &d)
            .stdout,
        "lane"
    );
    let done = "\"done\":{\"stdout\":\"done\",\"stderr\":\"\",\"code\":0}";
    assert_eq!(
        *asked.borrow(),
        format!("on-hand-in {{\"args\":[\"--hand-in\",\"a\"],{done},\"serves\":true}}\ncheck-tier {{\"args\":[\"--hand-in\",\"a\"],{done},\"staged\":true}}\n")
    );
    assert!(lane.serves_hand_ins(&Ok(l7r_base::builder_pool::Base::Origin)));
}

#[test]
fn a_step_unanswered_is_said_and_the_verb_s_reply_kept() {
    let d = TempDir::new("program-land-unanswered");
    let (lane, _asked) = lane(None);
    let r = lane.on_hand_in(&words(&["--hand-in"]), reply(0), true, &d);
    assert_eq!((r.code, r.stdout.as_str()), (0, "done"));
    assert!(
        r.stderr.contains("on-hand-in answered no reply"),
        "{}",
        r.stderr
    );
    assert_eq!(lane.held(&words(&["451"]), &d, &land).code, 1);
}

#[test]
fn the_land_verbs_reach_the_land_crate_and_no_other() {
    let _none = l7r_gate_core::ci::fixtures::no_repo("program-verbs");
    let d = TempDir::new("program-land-verbs");
    let (lane, asked) = lane(Some(LANE));
    // the carry refused for its usage outside a repository, as `l7r_gate_land::cli` answers it
    let carry = words(&["--carry"]);
    let r = dispatch_with(&[words(&["land"]), carry.clone()].concat(), &lane, &d).unwrap();
    assert_eq!(r.code, l7r_gate_land::cli(&carry, &d).code);
    assert_ne!(dispatch_with(&words(&["tick"]), &lane, &d).unwrap().code, 0);
    assert_ne!(
        dispatch_with(&words(&["backup-push"]), &lane, &d)
            .unwrap()
            .code,
        0
    );
    assert!(dispatch_with(&words(&["lane"]), &lane, &d).is_none());
    assert!(dispatch(&[]).is_none());
    let usage = dispatch_with(&words(&["meets-staging"]), &lane, &d).unwrap();
    assert_eq!(usage.code, 2);
    assert_eq!(VERBS, ["land", "tick", "backup-push", "meets-staging"]);
}

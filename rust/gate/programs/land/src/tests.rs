// 499 T38: the land program's lane is `l7r-gate`'s, asked through the launcher - a verb runs here, a landing is handed to `l7r-gate`
// whole, and each step after a hand-in, a filing or a tick is asked only where the lane would do something.

use std::path::Path;

use l7r_base::tempdir::TempDir;
use l7r_gate_core::Reply;
use l7r_gate_land::lane_door::LaneSteps as _;
use l7r_gate_land_run::HandHold;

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

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_verb_runs_here_its_moot_asked_of_the_lane() {
    let d = TempDir::new("program-land-verb");
    let lane = recording(&d);
    let land = |a: &[String], _: &Path, hold: &dyn HandHold| {
        hold.place("x");
        hold.lift();
        let moot = hold.moot("r1", "why");
        Reply {
            stdout: format!("{} {}", a.join(" "), moot.stdout),
            stderr: String::new(),
            code: 0,
        }
    };
    let r = lane.held(&words(&["--carry", "x"]), &d, &land);
    assert_eq!(r.stdout, "--carry x lane");
    assert_eq!(asked(&d), "moot {\"repair\":\"r1\",\"reason\":\"why\"}\n");
}

#[test]
fn a_landing_is_handed_to_l7r_gate_whole() {
    let d = TempDir::new("program-land-landing");
    let lane = recording(&d);
    let land = |_: &[String], _: &Path, _: &dyn HandHold| -> Reply { unreachable!() };
    assert_eq!(lane.held(&words(&["451"]), &d, &land).stdout, "lane");
    assert_eq!(asked(&d), "land-held {\"args\":[\"451\"]}\n");
}

#[test]
fn each_step_after_a_hand_in_is_asked_where_the_lane_would_act() {
    let d = TempDir::new("program-land-after");
    let lane = recording(&d);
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
    assert_eq!(asked(&d), "");
    assert_eq!(lane.on_hand_in(&hand_in, reply(0), true, &d).stdout, "lane");
    assert_eq!(
        lane.on_hand_in_check_tier(&hand_in, reply(0), true, &d)
            .stdout,
        "lane"
    );
    let done = "\"done\":{\"stdout\":\"done\",\"stderr\":\"\",\"code\":0}";
    assert_eq!(
        asked(&d),
        format!("on-hand-in {{\"args\":[\"--hand-in\",\"a\"],{done},\"serves\":true}}\ncheck-tier {{\"args\":[\"--hand-in\",\"a\"],{done},\"staged\":true}}\n")
    );
    assert!(lane.serves_hand_ins(&Ok(l7r_base::builder_pool::Base::Origin)));
}

#[test]
fn a_step_unanswered_is_said_and_the_verb_s_reply_kept() {
    let d = TempDir::new("program-land-unanswered");
    let lane = Remote {
        launcher: d.join("no-such-launcher.sh"),
    };
    let r = lane.on_hand_in(&words(&["--hand-in"]), reply(0), true, &d);
    assert_eq!((r.code, r.stdout.as_str()), (0, "done"));
    assert!(
        r.stderr.contains("on-hand-in answered no reply"),
        "{}",
        r.stderr
    );
    let land = |_: &[String], _: &Path, _: &dyn HandHold| -> Reply { unreachable!() };
    assert_eq!(lane.held(&words(&["451"]), &d, &land).code, 1);
}

#[test]
fn the_land_verbs_reach_the_land_crate_and_no_other() {
    let d = TempDir::new("program-land-verbs");
    let lane = recording(&d);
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
    assert_eq!(VERBS, ["land", "tick", "backup-push"]);
}

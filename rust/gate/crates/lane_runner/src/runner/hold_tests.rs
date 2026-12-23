// The hold in the runner: under one, no start, hand-in or spawned runner serves the lane. One placed while the start builds is seen
// after the build, and the loop ends on one placed between its polls or on a resume parked for a wind-down.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::Path;

use l7r_gate_core::ci::fixtures::repo;
use l7r_gate_core::Reply;
use l7r_lane::lane_hold::{write, Hold};
use serde_json::json;

use super::{keep_logs, log, on_hand_in, start, work, work_cli, Run, HELD};

fn hold() -> Hold {
    Hold {
        utc: "2026-11-28T19:00:00Z".into(),
        reason: "a hand landing".into(),
        who: "me".into(),
        wind_down: false,
    }
}

#[test]
fn under_a_hold_a_start_is_refused_a_hand_in_queued_and_a_spawned_runner_leaves() {
    let dir = repo("lane-held-start");
    let common = dir.path().join(".git");
    write(&common, &hold()).unwrap();
    let exe = Path::new("/no/such/l7r-gate");
    let refused = start(&common, exe, "setsid", 0.0);
    assert_eq!((refused.code, refused.stdout.as_str()), (1, ""));
    assert!(refused
        .stderr
        .contains("by me: a hand landing): no runner started"));
    let done = Reply {
        stdout: "handed in\n".into(),
        stderr: String::new(),
        code: 0,
    };
    let land = ["--hand-in".to_owned()];
    let said = on_hand_in(&land, done, true, dir.path(), exe);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let queued = said
        .stdout
        .starts_with("handed in\nlane: the lane is held (");
    assert!(queued, "{}", said.stdout);
    let left = work_cli(&common, &|_| None);
    assert_eq!(left.stdout, format!("lane: the runner stopped ({HELD})\n"));
    assert!(log::read(&common).is_empty());
}

// The launcher's build places the hold here, as a landing by hand that begins during a long build would.
#[test]
fn a_hold_placed_during_the_build_gets_no_runner() {
    let dir = repo("lane-held-built");
    let common = dir.path().join(".git");
    let exe = dir.path().join("l7r-gate.sh");
    let script = format!(
        "#!/bin/sh\nmkdir -p '{0}/l7r-lane'\necho '{{\"reason\": \"meanwhile\"}}' > '{0}/l7r-lane/hold.json'\n",
        common.display()
    );
    l7r_gate_core::write_executable(&exe, &script);
    let refused = start(&common, &exe, "setsid", 0.0);
    assert_eq!(refused.code, 1);
    assert!(refused.stderr.contains("meanwhile"), "{}", refused.stderr);
}

// The loop over the open batch `lane-5` whose resume answers `resumed`: why it stopped, and how many steps it ran before that.
fn stopped(common: &Path, resumed: &Result<(), String>) -> (String, u32) {
    let batch = json!({"batch": "lane-5", "changes": ["aaaaaaa1"]});
    log::append(common, "t", "batch", &batch).unwrap();
    let steps = Cell::new(0);
    let mut step = || {
        steps.set(steps.get() + 1);
        write(common, &hold()).map(|()| false)
    };
    let mut run = Run {
        common,
        pid: 7,
        idle_s: 5.0,
        poll_s: 1.0,
        now: &|| 0.0,
        sleep: &|_| (),
        hand_ins: &BTreeSet::new,
        resume: &mut |_, _| resumed.clone(),
        step: &mut step,
        built: "",
        moved: &|| None,
    };
    let why = work(&mut run).unwrap();
    let lines = log::read(common);
    let last = &lines[lines.len() - 1];
    assert_eq!(
        (&last["event"], &last["why"]),
        (&json!("stop"), &json!(why))
    );
    (why, steps.get())
}

#[test]
fn the_loop_ends_on_a_hold_between_its_polls_and_on_a_parked_resume() {
    let dir = repo("lane-held-loop");
    let got = stopped(&dir.path().join(".git"), &Ok(()));
    assert_eq!(got, (HELD.to_owned(), 1));
    let dir = repo("lane-held-parked");
    let parked = format!("{}: lane-5", crate::run::park::PARKED);
    let got = stopped(&dir.path().join(".git"), &Err(parked));
    assert_eq!(got, (HELD.to_owned(), 0));
}

#[test]
fn the_logs_are_kept_parsed_in_the_gate_s_own_process_alone() {
    let kept = Cell::new(0);
    let enable = || kept.set(kept.get() + 1);
    keep_logs(None, enable);
    assert_eq!(kept.get(), 0);
    keep_logs(Some(Path::new("/b/l7r-gate")), enable);
    assert_eq!(kept.get(), 1);
}

// A step parked for the wind-down ends the loop as the hold does, and so does the resume of a batch taken up when the `validation`
// switch comes on again.
#[test]
fn a_step_parked_for_the_wind_down_and_a_batch_taken_up_again_end_the_loop_as_the_hold_does() {
    let parked = || format!("{}: lane-5", crate::run::park::PARKED);
    // With `validation` off at the start the batch is parked, not resumed. The first step turns the switch on, and in one case is
    // then parked itself.
    let ended = |tag: &str, step_parks: bool| {
        let dir = repo(tag);
        let common = dir.path().join(".git");
        let batch = json!({"batch": "lane-5", "changes": ["aaaaaaa1"]});
        log::append(&common, "t", "batch", &batch).unwrap();
        let set = |to: &str| {
            let by = l7r_lane::tiers::By {
                why: "the parked batch's test",
                who: "test",
                utc: "2026-12-21T12:00:00Z",
            };
            l7r_lane::tiers::set(dir.path(), l7r_lane::tiers::VALIDATION, to, by).unwrap();
        };
        set("off");
        let (steps, resumes) = (Cell::new(0), Cell::new(0));
        let mut step = || {
            steps.set(steps.get() + 1);
            set("on");
            if step_parks {
                return Err(parked());
            }
            Ok(false)
        };
        let mut resume = |_: &log::Batch, _: &[String]| {
            resumes.set(resumes.get() + 1);
            Err(parked())
        };
        let mut run = Run {
            common: &common,
            pid: 7,
            idle_s: 5.0,
            poll_s: 1.0,
            now: &|| 0.0,
            sleep: &|_| (),
            hand_ins: &BTreeSet::new,
            resume: &mut resume,
            step: &mut step,
            built: "",
            moved: &|| None,
        };
        assert_eq!(work(&mut run).unwrap(), HELD);
        let last = log::read(&common).to_vec().pop().unwrap();
        assert_eq!(
            (&last["event"], &last["why"]),
            (&json!("stop"), &json!(HELD))
        );
        (steps.get(), resumes.get())
    };
    assert_eq!(ended("lane-step-parked", true), (1, 0));
    assert_eq!(ended("lane-taken-up-parked", false), (1, 1));
}

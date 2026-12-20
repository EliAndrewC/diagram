// 494 T81, the 2026-12-19 case: 494 T49's build half handed in at 13:03:39Z, its ref then lost, and at 13:04:59Z the lane's runner was
// offered T49 again and briefed a second build half.
// GUARD_EDIT_OK: feature 494 T81 - a test of the ranking passing over a task whose build half is handed in

use std::fmt::Write as _;

use super::left_rest::handed_in;
use super::on_main::{commit, done};
use super::*;

// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_task_whose_build_half_is_handed_in_waits_on_its_closing_half_though_no_ref_keeps_it() {
    let tasks = "- [ ] T70 two halves\n- [ ] T71 no half\n";
    let (_dir, clone) = handed_in("half-open", tasks, &[]);
    let mut log = String::new();
    let mut hand_in = |kind: &str| {
        let sha = commit(&clone, "462 T70: a half");
        let _ = write!(log, "{{\"utc\": \"2026-11-29T03:40:00Z\", \"event\": \"brief\", \"tree\": \"/t\", \"detail\": \"462 T70\", \"kind\": \"{kind}\"}}\n{}", done("462 T70", &sha));
        put(&clone.join(".git/builder-pool.log"), &log);
        sha
    };
    let half = hand_in("build-half");
    let r = ranked(&clone, "");
    let offered = names(&r.work);
    assert!(offered.contains(&"462 T71".to_owned()));
    assert!(!offered.contains(&"462 T70".to_owned()));
    let why = r.passed.iter().find(|p| p.name == "462 T70");
    let want = format!("its build half is handed in ({}) and waits on its closing half: make builder-brief T=T70 F=462 KIND=closing-half", &half[..10]);
    assert_eq!(why.unwrap().why, want);
    // the closing half handed in after it, on no branch: no half is open, and the task, its box unticked, is offered as before
    hand_in("closing-half");
    let r = ranked(&clone, "");
    assert!(
        names(&r.work).contains(&"462 T70".to_owned()),
        "{:?}",
        r.passed
    );
}

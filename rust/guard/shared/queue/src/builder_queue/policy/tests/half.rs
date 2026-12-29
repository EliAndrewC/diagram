// A task whose build half is handed in is offered as its closing half, whether its hand-in's ref stands or is lost: passed over for the one, no
// builder would finish it, and for the other the runner would brief a second build half.

use std::fmt::Write as _;

use super::left_rest::handed_in;
use super::on_main::{commit, done, git};
use super::*;

// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_task_whose_build_half_is_handed_in_is_offered_as_its_closing_half_whether_or_not_a_ref_keeps_it(
) {
    let tasks = "- [ ] T70 two halves\n- [ ] T71 no half\n";
    let (_dir, clone) = handed_in("half-open", tasks, &[]);
    // `develop`, moved below, holds the tasks' lines
    git(&clone, &["add", "-A"]);
    commit(&clone, "the record");
    let mut log = String::new();
    let mut hand_in = |kind: &str, body: &str| {
        let sha = commit(&clone, &format!("462 T70: a half{body}"));
        let _ = write!(log, "{{\"utc\": \"2026-11-29T03:40:00Z\", \"event\": \"brief\", \"tree\": \"/t\", \"detail\": \"462 T70\", \"kind\": \"{kind}\"}}\n{}", done("462 T70", &sha));
        put(&clone.join(".git/builder-pool.log"), &log);
        sha
    };
    let half = hand_in("build-half", "");
    let commands = |r: &Ranking| -> Vec<String> {
        let own = r.work.iter().filter(|w| w.work.tasks == ["T70"]);
        own.map(|w| w.work.command.clone()).collect()
    };
    let closing = ["make builder-brief T=T70 F=462 KIND=closing-half"];
    let r = ranked(&clone, "");
    assert!(names(&r.work).contains(&"462 T71".to_owned()));
    assert_eq!(commands(&r), closing);
    // its commit kept on its task branch, as it is until the closing half hands in, passes nothing over
    let kept = "refs/heads/task/462-T70";
    git(&clone, &["update-ref", kept, &half]);
    assert_eq!(commands(&ranked(&clone, "")), closing);
    // its commit on `staging`, `develop` and main, its message leaving the task open: neither owed a tick nor passed over
    let landed = hand_in("build-half", "\n\nLeaves open: T70\n");
    for branch in ["heads/staging", "heads/develop", "remotes/origin/main"] {
        git(&clone, &["update-ref", &format!("refs/{branch}"), &landed]);
        let r = ranked(&clone, "");
        assert_eq!(commands(&r), closing, "{branch}");
        assert!(r.owed.is_empty(), "{branch}: {:?}", r.owed);
    }
    // it is offered whatever the form
    for form in ["all", "share"] {
        record(&clone, &format!("462 {form}{WORDS}\n"));
        assert_eq!(commands(&ranked(&clone, "")), closing, "{form}");
    }
    record(&clone, &format!("462 all{WORDS}\n"));
    // the closing half handed in after it, on that branch: the task is handed in, and passed over
    let whole = hand_in("closing-half", "");
    git(&clone, &["update-ref", kept, &whole]);
    assert!(commands(&ranked(&clone, "")).is_empty());
    // on no branch: no half is open, and the task, its box unticked, is offered
    git(&clone, &["update-ref", "-d", kept]);
    let r = ranked(&clone, "");
    assert!(
        names(&r.work).contains(&"462 T70".to_owned()),
        "{:?}",
        r.passed
    );
}

// A build half ejected and mended on top of `staging`: the repair's `done` line is no hand-in, so the half still reads as the last one. Its
// closing half offered while the repair waits for `develop` would find the work built and its tick refused (529 T01, 2026-12-26).
// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_task_whose_repair_waits_on_staging_is_offered_again_only_once_develop_holds_the_repair() {
    let (_dir, clone) = handed_in("half-repaired", "- [ ] T70 two halves\n", &[]);
    git(&clone, &["add", "-A"]);
    let base = commit(&clone, "the record");
    git(&clone, &["update-ref", "refs/heads/develop", &base]);
    let half = commit(&clone, "462 T70: a half\n\nLeaves open: T70\n");
    git(&clone, &["update-ref", "refs/heads/staging", &half]);
    let brief = "{\"utc\": \"2026-11-29T03:40:00Z\", \"event\": \"brief\", \"tree\": \"/t\", \"detail\": \"462 T70\", \"kind\": \"build-half\"}\n";
    let mut log = format!("{brief}{}", done("462 T70", &half));
    put(&clone.join(".git/builder-pool.log"), &log);
    let lane = clone.join(".git/karo-lane/lane.jsonl");
    let eject = format!("{{\"event\": \"eject\", \"batch\": \"check-1\", \"change\": \"{half}\", \"repair\": \"r7\", \"why\": \"revert\"}}\n");
    let before = std::fs::read_to_string(&lane).unwrap();
    put(&lane, &(before + &eject));
    // the closing half where it is offered, else why it is passed over
    let said = || {
        let r = ranked(&clone, "");
        let own = r.work.iter().find(|w| w.work.tasks == ["T70"]);
        let why = r.passed.iter().find(|p| p.name == "462 T70");
        own.map(|w| w.work.command.clone())
            .or_else(|| why.map(|p| p.why.clone()))
            .unwrap()
    };
    let closing = "make builder-brief T=T70 F=462 KIND=closing-half";
    // the repair not built: it holds nothing back here
    assert_eq!(said(), closing);
    let repair = commit(&clone, "462 T70 repair r7: mended on top");
    let line = done("462 T70", &repair).replace("\"handed_in\": true", "\"repair_of\": \"r7\"");
    log += &line;
    put(&clone.join(".git/builder-pool.log"), &log);
    // a repair on no branch holds nothing either, or its task would wait for good
    assert_eq!(said(), closing);
    git(&clone, &["update-ref", "refs/heads/staging", &repair]);
    let short = &repair[..10];
    assert_eq!(said(), format!("handed in by its repair r7, whose {short} is on staging, not yet on develop: no tick of it is taken before"));
    git(&clone, &["update-ref", "refs/heads/develop", &repair]);
    assert_eq!(said(), closing);
}

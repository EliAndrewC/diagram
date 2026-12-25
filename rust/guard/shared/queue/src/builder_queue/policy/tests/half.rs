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
    let mut log = String::new();
    let mut hand_in = |kind: &str| {
        let sha = commit(&clone, "462 T70: a half");
        let _ = write!(log, "{{\"utc\": \"2026-11-29T03:40:00Z\", \"event\": \"brief\", \"tree\": \"/t\", \"detail\": \"462 T70\", \"kind\": \"{kind}\"}}\n{}", done("462 T70", &sha));
        put(&clone.join(".git/builder-pool.log"), &log);
        sha
    };
    let half = hand_in("build-half");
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
    // the queue line that briefed the build half is spent, and says nothing of the closing half: it is offered whatever the form
    let queue = clone.join("specs/462-efficiency-backlog/queue.txt");
    put(&queue, "T70 build-half crates=- files=a\n");
    for form in ["all", "share"] {
        record(&clone, &format!("462 {form}{WORDS}\n"));
        assert_eq!(commands(&ranked(&clone, "")), closing, "{form}");
    }
    // an old line that names the closing half still ranks as its own, and the task is offered once
    let old = "T70 build-half crates=- files=a\nT70 closing-half crates=- files=a\n";
    put(&queue, old);
    let own = commands(&ranked(&clone, ""));
    assert_eq!(own.len(), 1, "{own:?}");
    assert!(own[0].contains("KIND=closing-half"), "{own:?}");
    std::fs::remove_file(&queue).unwrap();
    record(&clone, &format!("462 all{WORDS}\n"));
    // the closing half handed in after it, on that branch: the task is handed in, and passed over
    let whole = hand_in("closing-half");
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

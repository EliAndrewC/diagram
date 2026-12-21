// 497 T62 (lane-621, 2026-12-20): a batch that holds a change out keeps the filings before it. Two filings of T02's line reach main as
// one copy of main's own, and the correctness tier's taking of main settles them on `staging`; T01, handed in after them, is then held
// out. Before it, each filing was picked onto main again without that taking, stopped there, and was left off the candidate.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_lane_batch::run::Lane;
use l7r_gate_lane_snapshot::run::hold_out;

use super::{handed, World, SPEC, STAGING, WORK};

const AT: &str = "refs/l7r/batch/lane-1";

#[test]
fn a_change_held_out_leaves_the_filings_before_it_on_the_candidate_each_task_once() {
    let w = World::new("flow-held-out");
    let lane = w.lane();
    w.file_tasks(&|text| text.replace("second task", "second task, amended"));
    w.file_tasks(&|text| text.replace("amended", "amended twice"));
    // main's own copy of the two, as a landing beside them leaves it
    let tasks = format!("{SPEC}/tasks.md");
    let filed = git(&w.root, &["show", &format!("{STAGING}:{tasks}")]);
    put(&lane, &tasks, &format!("{filed}\n"));
    git(&lane, &["commit", "-qam", "the filings, laid onto main"]);
    git(&lane, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git(&w.root, &["fetch", "-q", "origin"]);
    assert!(w.promote());
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    handed(&w.hand_in());
    let held = w.tip(STAGING);
    assert!(w.changed(&held).contains(&WORK.to_owned()));
    git(&w.root, &["update-ref", AT, &held]);
    let moved = std::cell::RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &|| 100.0,
        env: &|_| None,
        moved: &moved,
    };
    let made = hold_out(&l, "lane-1", &lane, std::slice::from_ref(&held), None).unwrap();
    assert!(made.built_on.is_empty(), "{made:?}");
    let left = w.tasks_at(AT);
    assert!(
        left.contains("- [ ] T01") && left.contains("amended twice"),
        "{left}"
    );
    assert!(w.taken_at(AT).is_empty(), "{left}");
    // the candidate stands on the chain itself, nothing before the held change copied
    assert_eq!(w.tip(AT), w.tip(&format!("{held}^")));
}

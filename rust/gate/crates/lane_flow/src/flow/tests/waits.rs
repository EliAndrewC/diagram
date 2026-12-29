// A task its builder ended as waiting on another (`make builder-done WAITS=`): its tree is free, and while the wait stands on `staging`
// alone, the coordinator's own tree without it, the task is not handed out again; once the other has landed it is.

use karo_gate_core::ci::fixtures::{git, put};
use karo_queue::builder_queue::Verdict;
use karo_text::builder_pool;

use super::{World, DEVELOP, FEATURE, SPEC, STAGING, WORK};

// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn a_waiting_task_s_tree_is_freed_and_the_task_offered_once_its_wait_is_met() {
    let w = World::new("flow-waits");
    let names = [("900 T01".to_owned(), None)];
    let run = ("the run", "2026-12-19T18:00:00Z");
    karo_lane::pool_hold::run::set(&w.common, &names, run, (false, 2, 10)).unwrap();
    let picked =
        || match karo_gate_lane_dispatch::offer::free_verdict_at(&w.common, &|_| false, 0, false) {
            Some(Verdict::Idle(i)) => Some(i.pick.tasks),
            _ => None,
        };
    // T01's file has words of its own on `staging`
    let own = format!("{SPEC}/tasks/F900.T01.md");
    let filing = w.root.parent().unwrap().join("own-filing");
    let at = filing.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    let head = "---\nid: F900.T01\ntitle: the flow's work\ntype: Lane\nkind: mechanism/tooling\nresearch: rendering\n---\n\nWhy.\n";
    put(&filing, &own, head);
    git(&filing, &["add", "-A"]);
    git(&filing, &["commit", "-qm", "900: T01 reworded"]);
    let to = git(&filing, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &to]);
    git(&w.root, &["worktree", "remove", "--force", &at]);
    put(&w.tree, WORK, "half the flow's work\n");
    let args = ["T01".to_owned(), FEATURE.to_owned()];
    let var = |n: &str| match n {
        "WAITS" => "T02".to_owned(),
        _ => String::new(),
    };
    let said = karo_gate_land::hand_in_with(&args, &w.tree, &var);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let trees = builder_pool::read_all(&w.common);
    assert!(trees.iter().any(|t| t.tree == w.tree && t.free()));
    let kept = format!("refs/karo/keep/900-T01-waits:{WORK}");
    assert_eq!(git(&w.root, &["show", &kept]), "half the flow's work");
    // the coordinator's tree lacks the wait, `staging`'s file has it
    let there = std::fs::read_to_string(w.coordinator.join(&own)).unwrap();
    assert!(!there.contains("waits-on"), "{there}");
    assert_eq!(w.changed(STAGING), [own]);
    assert_eq!(picked(), None);
    // T02 lands
    w.file_tasks(&|tree| karo_gate_core::ci::fixtures::tick(tree, SPEC, &["T02"]));
    git(&w.root, &["update-ref", DEVELOP, STAGING]);
    assert_eq!(picked(), Some(vec!["T01".to_owned()]));
}

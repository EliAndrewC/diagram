// 500 T62: a conversion a paperwork tree closes out is not offered a second time by its own close-out task, and is once the tree goes.

use super::*;

// GUARD_EDIT_OK: feature 500 T62 - a close-out under way elsewhere passed over
// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
#[test]
fn a_close_out_under_way_in_a_paperwork_tree_is_passed_over_till_the_tree_goes() {
    let (_dir, clone) = world("closing", "");
    answered(&clone);
    let tasks = std::fs::read_dir(clone.join("specs"))
        .unwrap()
        .flatten()
        .map(|d| d.path())
        .find(|d| crate::builder_queue::key_of(d) == "462")
        .unwrap()
        .join("tasks.md");
    let text: String = std::fs::read_to_string(&tasks)
        .unwrap()
        .lines()
        .map(|l| match l.strip_prefix("- [ ] T533 ") {
            Some(_) => format!(
                "- [ ] T533 {}\n",
                l7r_records::procedure::close_out::title("462", "T50", "X")
            ),
            None => format!("{l}\n"),
        })
        .collect();
    std::fs::write(&tasks, text).unwrap();
    let offered = || names(&ranked(&clone, "").work).contains(&"462 T533".to_owned());
    assert!(offered());
    let trees = clone.join(".git/worktrees");
    // another conversion's close-out, a paperwork tree of another dispatch, a builder's tree: none holds it
    for other in [
        "paperwork-close-out-462-T51",
        "paperwork-spec-cycle-481",
        "b3",
    ] {
        std::fs::create_dir_all(trees.join(other)).unwrap();
    }
    assert!(offered());
    let own = trees.join("paperwork-close-out-462-T50");
    std::fs::create_dir_all(&own).unwrap();
    let why = ranked(&clone, "")
        .passed
        .into_iter()
        .find(|p| p.name == "462 T533")
        .map(|p| p.why);
    assert_eq!(
        why.as_deref(),
        Some("462 T50 is being closed out in paperwork-close-out-462-T50")
    );
    assert!(!offered());
    let elsewhere =
        |t| crate::builder_queue::policy::closing::elsewhere(&clone.join(".git"), "462", t);
    assert_eq!(
        elsewhere("T50").as_deref(),
        Some("paperwork-close-out-462-T50")
    );
    assert_eq!(elsewhere("T52"), None);
    std::fs::remove_dir(&own).unwrap();
    assert!(offered());
}

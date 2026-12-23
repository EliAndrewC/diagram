// The task branch a handout stands on (`task_branch.rs`), asked of its own steps: the knob `hand-in-ref` at `branch`, the branch
// made, or reset where the base holds its commit, a tree left detached where the branch keeps a commit the base lacks, the failure
// said where git cannot make it, and a batch's fix-up named by its repair or its batch. The hand-ins that read the branch are
// `task_brief`'s `builder_done/tests/e2e.rs`.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{commit, git, put};

use super::{common_of, layout_world};
use crate::builder_tree::task_branch::{detached, made};

// The clone's knob `hand-in-ref` set to `value`, as `make tiers SET=` sets it.
fn hand_in_ref(root: &Path, value: &str) {
    let by = l7r_lane::tiers::By {
        why: "497 T92's test",
        who: "test",
        utc: "2026-12-20T22:00:00Z",
    };
    l7r_lane::tiers::set(root, l7r_lane::tiers::HAND_IN_REF, value, by).unwrap();
}

fn tasks(names: &[&str]) -> Vec<String> {
    names.iter().map(|&t| t.to_owned()).collect()
}

// Catches a handout put on a branch while the knob keeps done refs, a branch git can make left unmade, or one holding a commit its
// base lacks moved back to the base (its commit then on no ref).
#[test]
fn a_handout_stands_on_its_task_branch_and_is_left_detached_where_the_branch_is_ahead() {
    let (_dir, root) = layout_world("branch-made");
    let common = common_of(&root);
    let t01 = tasks(&["T01"]);
    assert_eq!(made(&common, &root, &t01, "9001", None), "");
    hand_in_ref(&root, "branch");
    // committed, so a checkout of the base below keeps it
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the knob"]);
    let said = made(&common, &root, &t01, "9001", None);
    assert!(
        said.contains("stands on its task branch task/9001-T01"),
        "{said}"
    );
    assert_eq!(
        git(&root, &["symbolic-ref", "HEAD"]),
        "refs/heads/task/9001-T01"
    );
    // asked again where it stands: reset there, said the same
    let again = made(&common, &root, &t01, "9001", None);
    assert!(again.contains("stands on its task branch"), "{again}");
    // the tree detached: its branch named, and a tree detached already names none
    assert_eq!(detached(&root).as_deref(), Some("refs/heads/task/9001-T01"));
    assert_eq!(detached(&root), None);
    // the branch ahead of the base the tree stands at: left as it is, the tree detached
    let base = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "-q", "task/9001-T01"]);
    commit(&root, "scripts/ahead.py", "a = 1\n");
    let ahead = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "-q", "--detach", &base]);
    let left = made(&common, &root, &t01, "9001", None);
    assert!(
        left.contains("is left detached: task/9001-T01 keeps a commit"),
        "{left}"
    );
    assert_eq!(
        git(&root, &["rev-parse", "refs/heads/task/9001-T01"]),
        ahead
    );
}

// Catches a branch git refused to make said as made, and a fix-up's handout named by its tasks.
#[test]
fn a_branch_git_cannot_make_is_said_and_a_fix_up_s_is_named_by_its_batch() {
    let (_dir, root) = layout_world("branch-refused");
    let common = common_of(&root);
    hand_in_ref(&root, "branch");
    let head = git(&root, &["rev-parse", "HEAD"]);
    // a ref under the branch's name as a directory: git cannot make the branch
    git(&root, &["update-ref", "refs/heads/task/9001-T05/x", &head]);
    let said = made(&common, &root, &tasks(&["T05"]), "9001", None);
    assert!(
        said.contains(
            "could NOT be checked out on its task branch task/9001-T05 (git checkout -b failed)"
        ),
        "{said}"
    );
    // a batch's fix-up with no open entry: its batch's name
    git(&root, &["checkout", "-q", "--detach"]);
    let at = Some("refs/l7r/batch/lane-1");
    let fixup = made(&common, &root, &tasks(&["T06"]), "9001", at);
    assert!(
        fixup.contains("stands on its task branch task/lane-1 "),
        "{fixup}"
    );
    // a start that is no batch's: its tasks' name
    git(&root, &["checkout", "-q", "--detach"]);
    let staged = made(
        &common,
        &root,
        &tasks(&["T07"]),
        "9001",
        Some("refs/heads/staging"),
    );
    assert!(staged.contains("task/9001-T07"), "{staged}");
    // a batch's fix-up the lane's open entry r7 names: its repair's name
    git(&root, &["checkout", "-q", "--detach"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let batch = "refs/l7r/batch/lane-2";
    git(&root, &["update-ref", batch, &base]);
    let lane = common.join("l7r-lane");
    put(&lane, "repairs.jsonl", "{\"utc\": \"2026-12-20T10:00:00Z\", \"repair\": \"r7\", \"feature\": \"9001-x\", \"tasks\": [\"9001:T08\"], \"kind\": \"fixup\", \"ejected\": [], \"batch\": \"lane-2\", \"why\": \"fixup\", \"units\": [\"rust/x lint\"], \"attempt\": \"/a.log\"}\n");
    put(&lane, "lane.jsonl", &format!("{{\"utc\": \"2026-12-20T09:50:00Z\", \"event\": \"batch\", \"batch\": \"lane-2\", \"changes\": [\"aaa\"]}}\n{{\"utc\": \"2026-12-20T10:00:01Z\", \"event\": \"fixup\", \"batch\": \"lane-2\", \"n\": 1, \"repair\": \"r7\", \"base\": \"{base}\", \"ref\": \"{batch}\", \"units\": [], \"carried\": [\"aaa\"]}}\n"));
    let named = made(&common, &root, &tasks(&["T08"]), "9001", Some(batch));
    assert!(
        named.contains("stands on its task branch task/r7 "),
        "{named}"
    );
}

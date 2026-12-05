//! A hand-in kept on a task branch (463 T151, step 9's unit B2d): the hand-in's own readers read it by T148's reader
//! (`l7r_shared::builder_queue::task_refs`) as they read a done ref - a handout waits on it, `make builder-trees` lists it under each
//! of its tasks, a landing carries it once, and a later hand-in deletes it once carried.

use super::*;

const BRANCH: &str = "refs/heads/task/9001-T01+T02";

#[test]
fn a_two_task_branch_at_an_uncarried_commit_is_waited_on_listed_carried_once_and_deleted_once_carried(
) {
    let (_dir, root, e, b1) = held("done-branch", "T01");
    put(&b1, "scripts/n.py", "n = 1\n");
    assert_eq!(done(&root, &e, "T01", "9001 T01: on a branch", "").code, 0);
    let sha = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    // the commit kept on its handout's branch alone, as the knob `hand-in-ref` at `branch` keeps it (T158)
    git(&root, &["update-ref", BRANCH, &sha]);
    git(&root, &["update-ref", "-d", "refs/l7r/done/9001-T01"]);
    // each of its tasks' handouts waits on it, the branch named
    for task in ["T01", "T02"] {
        let took = builder_tree::run(&words(&["take", task, "9001"]), &root, &e);
        assert_eq!(took.code, 2, "{}", took.stdout);
        let named = format!("refused - no tree handed out: {BRANCH} ({}, \"9001 T01: on a branch\") is done and not yet carried", &sha[..10]);
        assert!(took.stderr.contains(&named), "{}", took.stderr);
    }
    // a done ref beside it for one of its tasks: listed under both its tasks, each once
    git(&root, &["update-ref", "refs/l7r/done/9001-T01", &sha]);
    let listed = list(&root, &e);
    let line = format!(
        "  {}  9001-T01, 9001-T02  9001 T01: on a branch\n",
        &sha[..10]
    );
    assert!(listed.contains(&line), "{listed}");
    assert!(
        listed.contains("kept each under refs/l7r/done/ or refs/heads/task/): 1\n"),
        "{listed}"
    );
    // a landing of both carries it once, under each ref once
    let tasks = ["T01".to_owned(), "T02".to_owned()];
    let carried = super::super::build_on::to_carry(&root, "9001", &tasks).unwrap();
    let kept = vec![BRANCH.to_owned(), "refs/l7r/done/9001-T01".to_owned()];
    assert_eq!(carried, [(sha.clone(), kept)]);
    // carried: the next hand-in deletes the branch with the carried done ref
    git(&root, &["cherry-pick", &sha]);
    let next = builder_tree::run(&words(&["take", "T03", "9001"]), &root, &e);
    assert_eq!(next.code, 0, "{}", next.stderr);
    put(&b1, "scripts/m.py", "m = 1\n");
    assert_eq!(done(&root, &e, "T03", "9001 T03: the next", "").code, 0);
    assert_eq!(git(&root, &["for-each-ref", "refs/heads/task/"]), "");
    assert_eq!(refs(&root), "refs/l7r/done/9001-T03");
}

//! A TASK BRANCH AT ITS HOLD'S START IS NO DONE COMMIT (477 T491): r498's builder re-based its tree, handed out on
//! `task/477-T464` at `develop`'s tip, onto `staging` by hand, leaving the branch at the handout's base unchecked out; the hand-in
//! then read that `develop` commit as T464's done commit not yet carried and named `make carry` of it, which would have carried a
//! `develop` filing. The branch at the base the registry records for the tasks' held tree holds nothing of theirs.

use super::*;

#[test]
fn a_hand_in_reads_no_done_commit_from_its_task_branch_left_at_the_hold_s_base() {
    let (_dir, root, e, b1) = held("done-at-base", "T01");
    let head = git(&root, &["rev-parse", "HEAD"]);
    // the handout's base: a develop commit the clone's HEAD lacks, the task branch left there
    let tree = format!("{head}^{{tree}}");
    let base = git(
        &root,
        &[
            "commit-tree",
            &tree,
            "-p",
            &head,
            "-m",
            "develop: a filing taken",
        ],
    );
    let at = l7r_shared::builder_pool::Started {
        start: "develop".to_owned(),
        base: base.clone(),
    };
    l7r_shared::builder_pool::set_started(&common_of(&root), &b1, &at).unwrap();
    git(&root, &["update-ref", "refs/heads/task/9001-T01", &base]);
    put(&b1, "scripts/n.py", "n = 1\n");
    // RED FIRST: refused - "refs/heads/task/9001-T01 (<base>, \"develop: a filing taken\") is done and not yet carried"
    let said = done(&b1, &e, "T01", "9001 T01: built at staging", "");
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(
        !said.stdout.contains(&format!("COMMIT={base}")),
        "{}",
        said.stdout
    );
}

#[test]
fn a_task_branch_past_the_hold_s_base_still_waits_on_its_carry() {
    let (_dir, root, e, b1) = held("done-past-base", "T01");
    let head = git(&root, &["rev-parse", "HEAD"]);
    let tree = format!("{head}^{{tree}}");
    let base = git(
        &root,
        &[
            "commit-tree",
            &tree,
            "-p",
            &head,
            "-m",
            "develop: a filing taken",
        ],
    );
    let own = git(
        &root,
        &[
            "commit-tree",
            &tree,
            "-p",
            &base,
            "-m",
            "9001 T01: an earlier hand-in",
        ],
    );
    let at = l7r_shared::builder_pool::Started {
        start: "develop".to_owned(),
        base,
    };
    l7r_shared::builder_pool::set_started(&common_of(&root), &b1, &at).unwrap();
    git(&root, &["update-ref", "refs/heads/task/9001-T01", &own]);
    put(&b1, "scripts/n.py", "n = 1\n");
    let said = done(&b1, &e, "T01", "9001 T01: built at staging", "");
    assert_eq!(said.code, 2, "{}{}", said.stdout, said.stderr);
    let both = format!("{}{}", said.stdout, said.stderr);
    assert!(both.contains("is done and not yet carried"), "{both}");
}

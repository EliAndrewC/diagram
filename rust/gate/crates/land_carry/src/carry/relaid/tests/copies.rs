// The lane's copy ([`pick_copy`]) of commits cut before the move, made on a tip that has it (498 T27).

use super::super::super::taken::pick_copy;
use super::*;

const FOUR: &str = "- [ ] T04 four\n";

// `sha` copied onto HEAD: what the copy changed there. It is one commit on the tip, nothing of it at an old place, and by its author,
// author time and subject the lane reads it as its change.
fn copied(root: &Path, sha: &str) -> String {
    let tip = git(root, &["rev-parse", "HEAD"]);
    assert_eq!(pick_copy(root, sha), Ok(Some(Vec::new())));
    assert_eq!(git(root, &["rev-parse", "HEAD^"]), tip);
    let flat = git(root, &["ls-tree", "--name-only", "HEAD", "specs/"]);
    assert_eq!(flat, "specs/closed\nspecs/open\nspecs/task-map.tsv");
    let key = |c: &str| git(root, &["show", "-s", "--format=%an%x00%ae%x00%at%x00%s", c]);
    assert_eq!(key("HEAD"), key(sha));
    assert_eq!(git(root, &["status", "--porcelain"]), "");
    git(
        root,
        &["diff", "--name-status", "--no-renames", &tip, "HEAD"],
    )
}

// Would catch: a copy laid at the feature's old place, a second commit of the chain read against a tip without the first, or a copy
// the lane cannot tell for its change.
#[test]
fn a_chain_cut_before_the_move_is_copied_commit_by_commit_into_the_new_layout() {
    let (_dir, root, base) = world("copies-chain");
    let first = commit(
        &root,
        "the first",
        &[
            (
                "specs/498-a/tasks.md",
                &format!("{}{FOUR}", TASKS.replace("three", "three more")),
            ),
            ("specs/498-a/note.md", "of specs/498-a/plan.md\n"),
            ("rust/a.rs", "fn a() {}\n"),
        ],
    );
    // the second ticks T02 and edits the task the first filed
    let second = commit(
        &root,
        "the second",
        &[
            (
                "specs/498-a/tasks.md",
                "# Tasks\n\n- [ ] T01 one\n- [ ] T03 three more\n- [ ] T04 four, edited\n",
            ),
            (
                "specs/498-a/tasks-done.md",
                "# 498-a\n\n- [x] T02 [kind: docs/tooling] two\n      research: rendering\n      verify: DONE. b\n",
            ),
        ],
    );
    moved(&root, &base);
    assert_eq!(
        copied(&root, &first),
        format!("A\trust/a.rs\nA\t{HOME}/note.md\nM\t{HOME}/tasks/F498.T03.md\nA\t{HOME}/tasks/F498.T04.md")
    );
    assert_eq!(at(&root, &format!("{HOME}/note.md")), "of F498/plan.md\n");
    assert_eq!(
        copied(&root, &second),
        format!("D\t{HOME}/tasks/F498.T02.md\nM\t{HOME}/tasks/F498.T04.md\nA\t{HOME}/tasks/closed/F498.T02.md")
    );
    let four = at(&root, &format!("{HOME}/tasks/F498.T04.md"));
    assert!(four.contains("title: four, edited\n"), "{four}");
    let two = at(&root, &format!("{HOME}/tasks/closed/F498.T02.md"));
    assert!(two.contains("verify: DONE. b\n"), "{two}");
}

// Would catch: a merge written again with its second parent, or as what its last commit alone changes.
#[test]
fn a_merge_cut_before_the_move_is_copied_as_what_it_brings() {
    let (_dir, root, base) = world("copies-merge");
    commit(
        &root,
        "filed",
        &[("specs/498-a/tasks.md", &format!("{TASKS}{FOUR}"))],
    );
    let side = commit(&root, "beside", &[("side.txt", "s\n")]);
    git(&root, &["checkout", "-q", "--detach", &base]);
    commit(&root, "held out", &[("held.txt", "h\n")]);
    git(&root, &["merge", "-q", "--no-ff", "-m", "the merge", &side]);
    let merge = git(&root, &["rev-parse", "HEAD"]);
    moved(&root, &base);
    assert_eq!(
        copied(&root, &merge),
        format!("A\tside.txt\nA\t{HOME}/tasks/F498.T04.md")
    );
    assert_eq!(git(&root, &["show", "-s", "--format=%P"]).len(), 40);
}

// Would catch: a task filed a second time, or no copy made where the tip holds all of it.
#[test]
fn a_task_the_moved_tip_holds_is_not_filed_again_and_its_copy_is_still_made() {
    let (_dir, root, base) = world("copies-held");
    let work = format!("{TASKS}{FOUR}");
    let sha = commit(&root, "filed", &[("specs/498-a/tasks.md", &work)]);
    moved(&root, &base);
    let four = format!("{HOME}/tasks/F498.T04.md");
    let same = task("F498.T04", "title: four\ntype: bug", "");
    commit(&root, "filed there", &[(&four, &same)]);
    assert_eq!(copied(&root, &sha), "");
    assert_eq!(at(&root, &four), same);
}

// Would catch: a stop answered as a copy, or a tip moved by it.
#[test]
fn a_copy_that_conflicts_with_the_moved_tip_is_none_and_the_tip_stands() {
    let (_dir, root, base) = world("copies-conflict");
    let work = TASKS.replace("three", "trois");
    let sha = commit(&root, "the work", &[("specs/498-a/tasks.md", &work)]);
    moved(&root, &base);
    let three = format!("{HOME}/tasks/F498.T03.md");
    let theirs = task("F498.T03", "title: tres\ntype: chore", "");
    let tip = commit(&root, "later", &[(&three, &theirs)]);
    assert_eq!(pick_copy(&root, &sha), Ok(None));
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), tip);
    assert_eq!(
        git(&root, &["diff", "--name-only", "--diff-filter=U"]),
        three
    );
}

// Would catch: an added file left in a directory a held-out change made, the base it is followed from being the parent written again.
#[test]
fn a_file_added_where_a_held_out_change_moved_its_directory_follows_it_on_a_moved_tip() {
    let (_dir, root, base) = world("copies-follow");
    git(&root, &["checkout", "-q", "--detach", &base]);
    let base = commit(&root, "code", &[("old/src/a.rs", "fn a() {}\n")]);
    std::fs::create_dir_all(root.join("new")).unwrap();
    git(&root, &["mv", "old/src", "new/src"]);
    git(&root, &["commit", "-qm", "held out"]);
    let sha = commit(
        &root,
        "the work",
        &[
            ("new/src/a/tests.rs", "fn t() {}\n"),
            ("specs/498-a/note.md", "n\n"),
        ],
    );
    let tip = moved(&root, &base);
    let said = pick_copy(&root, &sha).unwrap().unwrap();
    assert_eq!(
        said,
        ["moved: new/src/a/tests.rs -> old/src/a/tests.rs (499 T27)"]
    );
    assert_eq!(
        git(&root, &["diff", "--name-status", &tip, "HEAD"]),
        format!("A\told/src/a/tests.rs\nA\t{HOME}/note.md")
    );
}

// What is said of a kept ref, by git's exit and words. A write that git refuses is tested in `fixup_carry/tests/carried.rs`.

use super::unkept;

// A ref that git wrote adds no words. One it did not is said on one line, with git's reason (or that it gave none, as where git could
// not start) and the command that keeps the commit.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.fixup_ends_with_batch.
#[test]
fn only_a_ref_that_git_did_not_write_is_said() {
    assert_eq!(unkept(Some(0), "warning: x", "refs/k", "c0ffee"), "");
    let by_hand = "): keep the commit before git prunes it, git update-ref refs/k c0ffee";
    assert_eq!(
        unkept(Some(128), "fatal: a\n  lock\n", "refs/k", "c0ffee"),
        format!("; BUT refs/k was NOT written (fatal: a lock{by_hand}")
    );
    assert_eq!(
        unkept(None, "", "refs/k", "c0ffee"),
        format!("; BUT refs/k was NOT written (git gave no reason{by_hand}")
    );
}

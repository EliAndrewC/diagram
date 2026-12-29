// `COORDINATOR_ONLY_ORCHESTRATES.archive_merge`, the hand merge of an archive: while a merge is in progress in the coordinator's
// tree (its `MERGE_HEAD`), a write under `specs/open/features/<feature>/archive/` is refused even with the escape or its permit, the refusal
// naming `git merge --abort` then `make archive-split F=<feature>`; with no merge, the guard's other rules judge it.

use serde_json::json;

use super::{ask, bash, edit, event, put, refused};
use karo_text::layout::own_git_dir;

const PART: &str = "specs/open/features/477-lane-builder-followups/archive/plan-03.md";
const ROUTE: &str =
    "git merge --abort, then make archive-split F=477 (it writes the parts and index.json whole)";

// `world`'s layout with a merge begun in the coordinator's tree: `MERGE_HEAD` in the tree's own git directory.
fn merging(tag: &str) -> (karo_os::tempdir::TempDir, std::path::PathBuf) {
    let (dir, clone) = super::world(tag);
    put(&clone.join(PART), "x\n");
    put(&own_git_dir(&clone).join("MERGE_HEAD"), "abc\n");
    (dir, clone)
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.archive_merge.
#[test]
fn a_write_under_an_archive_while_a_merge_is_in_progress_is_refused_even_escaped() {
    let (_dir, clone) = merging("archive-merge");
    let escaped = format!("COORDINATOR_EDIT_OK=\"merging the archive\" sed -i 's/a/b/' {PART}");
    assert!(refused(&bash(&clone, &escaped), ROUTE));
    assert!(refused(
        &bash(&clone, &format!("git checkout --theirs {PART}")),
        ROUTE
    ));
    let index = "specs/open/features/477-lane-builder-followups/archive/index.json";
    assert!(refused(
        &bash(&clone, &format!("echo '{{}}' > {index}")),
        "BLOCKED: "
    ));
    // the Edit tool, its permit open, is refused too
    assert!(bash(&clone, "COORDINATOR_EDIT_OK=\"a stated reason\" true").is_empty());
    assert!(refused(&edit(&clone, PART), ROUTE));
    let input = json!({"file_path": clone.join(PART), "content": "y"});
    assert!(refused(
        &ask(&event("Write", &input, &clone), &clone, 1000.0),
        ROUTE
    ));
    // an archive of a feature under `specs/closed/features/`
    let moved = "specs/closed/features/477-lane-builder-followups/archive/plan-03.md";
    put(&clone.join(moved), "x\n");
    assert!(refused(&edit(&clone, moved), ROUTE));
    // the refusal names the path and the merge it found
    assert!(refused(
        &edit(&clone, PART),
        &format!("BLOCKED: {PART} - a merge is in progress")
    ));
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.archive_merge.
#[test]
fn with_no_merge_or_outside_an_archive_the_rules_stand_as_before() {
    let (_dir, clone) = merging("archive-no-merge");
    // in a merge, a write outside an archive is judged by the other rules: the escape passes it
    let other = "COORDINATOR_EDIT_OK=\"one typo fixed\" sed -i 's/a/b/' specs/open/features/461-lane/plan.md";
    assert!(bash(&clone, other).is_empty());
    // a read of the archive is no write
    assert!(bash(&clone, &format!("grep -n T01 {PART}")).is_empty());
    std::fs::remove_file(own_git_dir(&clone).join("MERGE_HEAD")).unwrap();
    // no merge: the escape passes the archive's write, and bare it is refused
    let escaped = format!("COORDINATOR_EDIT_OK=\"a hand fix\" sed -i 's/a/b/' {PART}");
    assert!(bash(&clone, &escaped).is_empty());
    let bare = bash(&clone, &format!("sed -i 's/a/b/' {PART}"));
    assert!(refused(&bare, &format!("BLOCKED: {PART}")));
    assert!(!refused(&bare, ROUTE));
}

// A git write naming the archive directory `specs/open/features/<f>/archive` itself - a checkout of one side, an escaped one or a bare discard
// - hand-merges every part under it, so a merge in progress refuses it as it does a file under it, naming the route.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.archive_merge.
#[test]
fn a_git_write_of_the_archive_directory_itself_while_a_merge_is_in_progress_is_refused() {
    let (_dir, clone) = merging("archive-merge-dir");
    let dir = "specs/open/features/477-lane-builder-followups/archive";
    for cmd in [
        format!("COORDINATOR_EDIT_OK=\"merging the archive\" git checkout --theirs {dir}"),
        format!("git checkout --theirs {dir}"),
        format!("git checkout -- {dir}/"),
        format!("git checkout -- {dir}"),
    ] {
        let got = bash(&clone, &cmd);
        assert!(refused(&got, ROUTE), "{cmd}: {got:?}");
        assert!(refused(&got, &format!("BLOCKED: {dir}")), "{cmd}: {got:?}");
    }
}

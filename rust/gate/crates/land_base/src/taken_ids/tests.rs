// A task id put on a second task line between two commits is named; one standing already, or a change elsewhere, is not.

use karo_gate_core::ci::fixtures::{git, put};

use super::introduced;
use crate::testkit::{held::repo, TASKS};

const TASKS_MD: &str = "specs/open/features/451-x/tasks.md";

// The testkit's lines, ticked: no reader takes an open line, so an id on one is never on a second.
fn ticked() -> String {
    TASKS.replace("- [ ]", "- [x]")
}

// Asserts SPEC_WORKING_FILES_WHOLE.new_double_id_stops_a_move.
#[test]
fn an_id_put_on_a_second_line_is_named_and_one_already_standing_is_not() {
    let (_dir, root) = repo("taken-ids");
    let base = git(&root, &["rev-parse", "HEAD"]);
    // the line put again after the last task, the first copy left where it stood; ticked ones, since no reader takes an open line
    put(
        &root,
        TASKS_MD,
        &format!("{}- [x] T10 ten\n- [x] T9 nine\n", ticked()),
    );
    put(&root, "rust/lib.rs", "fn b() {}\n");
    git(&root, &["commit", "-qam", "the box again"]);
    let dup = git(&root, &["rev-parse", "HEAD"]);
    let said = introduced(&root, &base, &dup).unwrap();
    assert_eq!(said.len(), 1, "{said:?}");
    let first = &said[0];
    let named = first.starts_with("feature 451: task id T9 is on two task lines at ");
    assert!(named, "{first}");
    // the archive is read with tasks.md: an id ticked there and filed again is taken too
    put(
        &root,
        "specs/open/features/451-x/tasks-done.md",
        "- [x] T10 ten\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "archived"]);
    let archived = git(&root, &["rev-parse", "HEAD"]);
    let said = introduced(&root, &dup, &archived).unwrap();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("task id T10 "), "{}", said[0]);
    // a duplicate standing at the earlier commit is not the later one's; nor is a change outside the tasks
    put(&root, "rust/lib.rs", "fn c() {}\n");
    put(&root, "specs/open/features/451-x/spec.md", "# spec\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "code"]);
    let later = git(&root, &["rev-parse", "HEAD"]);
    assert!(introduced(&root, &archived, &later).unwrap().is_empty());
    // a commit git does not hold
    assert!(introduced(&root, "0123456789", &later).is_err());
}

// Asserts SPEC_WORKING_FILES_WHOLE.new_double_id_stops_a_move.
#[test]
fn a_pair_of_two_widths_already_standing_is_not_named_when_its_lines_swap() {
    // T076 and T76 stand as one id; a commit that moves them so the other form comes second adds no second line
    let (_dir, root) = repo("taken-ids-widths");
    put(
        &root,
        TASKS_MD,
        &format!("{}- [x] T076 a unit\n- [x] T76 withdrawn\n", ticked()),
    );
    git(&root, &["commit", "-qam", "the pair"]);
    let pair = git(&root, &["rev-parse", "HEAD"]);
    put(
        &root,
        TASKS_MD,
        &format!("{}- [x] T76 withdrawn\n- [x] T076 a unit\n", ticked()),
    );
    git(&root, &["commit", "-qam", "swapped"]);
    let swapped = git(&root, &["rev-parse", "HEAD"]);
    assert!(introduced(&root, &pair, &swapped).unwrap().is_empty());
}

// Asserts SPEC_WORKING_FILES_WHOLE.new_double_id_stops_a_move.
#[test]
fn a_task_s_own_file_under_the_id_of_a_line_is_named() {
    // 528's T92, 2026-12-25: a line written by hand on `staging`, and a file that another tree's filing had taken the id for
    let (_dir, root) = repo("taken-ids-file");
    put(&root, TASKS_MD, &ticked());
    git(&root, &["commit", "-qam", "ticked"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let file = "---\nid: F451.T9\ntitle: another task\ntype: Lane\n---\n\nWhy.\n";
    put(&root, "specs/open/features/451-x/tasks/F451.T9.md", file);
    git(&root, &["add", "-A"]);
    // the tree a commit would be made of, asked before the commit is
    let tree = git(&root, &["write-tree"]);
    let said = introduced(&root, &base, &tree).unwrap();
    assert_eq!(said.len(), 1, "{said:?}");
    let named = said[0].starts_with("feature 451: task id T9 is on two task lines at ");
    assert!(named, "{said:?}");
}

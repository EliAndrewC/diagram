// A hand-in's tree that gives a second task the id of a ticked line is refused; one whose file has an id of its own is not.

use karo_gate_core::ci::fixtures::{commit, git, put};
use karo_gate_land_base::testkit::held::repo;

use super::refused;

// Asserts SPEC_WORKING_FILES_WHOLE.new_double_id_stops_a_move.
#[test]
fn a_file_under_the_id_of_a_ticked_line_is_refused_and_one_of_its_own_id_is_not() {
    let (_dir, root) = repo("own-tick-twice");
    let done = "specs/open/features/451-x/tasks-done.md";
    commit(&root, done, "- [x] T9 ticked as a line\n");
    let base = git(&root, &["rev-parse", "HEAD"]);
    let own = |id: &str| format!("---\nid: F451.{id}\ntitle: a find\n---\n\nWhy.\n");
    put(
        &root,
        "specs/open/features/451-x/tasks/F451.T70.md",
        &own("T70"),
    );
    assert_eq!(refused(&root, &base), Ok(()));
    put(
        &root,
        "specs/open/features/451-x/tasks/F451.T9.md",
        &own("T9"),
    );
    let why = refused(&root, &base).unwrap_err();
    let says = "feature 451: task id T9 is on two task lines at ";
    assert!(why.starts_with(says), "{why}");
    assert_eq!(why.lines().count(), 1, "{why}");
}

//! 477 T42, RED FIRST: a late note (`folded::LATE`) the builder's own tree held - in front of it in `make plan-section` - is
//! cleared of its mark in the hand-in's commit, so the tick archives it with its task as built; one the tree did not hold keeps it.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_plan::plan::folded::{FOLDED, LATE};

use super::{clear, commit, handed, handed_out, landed, pool, DONE};

const AT: &str = "specs/9001-x/tasks.md";

#[test]
fn a_late_note_the_tree_held_is_handed_in_unmarked_and_one_it_did_not_keeps_its_mark() {
    let (_dir, root, tree) = pool("hand-in-late");
    let seen = format!("- [ ] T01 one\n{FOLDED}a quote{LATE}b2 held T01]\n");
    commit(&root, "a note", &[(AT, &seen)]);
    handed_out(&root, &tree);
    // filed while the tree was held: not in the tree, so not seen
    let unseen = format!("{seen}{FOLDED}a slip{LATE}t01 held T01]\n");
    commit(&root, "a later note", &[(AT, &unseen)]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    let text = git(&root, &["show", &format!("{DONE}:{AT}")]);
    let want = format!("- [ ] T01 one\n{FOLDED}a quote\n{FOLDED}a slip{LATE}t01 held T01]");
    assert_eq!(text, want);
    assert!(said.stdout.contains("a quote"), "{}", said.stdout);
}

// The work kept through an index of git's own, which the hand-in goes on with.

use std::cell::Cell;
use std::process::Command;
use std::rc::Rc;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::tests::{at_head, on_git, pool};
use super::super::super::{none as clear, run};

// The work is read and written to git's store once, as it is kept, and an edit made after that is still in the commit. Would catch a
// hand-in that stages the whole work again for its scratch commit, and one that takes the kept index for what the tree holds now.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.hand_in_work_kept.
#[test]
fn the_work_is_staged_once_and_an_edit_made_since_goes_in_with_it() {
    on_git();
    for edited in [false, true] {
        let (_dir, root, tree) = pool("hand-in-staged-once");
        at_head(&tree);
        put(&tree, "rust/new.rs", "fn one() {}\n");
        let (adds, commits) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        let (added, at) = (Rc::clone(&adds), tree.clone());
        let seen = move |cmd: &Command, _: &str| {
            let has = |w: &str| cmd.get_args().any(|x| x == w);
            if has("add") && has("rust/new.rs") {
                added.set(added.get() + 1);
            }
            // the first is the kept work's: the edit comes once its index is written
            if has("commit-tree") && commits.replace(1) == 0 && edited {
                put(&at, "rust/new.rs", "fn edited_since() {}\n");
            }
            None
        };
        l7r_os::spawn::answering(Some(Rc::new(seen)));
        let args = ["T01".to_owned(), "9001".to_owned()];
        let said = run(&args, &tree, ("9001 T01: the work", "", ""), &clear);
        l7r_os::spawn::answering(None);
        assert_eq!(said.code, 0, "{}", said.stderr);
        assert_eq!(adds.get(), 1 + usize::from(edited));
        let text = git(&root, &["show", "refs/heads/staging:rust/new.rs"]);
        assert_eq!(text.contains("edited_since"), edited);
    }
}

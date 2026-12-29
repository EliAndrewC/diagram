// A `make task-add` still running in the builder's tree while `make builder-done` runs holds the tree's lock
// (`karo_gate_task_add::task_add::in_flight`), so the hand-in waits for its end and carries what it kept, never a file half checked.

use super::{done, handed_at_head, landed, pool};
use karo_gate_core::ci::fixtures::{git, put};

// Would catch a hand-in that commits the tree while a filing is still writing in it.
#[test]
fn a_hand_in_waits_for_a_filing_that_runs_and_carries_what_it_kept() {
    let (_dir, root, tree) = pool("hand-in-stray");
    super::world::real_locks();
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let own = "specs/open/features/451-x/tasks/F451.T50.md";
    let at = tree.clone();
    let filing = karo_gate_task_add::task_add::in_flight::hold(&tree).unwrap();
    assert!(filing.is_some());
    // the filing's last act before it lets the lock go
    let ends = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        put(&at, own, "---\nid: F451.T50\ntitle: a find\n---\n");
        drop(filing);
    });
    let said = handed_at_head(&tree, &super::clear);
    ends.join().unwrap();
    landed(&said);
    assert_eq!(done(&root).1, format!("rust/held.rs\n{own}"));
}

// The filings' lock that cannot be taken (a directory stands at its path): the hand-in refuses and does nothing.
#[test]
fn a_filing_lock_that_cannot_be_taken_refuses_the_hand_in() {
    let (_dir, root, tree) = pool("hand-in-stray-lock");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let gitdir = std::path::PathBuf::from(git(&tree, &["rev-parse", "--absolute-git-dir"]));
    std::fs::create_dir_all(gitdir.join("karo-filing.lock")).unwrap();
    let said = handed_at_head(&tree, &super::clear);
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert!(
        said.stderr.contains("hand-in: refused - nothing done"),
        "{}",
        said.stderr
    );
    assert!(!super::holds(&root, super::DONE));
}

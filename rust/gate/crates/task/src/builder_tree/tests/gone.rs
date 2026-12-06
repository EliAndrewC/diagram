//! A tree git cannot name (lane-74's fix-up r118): its credential file not copied, its store of rendered messages not emptied, its
//! pre-warm not started, and its work never read as landed - each said or passed over, nothing failing the handout.

use l7r_gate_core::ci::fixtures::git;
use l7r_shared::builder_pool;

use super::{common_of, coordinator_entry, env, layout_world, words};
use crate::builder_tree::{credentials, empty_messages, run, tree_git_dir};

#[test]
fn a_tree_git_cannot_name_is_passed_over_and_said() {
    let (dir, root) = layout_world("pool-gone");
    let lone = dir.join("lone");
    std::fs::create_dir_all(&lone).unwrap();
    assert!(tree_git_dir(&lone).is_err());
    // the clone has a credential file, the tree no git directory to copy it into
    std::fs::write(common_of(&root).join(credentials::FILE), "dummy\n").unwrap();
    assert!(!credentials::carry(&common_of(&root), &lone));
    let mut notes = String::new();
    empty_messages(&lone, &mut notes);
    let said = notes.contains("store of rendered guard messages was not emptied");
    assert!(said, "{notes}");
    // a held tree with no git directory: its work is never landed, so the push releases nothing
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let held = builder_pool::Tree {
        tree: lone.clone(),
        feature: "9001".to_owned(),
        tasks: vec!["T01".to_owned()],
        since: String::new(),
    };
    builder_pool::write(&common_of(&root), &[coordinator_entry(&root), held]).unwrap();
    let pushed = run(&words(&["pushed"]), &root, &env(&dir));
    assert_eq!((pushed.code, pushed.stderr.as_str()), (0, ""));
    assert_eq!(builder_pool::read(&common_of(&root))[0].tasks, ["T01"]);
}

/// A clone whose git fails hands out no tree, saying why (463 T96), read at a directory the test names (lane-74's fix-up r118).
#[test]
fn a_clone_whose_git_fails_reads_as_switches_unread() {
    let dir = crate::tests::repo("pool-env-git-fails");
    let root = crate::tests::root_of(&dir);
    std::fs::write(common_of(&root).join("config"), "[[[bad\n").unwrap();
    let e = crate::builder_tree::Env::at(&root);
    let unread = e.knobs.starts_with("the clone's switches cannot be read: ")
        && e.knobs.contains("bad config");
    assert!(unread, "{}", e.knobs);
    assert!(e.origin && !e.develop && !e.staged);
}

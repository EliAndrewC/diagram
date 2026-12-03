//! `make pool-hold` (468 T130): a hold set with its reason, listed, lifted by name or whole, refused without a reason or with words
//! that name no task, outside a repository; and a builder's tree taken for a held task - cold, then warm - lifting it.

use l7r_shared::pool_hold;

use super::run;
use crate::builder_tree::tests::{env, words, world};
use crate::builder_tree::{self};

#[test]
fn a_hold_is_set_listed_and_lifted() {
    let (_dir, root) = world("pool-hold-verb");
    let common = root.join(".git");
    let r = |tasks: &str, reason: &str, clear: bool| {
        run(&root, tasks, reason, clear, "2026-12-03T11:10:00Z")
    };
    assert_eq!(r("", "", false).stdout, "pool-hold: nothing held\n");
    let no = r("9001 T01", "go", false);
    assert_eq!(no.code, 2);
    assert!(
        no.stderr.contains("REASON=\"<why it waits"),
        "{}",
        no.stderr
    );
    let bad = r("T01", "the GM's go", false);
    assert!(
        bad.code == 2 && bad.stderr.contains("names no feature"),
        "{}",
        bad.stderr
    );
    let held = r("9001 T01 T02", "a round-two pick, the GM's go", false);
    assert_eq!(held.code, 0, "{}", held.stderr);
    assert!(
        held.stdout.contains("held 9001 T01, 9001 T02"),
        "{}",
        held.stdout
    );
    assert_eq!(
        r("", "", false).stdout,
        "pool-hold: 9001 T01 held since 2026-12-03T11:10:00Z - a round-two pick, the GM's go\npool-hold: 9001 T02 held since 2026-12-03T11:10:00Z - a round-two pick, the GM's go\n"
    );
    assert!(r("9001 T02", "", true).stdout.contains("lifted 9001 T02"));
    assert!(r("9001 T02", "", true).stdout.contains("nothing lifted"));
    assert!(r("", "", true).stdout.contains("lifted 9001 T01"));
    assert!(pool_hold::read(&common).is_empty());
    // a hold that cannot be written is said
    std::fs::create_dir_all(pool_hold::path(&common).join("x")).unwrap();
    let unwritten = r("9001 T01", "the GM's go", false);
    assert!(
        unwritten.code == 1 && unwritten.stderr.contains("not written"),
        "{}",
        unwritten.stderr
    );
    // the binary's verb, its words from the environment (no POOL_HOLD_* set in a test): the hold listed
    let listed = crate::cli("pool-hold", &[], &root);
    assert_eq!(
        (listed.code, listed.stdout.as_str()),
        (0, "pool-hold: nothing held\n")
    );
    // no repository: refused
    let none = l7r_shared::tempdir::TempDir::new("pool-hold-none");
    assert_eq!(run(&none, "", "", false, "t").code, 2);
}

#[test]
fn a_tree_taken_for_a_held_task_lifts_it() {
    let (dir, root) = world("pool-hold-go");
    let common = root.join(".git");
    let mut e = env(&dir);
    e.prewarm = false;
    let names = pool_hold::parse("9001 T01 T02 T03").unwrap();
    pool_hold::set(&common, &names, "the GM's go", "t").unwrap();
    // cold: a new tree
    let first = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    assert!(
        first
            .stderr
            .contains("9001 T01 lifted from make pool-hold's hold"),
        "{}",
        first.stderr
    );
    let _ = builder_tree::run(&words(&["release", "T01", "9001"]), &root, &e);
    // warm: the freed tree
    let again = builder_tree::run(&words(&["take", "T02", "9001"]), &root, &e);
    assert!(again.stderr.contains("9001 T02 lifted"), "{}", again.stderr);
    let left: Vec<String> = pool_hold::read(&common)
        .into_iter()
        .map(|h| h.name)
        .collect();
    assert_eq!(left, ["9001 T03"]);
    // a task not held says nothing
    assert_eq!(super::go(&common, &["T09".to_owned()], "9001"), "");
}

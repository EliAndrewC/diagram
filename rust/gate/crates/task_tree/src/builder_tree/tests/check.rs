// The correctness tier's tree, made once by `builder-tree check` under the reserved holder `check`: no handout takes it, the cap
// does not count it, and no task names the word. It is brought to the commit asked (by default `staging`, else HEAD) over whatever
// it held, made again where it is gone from disk, and dropped only while its runner does not live.

use std::path::Path;

use karo_gate_core::ci::fixtures::{commit, git, put};

use super::{common_of, env, layout_world, pool_of, words};
use crate::builder_tree::run;

fn registry(root: &Path) -> String {
    std::fs::read_to_string(common_of(root).join("builder-pool.json")).unwrap_or_default()
}

#[test]
fn the_correctness_tier_s_tree_is_made_once_held_by_check_and_outside_the_cap() {
    let (dir, root) = layout_world("pool-check");
    let mut e = env(&dir);
    e.cap = 1;
    let tree = dir.join("repo/.worktrees/check");
    let tree_text = tree.to_string_lossy().into_owned();
    let made = run(&words(&["check"]), &root, &e);
    assert_eq!(made.code, 0, "{}", made.stderr);
    assert_eq!(made.stdout, format!("{tree_text}\n"));
    assert!(
        made.stderr.contains("is made, held by check"),
        "{}",
        made.stderr
    );
    assert!(registry(&root).contains("\"check\""));
    // no staging branch: the clone's HEAD
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    // the builders' reading leaves it out, and the cap of 1 is one builder's tree beside it
    assert!(pool_of(&root).is_empty());
    let b1 = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(b1.code, 0, "{}", b1.stderr);
    assert_ne!(b1.stdout, made.stdout);
    let full = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert!(full.stderr.contains("at its cap of 1"), "{}", full.stderr);
    assert!(!full.stderr.contains(".worktrees/check"), "{}", full.stderr);
    let listed = run(&words(&["list"]), &root, &e);
    assert!(
        listed
            .stdout
            .contains("(the cap), and the correctness tier's tree"),
        "{}",
        listed.stdout
    );
    // the word is reserved
    for asked in [&["take", "check", "9001"][..], &["release", "check"]] {
        let said = run(&words(asked), &root, &e);
        assert!(
            said.stderr
                .contains("`lane`, `check` and `coordinator` are"),
            "{asked:?}: {}",
            said.stderr
        );
    }
    // a worktree named -check is no builder's to adopt
    let other = dir.join("other-check");
    git(
        &root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &other.to_string_lossy(),
        ],
    );
    let adopted = run(
        &words(&["adopt", &other.to_string_lossy(), "T09", "9001"]),
        &root,
        &e,
    );
    assert_eq!(adopted.code, 2, "{}", adopted.stdout);
    // asked again: the same tree, no second made, whatever it held gone, at the commit asked - staging's by default
    put(&tree, "stray.txt", "left behind\n");
    commit(&root, "next.txt", "next\n");
    let next = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/heads/staging", &next]);
    let again = run(&words(&["check"]), &root, &e);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert_eq!(
        (again.stdout.as_str(), again.stderr.as_str()),
        (made.stdout.as_str(), "")
    );
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), next);
    assert!(!tree.join("stray.txt").exists());
    assert_eq!(registry(&root).matches("\"check\"").count(), 1);
    let at = run(&words(&["check", &head]), &root, &e);
    assert_eq!(at.code, 0, "{}", at.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    let none = run(&words(&["check", "refs/heads/nothing"]), &root, &e);
    assert_eq!(none.code, 2);
    assert!(
        none.stderr
            .contains("could not be brought to refs/heads/nothing"),
        "{}",
        none.stderr
    );
}

// Asserts BUILDER_TREES_FROM_POOL.removed_by_pool.
#[test]
fn the_correctness_tier_s_tree_is_made_again_where_gone_and_dropped_only_while_no_runner_lives() {
    let (dir, root) = layout_world("pool-check-gone");
    dir.real_locks();
    let mut e = env(&dir);
    let tree = dir.join("repo/.worktrees/check");
    let tree_text = tree.to_string_lossy().into_owned();
    assert_eq!(run(&words(&["check"]), &root, &e).code, 0);
    // gone from disk: made again at its path, its cache kept
    std::fs::create_dir_all(e.cache.join("check/debug")).unwrap();
    std::fs::remove_dir_all(&tree).unwrap();
    let remade = run(&words(&["check"]), &root, &e);
    assert_eq!(remade.code, 0, "{}", remade.stderr);
    assert!(
        remade
            .stderr
            .contains("was gone from disk: made again there"),
        "{}",
        remade.stderr
    );
    assert!(e.cache.join("check/debug").is_dir());
    // a file in its way: refused, saying so
    std::fs::remove_dir_all(&tree).unwrap();
    std::fs::write(&tree, "in the way\n").unwrap();
    let blocked = run(&words(&["check"]), &root, &e);
    assert_eq!(blocked.code, 2);
    assert!(
        blocked
            .stderr
            .contains("is gone from disk and could not be made there again"),
        "{}",
        blocked.stderr
    );
    std::fs::remove_file(&tree).unwrap();
    assert_eq!(run(&words(&["check"]), &root, &e).code, 0);
    // the drop: refused while its runner holds its lock, then it goes
    e.reason = "the test is done".to_owned();
    let lock_dir = common_of(&root).join("karo-lane");
    std::fs::create_dir_all(&lock_dir).unwrap();
    let lock = std::fs::File::create(lock_dir.join("check.lock")).unwrap();
    assert!(karo_os::tool::flock(&lock, "-n"));
    let while_held = run(&words(&["drop", &tree_text]), &root, &e);
    assert_eq!(while_held.code, 2);
    assert!(while_held.stderr.contains("is the correctness tier's tree and the correctness tier's runner lives - make lane-stop TIER=check first"), "{}", while_held.stderr);
    let _ = karo_os::tool::flock(&lock, "-u");
    // its supervisor's lock held with the runner's free: a restart within its grace, refused as a living runner is
    let sup = std::fs::File::create(lock_dir.join("supervise-check.lock")).unwrap();
    assert!(karo_os::tool::flock(&sup, "-n"));
    let restarting = run(&words(&["drop", &tree_text]), &root, &e);
    assert_eq!(restarting.code, 2);
    assert!(restarting.stderr.contains("is the correctness tier's tree and the correctness tier's runner is restarting under its supervisor - wait for it, then make lane-stop TIER=check first"), "{}", restarting.stderr);
    let _ = karo_os::tool::flock(&sup, "-u");
    let dropped = run(&words(&["drop", &tree_text]), &root, &e);
    assert_eq!(dropped.code, 0, "{}", dropped.stderr);
    assert!(!registry(&root).contains("\"check\""));
}

#[test]
fn a_correctness_tier_s_tree_that_cannot_be_made_is_refused_naming_it() {
    let (dir, root) = layout_world("pool-check-blocked");
    let e = env(&dir);
    std::fs::write(dir.join("repo/.worktrees/check"), "in the way\n").unwrap();
    let said = run(&words(&["check"]), &root, &e);
    assert_eq!(said.code, 2);
    assert!(said.stderr.contains("could not be made"), "{}", said.stderr);
    assert!(!registry(&root).contains("\"check\""));
}

#[test]
fn the_correctness_tier_s_tree_made_with_its_registry_unwritable_is_refused_naming_the_file() {
    let (dir, root) = layout_world("pool-check-unwritable");
    // the registry's temporary file a directory: the write fails
    std::fs::create_dir_all(common_of(&root).join("builder-pool.json.tmp/x")).unwrap();
    let said = run(&words(&["check"]), &root, &env(&dir));
    assert_ne!(said.code, 0, "{}", said.stdout);
    assert!(said.stderr.contains("builder-pool.json"), "{}", said.stderr);
    assert!(
        !said.stderr.contains("is made, held by check"),
        "{}",
        said.stderr
    );
}

// The coordinator's holder is reserved as `lane` and `check` are: no take, release, landing or adoption names it, and the registry
// is left as it was.
#[test]
fn the_coordinator_s_word_is_reserved_as_the_lane_s_and_the_check_s_are() {
    let (dir, root) = layout_world("pool-coordinator");
    let e = env(&dir);
    let before = registry(&root);
    for asked in [
        &["take", "coordinator", "9001"][..],
        &["release", "coordinator"],
        &["landed", "9001", "coordinator"],
        &[
            "adopt",
            &dir.join("repo/.worktrees/t1").to_string_lossy(),
            "T01,coordinator",
            "9001",
        ],
    ] {
        let said = run(&words(asked), &root, &e);
        // a landing's release never fails the landing: its refusal is in its words, its code 0
        let code = if asked[0] == "landed" { 0 } else { 2 };
        assert_eq!(said.code, code, "{asked:?}: {}", said.stderr);
        assert!(
            said.stderr
                .contains("`lane`, `check` and `coordinator` are"),
            "{asked:?}: {}",
            said.stderr
        );
    }
    assert_eq!(registry(&root), before);
}

// Would catch the second tree handed to a builder, one tree brought where the other was asked, or it dropped under its runner.
#[test]
fn the_tier_s_second_tree_stands_beside_the_first_and_is_nobody_else_s() {
    let (dir, root) = layout_world("pool-check-develop");
    dir.real_locks();
    let e = env(&dir);
    let first = git(&root, &["rev-parse", "HEAD"]);
    commit(&root, "next.txt", "next\n");
    let next = git(&root, &["rev-parse", "HEAD"]);
    let batch = run(&words(&["check", &next]), &root, &e);
    let second = run(&words(&["check-develop", &first]), &root, &e);
    assert_eq!(second.code, 0, "{}", second.stderr);
    let tree = dir.join("repo/.worktrees/check-develop");
    assert_eq!(second.stdout, format!("{}\n", tree.display()));
    assert!(second.stderr.contains("held by check-develop"));
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), first);
    let at = Path::new(batch.stdout.trim());
    assert_eq!(git(at, &["rev-parse", "HEAD"]), next);
    // made once, and in no builder's reading
    let again = run(&words(&["check-develop", &next]), &root, &e);
    assert_eq!((again.code, again.stderr.as_str()), (0, ""));
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), next);
    assert!(pool_of(&root).is_empty());
    let lane = common_of(&root).join("karo-lane");
    std::fs::create_dir_all(&lane).unwrap();
    let held = std::fs::File::create(lane.join("check.lock")).unwrap();
    assert!(karo_os::tool::flock(&held, "-n"));
    let mut e = env(&dir);
    e.reason = "the test's own drop".to_owned();
    let kept = run(&words(&["drop", second.stdout.trim()]), &root, &e);
    assert!(kept.stderr.contains("runner lives"), "{}", kept.stderr);
}

// The root's helpers, a scratch tree's removal, a filing's lost ids and the fixtures' own registry and hook, tested here so that this
// crate's own tests reach them and not only those of the crates above.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};

use crate::scratch_tree::standing;
use crate::testkit::held::{self, repo};
use crate::testkit::{coordinator, has, TASKS};

const TASKS_MD: &str = "specs/open/features/451-x/tasks.md";

// Catches a helper that loses a failure's words or the landing's default target.
#[test]
fn the_root_s_helpers_say_what_git_said_and_the_default_target() {
    let (_dir, root) = repo("base-helpers");
    assert_eq!(crate::io("no such file"), "no such file");
    assert_eq!(crate::name_of(&root), "repo");
    assert_eq!(crate::name_of(Path::new("/")), "");
    assert_eq!(
        crate::run_target(Path::new("/no/such/proc"), 1),
        crate::LAND
    );
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(crate::must(&root, &["rev-parse", "HEAD"]), Ok(head));
    let bad = crate::must(&root, &["rev-parse", "--verify", "no-such-ref"]).unwrap_err();
    has(&bad, "git rev-parse --verify no-such-ref failed in ");
    let common = crate::common_dir(&root).unwrap();
    assert_eq!(common, std::fs::canonicalize(root.join(".git")).unwrap());
    let outside = root.parent().unwrap().join("plain");
    std::fs::create_dir_all(&outside).unwrap();
    has(
        &crate::common_dir(&outside).unwrap_err(),
        "is no git tree: ",
    );
}

// Catches a standing tree made anew each time, one brought with an edit, an untracked or an ignored file or a half-done merge of its
// last holder, and one that keeps its build directory.
#[test]
fn a_standing_tree_is_kept_and_brought_clean_to_the_next_commit() {
    let (_dir, root) = repo("base-standing");
    let first = git(&root, &["rev-parse", "HEAD"]);
    put(&root, "docs/a.md", "a\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "a"]);
    let second = git(&root, &["rev-parse", "HEAD"]);
    let held = standing(&root, &first).unwrap();
    let at = held.at().to_path_buf();
    assert!(crate::name_of(&at).starts_with("karo-filing-0-"));
    assert_eq!(git(&at, &["rev-parse", "HEAD"]), first);
    let bin = karo_os::tool::gate_binary_in(&at.join("scripts/gates/karo-gate.sh"), None).unwrap();
    let target = bin.parent().and_then(Path::parent).unwrap().to_path_buf();
    std::fs::create_dir_all(target.join("tool")).unwrap();
    // what a killed holder leaves: a merge begun, an edit, a file untracked and one ignored
    git(&at, &["merge", "--no-ff", "--no-commit", "-q", &second]);
    put(&at, TASKS_MD, "half written\n");
    put(&at, ".gitignore", "ignored\n");
    put(&at, "ignored", "x\n");
    let admin = std::path::PathBuf::from(git(&at, &["rev-parse", "--absolute-git-dir"]));
    put(&admin, "kept-mark", "the same tree\n");
    drop(held);
    assert!(at.exists() && !target.exists());
    let again = standing(&root, "HEAD").unwrap();
    assert_eq!(again.at(), at);
    assert_eq!(git(&at, &["rev-parse", "HEAD"]), second);
    assert_eq!(git(&at, &["status", "--porcelain"]), "");
    assert!(!at.join(".gitignore").exists() && !at.join("ignored").exists());
    assert!(!admin.join("MERGE_HEAD").exists());
    assert!(admin.join("kept-mark").exists(), "the tree was made anew");
}

// Catches two holders in one standing tree, and a tree that cannot be brought to the commit - a killed git's lock on its index, its
// directory gone, its `.git` gone - left so.
#[test]
fn a_standing_tree_has_one_holder_and_a_broken_one_is_made_again() {
    let (_dir, root) = repo("base-standing-broken");
    // two holders at once: the lock is the real one
    held::locks_real();
    let one = standing(&root, "HEAD").unwrap();
    let two = standing(&root, "HEAD").unwrap();
    assert_ne!(one.at(), two.at());
    drop(two);
    let at = one.at().to_path_buf();
    drop(one);
    let admin = std::path::PathBuf::from(git(&at, &["rev-parse", "--absolute-git-dir"]));
    let whole = || {
        let held = standing(&root, "HEAD").unwrap();
        assert_eq!(held.at(), at);
        assert_eq!(git(&at, &["status", "--porcelain"]), "");
        assert!(at.join(TASKS_MD).is_file());
    };
    put(&admin, "index.lock", "");
    whole();
    std::fs::remove_dir_all(&at).unwrap();
    whole();
    std::fs::remove_file(at.join(".git")).unwrap();
    whole();
    has(
        &standing(&root, "no-such-ref").err().unwrap(),
        "git rev-parse --verify no-such-ref^{commit} failed in ",
    );
}

// Catches a tree taken by its number where another that is free stands on the commit already, each then moved the whole way at every turn
// between two branches; and a tree left out because one beside it cannot be told of.
#[test]
fn the_free_standing_tree_with_the_fewest_files_to_change_is_taken() {
    let (_dir, root) = repo("base-standing-near");
    // each tree's `HEAD` is read from its file
    karo_held_git::mirrored(&root);
    held::locks_real();
    let first = git(&root, &["rev-parse", "HEAD"]);
    for n in 0..5 {
        put(&root, &format!("docs/{n}.md"), "a\n");
    }
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "five"]);
    let far = git(&root, &["rev-parse", "HEAD"]);
    put(&root, "docs/0.md", "b\n");
    git(&root, &["commit", "-qam", "one more"]);
    let one = standing(&root, &first).unwrap();
    let two = standing(&root, &far).unwrap();
    let (low, high) = (one.at().to_path_buf(), two.at().to_path_buf());
    drop((one, two));
    assert_eq!(standing(&root, "HEAD").unwrap().at(), high);
    assert_eq!(standing(&root, &first).unwrap().at(), low);
    // the nearest held: the other is taken, not a third made
    let held = standing(&root, "HEAD").unwrap();
    assert_eq!(standing(&root, "HEAD").unwrap().at(), low);
    drop(held);
    // a commit git does not hold: by number
    let admin = std::path::PathBuf::from(git(&high, &["rev-parse", "--absolute-git-dir"]));
    put(&admin, "HEAD", &format!("{}\n", "1".repeat(40)));
    assert_eq!(standing(&root, "HEAD").unwrap().at(), low);
}

// Catches a standing tree still held after its holder ended, by the copy of its lock's open file that a child another thread was starting
// had inherited: the next taker went on to a second tree.
#[test]
fn a_standing_tree_let_go_is_free_whatever_child_holds_a_copy_of_its_lock() {
    let (_dir, root) = repo("base-standing-copied");
    let held = standing(&root, "HEAD").unwrap();
    let at = held.at().to_path_buf();
    let copy = held.lock.try_clone().unwrap();
    drop(held);
    assert_eq!(standing(&root, "HEAD").unwrap().at(), at);
    drop(copy);
}

// Catches a spared staged path still counted as a commit somebody began, or every git a step asks not recorded.
#[test]
fn a_spared_staged_path_is_no_begun_commit_and_every_git_is_recorded() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.filing_spares_tick.
    let (_dir, root) = repo("base-sparing");
    put(&root, "rust/new.rs", "fn n() {}\n");
    git(&root, &["add", "rust/new.rs"]);
    let (all, asked) = crate::unfinished::asked(|| crate::unfinished::refusals(&root).unwrap());
    assert_eq!(all.len(), 1, "{all:?}");
    assert!(!asked.is_empty());
    let spared = crate::unfinished::refusals_sparing(&root, &|p| p == "rust/new.rs").unwrap();
    assert!(spared.is_empty(), "{spared:?}");
}

// Catches the fixture's registry losing an entry it holds, or growing a second coordinator.
#[test]
fn the_fixtures_registry_keeps_one_coordinator() {
    let (_dir, root) = repo("base-fixtures");
    coordinator(&root);
    coordinator(&root);
    let pool = karo_text::builder_pool::read_all(&root.join(".git"));
    assert_eq!(pool.iter().filter(|t| t.coordinator()).count(), 1);
}

mod e2e;

// A filing holds the clone's commit lock while it runs, so that no other agent's filing or commit overlaps it in the same tree; and a tree
// that a stopped filing left at `staging`'s tip goes back to its own commit over untracked copies of that commit's own files. Were those
// copies in the way of the checkout, the tree would stay at the tip with its own commits on no ref.

use std::cell::Cell;
use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::{file, file_committed, onto};
use super::{World, STAGED};

// The lock the tier-cycle's commits in the tree wait on, in the tree's own git directory.
fn lock_of(tree: &Path) -> PathBuf {
    PathBuf::from(git(tree, &["rev-parse", "--absolute-git-dir"])).join("l7r-clone-commit.lock")
}

// Whether another writer could take the tree's commit lock within `wait` seconds. A lock let go reads held a moment longer, while a
// child another test's thread forked holds its file, so the ask after a filing waits; the ask inside one does not.
fn free(tree: &Path, wait: f64) -> bool {
    l7r_os::tool::flock_within(&lock_of(tree), wait)
        .unwrap()
        .is_some()
}

// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.one_committer_at_a_time.
#[test]
fn a_filing_holds_the_clone_s_commit_lock_while_it_runs() {
    let w = World::new("file-staged-locked", STAGED);
    crate::held::locks_real();
    w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    super::with_task(&w.root, "T10");
    let (root, seen) = (w.root.clone(), Cell::new(None));
    let writer = || seen.set(Some(free(&root, 0.0)));
    let said = file(&w.root, "451: T10 filed", &super::own("T10"), Some(&writer));
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(seen.get(), Some(false), "the lock was free mid-filing");
    assert!(free(&w.root, 10.0), "the lock outlived the filing");
    // COMMITTED=1, the tier-cycle's own filing, holds it too
    w.hand_in(&[("rust/second.rs", "fn s() {}\n")]);
    super::with_task(&w.root, "T11");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "451: T11 filed"]);
    let said = file_committed(&w.root, Some(&writer));
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(seen.get(), Some(false), "the lock was free mid-filing");
}

#[test]
fn the_clone_goes_back_to_its_commit_over_untracked_copies_of_its_own_files() {
    let w = World::new("file-staged-back", STAGED);
    let tip = w.rev(STAGING);
    put(
        &w.root,
        "specs/open/features/482-new/request.md",
        "# Request\n",
    );
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "482: request.md"]);
    let head = w.rev("HEAD");
    // the stopped merge's leftovers: the clone at staging's tip, the held draft on disk, untracked
    git(&w.root, &["checkout", "-q", "--detach", &tip]);
    put(
        &w.root,
        "specs/open/features/482-new/request.md",
        "# Request\n",
    );
    // beside it, a draft the commit has nothing of, and one whose name holds a line end, which git's lists cannot ask: both are left
    let drafts = ["a-draft.md", "two\nlines.md"];
    drafts.map(|d| put(&w.root, d, "draft\n"));
    let note = onto(&w.root, &tip, &head);
    assert_eq!(note, Ok(None));
    assert_eq!(w.rev("HEAD"), head);
    drafts.map(|d| std::fs::remove_file(w.root.join(d)).unwrap());
    assert_eq!(git(&w.root, &["status", "--porcelain"]), "");
    // a file in the way that is not the commit's own text is another writer's: kept, the checkout's refusal said
    git(&w.root, &["checkout", "-q", "--detach", &tip]);
    put(
        &w.root,
        "specs/open/features/482-new/request.md",
        "# Another writer's\n",
    );
    let why = onto(&w.root, &tip, &head).unwrap_err();
    assert!(why.contains("would be overwritten"), "{why}");
    assert_eq!(w.rev("HEAD"), tip);
    let kept =
        std::fs::read_to_string(w.root.join("specs/open/features/482-new/request.md")).unwrap();
    assert_eq!(kept, "# Another writer's\n");
}

// A copy of the commit's own file that cannot be removed (its directory read-only) leaves the clone where it stands, the removal's
// failure said with its path.
#[test]
fn a_copy_of_its_own_file_that_cannot_be_removed_is_said() {
    use std::os::unix::fs::PermissionsExt;
    let w = World::new("file-staged-back-stuck", STAGED);
    let tip = w.rev(STAGING);
    put(
        &w.root,
        "specs/open/features/482-new/request.md",
        "# Request\n",
    );
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "482: request.md"]);
    let head = w.rev("HEAD");
    git(&w.root, &["checkout", "-q", "--detach", &tip]);
    put(
        &w.root,
        "specs/open/features/482-new/request.md",
        "# Request\n",
    );
    let dir = w.root.join("specs/open/features/482-new");
    let mode = |m| std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(m)).unwrap();
    mode(0o555);
    let why = onto(&w.root, &tip, &head);
    mode(0o755);
    let why = why.unwrap_err();
    assert!(
        why.starts_with("specs/open/features/482-new/request.md: "),
        "{why}"
    );
    assert_eq!(w.rev("HEAD"), tip);
}

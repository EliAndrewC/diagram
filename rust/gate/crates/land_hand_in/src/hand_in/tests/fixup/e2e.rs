// The tests on real git: the repository in memory runs no hook, and the live `builder-green.sh` starts a git of its own.

use super::super::on_git;
use super::*;

#[test]
fn a_fix_up_s_hand_in_refuses_with_the_work_left_in_the_tree() {
    on_git();
    let (_dir, root, tree, base) = awaiting("fixup-refused");
    // nothing to commit: the tree's own refusal
    let empty = handed(&tree, &clear);
    assert_eq!(empty.code, 2);
    has(&empty.stderr, "refused - nothing to commit in ");
    put(&tree, REACH, "fn reach() {}\n");
    // a commit git refuses: nothing committed, nothing left staged
    let hook = root.join(".git/hooks/pre-commit");
    write_executable(&hook, "#!/bin/sh\necho no >&2\nexit 1\n");
    let said = handed(&tree, &clear);
    refused(
        &root,
        &tree,
        &base,
        &said,
        1,
        "hand-in: git commit failed in ",
    );
    assert_eq!(git(&tree, &["diff", "--cached", "--name-only"]), "");
    std::fs::remove_file(&hook).unwrap();
    // a ref git will not move: the commit left unreferenced, the work back uncommitted on the base
    let hook = root.join(".git/hooks/reference-transaction");
    write_executable(
        &hook,
        "#!/bin/sh\n[ \"$1\" = prepared ] || exit 0\nwhile read -r old new name; do case \"$name\" in refs/l7r/batch/*) exit 1 ;; esac; done\nexit 0\n",
    );
    let said = handed(&tree, &clear);
    let why = format!(
        "hand-in: refused - nothing handed in: {AT} could not be moved from the batch's base "
    );
    refused(&root, &tree, &base, &said, 2, &why);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), base);
    std::fs::remove_file(&hook).unwrap();
    // a commit made by hand: HEAD is not the base
    commit(
        &tree,
        "by hand",
        &[("rust/x/tests/hand.rs", "fn hand() {}\n")],
    );
    put(&tree, "rust/x/tests/more.rs", "fn more() {}\n");
    let said = handed(&tree, &clear);
    let why = format!("a commit made by hand stands there. Put its work back uncommitted on the base (git -C {} reset -q --soft {base})", tree.display());
    refused(&root, &tree, &base, &said, 2, &why);
    // the batch's ref moved off its base: the entry is no longer open
    git(&tree, &["reset", "-q", "--soft", &base]);
    let other = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", AT, &other]);
    let said = handed(&tree, &clear);
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    has(
        &said.stderr,
        "was briefed as a batch's fix-up (repair r1), and that entry is no longer open",
    );
    has(
        &said.stderr,
        "make builder-tree-release T=T01 F=9001 frees it",
    );
    assert!(held(&root) && !holds(&root, DONE));
}

// A superseded batch's fix-up the tree cannot commit - nothing there, or a commit git refuses - is refused as any tree is, the tree
// held, the way to free it named.
#[test]
fn a_superseded_batch_s_fix_up_the_tree_cannot_commit_is_refused_the_tree_held() {
    on_git();
    let (_dir, root, tree, _base) = awaiting("fixup-superseded-empty");
    let lane = root.join(".git/l7r-lane/lane.jsonl");
    let text = std::fs::read_to_string(&lane).unwrap();
    let ended =
        "{\"event\": \"landed\", \"batch\": \"9001-1\", \"ended\": {\"why\": \"superseded\"}}\n";
    put(&root, ".git/l7r-lane/lane.jsonl", &format!("{text}{ended}"));
    git(&root, &["update-ref", "-d", AT]);
    let said = handed(&tree, &clear);
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    has(
        &said.stderr,
        "hand-in: batch 9001-1 was ended by the lane as superseded",
    );
    has(&said.stderr, "refused - nothing to commit in ");
    has(
        &said.stderr,
        "make builder-tree-release T=T01 F=9001 frees the tree",
    );
    assert!(held(&root) && !holds(&root, DONE));
    // a commit git refuses: nothing committed, nothing left staged, the tree still held
    put(&tree, REACH, "fn reach() {}\n");
    let hook = root.join(".git/hooks/pre-commit");
    write_executable(&hook, "#!/bin/sh\nexit 1\n");
    let said = handed(&tree, &clear);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    has(
        &said.stderr,
        "so fix-up r1's work goes onto no batch; git commit failed in ",
    );
    assert_eq!(git(&tree, &["diff", "--cached", "--name-only"]), "");
    assert!(held(&root) && !holds(&root, DONE));
    // a commit made whose ref git refuses: undone, its work in the tree still
    std::fs::remove_file(&hook).unwrap();
    let lock = root.join(".git").join(format!("{CARRIED}.lock"));
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::write(&lock, "").unwrap();
    let head = git(&tree, &["rev-parse", "HEAD"]);
    let said = handed(&tree, &clear);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    has(&said.stderr, "was made but could not be kept at its ref (");
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    assert!(tree.join(REACH).exists());
    assert!(held(&root) && !holds(&root, CARRIED));
}

// Would catch a fix-up handed in with a crate nobody tested; the green `make crate-checks` keeps is enough for it.
#[test]
fn a_fix_up_is_handed_in_only_with_a_green_over_its_crates() {
    on_git();
    let (_dir, root, tree, base) = awaiting("fixup-green");
    put(&tree, "scripts/gates/builder-green.sh", "#!/bin/sh\n");
    put(&tree, "rust/x/Cargo.toml", "[package]\n");
    put(&tree, "rust/x/src/lib.rs", "fn x() {}\n");
    let said = handed(&tree, &clear);
    refused(&root, &tree, &base, &said, 2, "CRATE=\"rust/x\"");
    super::super::super::confirmed::tests::green(&tree, &["--tests", "x"]);
    let said = handed(&tree, &clear);
    assert_eq!(said.code, 0, "{}", said.stderr);
}

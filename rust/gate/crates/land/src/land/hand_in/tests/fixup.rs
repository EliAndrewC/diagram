//! A batch's fix-up handed in (461 T155): one commit on the batch as carried, the batch's ref moved onto it - no done ref, no
//! hand-in line, no first pass - and each way it refuses with the work left in the tree.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::{write_executable, Reply};
use l7r_shared::builder_queue::repairs;
use l7r_shared::tempdir::TempDir;

use super::{commit, handed, has, held, holds, pool, Asked, DONE, SCRATCH};

const AT: &str = "refs/l7r/batch/9001-1";

/// [`pool`]'s world with batch 9001-1 awaiting its fix-up (repair r1), kept at [`AT`], the tree handed out there and briefed as
/// `fixup` for it; the batch's base beside them.
fn awaiting(tag: &str) -> (TempDir, PathBuf, PathBuf, String) {
    let (dir, root, tree) = pool(tag);
    // the batch as carried: a commit the clone's HEAD does not hold
    let files = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let base = git(
        &root,
        &["commit-tree", &files, "-p", "HEAD", "-m", "as carried"],
    );
    git(&root, &["update-ref", AT, &base]);
    git(&tree, &["checkout", "-q", "--detach", &base]);
    put(
        &root,
        ".git/l7r-lane/repairs.jsonl",
        "{\"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"fixup\", \"ejected\": [], \"batch\": \"9001-1\", \"why\": \"fixup\", \"units\": [\"rust/x lint\"], \"attempt\": \"/a.log\"}\n",
    );
    put(
        &root,
        ".git/l7r-lane/lane.jsonl",
        &format!("{{\"event\": \"batch\", \"batch\": \"9001-1\", \"changes\": [\"aaa\"]}}\n{{\"event\": \"fixup\", \"batch\": \"9001-1\", \"repair\": \"r1\", \"base\": \"{base}\", \"ref\": \"{AT}\", \"carried\": [\"aaa\"]}}\n"),
    );
    // the batch's own hand-in, and the fix-up's brief
    put(
        &root,
        ".git/builder-pool.log",
        &format!("{{\"event\": \"done\", \"detail\": \"9001 T01\", \"commit\": \"aaa\", \"handed_in\": true}}\n{{\"event\": \"brief\", \"tree\": \"{}\", \"detail\": \"9001 T01\", \"kind\": \"fixup\", \"repair\": \"r1\"}}\n", tree.display()),
    );
    (dir, root, tree, base)
}

/// A first pass that refuses everything: a fix-up never asks it.
fn never(_: &Asked) -> Vec<String> {
    vec!["the first pass was asked of a fix-up".to_owned()]
}

/// A refusal with nothing handed in: the ref still at the base, no done ref, the tree held, its work uncommitted there.
fn refused(root: &Path, tree: &Path, base: &str, said: &Reply, code: i32, why: &str) {
    assert_eq!((said.code, said.stdout.as_str()), (code, ""));
    has(&said.stderr, why);
    assert_eq!(git(root, &["rev-parse", AT]), base);
    assert!(!holds(root, DONE) && held(root));
    assert!(!git(tree, &["status", "--porcelain"]).is_empty());
}

#[test]
fn a_fix_up_s_hand_in_is_one_commit_on_the_batch_moved_onto_its_ref() {
    let (_dir, root, tree, base) = awaiting("fixup-hand-in");
    put(&tree, "rust/x/tests/reach.rs", "fn reach() {}\n");
    let said = handed(&tree, "origin", &never);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    // exactly what the lane's `fixup::arrived` reads: ONE commit on the ref whose first parent is the base
    let tip = git(&root, &["rev-parse", AT]);
    assert_eq!(git(&root, &["rev-parse", &format!("{AT}^")]), base);
    assert_eq!(
        git(&root, &["log", "-1", "--format=%s", AT]),
        "9001 T01: the work"
    );
    assert_eq!(
        git(&root, &["show", "--name-only", "--format=", AT]),
        "rust/x/tests/reach.rs"
    );
    let first = format!("hand-in: the batch's fix-up (repair r1, batch 9001-1) committed as ONE commit on the batch as carried, {}\nbuilder-done: {} committed as {} (\"9001 T01: the work\"), the batch's ONE fix-up: {AT} moved onto it", &base[..10], tree.display(), &tip[..10]);
    assert!(said.stdout.starts_with(&first), "{}", said.stdout);
    // no hand-in of the queue: no done ref, no scratch ref, no `handed_in` line - and the entry is answered, the tree free
    assert!(!holds(&root, DONE) && !holds(&root, SCRATCH));
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    let done = log
        .lines()
        .rfind(|l| l.contains("\"event\":\"done\""))
        .unwrap();
    let want = format!("\"commit\":\"{tip}\",\"repair_of\":\"r1\"}}");
    assert!(done.ends_with(&want) && !done.contains("handed_in"));
    assert!(repairs::open(&root.join(".git")).is_empty());
    assert!(!held(&root));
}

#[test]
fn a_fix_up_s_hand_in_refuses_with_the_work_left_in_the_tree() {
    let (_dir, root, tree, base) = awaiting("fixup-refused");
    // nothing to commit: the tree's own refusal
    let empty = handed(&tree, "origin", &never);
    assert_eq!(empty.code, 2);
    has(&empty.stderr, "refused - nothing to commit in ");
    put(&tree, "rust/x/tests/reach.rs", "fn reach() {}\n");
    // a commit git refuses: nothing committed, nothing left staged
    let hook = root.join(".git/hooks/pre-commit");
    write_executable(&hook, "#!/bin/sh\necho no >&2\nexit 1\n");
    let said = handed(&tree, "origin", &never);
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
    let said = handed(&tree, "origin", &never);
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
    let said = handed(&tree, "origin", &never);
    let why = format!("a commit made by hand stands there. Put its work back uncommitted on the base (git -C {} reset -q --soft {base})", tree.display());
    refused(&root, &tree, &base, &said, 2, &why);
    // the batch's ref moved off its base: the entry is no longer open
    git(&tree, &["reset", "-q", "--soft", &base]);
    let other = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", AT, &other]);
    let said = handed(&tree, "origin", &never);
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

// The work applied onto its base from the tree that stands at the work (`apply_onto`), as a hand-in does it: joined in git's store and
// checked out once. What it leaves is what the base checked out and the work picked back would leave, a conflict included.

use std::path::Path;

use super::super::super::tests::has;
use super::super::super::unfinished::asked;
use super::super::apply::{apply, apply_onto, Applied};
use super::{commit, git, put, trees, with_line, TASKS_MD};

fn head(tree: &Path) -> String {
    git(tree, &["rev-parse", "HEAD"])
}

// Where `tree` stands: its HEAD, its status, and its index as a tree.
fn stands(tree: &Path) -> [String; 3] {
    [
        head(tree),
        git(tree, &["status", "--porcelain"]),
        git(tree, &["write-tree"]),
    ]
}

// How many `git` commands among `every` are `verb`.
fn count(every: &[Vec<String>], verb: &str) -> usize {
    every.iter().filter(|a| a.iter().any(|w| w == verb)).count()
}

// Catches a join that loses, adds or changes a file against the pick: an edit, a new file, a deleted one and a merged tasks.md, beside
// the base's own commits.
#[test]
fn the_joined_apply_stages_what_the_pick_would() {
    let (_dir, root, builder) = trees("joined-same");
    commit(&root, "first", &[("rust/gone.rs", "fn gone() {}\n")]);
    let first = head(&root);
    git(&builder, &["checkout", "-q", "--detach", &first]);
    commit(&root, "own", &[("rust/own.rs", "fn own() {}\n")]);
    git(&builder, &["rm", "-q", "rust/gone.rs"]);
    let work = [
        ("rust/lib.rs", "fn builder() {}\n"),
        ("rust/held.rs", "fn held() {}\n"),
        (TASKS_MD, &*with_line("T05")),
    ];
    commit(&builder, "T05: code", &work);
    let (sha, base) = (head(&builder), head(&root));
    let picked = apply(&root, &sha, false);
    assert!(
        matches!(picked, Ok(Applied::Verified { files: 3, .. })),
        "{picked:?}"
    );
    assert_eq!(apply_onto(&builder, &sha, &base, false), picked);
    assert_eq!(stands(&builder), stands(&root));
    assert_eq!(head(&builder), base);
    assert!(builder.join("rust/own.rs").exists() && !builder.join("rust/gone.rs").exists());
}

// Catches the base checked out before the work: each checkout looks at every file of the tree.
#[test]
fn the_joined_apply_asks_for_one_checkout() {
    let (_dir, root, builder) = trees("joined-once");
    commit(&root, "own", &[("rust/own.rs", "fn own() {}\n")]);
    commit(&builder, "T05", &[("rust/held.rs", "fn held() {}\n")]);
    let (sha, base) = (head(&builder), head(&root));
    let (said, every) = asked(|| apply_onto(&builder, &sha, &base, false));
    assert!(
        matches!(said, Ok(Applied::Verified { files: 1, .. })),
        "{said:?}"
    );
    let counts = (count(&every, "checkout"), count(&every, "cherry-pick"));
    assert_eq!(counts, (1, 0), "{every:?}");
}

// Catches a conflict left otherwise than the pick leaves it, which is what the builder resolves and a resumed hand-in reads.
#[test]
fn a_conflict_is_left_as_the_pick_leaves_it() {
    let (_dir, root, builder) = trees("joined-conflict");
    let work = [
        ("rust/lib.rs", "fn builder() {}\n"),
        ("rust/held.rs", "fn held() {}\n"),
    ];
    commit(&builder, "T05", &work);
    commit(&root, "own", &[("rust/lib.rs", "fn clone() {}\n")]);
    let (sha, base) = (head(&builder), head(&root));
    let picked = apply(&root, &sha, false).unwrap();
    assert!(matches!(picked, Applied::Conflict(_)), "{picked:?}");
    assert_eq!(apply_onto(&builder, &sha, &base, false), Ok(picked));
    let status = git(&root, &["status", "--porcelain"]);
    assert_eq!(status, "A  rust/held.rs\nUU rust/lib.rs");
    assert_eq!(git(&builder, &["status", "--porcelain"]), status);
    assert_eq!(head(&builder), base);
    let text = std::fs::read_to_string(builder.join("rust/lib.rs")).unwrap();
    has(&text, "<<<<<<<");
}

// An edit in the checkout's way is never written over unless the caller said so, and work begun in the tree is no place to apply onto.
#[test]
fn an_edit_in_the_way_refuses_the_apply_and_force_writes_over_it() {
    let (_dir, root, builder) = trees("joined-in-the-way");
    commit(&root, "own", &[("rust/lib.rs", "fn own() {}\n")]);
    commit(&builder, "T05", &[("rust/held.rs", "fn held() {}\n")]);
    let (sha, base) = (head(&builder), head(&root));
    put(&builder, "rust/lib.rs", "fn half_done() {}\n");
    let why = apply_onto(&builder, &sha, &base, false).unwrap_err();
    has(&why, "git checkout -q --detach ");
    assert_eq!(head(&builder), sha);
    let text = || std::fs::read_to_string(builder.join("rust/lib.rs")).unwrap();
    assert_eq!(text(), "fn half_done() {}\n");
    let said = apply_onto(&builder, &sha, &base, true);
    assert!(
        matches!(said, Ok(Applied::Verified { files: 1, .. })),
        "{said:?}"
    );
    assert_eq!(text(), "fn own() {}\n");
    // the work staged there now is a commit somebody began
    let said = apply_onto(&builder, &sha, &base, false);
    assert!(matches!(said, Ok(Applied::Refused(_))), "{said:?}");
}

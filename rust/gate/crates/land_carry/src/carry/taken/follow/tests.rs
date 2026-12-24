// A file that a pick adds follows its directory where a held-out change moved that directory.

use l7r_gate_core::ci::fixtures::{commit, git, put};

use crate::held::begun as repo;

use super::super::pick_copy;
use super::{follow, went};

// A change moves `old/src` to `new/src`, as a crate split does, and a merge on top of it edits `new/src/a.rs` and adds
// `new/src/a/t/tests.rs`, in a directory the base never held. Picked onto the chain without the move, the edit and the new file must
// both land under `old/src`, with the moved file said. Were anything left under `new/`, cargo would read it as a crate with no
// `Cargo.toml`.
#[test]
fn a_file_the_pick_adds_where_a_held_out_move_took_its_directory_follows_its_siblings() {
    let dir = repo("land-follow");
    commit(&dir, "old/src/a.rs", "fn a() {}\n");
    commit(&dir, "old/src/a/k.rs", "fn k() {}\n");
    commit(&dir, "old/Cargo.toml", "[package]\n");
    let chain = git(&dir, &["rev-parse", "HEAD"]);
    std::fs::create_dir_all(dir.join("new")).unwrap();
    git(&dir, &["mv", "old/src", "new/src"]);
    git(&dir, &["commit", "-qm", "the split"]);
    put(&dir, "new/src/a.rs", "fn a() {}\n\n#[cfg(test)]\nmod t;\n");
    commit(&dir, "new/src/a/t/tests.rs", "#[test]\nfn t() {}\n");
    let merge = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["checkout", "-q", "--detach", &chain]);
    let said = pick_copy(&dir, &merge).unwrap().unwrap();
    assert_eq!(
        said,
        ["moved: new/src/a/t/tests.rs -> old/src/a/t/tests.rs (499 T27)"]
    );
    let files = git(&dir, &["ls-tree", "-r", "--name-only", "HEAD"]);
    assert!(!files.contains("new/"), "{files}");
    assert!(files.contains("old/src/a/t/tests.rs"), "{files}");
    assert!(git(&dir, &["show", "HEAD:old/src/a.rs"]).contains("mod t;"));
    assert_eq!(git(&dir, &["status", "--porcelain"]), "");
}

// What stays where git laid it: a file at the top, a file in a directory new to both sides, a file whose new path is taken, and the
// files of a root commit, which has no first parent to read a move from.
#[test]
fn a_file_with_no_moved_directory_or_a_taken_place_stays_where_git_laid_it() {
    let dir = repo("land-follow-stays");
    commit(&dir, "old/src/a.rs", "fn a() {}\n");
    let chain = git(&dir, &["rev-parse", "HEAD"]);
    std::fs::create_dir_all(dir.join("new")).unwrap();
    git(&dir, &["mv", "old/src", "new/src"]);
    git(&dir, &["commit", "-qm", "the split"]);
    put(&dir, "top.txt", "top\n");
    put(&dir, "fresh/x.txt", "x\n");
    commit(&dir, "new/src/q/b.rs", "fn b() {}\n");
    let change = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["checkout", "-q", "--detach", &chain]);
    // `old/src/q/b.rs` stands already: the pick's `new/src/q/b.rs` is left
    commit(&dir, "old/src/q/b.rs", "fn b() {}\n");
    let said = pick_copy(&dir, &change).unwrap().unwrap();
    assert!(said.is_empty(), "{said:?}");
    let files = git(&dir, &["ls-tree", "-r", "--name-only", "HEAD"]);
    for f in ["top.txt", "fresh/x.txt", "new/src/q/b.rs"] {
        assert!(files.lines().any(|x| x == f), "{f}: {files}");
    }
    let root = git(&dir, &["rev-list", "--max-parents=0", "HEAD"]);
    assert_eq!(follow(&dir, &root), Ok(Vec::new()));
}

#[test]
fn a_directory_s_files_moved_to_one_place_name_it_and_to_none_or_several_name_none() {
    let r = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    let one = [
        r("n/s/a.rs", "o/s/a.rs"),
        r("n/s/k/b.rs", "o/s/k/b.rs"),
        r("z/c.rs", "y/c.rs"),
    ];
    assert_eq!(went("n/s", &one).as_deref(), Some("o/s"));
    let two = [r("n/s/a.rs", "o/s/a.rs"), r("n/s/b.rs", "p/b.rs")];
    assert_eq!(went("n/s", &two), None);
    // renamed within its directory, or under another file name: the directory went nowhere
    assert_eq!(went("n/s", &[r("n/s/a.rs", "n/s/b.rs")]), None);
    assert_eq!(went("n/s", &[r("n/s/a.rs", "o/s/b.rs")]), None);
    assert_eq!(went("n/s", &[]), None);
}

// A directory that the held-out change removed, its files renamed nowhere, names no place to go: the pick's new file stays.
#[test]
fn a_file_whose_directory_was_removed_stays_where_git_laid_it() {
    let dir = repo("land-follow-removed");
    commit(&dir, "n/a.rs", "fn a() {}\n");
    let base = git(&dir, &["rev-parse", "HEAD"]);
    commit(&dir, "n/c.rs", "fn c() {}\n");
    let change = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["checkout", "-q", "--detach", &base]);
    git(&dir, &["rm", "-q", "n/a.rs"]);
    git(&dir, &["commit", "-qm", "n removed"]);
    let said = pick_copy(&dir, &change).unwrap().unwrap();
    assert!(said.is_empty(), "{said:?}");
    let files = git(&dir, &["ls-tree", "-r", "--name-only", "HEAD"]);
    assert!(files.lines().any(|x| x == "n/c.rs"), "{files}");
}

// A move that cannot be made: a file stands where the new directory goes, or the picked file left the tree before its `git mv`.
#[test]
fn a_move_that_cannot_be_made_is_an_error_naming_it() {
    let dir = repo("land-follow-refused");
    commit(&dir, "old/src/a.rs", "fn a() {}\n");
    commit(&dir, "old/src/a/k.rs", "fn k() {}\n");
    let chain = git(&dir, &["rev-parse", "HEAD"]);
    std::fs::create_dir_all(dir.join("new")).unwrap();
    git(&dir, &["mv", "old/src", "new/src"]);
    git(&dir, &["commit", "-qm", "the split"]);
    commit(&dir, "new/src/a/t/tests.rs", "#[test]\nfn t() {}\n");
    let merge = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["checkout", "-q", "--detach", &chain]);
    git(&dir, &["cherry-pick", "-n", "-m", "1", &merge]);
    // a file where the directory `old/src/a/t` would be made
    put(&dir, "old/src/a/t", "in the way\n");
    let err = follow(&dir, &merge).unwrap_err();
    assert!(err.starts_with("old/src/a/t/tests.rs: "), "{err}");
    std::fs::remove_file(dir.join("old/src/a/t")).unwrap();
    // the picked file gone from the work tree: git cannot move it
    std::fs::remove_file(dir.join("new/src/a/t/tests.rs")).unwrap();
    let err = follow(&dir, &merge).unwrap_err();
    assert!(err.starts_with("git mv: "), "{err}");
}

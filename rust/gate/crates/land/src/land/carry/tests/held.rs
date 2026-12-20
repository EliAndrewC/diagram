// A carried file whose change HEAD already holds (461 T73): the review ledger's rows, appended by the builder, already in the clone
// among others - by another route, its union driver merging the pick to HEAD's own text, so the carry moves nothing there and HEAD's
// blob is not the commit's. Met carrying 461 T21 (230b5c0c9d, 2026-11-27) and at the lane's batch 462-1 (1136054db4, 2026-11-28).

use std::fmt::Write as _;
use std::path::PathBuf;

use l7r_base::tempdir::TempDir;

use super::super::super::tests::has;
use super::super::super::unfinished::tests::repo;
use super::super::apply::{apply, verified, Applied};
use super::super::{change_held, holds_change, missing, Form};
use super::{carried, commit, git};

const LEDGER: &str = "docs/records/review-ledger/2026-11.md";

// A clone whose ledger holds rows a and b under the union driver; a builder's commit adding x and y and `rust/held.rs`; then the
// clone given x and y with w after them, as the lane's base held 462 T549's rows: the clone, the builder and the builder's sha.
fn world(tag: &str) -> (TempDir, PathBuf, PathBuf, String) {
    let (dir, root) = repo(tag);
    commit(
        &root,
        "the ledger",
        &[
            (
                ".gitattributes",
                "docs/records/review-ledger/*.md merge=union\n",
            ),
            (LEDGER, "| a |\n| b |\n"),
        ],
    );
    let builder = dir.join("builder");
    let path = builder.to_string_lossy().into_owned();
    git(&root, &["worktree", "add", "-q", "-b", "builder", &path]);
    commit(
        &builder,
        "T73: code",
        &[
            ("rust/held.rs", "fn held() {}\n"),
            (LEDGER, "| a |\n| b |\n| x |\n| y |\n"),
        ],
    );
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    commit(
        &root,
        "its rows by another route",
        &[(LEDGER, "| a |\n| b |\n| x |\n| y |\n| w |\n")],
    );
    (dir, root, builder, sha)
}

#[test]
fn a_carry_whose_ledger_rows_head_already_holds_among_others_is_verified() {
    let (_dir, root, builder, _) = world("carry-held-rows");
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""));
    has(&out, "its 2 non-spec file(s) in HEAD");
    assert_eq!(
        std::fs::read_to_string(root.join(LEDGER)).unwrap(),
        "| a |\n| b |\n| x |\n| y |\n| w |\n"
    );
}

#[test]
fn a_file_whose_change_head_holds_is_held_and_one_head_lacks_still_is_not() {
    let (_dir, root, _builder, sha) = world("carry-held-missing");
    let head = git(&root, &["rev-parse", "HEAD"]);
    let lacks = Ok((2, vec!["rust/held.rs".to_owned()]));
    assert_eq!(missing(&root, &sha, &head, &[], Form::Commit), lacks);
    // the no-commit form reads the working tree: the same file held there, the same one lacking
    assert_eq!(missing(&root, &sha, &head, &[], Form::NoCommit), lacks);
    // HEAD's rows taken out again: the ledger no longer held
    commit(&root, "rows gone", &[(LEDGER, "| a |\n| b |\n| w |\n")]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    let both = vec![
        "docs/records/review-ledger/2026-11.md".to_owned(),
        "rust/held.rs".to_owned(),
    ];
    assert_eq!(
        missing(&root, &sha, &head, &[], Form::Commit),
        Ok((2, both))
    );
}

#[test]
fn a_change_is_held_by_its_lines_counted_never_by_a_reorder_or_a_common_line_alone() {
    let parent = "a\n}\nb\n";
    // added rows held among others, and a removed line gone
    assert!(holds_change(parent, "a\n}\nb\nx\n", "a\n}\nw\nb\nx\nv\n"));
    assert!(holds_change(parent, "a\n}\n", "a\n}\nw\n"));
    // an added row missing, a removed line still there
    assert!(!holds_change(parent, "a\n}\nb\nx\n", "a\n}\nb\nw\n"));
    assert!(!holds_change(parent, "a\n}\n", "a\n}\nb\nw\n"));
    // a common line added: held only where HEAD has as many of it as the commit's file
    assert!(!holds_change(parent, "a\n}\nb\n}\n", "a\n}\nb\nw\n"));
    assert!(holds_change(parent, "a\n}\nb\n}\n", "}\na\n}\nb\n"));
    // a reorder changes no count: held by no count
    assert!(!holds_change(parent, "b\n}\na\n", parent));
}

// 467 T47's predecessor walk asks nothing of a root commit (`sha^` unknown): a file the root commit left otherwise than HEAD holds
// it is not held.
#[test]
fn a_root_commit_s_file_head_rewrote_is_not_held_and_no_predecessor_is_asked() {
    let (_dir, root) = repo("carry-held-root");
    let base = git(&root, &["rev-parse", "HEAD"]);
    commit(&root, "rewritten", &[("rust/lib.rs", "fn b() {}\n")]);
    assert_eq!(
        change_held(&root, &base, "rust/lib.rs", Form::Commit),
        Ok(false)
    );
}

// A MODIFY/DELETE RESOLVED AS THE BASE'S DELETION (477 T65): the builder edits `rust/lib.rs`, the base deletes it, the no-commit
// apply stops on it unmerged, and the builder resolves it by keeping the deletion (`git rm`) - met by 479 T18 (scratch 0bb1beb9ab,
// 2026-12-07), its resume refused "does not hold the applied commit's" the file. The deletion the resolution kept is held; a file
// the commit edits that the base still holds, dropped from the working tree, is not.
#[test]
fn a_file_the_base_deleted_and_the_resolution_kept_deleted_is_held() {
    let (_dir, root, builder) = super::trees("held-base-deleted");
    commit(
        &builder,
        "T65: code",
        &[
            ("rust/lib.rs", "fn builder() {}\n"),
            ("rust/held.rs", "fn held() {}\n"),
        ],
    );
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    git(&root, &["rm", "-q", "--", "rust/lib.rs"]);
    git(&root, &["commit", "-qm", "the base retires it"]);
    assert!(matches!(
        apply(&root, &sha, false),
        Ok(Applied::Conflict(_))
    ));
    git(&root, &["rm", "-q", "--", "rust/lib.rs"]);
    assert_eq!(verified(&root, &sha, &[]), Ok(Ok(2)));
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(
        missing(&root, &sha, &head, &[], Form::Commit).map(|m| m.1),
        Ok(vec!["rust/held.rs".to_owned()])
    );
    // the commit's new file dropped as well: the base never held it, so its absence is no kept deletion
    git(&root, &["rm", "-q", "--cached", "--", "rust/held.rs"]);
    std::fs::remove_file(root.join("rust/held.rs")).unwrap();
    assert_eq!(
        verified(&root, &sha, &[]),
        Ok(Err(vec![
            "the working tree does not hold the applied commit's rust/held.rs".to_owned()
        ]))
    );
}

// A DELETION THE BASE NEVER MADE (477 T70, the tier review's f336 on 477 T65): the builder starts from a tree holding
// `rust/staged.rs` that the landing tree has not received, and edits it; the apply stops on a modify/delete, and the hand
// `git rm` drops the edit. The base never held the file - the merge base of `before` and the commit lacks it - so the absence is
// no kept deletion: the file is not held.
#[test]
fn a_deletion_the_base_never_made_is_not_held() {
    let (_dir, root, builder) = super::trees("held-never-based");
    commit(
        &builder,
        "staging's file",
        &[("rust/staged.rs", "fn staged() {}\n")],
    );
    commit(
        &builder,
        "T70: code",
        &[("rust/staged.rs", "fn staged() { builder() }\n")],
    );
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    assert!(matches!(
        apply(&root, &sha, false),
        Ok(Applied::Conflict(_))
    ));
    git(&root, &["rm", "-q", "--", "rust/staged.rs"]);
    assert_eq!(
        verified(&root, &sha, &[]),
        Ok(Err(vec![
            "the working tree does not hold the applied commit's rust/staged.rs".to_owned()
        ]))
    );
}

// The file the work moves in the cases below, at its base's path and at the work's.
const OLD: &str = "rust/shared/src/policy/bundle.rs";
const NEW: &str = "rust/shared/queue/src/policy/bundle.rs";

// 494 T40's shape: the module's text, its crate and its directory the base's or the work's; most of it the same in both, as the real
// two were (95% and 93%), so git reads the move as one.
fn module(krate: &str, dir: &str) -> String {
    let rest: String = (0..20).fold(String::new(), |mut folded, n| {
        let _ = writeln!(folded, "// What stands, line {n}.");
        folded
    });
    format!("{rest}// The bundle is at most [`{krate}::brief::JOBS_MAX`] tasks.\nuse std::path::Path;\n\npub fn touches(line: &str) -> bool {{\n    {krate}::brief::mechanism(line)\n}}\n\npub fn file() -> &'static Path {{\n    Path::new(\"{dir}/src/policy.rs\")\n}}\n")
}

// The base holding [`OLD`], the builder's commit moving it to [`NEW`] as `text`, then - where `retired` - the base deleting it at
// the old path; the work applied onto the base and its copy dropped from the tree. The tree and the commit.
fn moved_away(tag: &str, text: &str, retired: bool) -> (TempDir, PathBuf, String) {
    let (dir, root, builder) = super::trees(tag);
    let was = module("crate", "rust/shared");
    commit(&root, "the module", &[(OLD, &was)]);
    let tip = git(&root, &["rev-parse", "HEAD"]);
    git(&builder, &["merge", "-q", "--ff-only", &tip]);
    git(&builder, &["rm", "-q", "--", OLD]);
    commit(&builder, "T40: the split", &[(NEW, text)]);
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    if retired {
        git(&root, &["rm", "-q", "--", OLD]);
        git(&root, &["commit", "-qm", "the base retires it"]);
    }
    let applied = apply(&root, &sha, false);
    assert_eq!(matches!(applied, Ok(Applied::Conflict(_))), retired);
    git(&root, &["rm", "-q", "-f", "--", NEW]);
    (dir, root, sha)
}

// What the no-commit form's end says where the work's copy at [`NEW`] is dropped and not held.
fn dropped() -> Result<usize, Vec<String>> {
    Err(vec![format!(
        "the working tree does not hold the applied commit's {NEW}"
    )])
}

// A FILE THE WORK MOVED AND THE BASE DELETED (494 T54): 494 T40 moved `policy/bundle.rs` into a new crate, re-pathed alone, while
// 494 T43 deleted it at its old path; the deletion kept, T40's hand-in read as dropping its own file and cost an arbiter's ruling
// (ask:494-t40-bundle-deleted). The deletion is found at the path the work moved the file from, so it is held.
#[test]
fn a_file_the_work_moved_and_the_base_deleted_is_held() {
    let text = module("l7r_lane", "rust/shared/queue");
    let (_dir, root, sha) = moved_away("held-moved-deleted", &text, true);
    assert_eq!(verified(&root, &sha, &[]), Ok(Ok(2)));
}

// ...and one the work changed beyond its paths is the work's own, lost: refused, named.
#[test]
fn a_moved_file_the_work_also_changed_is_not_held_by_the_base_s_deletion() {
    let text = module("l7r_lane", "rust/shared/queue").replace("(line)\n", "(line) || true\n");
    let (_dir, root, sha) = moved_away("held-moved-changed", &text, true);
    assert_eq!(verified(&root, &sha, &[]), Ok(dropped()));
}

// ...as is a moved file the base still holds at its old path: no deletion to keep.
#[test]
fn a_moved_file_the_base_still_holds_dropped_from_the_tree_is_not_held() {
    let text = module("l7r_lane", "rust/shared/queue");
    let (_dir, root, sha) = moved_away("held-moved-standing", &text, false);
    assert_eq!(verified(&root, &sha, &[]), Ok(dropped()));
}

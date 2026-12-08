//! 477 T219, RED FIRST: off a `develop` start, a held filing's own merges refused every handout. While 468 T13 holds a spec draft
//! back, each `make file-staged` gives `staging` a one-parent copy of the filing less the held directory and moves the clone to its
//! own commit merged with that copy (the land crate's `held::kept`), so `staging..HEAD` grows by the filing's commit and its merge
//! each time though `staging` holds both changes: the clone on 2026-12-08 listed 14 (7 kept merges, 7 spec-only commits) where by
//! content one commit, 482's held drafts, was lacked. Counted by content ([`crate::lacked`]), the draft still left out.

use l7r_gate_core::ci::fixtures::{commit, git};

use super::{env, layout_world, words};
use crate::builder_tree::run;

const STAGING: &str = "refs/heads/staging";

/// One held filing of the clone's HEAD: `staging` gets HEAD's tree less `specs/482-held` as a commit over its tip, and the clone
/// moves to HEAD merged with it, the drafts kept in its tree.
fn file_held(root: &std::path::Path) {
    let head = git(root, &["rev-parse", "HEAD"]);
    let head = head.trim();
    git(root, &["checkout", "-q", "--detach", STAGING]);
    git(root, &["checkout", "-q", head, "--", "."]);
    git(root, &["rm", "-rq", "--cached", "specs/482-held"]);
    std::fs::remove_dir_all(root.join("specs/482-held")).unwrap();
    git(root, &["commit", "-q", "-m", "filed, 482 held back"]);
    let copy = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", STAGING, copy.trim()]);
    git(root, &["checkout", "-q", "--detach", head]);
    git(root, &["merge", "-q", "--no-edit", copy.trim()]);
}

#[test]
fn at_staged_from_origin_a_held_filing_s_merges_refuse_no_handout() {
    let (dir, root) = layout_world("pool-held-filing");
    let mut e = env(&dir);
    e.origin = true;
    e.staged = true;
    git(&root, &["update-ref", STAGING, "HEAD"]);
    commit(&root, "specs/482-held/spec.md", "# 482 draft\n");
    commit(&root, "scripts/tool.sh", "tool 1\n");
    file_held(&root);
    commit(&root, "scripts/tool.sh", "tool 2\n");
    file_held(&root);
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(said.code, 0, "{}", said.stderr);
    // a tooling commit staging lacks still counts, the draft and the filings' merges still left out
    commit(&root, "scripts/tool.sh", "tool 3\n");
    let said = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(
        said.stderr
            .contains("the clone's HEAD holds 1 commit(s) refs/heads/staging lacks"),
        "{}",
        said.stderr
    );
}

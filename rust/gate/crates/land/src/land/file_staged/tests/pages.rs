//! 477 T88, RED FIRST: the pages tree's commits filed onto `staging` at its page-session queue's end (`l7r-gate land --file-pages`),
//! and the tree synced to `staging`'s tip for the next queue. Before it `make file-staged` refused the pages tree as "a linked tree,
//! not the clone", and 454's 34 research commits sat in it until the coordinator carried them by hand (0f5299d561, 2026-12-07).

use std::path::PathBuf;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::pages::{file_pages, synced};
use super::{World, STAGED};

const PAGE: &str = "research/questions/0001-x.html";

/// The pages role's tree of the fixture's layout: `<main checkout>/.worktrees/pages`, a linked tree detached at `staging`.
fn pages_tree(w: &World) -> PathBuf {
    put(&w.root, ".git/info/exclude", ".worktrees/\n");
    let pages = w.root.join(".worktrees/pages");
    git(
        &w.root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &pages.to_string_lossy(),
            STAGING,
        ],
    );
    pages
}

fn page_commit(pages: &std::path::Path, text: &str) -> String {
    put(pages, PAGE, text);
    git(pages, &["add", "-A"]);
    git(pages, &["commit", "-qm", "a page session's commit"]);
    git(pages, &["rev-parse", "HEAD"])
}

#[test]
fn the_pages_tree_s_commits_are_filed_onto_staging_and_the_tree_stands_at_its_tip() {
    let w = World::new("file-pages", STAGED);
    let pages = pages_tree(&w);
    let made = page_commit(&pages, "<p>one</p>\n");
    // the binary's arm, run by the page-session runner in the tree
    let said = super::super::super::cli(&["--file-pages".to_owned()], &pages);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(w.rev(STAGING), made);
    assert!(
        said.stdout.contains(&format!(
            "1 commit(s) of the pages tree filed onto {STAGING}"
        )),
        "{}",
        said.stdout
    );
    assert!(!said.stdout.contains("the clone"), "{}", said.stdout);
    // a hand-in moves staging; the next page commit is merged onto it, the tree at the merge
    w.hand_in(&[("docs/a.md", "a hand-in\n")]);
    page_commit(&pages, "<p>two</p>\n");
    let said = file_pages(&pages);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("(merged)"), "{}", said.stdout);
    assert_eq!(git(&pages, &["rev-parse", "HEAD"]), w.rev(STAGING));
    assert!(pages.join("docs/a.md").is_file());
}

#[test]
fn a_queue_that_committed_nothing_still_syncs_the_tree_to_staging_s_tip() {
    let w = World::new("file-pages-sync", STAGED);
    let pages = pages_tree(&w);
    let tip = w.hand_in(&[("docs/a.md", "a hand-in\n")]);
    // a session's uncommitted edit of a file the tip did not change rides along
    put(&pages, "docs/b.md", "tracked\n");
    git(&pages, &["add", "-A"]);
    git(&pages, &["commit", "-qm", "b"]);
    git(
        &w.root,
        &["update-ref", STAGING, &git(&pages, &["rev-parse", "HEAD"])],
    );
    let tip = {
        let _ = tip;
        w.hand_in(&[("docs/a.md", "a second hand-in\n")])
    };
    put(&pages, "docs/b.md", "edited\n");
    let said = file_pages(&pages);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("nothing to file"), "{}", said.stdout);
    assert!(
        said.stdout
            .contains(&format!("the pages tree synced to {STAGING}'s tip")),
        "{}",
        said.stdout
    );
    assert_eq!(git(&pages, &["rev-parse", "HEAD"]), tip);
    assert_eq!(
        std::fs::read_to_string(pages.join("docs/b.md")).unwrap(),
        "edited\n"
    );
    // at the tip already: nothing to file, nothing moved, no sync said
    let again = file_pages(&pages);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(!again.stdout.contains("synced"), "{}", again.stdout);
}

#[test]
fn only_the_pages_tree_files_by_its_door_and_the_hand_door_refuses_it() {
    let w = World::new("file-pages-doors", STAGED);
    let pages = pages_tree(&w);
    page_commit(&pages, "<p>one</p>\n");
    let before = w.rev(STAGING);
    // a builder's tree, or the coordinator's, is not the pages tree: its refusal names the clone, the door it files by, whole - the
    // pages tree's rewrite of the filing's words never reaches it (477 T92)
    for tree in [&w.tool, &w.root] {
        let said = file_pages(tree);
        assert_eq!(said.code, 2, "{}", said.stdout);
        assert_eq!(
            said.stderr,
            format!(
                "file-staged: refused - nothing done: {} is not the pages tree - its queue's end files that tree alone; file the clone by make file-staged\n",
                tree.display()
            )
        );
    }
    // make file-staged in the pages tree names the queue's end, which files it; a running queue's tree is never moved by hand
    for said in [
        super::super::file(&pages, "file it", &[], None),
        super::super::file_committed(&pages, None),
    ] {
        assert_eq!(said.code, 2, "{}", said.stdout);
        assert!(
            said.stderr.contains("is the pages tree: its page-session queue's end files its commits onto staging (477 T88)"),
            "{}",
            said.stderr
        );
    }
    assert_eq!(w.rev(STAGING), before);
    let off = World::new("file-pages-off", "{}\n");
    let pages = pages_tree(&off);
    assert_eq!(file_pages(&pages).code, 2);
    assert_eq!(file_pages(&off.dir.join("nowhere")).code, 1);
}

#[test]
fn a_sync_stopped_by_a_session_s_untracked_file_says_so_and_leaves_the_tree() {
    let w = World::new("file-pages-stopped", STAGED);
    let pages = pages_tree(&w);
    let head = git(&pages, &["rev-parse", "HEAD"]);
    w.hand_in(&[("docs/a.md", "a hand-in\n")]);
    // a session's untracked file where the tip adds one: the checkout stops, and no edit of a tracked file is there to carry
    put(&pages, "docs/a.md", "a session's own\n");
    let said = file_pages(&pages);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains(&format!(
            "the pages tree left at its commit {}, which {STAGING} holds",
            &head[..10]
        )),
        "{}",
        said.stdout
    );
    assert_eq!(git(&pages, &["rev-parse", "HEAD"]), head);
    assert_eq!(
        std::fs::read_to_string(pages.join("docs/a.md")).unwrap(),
        "a session's own\n"
    );
}

#[test]
fn a_tree_with_no_staging_branch_is_not_synced() {
    let w = World::new("file-pages-no-staging", STAGED);
    let pages = pages_tree(&w);
    git(&w.root, &["update-ref", "-d", STAGING]);
    assert_eq!(synced(&pages), Ok(String::new()));
}

#[test]
fn a_filing_its_merge_stops_is_not_synced() {
    let w = World::new("file-pages-merge-stops", STAGED);
    let pages = pages_tree(&w);
    put(&pages, "docs/c.md", "the page session's line\n");
    git(&pages, &["add", "-A"]);
    git(&pages, &["commit", "-qm", "a page session's commit"]);
    let head = git(&pages, &["rev-parse", "HEAD"]);
    let tip = w.hand_in(&[("docs/c.md", "a hand-in's line\n")]);
    let said = file_pages(&pages);
    assert_ne!(said.code, 0, "{}", said.stdout);
    assert!(!said.stdout.contains("synced"), "{}", said.stdout);
    assert_eq!(w.rev(STAGING), tip);
    assert_eq!(git(&pages, &["rev-parse", "HEAD"]), head);
}

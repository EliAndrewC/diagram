// A light tree's hand-in takes documents, comments and deletions said to be safe. Code is turned back with the work kept; a conversion's code is only refused.

use std::path::{Path, PathBuf};

use l7r_gate_cohort::make_docs;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_os::tempdir::TempDir;
use l7r_text::builder_pool;

use super::super::super::tests::has;
use super::{
    clear, commit, files, handed, handed_out, holds, landed, nothing_done, pool, register, DONE,
    SCRATCH,
};

const PAGE: &str = "docs/generated/make-targets.html";
const KEPT: &str = "refs/l7r/keep/9001-T01-light";

// [`pool`]'s world with T01 (`title`) holding a tree named light1, a Rust file there with a comment.
fn light(tag: &str, title: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root, old) = pool(tag);
    git(
        &root,
        &["worktree", "remove", "--force", &old.to_string_lossy()],
    );
    let own = format!("T01 {title}");
    let code = [("rust/a.rs", "// one\nfn a() {}\n")];
    super::filed(&root, "the tasks", &[&own], &code);
    let tree = dir.join("light1");
    git(
        &root,
        &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
    );
    register(
        &root,
        builder_pool::Tree {
            tree: tree.clone(),
            feature: "9001".to_owned(),
            tasks: vec!["T01".to_owned()],
            since: String::new(),
        },
    );
    handed_out(&root, &tree);
    (dir, root, tree)
}

fn free(root: &Path) -> bool {
    builder_pool::read(&root.join(".git"))[0].free()
}

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn documents_and_comments_are_handed_in_from_a_light_tree() {
    let (_dir, root, tree) = light("light-hand-in", "[kind: docs/tooling] a guide");
    put(&tree, "docs/guide.md", "a guide\n");
    put(&tree, "rust/a.rs", "// two\nfn a() {}\n");
    // a conversion's recorded measurement
    let row = "{\"date\": \"2026-11-28\", \"command\": \"x\"}\n";
    put(&tree, "docs/process/X/measurements.jsonl", row);
    landed(&handed(&tree, "clone", &clear));
    assert!(holds(&root, DONE));
}

// The records that `make claims-triage` writes are no code, and do not turn a hand-in back.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn the_stop_point_s_own_records_are_handed_in_from_a_light_tree() {
    let (_dir, root, tree) = light("light-records", "[kind: docs/tooling] a guide");
    put(&tree, "docs/guide.md", "a guide\n");
    for record in [
        "docs/generated/claims-index.json",
        "docs/generated/claims-pages.json",
        ".tooling/logs/claims-section-words.jsonl",
    ] {
        put(&tree, record, "{}\n");
    }
    landed(&handed(&tree, "clone", &clear));
    assert!(holds(&root, DONE));
}

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn code_from_a_light_tree_is_turned_back_with_its_work_kept() {
    let (_dir, root, tree) = light("light-back", "[kind: docs/tooling] a guide");
    put(&tree, "docs/guide.md", "a guide\n");
    put(&tree, "rust/a.rs", "// two\nfn b() {}\n");
    let said = handed(&tree, "clone", &clear);
    assert_eq!(said.code, 2, "{}", said.stderr);
    has(&said.stderr, "hand-in: TURNED BACK - ");
    has(&said.stderr, "(rust/a.rs)");
    assert!(!holds(&root, DONE));
    assert!(free(&root));
    assert_eq!(
        git(&root, &["show", &format!("{KEPT}:rust/a.rs")]),
        "// two\nfn b() {}"
    );
    assert_eq!(
        git(&root, &["show", &format!("{KEPT}:docs/guide.md")]),
        "a guide"
    );
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    assert!(log.contains("\"light-back\""), "{log}");
}

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.conversion_not_turned_back.
#[test]
fn a_conversion_with_code_is_refused_and_keeps_its_tree() {
    let (_dir, root, tree) = light(
        "light-convert",
        "[kind: docs/tooling] [procedure: process-decision-conversion] convert `X`",
    );
    put(&tree, "rust/a.rs", "// one\nfn b() {}\n");
    let said = handed(&tree, "clone", &clear);
    nothing_done(&root, &said, 2, "A conversion is not turned back: take that change out, file it as a task of its own (make task-add F=9001 ");
    assert!(!holds(&root, KEPT));
    assert_eq!(git(&tree, &["status", "--porcelain"]), "M rust/a.rs");
}

// A hand-in stopped on a conflict whose resolving brought code in: judged on the base it stopped on, once nothing is unmerged.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_resumed_hand_in_is_judged_once_its_conflict_is_resolved() {
    let (_dir, root, tree) = light("light-resume", "[kind: docs/tooling] a guide");
    commit(&root, "later", &[("rust/a.rs", "// base\nfn a() {}\n")]);
    put(&tree, "rust/a.rs", "// mine\nfn a() {}\n");
    let stopped = handed(&tree, "clone", &clear);
    assert_eq!(stopped.code, 2, "{}", stopped.stderr);
    has(&stopped.stderr, "STOPPED");
    let again = handed(&tree, "clone", &clear);
    has(&again.stderr, "STOPPED");
    put(&tree, "rust/a.rs", "// both\nfn c() {}\n");
    git(&tree, &["add", "rust/a.rs"]);
    let said = handed(&tree, "clone", &clear);
    has(&said.stderr, "TURNED BACK");
    assert!(free(&root) && !holds(&root, SCRATCH) && !files(&tree).exists());
}

// Code committed by hand since the handout is in the delta too: it is measured from the base the registry records.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_commit_made_in_a_light_tree_is_judged_from_the_base_its_handout_recorded() {
    let (_dir, root, tree) = light("light-started", "[kind: docs/tooling] a guide");
    let base = git(&root, &["rev-parse", "HEAD"]);
    let started = builder_pool::Started {
        start: base.clone(),
        base: base.clone(),
    };
    builder_pool::set_started(&root.join(".git"), &tree, &started).unwrap();
    commit(&tree, "by hand", &[("rust/a.rs", "// one\nfn b() {}\n")]);
    let said = handed(&tree, "clone", &clear);
    has(&said.stderr, "TURNED BACK");
    has(&said.stderr, "(rust/a.rs)");
    assert_eq!(git(&root, &["rev-parse", &format!("{KEPT}^")]), base);
    assert!(free(&root));
}

// The hand-in of `tree` by the message `msg`.
fn saying(tree: &Path, msg: &str) -> l7r_gate_core::Reply {
    super::handed_saying(tree, "clone", &clear, msg)
}

const WHY: &str = "the work\n\nDeletion safe: rust/a.rs - git grep finds no mod line and no caller";

// Catches a deletion refused for want of a crate's tests, which a light tree cannot run, and a commit that lost the reason.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_deletion_said_to_be_safe_is_handed_in_from_a_light_tree() {
    let (_dir, root, tree) = light("light-deletion", "[kind: docs/tooling] an unused file");
    std::fs::remove_file(tree.join("rust/a.rs")).unwrap();
    landed(&saying(&tree, WHY));
    assert!(holds(&root, DONE));
    let message = git(&root, &["log", "-1", "--format=%B", DONE]);
    has(&message, "Deletion safe: rust/a.rs - ");
    // counted by the hand-in's one line of the pool's log
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    let count = log
        .matches("\"deletion\":\"Deletion safe: rust/a.rs - ")
        .count();
    assert_eq!(count, 1, "{log}");
}

// Catches a make target's deletion turned back for the count of targets in its regenerated page, which is one lower.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_make_target_s_deletion_is_handed_in_with_its_page_regenerated() {
    let (_dir, root, tree) = light("light-target", "[kind: docs/tooling] an unused target");
    let kept = "all: ## [tests] the base\n\t@echo base\n";
    let both = format!("{kept}old: ## [tests] unused\n\t@echo old\n");
    put(&root, "Makefile", &both);
    assert_eq!(make_docs::write(&root).code, 0);
    commit(&root, "two targets", &[]);
    handed_out(&root, &tree);
    put(&tree, "Makefile", kept);
    assert_eq!(make_docs::write(&tree).code, 0);
    let page = std::fs::read_to_string(tree.join(PAGE)).unwrap();
    assert!(page.contains("1 documented"), "{page}");
    let why = "the work\n\nDeletion safe: make old - git grep finds no caller";
    let args = ["T01".to_owned(), "9001".to_owned()];
    let base = builder_pool::hand_in_base(Some("clone"));
    let said = super::super::run(&args, &tree, (why, "an unused target", ""), &base, &clear);
    landed(&said);
    assert!(holds(&root, DONE));
}

// Catches a move of research data turned back as code, or asked for the reason a deletion gives (S1627, 2026-12-25).
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn research_data_moved_unchanged_is_handed_in_from_a_light_tree() {
    let (_dir, root, tree) = light("light-move", "[kind: docs/tooling] the works filed");
    let [old, new] =
        ["1.html", "a/1.html"].map(|f| format!("research/sources/010-works-cited/{f}"));
    commit(&root, "a work", &[(&old, "<p>1</p>\n")]);
    handed_out(&root, &tree);
    put(&tree, &new, "<p>1</p>\n");
    std::fs::remove_file(tree.join(&old)).unwrap();
    landed(&saying(&tree, "the works filed"));
    assert_eq!(git(&root, &["show", &format!("{DONE}:{new}")]), "<p>1</p>");
}

// Catches record pages written in a light tree turned back as more than documents (S154, 2026-12-25).
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn record_pages_are_handed_in_from_a_light_tree() {
    let (_dir, root, tree) = light("light-record", "[kind: docs/tooling] the figures written");
    let [old, new] = ["0001-a", "0002-b"].map(|f| format!("research/questions/{f}.html"));
    commit(&root, "a page", &[(&old, "<p>1</p>\n")]);
    handed_out(&root, &tree);
    put(&tree, &old, "<p>2</p>\n");
    put(&tree, &new, "<p>3</p>\n");
    landed(&saying(&tree, "the figures written"));
    for (path, text) in [(&old, "<p>2</p>"), (&new, "<p>3</p>")] {
        assert_eq!(git(&root, &["show", &format!("{DONE}:{path}")]), text);
    }
}

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_deletion_without_a_reason_or_still_named_is_turned_back() {
    let (_dir, root, tree) = light("light-deletion-bare", "[kind: docs/tooling] an unused file");
    std::fs::remove_file(tree.join("rust/a.rs")).unwrap();
    let said = saying(&tree, "the work");
    has(&said.stderr, "TURNED BACK");
    has(
        &said.stderr,
        "no line `Deletion safe: <what goes> - <why it is safe>` in MSG",
    );
    assert!(free(&root) && !holds(&root, DONE));

    let (_dir, root, tree) = light(
        "light-deletion-named",
        "[kind: docs/tooling] an unused file",
    );
    commit(&tree, "its caller", &[("run.cfg", "rust/a.rs\n")]);
    std::fs::remove_file(tree.join("rust/a.rs")).unwrap();
    let said = saying(&tree, WHY);
    has(&said.stderr, "TURNED BACK");
    has(&said.stderr, "rust/a.rs, which run.cfg still names");
    assert!(free(&root) && !holds(&root, DONE));
}

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn code_added_beside_a_deletion_is_turned_back() {
    let (_dir, root, tree) = light("light-deletion-more", "[kind: docs/tooling] an unused file");
    std::fs::remove_file(tree.join("rust/a.rs")).unwrap();
    put(&tree, "rust/b.rs", "fn b() {}\n");
    let said = saying(&tree, WHY);
    has(&said.stderr, "TURNED BACK");
    has(&said.stderr, "(rust/b.rs)");
    assert!(free(&root) && !holds(&root, DONE));
}

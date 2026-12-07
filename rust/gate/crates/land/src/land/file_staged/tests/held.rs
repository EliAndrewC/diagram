//! 468 T13, RED FIRST on lane-68's shape: the session's filing of new features' drafts - a spec with no FAITHFUL, a feature
//! directory with only its request.md - put on `staging` what the landing's first pass refuses there (the review gate, the Affects
//! check), and every lane batch stopped. Each such directory is held back, the rest filed, the clone keeping the drafts.

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::{file, file_from};
use super::{hand_in_at, with_task, World, FAITHFUL_SPEC, STAGED, TASKS_MD};

const DRAFT: &str = "# Feature\n\n**Status**: Draft\n**Affects**: tooling\n";

/// Whether `staging`'s tip holds `rel`.
fn on_staging(w: &World, rel: &str) -> bool {
    git(&w.root, &["ls-tree", "--name-only", STAGING, "--", rel]).trim() == rel
}

/// lane-68's shape: a spec-amend's commit of two new features' drafts (467's unreviewed spec, 468's request.md alone) and a
/// request.md beside a FAITHFUL spec, then the session's own tasks.md filing.
fn drafted(tag: &str) -> World {
    let w = World::new(tag, STAGED);
    put(&w.root, "specs/467-a/spec.md", DRAFT);
    put(&w.root, "specs/467-a/request.md", "# Request\n");
    put(&w.root, "specs/468-b/request.md", "# Request\n");
    put(&w.root, "specs/451-x/request.md", "# Request\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "467, 468: first specs drafted"]);
    put(&w.root, TASKS_MD, &with_task("T10"));
    w
}

#[test]
fn an_unreviewed_spec_and_a_directory_with_no_spec_are_held_back_and_the_rest_filed() {
    let w = drafted("file-staged-held");
    let said = file(&w.root, "file it", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    // filed: the session's tasks.md, and a request.md whose directory holds a FAITHFUL spec
    assert!(git(&w.root, &["show", &format!("{STAGING}:{TASKS_MD}")]).contains("T10 filed"));
    assert!(on_staging(&w, "specs/451-x/request.md"));
    // held: each directory the first pass would refuse, named with the spec-cycle that owes it
    assert!(!on_staging(&w, "specs/467-a/spec.md"));
    assert!(!on_staging(&w, "specs/468-b/request.md"));
    assert!(said.stdout.contains("held back"), "{}", said.stdout);
    assert!(said.stdout.contains("specs/467-a (its spec.md's Review history records no FAITHFUL - feature 467's spec-cycle owes"), "{}", said.stdout);
    assert!(
        said.stdout
            .contains("specs/468-b (no spec.md yet - feature 468's spec-cycle owes"),
        "{}",
        said.stdout
    );
    // staging's commit is its own, one parent, and the clone keeps the drafts at its HEAD
    let tip = w.rev(STAGING);
    assert_eq!(
        git(&w.root, &["rev-list", "--parents", "-n1", &tip])
            .split_whitespace()
            .count(),
        2
    );
    assert!(w.root.join("specs/467-a/spec.md").is_file());
    assert!(w.root.join("specs/468-b/request.md").is_file());
    assert_eq!(
        git(&w.root, &["status", "--porcelain", "--untracked-files=no"]),
        ""
    );
    // again, with nothing new: staging unmoved
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("nothing new"), "{}", said.stdout);
    assert_eq!(w.rev(STAGING), tip);
    // a later filing beside the held drafts still files
    put(
        &w.root,
        TASKS_MD,
        &with_task("T10").replace("T10 filed\n", "T10 filed\n- [ ] T11 filed\n"),
    );
    let said = file(&w.root, "file T11", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(git(&w.root, &["show", &format!("{STAGING}:{TASKS_MD}")]).contains("T11 filed"));
    assert!(!on_staging(&w, "specs/467-a/spec.md"));
    // 467's spec-cycle records FAITHFUL: it is filed, 468 still held
    put(&w.root, "specs/467-a/spec.md", FAITHFUL_SPEC);
    git(&w.root, &["commit", "-qam", "467: round 1 FAITHFUL"]);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(on_staging(&w, "specs/467-a/spec.md"));
    assert!(!on_staging(&w, "specs/468-b/request.md"));
    // 468's too: everything filed, and the clone converges under staging
    put(&w.root, "specs/468-b/spec.md", FAITHFUL_SPEC);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "468: round 1 FAITHFUL"]);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("held back"), "{}", said.stdout);
    assert!(on_staging(&w, "specs/468-b/request.md"));
    assert_eq!(
        git(
            &w.root,
            &["rev-list", "--count", &format!("{STAGING}..HEAD")]
        )
        .trim(),
        "0"
    );
    assert!(git(&w.root, &["show", &format!("{STAGING}:{TASKS_MD}")]).contains("T11 filed"));
}

#[test]
fn a_spec_the_review_gate_exempts_is_filed_and_the_affects_check_holds_a_spec_naming_no_tag() {
    let w = World::new("file-staged-held-exempt", STAGED);
    put(
        &w.root,
        ".specify/affects.json",
        "{\"tags\": {\"tooling\": {\"stage\": \"hamlet\"}}}\n",
    );
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the vocabulary"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    // a Filed spec with no tasks.md implements nothing; a FAITHFUL spec naming no tag fails the Affects check
    put(
        &w.root,
        "specs/470-c/spec.md",
        "# Filed\n\n**Status**: Filed\n**Affects**: tooling\n",
    );
    put(
        &w.root,
        "specs/471-d/spec.md",
        &FAITHFUL_SPEC.replace("**Affects**: tooling\n", ""),
    );
    put(&w.root, "l7r/x.py", "x = 1\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "470, 471"]);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(on_staging(&w, "specs/470-c/spec.md"));
    assert!(on_staging(&w, "l7r/x.py"));
    assert!(!on_staging(&w, "specs/471-d/spec.md"));
    assert!(said.stdout.contains("specs/471-d (the Affects check: no **Affects** line - feature 471's spec-cycle owes the line)"), "{}", said.stdout);
}

/// 468 T10's door - the clone's spec-cycle commits filed from a held tree at a handout - holds the same back.
#[test]
fn a_filing_from_a_held_tree_holds_the_same_back() {
    let w = drafted("file-staged-held-from");
    git(&w.root, &["checkout", "-q", "--", TASKS_MD]);
    let head = w.rev("HEAD");
    let handed = hand_in_at(&w.tool, &[("rust/handed.rs", "fn h() {}\n")]);
    let said = file_from(&w.tool, &head);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("held back"), "{}", said.stdout);
    assert!(on_staging(&w, "specs/451-x/request.md"));
    assert!(on_staging(&w, "rust/handed.rs"));
    assert!(!on_staging(&w, "specs/467-a/spec.md"));
    assert_eq!(w.rev(&format!("{STAGING}^1")), handed);
    assert_eq!(w.rev("HEAD"), head);
}

/// 477 T34, RED FIRST on lane-254's shape: 449's closing commit (its last box ticked, its report) was filed spec-only while it
/// still owed what closing owes, and the closing check was first asked by the lane's push, which refused the whole batch. A closing
/// the push would refuse is held back where it is filed, naming the same reasons; once paid, the next filing files it.
#[test]
fn a_closing_that_owes_what_closing_owes_is_held_back_with_the_push_s_reasons() {
    let w = World::new("file-staged-held-closing", STAGED);
    put(&w.root, "specs/449-r/spec.md", FAITHFUL_SPEC);
    put(
        &w.root,
        "specs/449-r/tasks.md",
        "# Tasks\n\n- [x] T1 one\n- [x] T2 two\n",
    );
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "449: closed"]);
    put(&w.root, TASKS_MD, &with_task("T10"));
    let said = file(&w.root, "file it", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(git(&w.root, &["show", &format!("{STAGING}:{TASKS_MD}")]).contains("T10 filed"));
    assert!(!on_staging(&w, "specs/449-r/tasks.md"));
    assert!(said.stdout.contains("specs/449-r (what closing owes (feature 375), as the push would refuse it: 449-r has no report.md - `make feature-report F=449 WRITE=1` writes it (FR-009))"), "{}", said.stdout);
    // the report written: the closing is filed
    put(&w.root, "specs/449-r/report.md", "# Report\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "449: its report"]);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("held back"), "{}", said.stdout);
    assert!(on_staging(&w, "specs/449-r/tasks.md"));
}

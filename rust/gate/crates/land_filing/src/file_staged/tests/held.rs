// A filing of new features' drafts - a spec with no FAITHFUL, a feature directory with only its request.md - holds each such directory
// back, files the rest, and the clone keeps the drafts. On `staging` the landing's first pass would refuse them (the review gate, the
// Affects check) and stop every lane batch.

use karo_gate_core::ci::fixtures::{git, put, task_file, tasks_done};

use super::super::super::branches::STAGING;
use super::super::kept_ref::REF;
use super::super::{file, file_from};
use super::{hand_in_at, holds_task, list, with_task, World, FAITHFUL_SPEC, HOME, TASKS_MD, UNSET};

const DRAFT: &str = "# Feature\n\n**Status**: Draft\n**Affects**: tooling\n";

// Whether `staging`'s tip holds `rel`.
fn on_staging(w: &World, rel: &str) -> bool {
    git(&w.root, &["ls-tree", "--name-only", STAGING, "--", rel]).trim() == rel
}

// A spec-amend's commit of two new features' drafts (467's unreviewed spec, 468's request.md alone) and a request.md beside a FAITHFUL
// spec, then the session's own tasks.md filing.
fn drafted(tag: &str) -> World {
    let w = World::new(tag, UNSET);
    put(&w.root, "specs/open/features/467-a/spec.md", DRAFT);
    put(
        &w.root,
        "specs/open/features/467-a/request.md",
        "# Request\n",
    );
    put(
        &w.root,
        "specs/open/features/468-b/request.md",
        "# Request\n",
    );
    put(
        &w.root,
        "specs/open/features/451-x/request.md",
        "# Request\n",
    );
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "467, 468: first specs drafted"]);
    with_task(&w.root, "T10");
    w
}

#[test]
fn an_unreviewed_spec_and_a_directory_with_no_spec_are_held_back_and_the_rest_filed() {
    // Asserts SPEC_VERDICT_READ_ONCE.one_reader.
    // Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
    let w = drafted("file-staged-held");
    let said = file(&w.root, "file it", &super::own("T10"), None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    // filed: the session's task, and a request.md whose directory holds a FAITHFUL spec
    assert!(holds_task(&w.root, STAGING, "T10"));
    assert!(on_staging(&w, "specs/open/features/451-x/request.md"));
    // held: each directory the first pass would refuse, named with the spec-cycle that owes it
    assert!(!on_staging(&w, "specs/open/features/467-a/spec.md"));
    assert!(!on_staging(&w, "specs/open/features/468-b/request.md"));
    assert!(said.stdout.contains("held back"), "{}", said.stdout);
    assert!(said.stdout.contains("specs/open/features/467-a (its spec.md's Review history records no FAITHFUL - feature 467's spec-cycle owes"), "{}", said.stdout);
    assert!(
        said.stdout
            .contains("specs/open/features/468-b (no spec.md yet - feature 468's spec-cycle owes"),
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
    assert!(w.root.join("specs/open/features/467-a/spec.md").is_file());
    assert!(w
        .root
        .join("specs/open/features/468-b/request.md")
        .is_file());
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
    with_task(&w.root, "T11");
    let said = file(&w.root, "file T11", &super::own("T11"), None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(holds_task(&w.root, STAGING, "T11"));
    assert!(!on_staging(&w, "specs/open/features/467-a/spec.md"));
    // 467's spec-cycle records FAITHFUL: it is filed, 468 still held
    put(&w.root, "specs/open/features/467-a/spec.md", FAITHFUL_SPEC);
    git(&w.root, &["commit", "-qam", "467: round 1 FAITHFUL"]);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(on_staging(&w, "specs/open/features/467-a/spec.md"));
    assert!(!on_staging(&w, "specs/open/features/468-b/request.md"));
    // 468's too: everything filed, and the clone converges under staging
    put(&w.root, "specs/open/features/468-b/spec.md", FAITHFUL_SPEC);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "468: round 1 FAITHFUL"]);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("held back"), "{}", said.stdout);
    assert!(on_staging(&w, "specs/open/features/468-b/request.md"));
    assert_eq!(
        git(
            &w.root,
            &["rev-list", "--count", &format!("{STAGING}..HEAD")]
        )
        .trim(),
        "0"
    );
    assert!(holds_task(&w.root, STAGING, "T11"));
}

#[test]
fn a_spec_the_review_gate_exempts_is_filed_and_the_affects_check_holds_a_spec_naming_no_tag() {
    // Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
    let w = World::new("file-staged-held-exempt", UNSET);
    put(
        &w.root,
        ".tooling/affects.json",
        "{\"tags\": {\"tooling\": {\"stage\": \"hamlet\"}}}\n",
    );
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the vocabulary"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    // a Filed spec with no tasks.md implements nothing; a FAITHFUL spec naming no tag fails the Affects check
    put(
        &w.root,
        "specs/open/features/470-c/spec.md",
        "# Filed\n\n**Status**: Filed\n**Approved**: the GM, 2026-12-01, \"please build this one\"\n**Affects**: tooling\n",
    );
    put(
        &w.root,
        "specs/open/features/471-d/spec.md",
        &FAITHFUL_SPEC.replace("**Affects**: tooling\n", ""),
    );
    put(&w.root, "karo/x.py", "x = 1\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "470, 471"]);
    w.answered();
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(on_staging(&w, "specs/open/features/470-c/spec.md"));
    assert!(on_staging(&w, "karo/x.py"));
    assert!(!on_staging(&w, "specs/open/features/471-d/spec.md"));
    assert!(said.stdout.contains("specs/open/features/471-d (the Affects check: no **Affects** line - feature 471's spec-cycle owes the line: dispatch it)"), "{}", said.stdout);
}

// The clone's spec-cycle commits filed from a held tree at a handout: the same directories are held back.
#[test]
fn a_filing_from_a_held_tree_holds_the_same_back() {
    // Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
    let w = drafted("file-staged-held-from");
    std::fs::remove_file(w.root.join(task_file(HOME, "T10"))).unwrap();
    let head = w.rev("HEAD");
    let handed = hand_in_at(&w.tool, &[("rust/handed.rs", "fn h() {}\n")]);
    let said = file_from(&w.tool, &head);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("held back"), "{}", said.stdout);
    assert!(on_staging(&w, "specs/open/features/451-x/request.md"));
    assert!(on_staging(&w, "rust/handed.rs"));
    assert!(!on_staging(&w, "specs/open/features/467-a/spec.md"));
    assert_eq!(w.rev(&format!("{STAGING}^1")), handed);
    // the clone's place beside the held filing kept by its own ref: the clone never moved, its drafts kept
    assert_eq!(w.rev("HEAD"), head);
    assert_eq!(w.rev(&format!("{REF}^1")), head);
    assert_eq!(w.rev(&format!("{REF}^2")), w.rev(STAGING));
    assert!(w.root.join("specs/open/features/467-a/spec.md").is_file());
}

// A closing the lane's push would refuse for what it still owes is held back where it is filed, naming the same reasons, so that it does
// not stop a whole batch at the push; once paid, the next filing files it.
#[test]
fn a_closing_that_owes_what_closing_owes_is_held_back_with_the_push_s_reasons() {
    // Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
    let w = World::new("file-staged-held-closing", UNSET);
    put(&w.root, "specs/open/features/449-r/spec.md", FAITHFUL_SPEC);
    tasks_done(&w.root, "specs/open/features/449-r", &["T1 one", "T2 two"]);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "449: closed"]);
    with_task(&w.root, "T10");
    let said = file(&w.root, "file it", &super::own("T10"), None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(holds_task(&w.root, STAGING, "T10"));
    assert!(!on_staging(&w, "specs/closed/features/449-r/spec.md"));
    assert!(said.stdout.contains("specs/closed/features/449-r (it may not close: 449-r has no report.md - `make feature-report F=449 WRITE=1` writes it (FR-009))"), "{}", said.stdout);
    // the report written: the closing is filed
    put(
        &w.root,
        "specs/closed/features/449-r/report.md",
        "# Report\n",
    );
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "449: its report"]);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("held back"), "{}", said.stdout);
    assert!(on_staging(&w, "specs/closed/features/449-r/spec.md"));
}

// A file filed beside a held directory files again when the clone changes it further. `staging` takes such a filing in a commit of its own
// that the clone's commit is no ancestor of, so the clone's next change to the same lines would meet `staging`'s copy as a second change
// from their older common ancestor, and stop. The clone's commit merged with the held filing is kept, so what was filed is common ground.
// Asserts FILING_REPLAYED_NEVER_MERGED.held_place_by_ref.
#[test]
fn a_file_filed_beside_a_held_directory_files_again_once_the_clone_changes_it_further() {
    // Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
    const SPEC: &str = "specs/open/features/479-p/spec.md";
    let w = World::new("file-staged-held-again", UNSET);
    put(&w.root, SPEC, FAITHFUL_SPEC);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "479: FAITHFUL"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    // 479's amendment, and a draft the review gate would refuse beside it
    let amended =
        format!("{FAITHFUL_SPEC}\n## Amendment 1\n\nEvery ident declares its enforcement.\n");
    put(&w.root, SPEC, &amended);
    put(&w.root, "specs/open/features/467-a/spec.md", DRAFT);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "479: amendment 1"]);
    let own = w.rev("HEAD");
    w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("specs/open/features/467-a"),
        "{}",
        said.stdout
    );
    assert_eq!(
        git(&w.root, &["show", &format!("{STAGING}:{SPEC}")]),
        amended.trim()
    );
    assert!(!on_staging(&w, "specs/open/features/467-a/spec.md"));
    // the clone keeps its drafts at its own commit, untouched; its place beside staging's tip kept as its ref
    assert!(w.root.join("specs/open/features/467-a/spec.md").is_file());
    assert_eq!(w.rev("HEAD"), own);
    assert_eq!(
        git(&w.root, &["merge-base", "--is-ancestor", STAGING, REF]),
        ""
    );
    assert_eq!(
        git(&w.root, &["status", "--porcelain", "--untracked-files=no"]),
        ""
    );
    // the next round on the same lines files
    let round = amended.replace(
        "its enforcement.",
        "its enforcement and, apart from it, its self-assessment.",
    );
    put(&w.root, SPEC, &round);
    git(&w.root, &["commit", "-qam", "479: amendment 1, round 2"]);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert_eq!(
        git(&w.root, &["show", &format!("{STAGING}:{SPEC}")]),
        round.trim()
    );
    assert!(on_staging(&w, "rust/handed.rs"));
    assert!(!on_staging(&w, "specs/open/features/467-a/spec.md"));
    assert!(w.root.join("specs/open/features/467-a/spec.md").is_file());
}

// A held filing beside another agent's draft: the clone never moves - its own commit merged with the held filing is kept as its ref, the
// draft untouched - and where a hand-in changed the drafted file, nothing changes for the clone: no checkout to name.
// Asserts FILING_REPLAYED_NEVER_MERGED.held_place_by_ref.
#[test]
fn a_filing_aside_that_holds_back_keeps_the_clone_s_merge_as_its_ref() {
    // Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
    let w = super::with_a_foreign_draft("file-staged-held-aside");
    put(&w.root, "specs/open/features/467-a/spec.md", DRAFT);
    git(&w.root, &["add", "specs/open/features/467-a/spec.md"]);
    git(&w.root, &["commit", "-qm", "467: drafted"]);
    w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    with_task(&w.root, "T10");
    let said = file(&w.root, "451: T10 filed", &super::own("T10"), None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains(&format!(
            "which keeps what was held, its place beside that tip kept as {REF}"
        )),
        "{}",
        said.stdout
    );
    assert_eq!(w.rev(&format!("{REF}^2")), w.rev(STAGING));
    assert_eq!(w.rev(&format!("{REF}^1")), w.rev("HEAD"));
    assert!(!w.root.join("rust/handed.rs").exists());
    assert!(!on_staging(&w, "specs/open/features/467-a/spec.md"));
    super::the_draft_stands(&w);
    // a hand-in changed the drafted file: the clone still untouched, its ref moved beside the new tip
    w.hand_in(&[(
        super::SPEC_MD,
        &format!("{FAITHFUL_SPEC}- as a hand-in left it\n"),
    )]);
    with_task(&w.root, "T11");
    let said = file(&w.root, "451: T11 filed", &super::own("T11"), None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("the clone untouched at its"),
        "{}",
        said.stdout
    );
    assert!(
        !said.stdout.contains("checkout --detach"),
        "{}",
        said.stdout
    );
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s"]),
        "451: T11 filed"
    );
    assert_eq!(w.rev(&format!("{REF}^2")), w.rev(STAGING));
    assert!(holds_task(&w.root, STAGING, "T11"));
    super::the_draft_stands(&w);
}

// A file filed beside a held directory, filed from a held tree (`land --file-onto-staging`, a `develop` handout filing the clone's HEAD):
// the clone's own commit merged with the held filing is kept as its ref, the clone and its uncommitted edit untouched, and its next round
// on the same lines files.
// Asserts FILING_REPLAYED_NEVER_MERGED.held_place_by_ref.
#[test]
fn a_held_filing_from_a_held_tree_keeps_the_clone_beside_staging_by_ref_and_its_next_round_files() {
    // Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
    const SPEC: &str = "specs/open/features/479-p/spec.md";
    let w = World::new("file-staged-held-from-again", UNSET);
    put(&w.root, SPEC, FAITHFUL_SPEC);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "479: FAITHFUL"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    let amended =
        format!("{FAITHFUL_SPEC}\n## Amendment 1\n\nEvery ident declares its enforcement.\n");
    put(&w.root, SPEC, &amended);
    put(&w.root, "specs/open/features/467-a/spec.md", DRAFT);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "479: amendment 1"]);
    let own = w.rev("HEAD");
    hand_in_at(&w.tool, &[("rust/handed.rs", "fn h() {}\n")]);
    // the session's uncommitted filing in the clone, staged: untouched by the filing
    with_task(&w.root, "T10");
    let filed = task_file(HOME, "T10");
    git(&w.root, &["add", "--", &filed]);
    let said = file_from(&w.tool, &own);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("specs/open/features/467-a"),
        "{}",
        said.stdout
    );
    assert!(
        said.stdout.contains(&format!(
            "the clone untouched, its place beside that tip, keeping what was held, kept as {REF}"
        )),
        "{}",
        said.stdout
    );
    assert_eq!(
        git(&w.root, &["show", &format!("{STAGING}:{SPEC}")]),
        amended.trim()
    );
    assert!(!on_staging(&w, "specs/open/features/467-a/spec.md"));
    // the clone at its own commit, beside staging's tip by its ref, its draft and its uncommitted edit kept; the held tree where it was
    assert_eq!(w.rev("HEAD"), own);
    assert_eq!(w.rev(&format!("{REF}^1")), own);
    assert_eq!(w.rev(&format!("{REF}^2")), w.rev(STAGING));
    assert!(!w.root.join("rust/handed.rs").exists());
    assert!(w.root.join("specs/open/features/467-a/spec.md").is_file());
    assert!(w.root.join(&filed).is_file());
    assert_eq!(git(&w.tool, &["rev-parse", "HEAD"]), own);
    // still staged, untouched; unstaged again, as the session's plain filing finds it
    assert_eq!(git(&w.root, &["diff", "--cached", "--name-only"]), filed);
    git(&w.root, &["reset", "-q", "--", &filed]);
    // the next round on the same lines files
    let round = amended.replace(
        "its enforcement.",
        "its enforcement and, apart from it, its self-assessment.",
    );
    put(&w.root, SPEC, &round);
    git(
        &w.root,
        &["commit", "-qm", "479: amendment 1, round 2", "--", SPEC],
    );
    let said = file(&w.root, "451: T10 filed", &super::own("T10"), None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert_eq!(
        git(&w.root, &["show", &format!("{STAGING}:{SPEC}")]),
        round.trim()
    );
    assert!(holds_task(&w.root, STAGING, "T10"));
    assert!(!on_staging(&w, "specs/open/features/467-a/spec.md"));
}

// The clone's next round filed through the held tree's door again (the next `develop` handout): the door merges the clone's kept ref first,
// as `make file-staged` does, and drops it once a filing holds nothing back. The clone's HEAD taken alone would stop on the lines filed
// beside the held directory.
// Asserts FILING_REPLAYED_NEVER_MERGED.held_place_by_ref.
#[test]
fn a_held_tree_s_filing_of_the_clone_s_next_round_takes_its_kept_ref_and_drops_it_once_nothing_is_held(
) {
    // Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
    const SPEC: &str = "specs/open/features/479-p/spec.md";
    let w = World::new("file-staged-held-from-kept", UNSET);
    put(&w.root, SPEC, FAITHFUL_SPEC);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "479: FAITHFUL"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    let amended = format!("{FAITHFUL_SPEC}\n## Amendment 1\n\nEvery ident declares it.\n");
    put(&w.root, SPEC, &amended);
    put(&w.root, "specs/open/features/467-a/spec.md", DRAFT);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "479: amendment 1"]);
    let own = w.rev("HEAD");
    hand_in_at(&w.tool, &[("rust/handed.rs", "fn h() {}\n")]);
    let said = file_from(&w.tool, &own);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["for-each-ref", "--format=%(refname)", REF]),
        REF
    );
    assert_eq!(w.rev(&format!("{REF}^1")), own);
    // the clone's next round on the same lines, filed through the held tree's door again
    let round = amended.replace("declares it.", "declares it, and its self-assessment.");
    put(&w.root, SPEC, &round);
    git(&w.root, &["commit", "-qm", "479: round 2", "--", SPEC]);
    let next = w.rev("HEAD");
    let said = file_from(&w.tool, &next);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(
        said.stdout.contains(&format!("with {REF}")),
        "{}",
        said.stdout
    );
    assert_eq!(
        git(&w.root, &["show", &format!("{STAGING}:{SPEC}")]),
        round.trim()
    );
    assert!(!on_staging(&w, "specs/open/features/467-a/spec.md"));
    assert_eq!(w.rev(&format!("{REF}^2")), w.rev(STAGING));
    assert_eq!(w.rev("HEAD"), next);
    // the draft's directory gone from the clone: nothing held, the ref dropped
    git(&w.root, &["rm", "-rq", "specs/open/features/467-a"]);
    git(&w.root, &["commit", "-qm", "467: withdrawn"]);
    let said = file_from(&w.tool, &w.rev("HEAD"));
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(!said.stdout.contains("held back"), "{}", said.stdout);
    assert_eq!(
        git(&w.root, &["for-each-ref", "--format=%(refname)", REF]),
        ""
    );
}

// A held filing from a held tree beside the clone's other states: with another agent's draft in the clone, the clone is untouched all the
// same, its merge kept as its ref; a released pool tree filing its own HEAD (`make task-add`'s) moves itself, the clone untouched, and ends red,
// since no later filing files from that tree (S2585).
// Asserts FILING_REPLAYED_NEVER_MERGED.held_place_by_ref.
#[test]
fn a_held_filing_from_a_held_tree_keeps_the_clone_s_merge_or_moves_the_tree_that_filed_its_own_head(
) {
    // Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
    let w = super::with_a_foreign_draft("file-staged-held-from-aside");
    put(&w.root, "specs/open/features/467-a/spec.md", DRAFT);
    put(
        &w.root,
        "specs/open/features/451-x/request.md",
        "# Request\n",
    );
    git(
        &w.root,
        &[
            "add",
            "specs/open/features/467-a/spec.md",
            "specs/open/features/451-x/request.md",
        ],
    );
    git(&w.root, &["commit", "-qm", "467: drafted"]);
    let own = w.rev("HEAD");
    hand_in_at(
        &w.tool,
        &[(
            super::SPEC_MD,
            &format!("{FAITHFUL_SPEC}- as a hand-in left it\n"),
        )],
    );
    let said = file_from(&w.tool, &own);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains(&format!("kept as {REF}")),
        "{}",
        said.stdout
    );
    assert_eq!(w.rev(&format!("{REF}^1")), own, "{}", said.stdout);
    assert_eq!(w.rev(&format!("{REF}^2")), w.rev(STAGING));
    assert_eq!(w.rev("HEAD"), own);
    super::the_draft_stands(&w);
    // a released pool tree's own commit, a held draft in it: the tree moves beside staging, the clone untouched
    git(&w.tool, &["checkout", "-q", "--detach", STAGING]);
    put(
        &w.tool,
        "specs/open/features/468-b/request.md",
        "# Request\n",
    );
    put(&w.tool, "rust/released.rs", "fn r() {}\n");
    git(&w.tool, &["add", "-A"]);
    git(
        &w.tool,
        &["commit", "-qm", "468: filed from a released tree"],
    );
    let mine = git(&w.tool, &["rev-parse", "HEAD"]);
    let said = file_from(&w.tool, "HEAD");
    assert_eq!(said.code, 1, "{}", said.stdout);
    let held = "file-staged: held back, NOT filed: specs/open/features/468-b (";
    assert!(said.stderr.starts_with(held), "{}", said.stderr);
    let dropped = format!("the next handout of {} drops it", w.tool.display());
    assert!(said.stderr.contains(&dropped), "{}", said.stderr);
    assert!(!said.stdout.contains("clone keeps it"), "{}", said.stdout);
    assert!(said.stdout.contains("the clone, not at"), "{}", said.stdout);
    assert!(on_staging(&w, "rust/released.rs"));
    assert!(!on_staging(&w, "specs/open/features/468-b/request.md"));
    assert_eq!(git(&w.tool, &["rev-parse", "HEAD^1"]), mine);
    assert_eq!(git(&w.tool, &["rev-parse", "HEAD^2"]), w.rev(STAGING));
    assert_eq!(w.rev("HEAD"), own);
}

// The commits a filing counts are those whose change `staging` lacks by content: the draft's, held still, and the one just committed - the
// same two at every filing while the hold lasts. A count of `staging..HEAD` would grow at each, since a held filing leaves the clone's own
// commits beside `staging`'s copies of them.
#[test]
fn a_held_filing_counts_only_the_commits_whose_change_staging_lacks() {
    let w = drafted("file-staged-held-count");
    let said = file(&w.root, "file it", &super::own("T10"), None);
    assert!(
        said.stdout
            .contains("2 commit(s) of the clone, one just committed, filed onto"),
        "{}",
        said.stdout
    );
    for id in ["T11", "T12", "T13"] {
        with_task(&w.root, id);
        let said = file(&w.root, &format!("file {id}"), &super::own(id), None);
        assert_eq!(said.code, 0, "{}", said.stderr);
        assert!(
            said.stdout
                .contains("2 commit(s) of the clone, one just committed, filed onto"),
            "{id}: {}",
            said.stdout
        );
    }
    // by reachability the clone's HEAD stands ahead of staging by its own commits since the hold alone - the draft's and the four filings'
    // - no merge among them, the clone never moved
    let ahead = git(
        &w.root,
        &["rev-list", "--count", &format!("{STAGING}..HEAD")],
    );
    assert_eq!(ahead.trim(), "5");
}

// A landing's filing (`file_rows`, which `rows_filed.rs`, `pool_filed.rs` and `carry_filed.rs` of `rust/gate/crates/land_run/src/` file by)
// that holds a directory back is a stop naming it, never `None` (filed): `staging` took nothing of it, and the scratch tree that holds it
// is removed with its kept ref.
// Asserts LANDING_WRITES_NO_TRACKED_FILE.landing_tree_put_back.
#[test]
fn a_landing_s_filing_that_holds_a_directory_back_is_a_stop_naming_it() {
    // Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
    let w = World::new("file-rows-held", UNSET);
    let tip = w.rev(STAGING);
    put(
        &w.root,
        "specs/open/features/468-b/claims-carried.jsonl",
        "{}\n",
    );
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "rows"]);
    let head = w.rev("HEAD");
    let stop = super::super::file_rows(&w.root, &head).unwrap();
    assert_eq!(w.rev(STAGING), tip);
    let stop = stop.unwrap_or_default();
    assert!(
        stop.contains("held back: specs/open/features/468-b (no spec.md yet"),
        "{stop}"
    );
    assert!(stop.contains("staging took nothing of it"), "{stop}");
    // beside a part staging takes: that part filed, the held one still the stop
    with_task(&w.root, "T10");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "rows and a task"]);
    let head = w.rev("HEAD");
    let stop = super::super::file_rows(&w.root, &head)
        .unwrap()
        .unwrap_or_default();
    assert!(holds_task(&w.root, STAGING, "T10"));
    assert!(
        stop.contains("held back: specs/open/features/468-b"),
        "{stop}"
    );
    assert!(
        stop.contains(&format!(
            "the rest filed onto staging {}",
            super::super::short(&w.rev(STAGING))
        )),
        "{stop}"
    );
}

// A landing's filing that one of the filing's stops refuses (a task id put on a second task line) is that stop's words, `staging`
// unmoved - never `None`, which says the rows filed.
#[test]
fn a_landing_s_filing_a_stop_refuses_says_the_stop() {
    // Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
    let w = World::new("file-rows-stop", UNSET);
    let tip = w.rev(STAGING);
    put(&w.root, TASKS_MD, &list("- [x] T9 again\n"));
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "T9 filed again"]);
    let head = w.rev("HEAD");
    let stop = super::super::file_rows(&w.root, &head)
        .unwrap()
        .unwrap_or_default();
    assert!(stop.contains("task id T9"), "{stop}");
    assert_eq!(w.rev(STAGING), tip);
}

// Catches a filing that names a rule its decision's card does not have passed, where the whole tree's own check would refuse every batch.
// Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
#[test]
fn a_rule_no_card_names_stops_the_filing() {
    let w = World::new("file-staged-rule-unnamed", UNSET);
    let ident = "docs/process/HELD_RULE";
    let card = "the summary\n\n- `first`: one\n";
    put(&w.root, &format!("{ident}/CLAUDE.md"), card);
    put(&w.root, &format!("{ident}/why.md"), "why\n");
    put(&w.root, &format!("{ident}/ident.json"), "{}\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the decision"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    let tip = git(&w.root, &["rev-parse", STAGING]);
    // a file the coordinator keeps, so no answers are asked of it first
    let entry = "docs/process/audits/citation-trials/500-T58.md";
    put(&w.root, entry, "HELD_RULE.other\n");
    let said = file(&w.root, "479: a rule", &[entry.to_owned()], None);
    let err = said.stderr;
    assert_eq!(said.code, 1, "{err}");
    assert!(
        err.contains("a check of the whole tree would refuse every batch"),
        "{err}"
    );
    assert!(err.contains("HELD_RULE.other"), "{err}");
    assert_eq!(git(&w.root, &["rev-parse", STAGING]), tip);
}

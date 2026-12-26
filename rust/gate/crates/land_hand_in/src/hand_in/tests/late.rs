// A late note (`folded::LATE`) that the builder's own tree held, and so stood in front of it in `make plan-section`, loses its mark in
// the hand-in's commit, so that the tick closes it with its task as built. One the tree did not hold keeps its mark.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_plan::plan::folded::{FOLDED, LATE};

use super::{clear, commit, handed, handed_out, landed, pool, DONE};

const AT: &str = "specs/open/features/9001-x/tasks.md";

// The hand-in's commit holds its tick: T01 ticked, and the late note `slip` kept open as a box of its own (`T01a`). Its mark kept it
// from being archived, unbuilt, with T01.
fn kept_open(root: &std::path::Path, slip: &str) {
    let open = git(root, &["show", &format!("{DONE}:{AT}")]);
    assert!(
        open.contains(&format!("- [ ] T01a {slip} (folded into T01 late")),
        "{open}"
    );
    let all = l7r_records::features::tasks::all_text_at(root, DONE, "9001");
    assert!(l7r_records::features::tasks::archived(&all, "T01"), "{all}");
}

// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_late_note_the_tree_held_is_handed_in_unmarked_and_one_it_did_not_keeps_its_mark() {
    let (_dir, root, tree) = pool("hand-in-late");
    let seen = format!("- [ ] T01 one\n{FOLDED}a quote{LATE}b2 held T01]\n");
    commit(&root, "a note", &[(AT, &seen)]);
    handed_out(&root, &tree);
    // filed while the tree was held: not in the tree, so not seen
    let unseen = format!("{seen}{FOLDED}a slip{LATE}t01 held T01]\n");
    commit(&root, "a later note", &[(AT, &unseen)]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    // the note the tree held stands under the ticked T01 as built, and the one it did not hold is kept open as T01a
    kept_open(&root, "a slip");
    let tasks = git(&root, &["show", &format!("{DONE}:{AT}")]);
    assert!(
        tasks.contains("- [x] T01 one\n      folded in: a quote\n"),
        "{tasks}"
    );
    assert!(said.stdout.contains("a quote"), "{}", said.stdout);
}

// A hand-in that stopped on a conflict and resumed after its base moved commits its scratch again on the old base. That base's tasks.md
// holds a late note filed before the first attempt, which the builder never saw. The note keeps its mark, because across the resume the
// comparison reads the first scratch commit, the tree as the builder held it.
// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_late_note_the_base_held_keeps_its_mark_across_a_resume_whose_base_moved() {
    let (_dir, root, tree) = pool("hand-in-late-moved");
    commit(&root, "a task", &[(AT, "- [ ] T01 one\n")]);
    handed_out(&root, &tree);
    let unseen = format!("- [ ] T01 one\n{FOLDED}a slip{LATE}t01 held T01]\n");
    let lib = ("rust/lib.rs", "fn base() {}\n");
    commit(&root, "a later note", &[(AT, &unseen), lib]);
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    let said = handed(&tree, "clone", &clear);
    assert_eq!(said.code, 2, "{}", said.stderr);
    commit(
        &root,
        "the base moves",
        &[("rust/later.rs", "fn later() {}\n")],
    );
    put(&tree, "rust/lib.rs", "fn both() {}\n");
    git(&tree, &["add", "--", "rust/lib.rs"]);
    let resumed = handed(&tree, "clone", &clear);
    landed(&resumed);
    assert!(
        resumed.stdout.contains("the base moved"),
        "{}",
        resumed.stdout
    );
    assert!(
        !resumed.stdout.contains("handed in unmarked"),
        "{}",
        resumed.stdout
    );
    kept_open(&root, "a slip");
}

// A lost swap carries the hand-in's commit, the base and the work, onto the new tip and asks of its notes again. That commit's tasks.md
// holds a late note the base held, which the builder never saw, and the note keeps its mark.
// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_late_note_the_base_held_keeps_its_mark_across_a_lost_swap_s_carry() {
    let (_dir, root, t01, t02) = super::staged::two("hand-in-late-carried");
    commit(&root, "a task", &[(AT, "- [ ] T01 one\n- [ ] T02 two\n")]);
    handed_out(&root, &t01);
    let unseen = format!("- [ ] T01 one\n{FOLDED}a slip{LATE}t01 held T01]\n- [ ] T02 two\n");
    commit(&root, "a later note", &[(AT, &unseen)]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&t01, "rust/a.rs", "fn a() {}\n");
    put(&t02, "rust/b.rs", "fn b() {}\n");
    let once = std::rc::Rc::new(std::cell::Cell::new(false));
    let (t02_, once_) = (t02.clone(), std::rc::Rc::clone(&once));
    let _seam = super::staged::Seam::set(move || {
        if !once_.replace(true) {
            landed(&super::staged::second(&t02_));
        }
    });
    let said = handed(&t01, "staged", &clear);
    landed(&said);
    assert!(said.stdout.contains("after a lost swap"), "{}", said.stdout);
    assert!(
        !said.stdout.contains("handed in unmarked"),
        "{}",
        said.stdout
    );
    kept_open(&root, "a slip");
}

// A stop that kept no held file: its resume reads the scratch commit it stands at as the first one.
#[test]
fn a_stop_with_no_held_file_resumes_from_its_scratch_commit() {
    let (_dir, root, tree) = pool("hand-in-late-unheld");
    let seen = format!("- [ ] T01 one\n{FOLDED}a quote{LATE}b2 held T01]\n");
    commit(
        &root,
        "a note",
        &[(AT, &seen), ("rust/lib.rs", "fn base() {}\n")],
    );
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    let said = handed(&tree, "clone", &clear);
    assert_eq!(said.code, 2, "{}", said.stderr);
    let files = git(&tree, &["rev-parse", "--absolute-git-dir"]);
    std::fs::remove_file(std::path::Path::new(&files).join("l7r-hand-in/9001-T01.held")).unwrap();
    put(&tree, "rust/lib.rs", "fn both() {}\n");
    git(&tree, &["add", "--", "rust/lib.rs"]);
    landed(&handed(&tree, "clone", &clear));
    kept_open(&root, "a quote");
}

// The same of a task that is a file of its own: the note its tree held goes with it to `tasks/closed/`, and the one filed later is a file.
// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_late_note_in_a_task_s_own_file_is_unmarked_where_the_tree_held_it() {
    let (_dir, root, tree) = pool("hand-in-late-file");
    let (list, own) = (AT, "specs/open/features/9001-x/tasks/F9001.T01.md");
    let head = "---\nid: F9001.T01\ntitle: one\ntype: Lane\n---\n\n";
    let seen = format!("{head}{FOLDED}a quote{LATE}b2 held T01]\n");
    commit(&root, "a note", &[(list, "- [ ] T02 two\n"), (own, &seen)]);
    handed_out(&root, &tree);
    let unseen = format!("{seen}{FOLDED}a slip{LATE}t01 held T01]\n");
    commit(&root, "a later note", &[(own, &unseen)]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    assert!(said.stdout.contains("a quote"), "{}", said.stdout);
    let at = |rel: &str| {
        git(
            &root,
            &[
                "show",
                &format!("{DONE}:specs/open/features/9001-x/tasks/{rel}"),
            ],
        )
    };
    let closed = at("closed/F9001.T01.md");
    // the unmarked note is the file's whole text
    assert!(
        closed.ends_with(&format!("---\n\n{FOLDED}a quote")),
        "{closed}"
    );
    let kept = at("F9001.T01a.md");
    assert!(
        kept.contains("title: a slip (folded into T01 late"),
        "{kept}"
    );
}

// A batch's fix-up merged into `staging` by its own hand-in, on scratch clones. The batch's ref is moved first, whatever the merge
// comes to: clean, stopped in conflict for its builder and finished by the same command, a second fix-up of the batch merged as the
// first, or a merge given up and left to the taking of main.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool::{self, Base};
use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use l7r_queue::builder_queue::repairs;

use super::super::super::tests::has;
use super::super::staged::BETWEEN;
use super::super::{none as clear, run};
use super::fixup::{awaiting, AT};
use super::{commit, held};

const STAGING: &str = "refs/heads/staging";
const LIB: &str = "rust/lib.rs";
// The exit of a fix-up handed in whose merge into `staging` its builder still owes.
const OWED: i32 = 4;

// [`awaiting`]'s world with `staging` one commit past the batch, `files` its change: the tip beside them.
fn world(tag: &str, files: &[(&str, &str)]) -> (TempDir, PathBuf, PathBuf, String) {
    let (dir, root, tree, base) = awaiting(tag);
    let tip = on_staging(&root, &base, files);
    (dir, root, tree, tip)
}

// A commit of `files` on `parent`, `staging` moved to it.
fn on_staging(root: &Path, parent: &str, files: &[(&str, &str)]) -> String {
    let side = root.join("../side");
    if !side.exists() {
        let at = side.to_string_lossy().into_owned();
        git(root, &["worktree", "add", "-q", "--detach", &at]);
    }
    git(&side, &["checkout", "-q", "-f", "--detach", parent]);
    commit(&side, "staging's", files);
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", STAGING, &sha]);
    sha
}

fn handed(tree: &Path) -> Reply {
    let args = ["T01".to_owned(), "9001".to_owned()];
    let msg = ("9001 T01: the fix-up", "", "");
    run(&args, tree, msg, &Ok(Base::Staged), &clear)
}

fn tip(root: &Path, name: &str) -> String {
    git(root, &["rev-parse", name])
}

// `staging`'s tip is the merge of `fix` onto `was`.
fn merged(root: &Path, was: &str, fix: &str) {
    let parents = git(root, &["log", "-1", "--format=%P", STAGING]);
    assert_eq!(parents, format!("{was} {fix}"));
}

// The fix-up stopped in conflict on [`LIB`]: the batch moved on, its entry answered, the tree held with the conflict in it.
fn stopped(tag: &str) -> (TempDir, PathBuf, PathBuf, String, String) {
    let (dir, root, tree, was) = world(tag, &[(LIB, "fn staging() {}\n")]);
    let base = tip(&root, AT);
    put(&tree, LIB, "fn fix() {}\n");
    let said = handed(&tree);
    assert_eq!((said.code, said.stdout.as_str()), (OWED, ""));
    has(&said.stderr, "HANDED IN");
    has(&said.stderr, LIB);
    has(&said.stderr, "make builder-done T=T01 F=9001");
    let fix = tip(&root, AT);
    assert_eq!(git(&root, &["rev-parse", &format!("{AT}^")]), base);
    assert!(repairs::open(&root.join(".git")).is_empty());
    assert_eq!(tip(&root, STAGING), was);
    assert!(held(&root));
    has(&std::fs::read_to_string(tree.join(LIB)).unwrap(), "<<<<<<<");
    (dir, root, tree, was, fix)
}

// Asserts FIXUP_MERGED_BY_ITS_BUILDER.merged_at_hand_in.
#[test]
fn a_fix_up_s_hand_in_merges_it_into_staging_and_the_batch_s_ref_moves_as_before() {
    let (_dir, root, tree, was) = world("fixup-merge", &[("docs/b.md", "staging's\n")]);
    put(&tree, LIB, "fn fix() {}\n");
    let said = handed(&tree);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(&said.stdout, "merged into staging as ");
    let fix = tip(&root, AT);
    merged(&root, &was, &fix);
    let lib = git(&root, &["show", &format!("{STAGING}:{LIB}")]);
    assert_eq!(lib, "fn fix() {}");
    let subject = git(&root, &["log", "-1", "--format=%s", STAGING]);
    has(&subject, "take fix-up: batch 9001-1's r1 ");
    assert!(!held(&root) && repairs::open(&root.join(".git")).is_empty());
}

// Asserts FIXUP_MERGED_BY_ITS_BUILDER.batch_never_waits.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.conflict_is_the_builders.
#[test]
fn a_fix_up_that_conflicts_with_staging_moves_the_batch_on_and_is_finished_by_the_same_command() {
    let (_dir, root, tree, was, fix) = stopped("fixup-merge-conflict");
    // run again unresolved: refused, nothing moved
    let early = handed(&tree);
    assert_eq!(early.code, 2);
    has(&early.stderr, "an unmerged path stands: rust/lib.rs");
    put(&tree, LIB, "fn staging() {}\nfn fix() {}\n");
    git(&tree, &["add", "--", LIB]);
    let said = handed(&tree);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    merged(&root, &was, &fix);
    assert_eq!(tip(&root, AT), fix, "the batch's ref is moved once");
    assert!(!held(&root));
    // the resolution is the next snapshot's tier review's to read, as an integrate repair's is
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    let last = log.lines().rfind(|l| l.contains("\"done\"")).unwrap();
    has(last, &tip(&root, STAGING));
    has(last, "\"base\":\"staged\"");
}

// A resolution that is `staging`'s side whole still makes the merge.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.conflict_is_the_builders.
#[test]
fn a_fix_up_resolved_to_staging_s_side_is_merged() {
    let (_dir, root, tree, was, fix) = stopped("fixup-merge-ours");
    put(&tree, LIB, "fn staging() {}\n");
    git(&tree, &["add", "--", LIB]);
    let said = handed(&tree);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    merged(&root, &was, &fix);
}

// A merge aborted by hand is made again, never read as resolved with the fix left out; a commit by hand is refused.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.conflict_is_the_builders.
#[test]
fn a_merge_undone_by_hand_is_made_again_and_a_commit_by_hand_is_refused() {
    let (_dir, root, tree, was, _fix) = stopped("fixup-merge-undone");
    git(&tree, &["merge", "--abort"]);
    let again = handed(&tree);
    assert_eq!(again.code, OWED, "{}", again.stderr);
    put(&tree, LIB, "fn both() {}\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "by hand"]);
    put(&tree, LIB, "fn more() {}\n");
    let said = handed(&tree);
    assert_eq!(said.code, 2);
    has(&said.stderr, "a commit made by hand stands there");
    assert_eq!(tip(&root, STAGING), was);
    assert!(held(&root));
}

// The batch landed first and main was taken: `staging` holds the fix-up, so nothing is left to merge and the tree goes free.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.main_taken_as_backstop.
#[test]
fn a_stopped_merge_staging_came_to_hold_meanwhile_is_let_go() {
    let (_dir, root, tree, _was, fix) = stopped("fixup-merge-held");
    let took = on_staging(&root, &fix, &[("docs/c.md", "main taken\n")]);
    let said = handed(&tree);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(&said.stdout, "staging holds it already");
    assert_eq!(tip(&root, STAGING), took);
    assert!(!held(&root));
}

// A second fix-up of the batch is merged as the first was.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.merged_at_hand_in.
#[test]
fn a_second_fix_up_of_the_batch_is_merged_too() {
    let (_dir, root, tree, _was) = world("fixup-merge-second", &[("docs/b.md", "staging's\n")]);
    put(&tree, LIB, "fn fix() {}\n");
    assert_eq!(handed(&tree).code, 0);
    let (first, was) = (tip(&root, AT), tip(&root, STAGING));
    let add = |rel: &str, line: String| {
        let had = std::fs::read_to_string(root.join(rel)).unwrap();
        put(&root, rel, &format!("{had}{line}\n"));
    };
    add(".git/l7r-lane/repairs.jsonl", r#"{"repair": "r2", "feature": "9001-x", "tasks": ["T01"], "kind": "fixup", "ejected": [], "batch": "9001-1", "why": "fixup", "units": ["rust/x lint"], "attempt": "/b.log"}"#.to_owned());
    add(
        ".git/l7r-lane/lane.jsonl",
        format!(
            r#"{{"event": "fixup", "batch": "9001-1", "n": 2, "repair": "r2", "base": "{first}", "ref": "{AT}", "carried": ["aaa"]}}"#
        ),
    );
    add(
        ".git/builder-pool.log",
        format!(
            r#"{{"event": "take", "tree": "{0}", "detail": "9001 T01"}}
{{"event": "brief", "tree": "{0}", "detail": "9001 T01", "kind": "fixup", "repair": "r2"}}"#,
            tree.display()
        ),
    );
    let hold = builder_pool::Tree {
        tree: tree.clone(),
        feature: "9001".to_owned(),
        tasks: vec!["T01".to_owned()],
        since: String::new(),
    };
    super::register(&root, hold);
    git(&tree, &["checkout", "-q", "-f", "--detach", &first]);
    put(&tree, LIB, "fn fix_again() {}\n");
    let said = handed(&tree);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    merged(&root, &was, &tip(&root, AT));
    assert_ne!(tip(&root, AT), first);
}

// Another hand-in takes the swap: the merge is made again on its tip; one that takes every swap leaves the fix-up handed in, the
// tree free and `staging` to the taking of main.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.batch_never_waits.
#[test]
fn a_lost_swap_is_merged_again_and_a_merge_that_cannot_be_made_never_holds_the_hand_in() {
    for (every, tag) in [(false, "fixup-merge-lost"), (true, "fixup-merge-starved")] {
        let (_dir, root, tree, _was) = world(tag, &[("docs/b.md", "staging's\n")]);
        put(&tree, LIB, "fn fix() {}\n");
        let (at, n) = (root.clone(), std::cell::Cell::new(0));
        BETWEEN.with(|b| {
            *b.borrow_mut() = Some(Box::new(move || {
                n.set(n.get() + 1);
                if every || n.get() == 1 {
                    let file = format!("docs/n{}.md", n.get());
                    on_staging(&at, STAGING, &[(&file, "another's\n")]);
                }
            }));
        });
        let said = handed(&tree);
        BETWEEN.with(|b| *b.borrow_mut() = None);
        assert_eq!((said.code, said.stderr.as_str()), (0, ""));
        assert!(!held(&root));
        let fix = tip(&root, AT);
        if every {
            has(&said.stdout, "NOT merged into staging");
            has(&said.stdout, "the taking of main");
        } else {
            merged(&root, &tip(&root, &format!("{STAGING}^1")), &fix);
            let names = git(&root, &["ls-tree", "--name-only", STAGING, "docs/"]);
            has(&names, "docs/n1.md");
        }
    }
}

// A builder that ends with its merge stopped (its context cap): its tree's release puts the merge back, so nothing is left in the
// tree to hold the next handout, and the batch went on at the hand-in.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.conflict_is_the_builders.
#[test]
fn a_released_tree_s_stopped_merge_is_put_back() {
    let (_dir, root, tree, was, fix) = stopped("fixup-merge-released");
    let args = ["release", "T01", "9001"].map(str::to_owned);
    let said = l7r_gate_task_tree::builder_tree::cli(&args, &root);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert_eq!(git(&tree, &["status", "--porcelain"]), "");
    assert!(!held(&root));
    // the fix-up stays the batch's, `staging` left to the taking of main
    assert_eq!((tip(&root, STAGING), tip(&root, AT)), (was, fix));
}

// With no `staging` to merge into, the fix-up is the batch's all the same.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.batch_never_waits.
#[test]
fn a_fix_up_with_no_staging_is_handed_in_and_said_not_merged() {
    let (_dir, root, tree, base) = awaiting("fixup-merge-none");
    put(&tree, LIB, "fn fix() {}\n");
    let said = handed(&tree);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(
        &said.stdout,
        "NOT merged into staging (refs/heads/staging does not exist)",
    );
    assert_eq!(git(&root, &["rev-parse", &format!("{AT}^")]), base);
    assert!(!held(&root));
}

// A merge quit by hand with its conflict left is refused as one in progress is; the mark of a run cut short before its merge began
// makes it from the start.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.conflict_is_the_builders.
#[test]
fn a_quit_merge_is_asked_its_conflict_and_a_run_cut_short_is_made_from_the_start() {
    let (_dir, root, tree, was, fix) = stopped("fixup-merge-quit");
    git(&tree, &["merge", "--quit"]);
    let said = handed(&tree);
    assert_eq!(said.code, 2);
    has(&said.stderr, "an unmerged path stands: rust/lib.rs");
    git(&tree, &["checkout", "-q", "-f", "--detach", &fix]);
    let again = handed(&tree);
    assert_eq!(again.code, OWED, "{}", again.stderr);
    put(&tree, LIB, "fn both() {}\n");
    git(&tree, &["add", "--", LIB]);
    let said = handed(&tree);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    merged(&root, &was, &fix);
}

// The swap lost to a taking that carried the fix-up itself: `staging` holds it, so no second merge is made.
// Asserts FIXUP_MERGED_BY_ITS_BUILDER.main_taken_as_backstop.
#[test]
fn a_swap_lost_to_a_tip_that_holds_the_fix_up_leaves_nothing_to_merge() {
    let (_dir, root, tree, _was) = world("fixup-merge-carried", &[("docs/b.md", "staging's\n")]);
    put(&tree, LIB, "fn fix() {}\n");
    let at = root.clone();
    BETWEEN.with(|b| {
        *b.borrow_mut() = Some(Box::new(move || {
            on_staging(&at, &tip(&at, AT), &[("docs/c.md", "main taken\n")]);
        }));
    });
    let said = handed(&tree);
    BETWEEN.with(|b| *b.borrow_mut() = None);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(&said.stdout, "staging holds it already");
    assert_eq!(tip(&root, &format!("{STAGING}^")), tip(&root, AT));
    assert!(!held(&root));
}

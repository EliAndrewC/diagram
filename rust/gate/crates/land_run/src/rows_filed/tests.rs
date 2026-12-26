// The rows owed at landing for hand-ins that wrote none, filed onto `staging` by the filing's own route, never main; the rows of a
// hand-in that carries the mark left to the check, which refuses them.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::tests::{fx, has, Fx};

// A row the ledger's check owes, so it would refuse.
const OWED: &str = "  | 2026-12-14 | spec-fidelity | MODE 4: PLAN REVIEW of one task's section - feature 449-x, task T1 (one) | ? | ? | ? | ? | ? | 5 s | 1k |\n";
// What the plan reviews' write appends: T1's own, a block review of the session's and another feature's task of the same id.
const T1_ROW: &str = "| 2026-12-14 | spec-fidelity | MODE 4: PLAN REVIEW of one task's section - feature 449-x, task T1 (one) | CLEAR |";
const BLOCK_ROW: &str =
    "| 2026-12-14 | spec-fidelity | MODE 4: PLAN REVIEW of block 2 - feature 449-x | CLEAR |";
const OTHER_ROW: &str =
    "| 2026-12-14 | spec-fidelity | MODE 4: PLAN REVIEW - feature 450-y, task T1 | CLEAR |";
// What the traced write appends: a pass naming T1, and one traced to the feature alone, which a later hand-in's may be.
const TRACED_ROW: &str =
    "| 2026-12-14 | impl-drift | Check the claims of feature 449-x, task T1 | IN-STEP |";
const FEATURE_ROW: &str = "| 2026-12-14 | impl-drift | Check the claims of 449-x | IN-STEP |";
const LEDGER: &str = ".tooling/logs/review-ledger/2026-12.md";

// T1 handed in without the mark, T2 with it.
fn tasks() -> Vec<String> {
    vec!["T1".to_owned(), "T2".to_owned()]
}

fn dir(fx: &Fx) -> PathBuf {
    fx.root.join("specs/open/features/449-x")
}

fn writes(plan: &str, traced: &str) -> Vec<String> {
    vec![plan.to_owned(), traced.to_owned()]
}

// The pool's log: a `done` line of each `(tasks, commit)`.
fn handed_in(fx: &Fx, lines: &[(&str, &str)]) {
    let text: String = lines
        .iter()
        .map(|(tasks, commit)| {
            let done = serde_json::json!({"utc": "2026-12-14T10:00:00Z", "event": "done", "tree": "/t", "detail": format!("449 {tasks}"), "commit": commit, "handed_in": true});
            done.to_string() + "\n"
        })
        .collect();
    put(
        &fx.root,
        &format!(".git/{}", l7r_text::names::POOL_LOG),
        &text,
    );
}

// A commit beside HEAD whose message carries the hand-in's mark: a hand-in whose writes ran.
fn marked(fx: &Fx) -> String {
    let message = format!(
        "449 T2: a hand-in after T09\n\nCo-Authored-By: A <a@b>\n{}\n",
        crate::MARK
    );
    git(&fx.root, &["commit", "-q", "--allow-empty", "-m", &message]);
    let made = tip(&fx.root, "HEAD");
    git(&fx.root, &["reset", "-q", "--hard", "HEAD~1"]);
    made
}

// A fixture with `staging` at its HEAD, T1 handed in at HEAD (no mark) and T2 with the mark, the ledger's check owing a row and the
// two writes appending their rows.
fn owing(tag: &str) -> Fx {
    let fx = fx(tag);
    let later = marked(&fx);
    let head = tip(&fx.root, "HEAD");
    handed_in(&fx, &[("T1", &head), ("T2", &later)]);
    git(&fx.root, &["update-ref", super::STAGING, "HEAD"]);
    *fx.answers.ledger.borrow_mut() = OWED.to_owned();
    *fx.answers.ledger_in_dir.borrow_mut() = writes(
        &format!("{T1_ROW}\n{BLOCK_ROW}\n{OTHER_ROW}\n"),
        &format!("{TRACED_ROW}\n{FEATURE_ROW}\n"),
    );
    fx
}

fn tip(root: &Path, r: &str) -> String {
    git(root, &["rev-parse", r])
}

fn asked(fx: &Fx) -> String {
    fx.answers.asked.borrow().join("\n")
}

// Asserts LANDING_WRITES_NO_TRACKED_FILE.push_adds_nothing.
// Asserts LANDING_WRITES_NO_TRACKED_FILE.rest_filed_to_staging.
#[test]
fn an_earlier_hand_in_s_owed_rows_go_onto_staging_by_the_filing_and_a_later_one_s_do_not() {
    let fx = owing("rows-filed");
    let (head, was) = (tip(&fx.root, "HEAD"), tip(&fx.root, super::STAGING));
    assert_eq!(fx.land.file_owed_rows(&dir(&fx), &tasks()), Ok(()));
    let now = tip(&fx.root, super::STAGING);
    assert_eq!(tip(&fx.root, &format!("{now}^")), was);
    assert_eq!(git(&fx.root, &["diff", "--name-only", &was, &now]), LEDGER);
    // T1's plan review and its traced pass kept; the session's block review, another feature's and the feature-only pass dropped
    let rows = git(&fx.root, &["show", &format!("{now}:{LEDGER}")]);
    assert_eq!(rows, format!("{T1_ROW}\n{TRACED_ROW}"));
    let subject = git(&fx.root, &["log", "-1", "--format=%s", &now]);
    has(
        &subject,
        "449-x T1: the ledger rows owed at landing for hand-ins made before 486 T09",
    );
    // the landing's own tree and HEAD as they were, its scratch tree gone, the filing's standing one alone left
    assert_eq!(tip(&fx.root, "HEAD"), head);
    assert_eq!(git(&fx.root, &["status", "--porcelain"]), "");
    assert!(!fx.root.join(".git/l7r-rows-filed").exists());
    let trees = git(&fx.root, &["worktree", "list"]);
    let (standing, own): (Vec<_>, Vec<_>) = trees.lines().partition(|l| l.contains("l7r-filing-"));
    assert_eq!((standing.len(), own.len()), (1, 1), "{trees}");
    has(&fx.said().0, "rows owed for 449-x T1, handed in before their hand-ins wrote rows, filed onto staging by the filing's own route");
    // both writes asked of the scratch tree's ledger for the earlier task alone - T2, whose hand-in has the mark, is no part of
    // them
    let asked = asked(&fx);
    has(
        &asked,
        "/.tooling/logs/review-ledger --refuse --landing 449-x --tasks T1 T2",
    );
    has(&asked, "ledger --write-plan-reviews --ledger ");
    has(
        &asked,
        "ledger --write specs/open/features/449-x/ (the records its checks wrote; make land) --ledger ",
    );
    let scratch_writes = asked.lines().filter(|l| {
        l.starts_with("ledger --write")
            && l.ends_with("l7r-rows-filed/.tooling/logs/review-ledger --landing 449-x --tasks T1")
    });
    assert_eq!(scratch_writes.count(), 2, "{asked}");
    let all = asked.lines().filter(|l| l.starts_with("ledger --write"));
    assert_eq!(all.count(), 2, "{asked}");
}

// Asserts LANDING_WRITES_NO_TRACKED_FILE.rest_filed_to_staging.
#[test]
fn nothing_is_written_without_staging_at_a_hand_in_or_for_no_earlier_hand_in() {
    // no `staging`: nothing asked
    let fx = fx("rows-filed-none");
    *fx.answers.ledger.borrow_mut() = OWED.to_owned();
    assert_eq!(fx.land.file_owed_rows(&dir(&fx), &tasks()), Ok(()));
    assert!(fx.answers.asked.borrow().is_empty());
    // a hand-in's first pass: its own write is the hand-in's (`hand_in/rows.rs`)
    let fx = owing("rows-filed-hand-in");
    fx.land.hand_in.replace(Some(tip(&fx.root, "HEAD")));
    assert_eq!(fx.land.file_owed_rows(&dir(&fx), &tasks()), Ok(()));
    assert!(fx.answers.asked.borrow().is_empty());
    // nothing owed: the check asked, nothing written
    let fx = owing("rows-filed-clear");
    *fx.answers.ledger.borrow_mut() = String::new();
    assert_eq!(fx.land.file_owed_rows(&dir(&fx), &tasks()), Ok(()));
    assert!(!asked(&fx).contains("--write"), "{}", asked(&fx));
    // no earlier hand-in: T2's has the mark, T3 is in no hand-in, T4's commit is gone - the check refuses, not even asked here
    let fx = owing("rows-filed-later");
    let gone = "0123456789abcdef0123456789abcdef01234567";
    let later = marked(&fx);
    handed_in(&fx, &[("T2", &later), ("T4", gone)]);
    let was = tip(&fx.root, super::STAGING);
    let ids = ["T2", "T3", "T4"].map(str::to_owned);
    assert_eq!(fx.land.file_owed_rows(&dir(&fx), &ids), Ok(()));
    assert_eq!(tip(&fx.root, super::STAGING), was);
    assert!(fx.answers.asked.borrow().is_empty(), "{}", asked(&fx));
    // a task handed in again, with the mark, is read by its newest hand-in
    let fx = owing("rows-filed-again");
    let (head, later) = (tip(&fx.root, "HEAD"), marked(&fx));
    handed_in(&fx, &[("T1", &head), ("T1", &later)]);
    assert_eq!(fx.land.file_owed_rows(&dir(&fx), &tasks()), Ok(()));
    assert!(fx.answers.asked.borrow().is_empty(), "{}", asked(&fx));
}

#[test]
fn a_write_of_no_row_to_keep_files_nothing() {
    // the writes append only the session's block review and another feature's plan review: none kept, no commit, no file left
    let fx = owing("rows-filed-unkept");
    *fx.answers.ledger_in_dir.borrow_mut() = writes(&format!("{BLOCK_ROW}\n{OTHER_ROW}\n"), "");
    let was = tip(&fx.root, super::STAGING);
    assert_eq!(fx.land.file_owed_rows(&dir(&fx), &tasks()), Ok(()));
    assert_eq!(tip(&fx.root, super::STAGING), was);
    assert!(fx.said().0.is_empty());
    // a ledger file the tip holds keeps its rows, the kept ones appended
    let fx = owing("rows-filed-kept-file");
    put(&fx.root, LEDGER, "| kept |\n");
    git(&fx.root, &["add", "--", LEDGER]);
    git(&fx.root, &["commit", "-q", "-m", "a ledger"]);
    git(&fx.root, &["update-ref", super::STAGING, "HEAD"]);
    assert_eq!(fx.land.file_owed_rows(&dir(&fx), &tasks()), Ok(()));
    let rows = git(&fx.root, &["show", &format!("{}:{LEDGER}", super::STAGING)]);
    assert_eq!(rows, format!("| kept |\n{T1_ROW}\n{TRACED_ROW}"));
}

#[test]
fn staging_moved_meanwhile_is_taken_by_the_filing_s_merge() {
    let fx = owing("rows-filed-moved");
    let root = fx.root.clone();
    *fx.answers.on_write.borrow_mut() = Some(Box::new(move || {
        let tree = git(&root, &["write-tree"]);
        let parent = tip(&root, super::STAGING);
        let other = git(
            &root,
            &[
                "commit-tree",
                &tree,
                "-p",
                &parent,
                "-m",
                "another's hand-in",
            ],
        );
        git(&root, &["update-ref", super::STAGING, &other]);
    }));
    assert_eq!(fx.land.file_owed_rows(&dir(&fx), &tasks()), Ok(()));
    let now = tip(&fx.root, super::STAGING);
    let log = git(&fx.root, &["log", "--format=%s", &now]);
    has(&log, "another's hand-in");
    has(&log, "449-x T1: the ledger rows owed at landing");
    assert_eq!(
        git(&fx.root, &["show", &format!("{now}:{LEDGER}")]),
        format!("{T1_ROW}\n{TRACED_ROW}")
    );
    has(&fx.said().0, "filed onto staging by the filing's own route");
}

// Asserts LANDING_WRITES_NO_TRACKED_FILE.landing_tree_put_back.
#[test]
fn a_filing_that_stops_is_said_and_staging_is_unmoved() {
    // a task id put on a second task line under the rows' commit: the filing's own task-id stop
    let fx = owing("rows-filed-stopped");
    let scratch = fx.root.join(".git/l7r-rows-filed");
    let once = std::cell::Cell::new(true);
    *fx.answers.on_write.borrow_mut() = Some(Box::new(move || {
        if once.replace(false) {
            put(
                &scratch,
                "specs/open/features/449-x/tasks.md",
                "# Tasks\n\n- [ ] T1 one\n- [ ] T1 again\n",
            );
            git(&scratch, &["add", "-A"]);
            git(&scratch, &["commit", "-q", "-m", "a second T1"]);
        }
    }));
    let was = tip(&fx.root, super::STAGING);
    assert_eq!(fx.land.file_owed_rows(&dir(&fx), &tasks()), Ok(()));
    assert_eq!(tip(&fx.root, super::STAGING), was);
    has(&fx.said().1, "rows owed for 449-x T1 could not be filed onto staging - the filing stopped, staging unmoved: feature 449: task id T1 is on two task lines");
    assert!(!fx.root.join(".git/l7r-rows-filed").exists());
}

#[test]
fn a_scratch_tree_that_cannot_be_made_or_a_commit_refused_is_an_error() {
    let fx = owing("rows-filed-no-tree");
    put(&fx.root, ".git/l7r-rows-filed", "in the way\n");
    let err = fx.land.file_owed_rows(&dir(&fx), &tasks()).unwrap_err();
    has(&err, "land: no scratch tree for the owed ledger rows");
    let fx = owing("rows-filed-hook");
    fx.refuses("commit");
    let err = fx.land.file_owed_rows(&dir(&fx), &tasks()).unwrap_err();
    has(&err, "land: the owed ledger rows could not be committed");
}

// The ledger folder's files read: none where it is absent, a folder inside it passed over, an unreadable file an error naming it;
// a file the writes made that keeps nothing and cannot be removed is an error naming it.
#[test]
fn the_ledger_folder_s_files_are_read_and_put_back_or_their_failure_named() {
    use std::os::unix::fs::PermissionsExt as _;
    let t = l7r_os::tempdir::TempDir::new("rows-filed-texts");
    let ledger = t.path().join("ledger");
    assert!(super::texts(&ledger).unwrap().is_empty());
    std::fs::create_dir_all(ledger.join("inner")).unwrap();
    std::fs::write(ledger.join("2026-12.md"), "| row |\n").unwrap();
    let read: Vec<PathBuf> = super::texts(&ledger).unwrap().into_keys().collect();
    assert_eq!(read, [ledger.join("2026-12.md")]);
    std::fs::write(ledger.join("bad.md"), [0xff, 0xfe]).unwrap();
    has(&super::texts(&ledger).unwrap_err(), "bad.md: ");
    std::fs::remove_file(ledger.join("bad.md")).unwrap();
    // the file is new since `before` and keeps no row: removed, which a folder no one may write refuses
    let before = std::collections::BTreeMap::new();
    std::fs::set_permissions(&ledger, std::fs::Permissions::from_mode(0o555)).unwrap();
    let refused = super::kept_only(&ledger, &before, "449-x", &["T1"]);
    std::fs::set_permissions(&ledger, std::fs::Permissions::from_mode(0o755)).unwrap();
    has(&refused.unwrap_err(), "2026-12.md: ");
}

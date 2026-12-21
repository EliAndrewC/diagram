// RED FIRST (464 T03): a staged setting's integrate repair handed in - a taking's conflict as a MERGE commit onto `staging` (parents
// its tip and the entry's tip of main), a red merge's and a revert's repair as one plain commit there, a lost swap carried onto the
// tip that stands (cleanly, or stopped for the builder and resumed), no done ref and no `handed_in` kept, a revert's hand-in not
// refused for the failing change's uncarried done ref - and each way it refuses with nothing done.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use l7r_base::builder_pool::{self, Base};
use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use l7r_queue::builder_queue::repairs;
use serde_json::Value;

use super::super::super::carry::apply::Applied;
use super::super::super::tests::has;
use super::super::integrate::{of, Carry};
use super::super::staged::{BETWEEN, HAND_IN_TRIES};
use super::super::{none as clear, run};
use super::phases::{named, steps};
use super::{commit, held, holds, pool};

const STAGING: &str = "refs/heads/staging";
const SCRATCH: &str = "refs/l7r/hand-in/main-r1";

// The seam between a commit and its swap, cleared at the end.
struct Seam;

impl Seam {
    fn set(seam: impl Fn() + 'static) -> Self {
        BETWEEN.with(|b| *b.borrow_mut() = Some(Box::new(seam)));
        Self
    }
}

impl Drop for Seam {
    fn drop(&mut self) {
        BETWEEN.with(|b| *b.borrow_mut() = None);
    }
}

// A commit of `files` on `parent` in `root`, made without moving any ref.
fn on(root: &Path, parent: &str, subject: &str, files: &[(&str, &str)]) -> String {
    let side = root.join("../side");
    if !side.exists() {
        git(
            root,
            &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
        );
    }
    git(&side, &["checkout", "-q", "-f", "--detach", parent]);
    commit(&side, subject, files);
    git(&side, &["rev-parse", "HEAD"])
}

fn tip(root: &Path) -> String {
    git(root, &["rev-parse", STAGING])
}

fn parents(root: &Path, sha: &str) -> Vec<String> {
    git(root, &["rev-list", "--parents", "-n1", sha])
        .split_whitespace()
        .skip(1)
        .map(str::to_owned)
        .collect()
}

// The pool's log lines of `event`.
fn events(root: &Path, event: &str) -> Vec<Value> {
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap_or_default();
    log.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|l| l["event"] == event)
        .collect()
}

// The tree held by `feature` `task`, briefed as a fix for `repair`.
fn hold(root: &Path, tree: &Path, feature: &str, task: &str, repair: &str) {
    let held = builder_pool::Tree {
        tree: tree.to_path_buf(),
        feature: feature.to_owned(),
        tasks: vec![task.to_owned()],
        since: String::new(),
    };
    super::register(root, held);
    let brief = format!("{{\"event\": \"brief\", \"tree\": \"{}\", \"detail\": \"{feature} {task}\", \"kind\": \"fix\", \"repair\": \"{repair}\"}}\n", tree.display());
    let log = root.join(".git/builder-pool.log");
    let had = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, had + &brief).unwrap();
}

// The hand-in of `task` `feature` at `staged`, its message `msg`.
fn said_as(tree: &Path, task: &str, feature: &str, msg: &str) -> Reply {
    let args = [task.to_owned(), feature.to_owned()];
    run(&args, tree, (msg, "", ""), &Ok(Base::Staged), &clear)
}

// [`said_as`] with a Decisions list, which the default review tier asks.
fn handed(tree: &Path, task: &str, feature: &str) -> Reply {
    said_as(tree, task, feature, "the repair\n\nDecisions: none")
}

// A world with a taking's conflict filed as r1: `staging` and main each changed `rust/lib.rs` from the clone's HEAD, the tree held
// for `main r1` and standing at `staging`'s tip with main merged in uncommitted, in conflict (as `land --keep merge` leaves it).
// With `taken` false the entry is a red merge's: no `take-main` line, the tree clean at the tip.
fn main_world(tag: &str, taken: bool) -> (TempDir, PathBuf, PathBuf, String, String) {
    let (dir, root, tree) = pool(tag);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let staging = on(&root, &base, "staging's", &[("rust/lib.rs", "fn s() {}\n")]);
    git(&root, &["update-ref", STAGING, &staging]);
    let main = on(&root, &base, "main's", &[("rust/lib.rs", "fn m() {}\n")]);
    let entry = format!("{{\"utc\": \"2026-11-29T01:00:00Z\", \"repair\": \"r1\", \"feature\": \"\", \"tasks\": [], \"kind\": \"integrate\", \"ejected\": [], \"batch\": \"main-{main}\", \"why\": \"main\", \"units\": [], \"attempt\": \"a\"}}\n");
    put(&root, ".git/l7r-lane/repairs.jsonl", &entry);
    if taken {
        let took = format!("{{\"event\": \"take-main\", \"main\": \"{main}\", \"conflict\": [\"rust/lib.rs\"], \"repair\": \"r1\"}}\n");
        put(&root, ".git/l7r-lane/lane.jsonl", &took);
    }
    hold(&root, &tree, "main", "r1", "r1");
    git(&tree, &["checkout", "-q", "-f", "--detach", &staging]);
    if taken {
        let (rc, _) = super::super::super::unfinished::git(
            &tree,
            &["merge", "--no-commit", "--no-ff", &main],
        )
        .unwrap();
        assert_ne!(rc, 0);
    }
    (dir, root, tree, staging, main)
}

// The builder's resolution of the merge: both sides kept, added.
fn resolved(tree: &Path) {
    put(tree, "rust/lib.rs", "fn s() {}\nfn m() {}\n");
    git(tree, &["add", "-A"]);
}

// The repair kept: the `done` line answers it, `base` staged, no done ref, no `handed_in`, the entry closed and the tree free.
fn answered(root: &Path, id: &str) {
    let done = events(root, "done").pop().unwrap();
    assert_eq!(
        (&done["repair_of"], &done["base"], done.get("handed_in")),
        (&Value::from(id), &Value::from("staged"), None)
    );
    assert_eq!(
        git(
            root,
            &["for-each-ref", "--format=%(refname)", "refs/l7r/done"]
        ),
        ""
    );
    assert!(!holds(root, SCRATCH));
    assert!(repairs::open(&root.join(".git")).iter().all(|r| r.id != id));
    assert!(!held(root));
}

#[test]
fn a_taking_s_conflict_hands_in_as_a_merge_of_staging_s_tip_and_that_tip_of_main() {
    let (_dir, root, tree, staging, main) = main_world("integrate-main", true);
    resolved(&tree);
    let said = handed(&tree, "r1", "main");
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    has(
        &said.stdout,
        &format!(
            "hand-in: repair r1 (main) committed as the merge of main {} ",
            &main[..10]
        ),
    );
    has(
        &said.stdout,
        ", refs/heads/staging moved to it\nbuilder-done: ",
    );
    let now = tip(&root);
    assert_eq!(parents(&root, &now), [staging, main.clone()]);
    assert_eq!(
        git(&root, &["show", &format!("{now}:rust/lib.rs")]),
        "fn s() {}\nfn m() {}"
    );
    // the merge left in progress was quit, nothing of it left in the tree
    let merging = git(&tree, &["rev-parse", "--git-path", "MERGE_HEAD"]);
    assert!(!tree.join(merging).exists());
    answered(&root, "r1");
    // staging holds main: the queue's own rule closes the conflict
    assert_eq!(
        git(&root, &["merge-base", "--is-ancestor", &main, STAGING]),
        ""
    );
}

#[test]
fn a_red_merge_s_repair_is_one_plain_commit_on_staging_s_tip() {
    let (_dir, root, tree, staging, _main) = main_world("integrate-red", false);
    put(&tree, "rust/fix.rs", "fn fix() {}\n");
    let said = handed(&tree, "r1", "main");
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    has(
        &said.stdout,
        "hand-in: repair r1 (main) committed as the commit ",
    );
    has(
        &said.stdout,
        ", 1 file(s), refs/heads/staging moved to it\n",
    );
    let now = tip(&root);
    assert_eq!(parents(&root, &now), [staging]);
    assert_eq!(
        git(&root, &["show", "--name-only", "--format=", &now]),
        "rust/fix.rs"
    );
    answered(&root, "r1");
}

// 465 T03 (lane-48's f83): a red alone batch's repair - develop's own commits gated red, no hand-in among them - is held under
// `main` and handed in as a red merge's is: one plain commit on `staging`'s tip, the entry answered.
#[test]
fn a_red_alone_batch_s_repair_is_one_plain_commit_on_staging_s_tip() {
    let (_dir, root, tree, staging, _main) = main_world("integrate-alone", false);
    let entry = "{\"utc\": \"2026-12-01T01:00:00Z\", \"repair\": \"r1\", \"feature\": \"464-z\", \"tasks\": [], \"kind\": \"integrate\", \"ejected\": [], \"batch\": \"lane-48\", \"why\": \"red\", \"units\": [], \"attempt\": \"a\"}\n";
    put(&root, ".git/l7r-lane/repairs.jsonl", entry);
    let formed = format!("{{\"event\": \"batch\", \"batch\": \"lane-48\", \"mode\": \"snapshot\", \"snapshot\": \"{staging}\", \"changes\": [], \"alone\": true}}\n");
    put(&root, ".git/l7r-lane/lane.jsonl", &formed);
    put(&tree, "rust/fix.rs", "fn fix() {}\n");
    let said = handed(&tree, "r1", "main");
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    let now = tip(&root);
    assert_eq!(parents(&root, &now), [staging]);
    assert_eq!(
        git(&root, &["show", "--name-only", "--format=", &now]),
        "rust/fix.rs"
    );
    answered(&root, "r1");
}

// 468 T54 (r121, 2026-12-02): a taskless fix repair - its ejected change a session's hand carry, no task named - is held under
// `main` as a red merge's is (the queue's reader) and handed in the same way: the change and its fix one plain commit on `staging`'s
// tip, the entry answered.
#[test]
fn a_taskless_repair_is_one_plain_commit_on_staging_s_tip() {
    let (_dir, root, tree, staging, _main) = main_world("integrate-taskless", false);
    let change = "8".repeat(40);
    let entry = format!("{{\"utc\": \"2026-12-02T03:20:36Z\", \"repair\": \"r1\", \"feature\": \"\", \"tasks\": [], \"kind\": \"fix\", \"ejected\": [\"{change}\"], \"batch\": \"check-589\", \"why\": \"red\", \"units\": [\"hooks-changed\"], \"attempt\": \"a\"}}\n");
    put(&root, ".git/l7r-lane/repairs.jsonl", &entry);
    let eject = format!("{{\"utc\": \"2026-12-02T03:20:36Z\", \"event\": \"eject\", \"batch\": \"check-589\", \"change\": \"{change}\", \"repair\": \"r1\", \"why\": \"red\"}}\n");
    put(&root, ".git/l7r-lane/lane.jsonl", &eject);
    put(&tree, "rust/fix.rs", "fn fix() {}\n");
    let said = handed(&tree, "r1", "main");
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    let now = tip(&root);
    assert_eq!(parents(&root, &now), [staging]);
    assert_eq!(
        git(&root, &["show", "--name-only", "--format=", &now]),
        "rust/fix.rs"
    );
    answered(&root, "r1");
}

#[test]
fn a_revert_s_repair_is_not_held_by_the_failing_change_s_uncarried_done_ref() {
    let (_dir, root, tree) = pool("integrate-revert");
    let base = git(&root, &["rev-parse", "HEAD"]);
    // the failing change C on staging, kept at its done ref and not carried; a later change touching its lines on top
    let c = on(
        &root,
        &base,
        "9001 T01: the change",
        &[("rust/lib.rs", "fn c() {}\n")],
    );
    let later = on(&root, &c, "later", &[("rust/lib.rs", "fn later() {}\n")]);
    git(&root, &["update-ref", STAGING, &later]);
    let done = "refs/l7r/done/9001-T01";
    git(&root, &["update-ref", done, &c]);
    put(&root, ".git/builder-pool.log", &format!("{{\"utc\": \"2026-11-29T00:00:00Z\", \"event\": \"done\", \"detail\": \"9001 T01\", \"commit\": \"{c}\", \"handed_in\": true}}\n"));
    put(&root, ".git/l7r-lane/repairs.jsonl", "{\"utc\": \"2026-11-29T01:00:00Z\", \"repair\": \"r2\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"integrate\", \"ejected\": [], \"batch\": \"9001-4\", \"why\": \"revert\", \"units\": [\"rust/lib.rs\"], \"attempt\": \"a\"}\n");
    put(&root, ".git/l7r-lane/lane.jsonl", &format!("{{\"utc\": \"2026-11-29T01:00:00Z\", \"event\": \"eject\", \"batch\": \"9001-4\", \"change\": \"{c}\", \"repair\": \"r2\", \"why\": \"revert\"}}\n"));
    hold(&root, &tree, "9001", "T01", "r2");
    git(&tree, &["checkout", "-q", "-f", "--detach", &later]);
    let (rc, _) =
        super::super::super::unfinished::git(&tree, &["revert", "--no-commit", &c]).unwrap();
    assert_ne!(rc, 0);
    put(&tree, "rust/lib.rs", "fn later_without_c() {}\n");
    git(&tree, &["add", "-A"]);
    let said = handed(&tree, "T01", "9001");
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    has(
        &said.stdout,
        "hand-in: repair r2 (revert) committed as the commit ",
    );
    let now = tip(&root);
    assert_eq!(parents(&root, &now), [later]);
    // the failing change's done ref is left as it was, for its own repair to build on
    assert_eq!(git(&root, &["rev-parse", done]), c);
    let line = events(&root, "done").pop().unwrap();
    assert_eq!(
        (&line["repair_of"], line.get("handed_in")),
        (&Value::from("r2"), None)
    );
    assert!(repairs::open(&root.join(".git")).is_empty());
}

#[test]
fn a_lost_swap_carries_the_merge_onto_the_tip_that_stands() {
    let (_dir, root, tree, _staging, main) = main_world("integrate-race", true);
    resolved(&tree);
    let once = Rc::new(Cell::new(false));
    let (root_, once_) = (root.clone(), Rc::clone(&once));
    let _seam = Seam::set(move || {
        if !once_.replace(true) {
            let t = tip(&root_);
            let other = on(
                &root_,
                &t,
                "another hand-in",
                &[("rust/other.rs", "fn o() {}\n")],
            );
            git(&root_, &["update-ref", STAGING, &other]);
        }
    });
    let said = handed(&tree, "r1", "main");
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    has(
        &said.stdout,
        "(carried onto its new tip 1 time(s) after a lost swap)",
    );
    let now = tip(&root);
    let ps = parents(&root, &now);
    assert_eq!(ps[1], main);
    assert_eq!(
        git(&root, &["log", "-1", "--format=%s", &ps[0]]),
        "another hand-in"
    );
    assert_eq!(
        git(&root, &["show", &format!("{now}:rust/other.rs")]),
        "fn o() {}"
    );
    assert_eq!(
        git(&root, &["show", &format!("{now}:rust/lib.rs")]),
        "fn s() {}\nfn m() {}"
    );
    answered(&root, "r1");
    // 462 T610: an integrate repair's steps are lined, the lost swap's carry its own line
    assert_eq!(
        steps(&root),
        named(&[
            ("found", 0),
            ("ready", 0),
            ("settle", 0),
            ("commit", 0),
            ("swap", 1),
            ("carry", 0),
            ("commit", 0),
            ("swap", 0),
            ("keep", 0),
            ("end", 0)
        ])
    );
}

#[test]
fn a_carry_that_stops_is_left_for_the_builder_and_the_next_run_commits_it() {
    let (_dir, root, tree, staging, _main) = main_world("integrate-race-stop", false);
    put(&tree, "rust/lib.rs", "fn fixed() {}\n");
    let once = Rc::new(Cell::new(false));
    let (root_, once_) = (root.clone(), Rc::clone(&once));
    let _seam = Seam::set(move || {
        if !once_.replace(true) {
            let t = tip(&root_);
            let other = on(&root_, &t, "another", &[("rust/lib.rs", "fn other() {}\n")]);
            git(&root_, &["update-ref", STAGING, &other]);
        }
    });
    let said = handed(&tree, "r1", "main");
    assert_eq!(said.code, 2, "{}", said.stdout);
    has(&said.stderr, "stops in conflict: rust/lib.rs");
    let other = tip(&root);
    assert_ne!(other, staging);
    assert!(holds(&root, SCRATCH) && held(&root));
    assert_eq!(events(&root, "hand-in-conflict").len(), 1);
    // the builder resolves on the new tip; the next run commits there (the carry's pick quit first)
    put(&tree, "rust/lib.rs", "fn fixed_on_other() {}\n");
    git(&tree, &["add", "-A"]);
    let said = handed(&tree, "r1", "main");
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    assert_eq!(parents(&root, &tip(&root)), [other]);
    answered(&root, "r1");
}

#[test]
fn past_the_bound_on_lost_swaps_the_work_is_left_uncommitted_on_its_head() {
    let (_dir, root, tree, staging, _main) = main_world("integrate-bound", false);
    put(&tree, "rust/fix.rs", "fn fix() {}\n");
    let root_ = root.clone();
    let _seam = Seam::set(move || {
        let t = tip(&root_);
        let n = git(&root_, &["rev-list", "--count", &t]);
        let other = on(
            &root_,
            &t,
            "another",
            &[(&format!("rust/o{n}.rs"), "fn o() {}\n")],
        );
        git(&root_, &["update-ref", STAGING, &other]);
    });
    let said = handed(&tree, "r1", "main");
    assert_eq!(said.code, 1, "{}", said.stdout);
    has(
        &said.stderr,
        &format!("was lost {} times running", HAND_IN_TRIES + 1),
    );
    // the work is uncommitted on the HEAD the last carry stood on, kept at the scratch ref too
    assert!(holds(&root, SCRATCH) && held(&root));
    assert_ne!(git(&tree, &["rev-parse", "HEAD"]), staging);
    has(&git(&tree, &["status", "--porcelain"]), "rust/fix.rs");
}

// 490 T69: an integrate repair whose one task is another feature's (`T=9002:T02 F=9001`) keeps its lost swap's commit under that
// task's own feature. Red before: `git update-ref refs/l7r/hand-in/9001-9002:T02` failed, a name git refuses.
#[test]
fn a_lost_swap_of_another_feature_s_task_is_kept_under_its_own_feature() {
    let (_dir, root, tree, staging, _main) = main_world("integrate-spanning", false);
    put(&root, ".git/l7r-lane/repairs.jsonl", "{\"utc\": \"2026-12-18T01:00:00Z\", \"repair\": \"r2\", \"feature\": \"9001-x\", \"tasks\": [\"9002:T02\"], \"kind\": \"integrate\", \"ejected\": [], \"batch\": \"9001-4\", \"why\": \"revert\", \"units\": [], \"attempt\": \"a\"}\n");
    put(&root, ".git/l7r-lane/lane.jsonl", &format!("{{\"utc\": \"2026-12-18T01:00:00Z\", \"event\": \"eject\", \"batch\": \"9001-4\", \"change\": \"{staging}\", \"repair\": \"r2\", \"why\": \"revert\"}}\n"));
    hold(&root, &tree, "9001", "9002:T02", "r2");
    put(&tree, "rust/lib.rs", "fn fixed() {}\n");
    let once = Rc::new(Cell::new(false));
    let (root_, once_) = (root.clone(), Rc::clone(&once));
    let _seam = Seam::set(move || {
        if !once_.replace(true) {
            let t = tip(&root_);
            let other = on(&root_, &t, "another", &[("rust/lib.rs", "fn other() {}\n")]);
            git(&root_, &["update-ref", STAGING, &other]);
        }
    });
    let said = handed(&tree, "9002:T02", "9001");
    assert_eq!(said.code, 2, "{}", said.stdout);
    has(&said.stderr, "stops in conflict: rust/lib.rs");
    assert!(holds(&root, "refs/l7r/hand-in/9002-T02") && held(&root));
    put(&tree, "rust/lib.rs", "fn other() {}\nfn fixed() {}\n");
    git(&tree, &["add", "-A"]);
    let said = handed(&tree, "9002:T02", "9001");
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(!holds(&root, "refs/l7r/hand-in/9002-T02"));
    answered(&root, "r2");
}

#[test]
fn an_integrate_hand_in_refuses_with_nothing_done() {
    let (_dir, root, tree, staging, main) = main_world("integrate-refused", true);
    // an unmerged path still stands: the merge is quit, the path still unmerged, nothing committed
    let said = handed(&tree, "r1", "main");
    assert_eq!(said.code, 2);
    has(&said.stderr, "an unmerged path stands: rust/lib.rs");
    assert_eq!(tip(&root), staging);
    resolved(&tree);
    // a commit made by hand off staging's chain
    let away = on(&root, &main, "away", &[("rust/away.rs", "fn a() {}\n")]);
    git(&tree, &["update-ref", "--no-deref", "HEAD", &away]);
    let said = handed(&tree, "r1", "main");
    assert_eq!(said.code, 2);
    has(&said.stderr, "a commit made by hand stands there");
    git(&tree, &["update-ref", "--no-deref", "HEAD", &staging]);
    // no staging at all
    git(&root, &["update-ref", "-d", STAGING]);
    let said = handed(&tree, "r1", "main");
    has(&said.stderr, "refs/heads/staging does not exist");
    git(&root, &["update-ref", STAGING, &staging]);
    // the review tier past the builder's (the default): a message with no Decisions list
    let said = said_as(&tree, "r1", "main", "the repair");
    assert_eq!(said.code, 2);
    has(&said.stderr, "carries no Decisions: list");
    assert_eq!(git(&tree, &["diff", "--cached", "--name-only"]), "");
    // the entry no longer open: staging holds that tip of main
    git(&root, &["update-ref", STAGING, &main]);
    let said = handed(&tree, "r1", "main");
    assert_eq!(said.code, 2);
    has(&said.stderr, "and that entry is no longer open");
    assert!(held(&root));
}

// A lost swap whose carry cannot be made (464 T15): `staging` moved meanwhile in the seam, and `broken` - run there too, on the tree
// and the root - makes the carry onto the tip that stands refuse after its clean checkout. The reply names the carry's why, and the
// work is back uncommitted on the HEAD it stood on, the commit kept at the scratch ref, the tree held.
fn back(tree: &Path, root: &Path, broken: impl Fn(&Path, &Path) + 'static) -> (Reply, String) {
    let staging = tip(root);
    let once = Rc::new(Cell::new(false));
    let (root_, tree_, once_) = (root.to_path_buf(), tree.to_path_buf(), Rc::clone(&once));
    let _seam = Seam::set(move || {
        if !once_.replace(true) {
            let t = tip(&root_);
            let other = on(&root_, &t, "another", &[("rust/other.rs", "fn o() {}\n")]);
            git(&root_, &["update-ref", STAGING, &other]);
            broken(&tree_, &root_);
        }
    });
    let said = handed(tree, "r1", "main");
    assert_eq!(said.code, 2, "{}", said.stdout);
    let other = tip(root);
    has(
        &said.stderr,
        &format!(
            "refs/heads/staging moved meanwhile, and the repair's commit could not be carried onto refs/heads/staging's tip {}: ",
            &other[..10]
        ),
    );
    has(
        &said.stderr,
        &format!(" uncommitted on {}; run it again: ", &staging[..10]),
    );
    assert_eq!(git(tree, &["rev-parse", "HEAD"]), staging);
    assert!(holds(root, SCRATCH) && held(root));
    assert!(events(root, "done").is_empty());
    (said, other)
}

#[test]
fn a_lost_swap_whose_merge_stops_in_conflict_is_left_for_the_builder() {
    let (_dir, root, tree, staging, _main) = main_world("integrate-race-merge-stop", true);
    resolved(&tree);
    // another hand-in changes the merged file meanwhile: the merge carried onto its tip stops there
    let once = Rc::new(Cell::new(false));
    let (root_, once_) = (root.clone(), Rc::clone(&once));
    let _seam = Seam::set(move || {
        if !once_.replace(true) {
            let t = tip(&root_);
            let other = on(&root_, &t, "another", &[("rust/lib.rs", "fn other() {}\n")]);
            git(&root_, &["update-ref", STAGING, &other]);
        }
    });
    let said = handed(&tree, "r1", "main");
    assert_eq!(said.code, 2, "{}", said.stdout);
    has(&said.stderr, "stops in conflict: rust/lib.rs");
    assert_ne!(tip(&root), staging);
    assert!(holds(&root, SCRATCH) && held(&root));
    assert_eq!(events(&root, "hand-in-conflict").len(), 1);
}

#[test]
fn a_lost_swap_whose_merge_does_not_start_puts_the_work_back_on_its_head() {
    let (_dir, root, tree, _staging, main) = main_world("integrate-back-merge", true);
    resolved(&tree);
    // a merge refused before it starts, nothing left unmerged: git's own check of the merged commit's signature
    let (said, other) = back(&tree, &root, |_, root| {
        git(root, &["config", "merge.verifySignatures", "true"]);
    });
    has(&said.stderr, "did not start: ");
    has(&said.stderr, "does not have a GPG signature");
    // the resolution back uncommitted, nothing of the merge in progress
    has(&git(&tree, &["status", "--porcelain"]), "rust/lib.rs");
    let merging = git(&tree, &["rev-parse", "--git-path", "MERGE_HEAD"]);
    assert!(!tree.join(merging).exists());
    // the cause gone, the next run carries it onto the tip that stands
    git(&root, &["config", "--unset", "merge.verifySignatures"]);
    let said = handed(&tree, "r1", "main");
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    let ps = parents(&root, &tip(&root));
    assert_eq!(ps, [other, main]);
    answered(&root, "r1");
}

#[test]
fn a_lost_swap_whose_plain_carry_is_refused_puts_the_work_back_on_its_head() {
    let (_dir, root, tree, _staging, _main) = main_world("integrate-back-plain", false);
    put(&tree, "rust/fix.rs", "fn fix() {}\n");
    // unfinished work the carry's refusals name, standing past its clean checkout: a rebase's directory in the tree's git dir
    let (said, other) = back(&tree, &root, |tree, _| {
        let at = git(tree, &["rev-parse", "--git-path", "rebase-merge"]);
        std::fs::create_dir_all(tree.join(at)).unwrap();
    });
    has(&said.stderr, "holds unfinished work: ");
    has(&git(&tree, &["status", "--porcelain"]), "rust/fix.rs");
    let at = git(&tree, &["rev-parse", "--git-path", "rebase-merge"]);
    std::fs::remove_dir_all(tree.join(at)).unwrap();
    let said = handed(&tree, "r1", "main");
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert_eq!(parents(&root, &tip(&root)), [other]);
    answered(&root, "r1");
}

#[test]
fn a_plain_carry_s_end_that_does_not_verify_puts_the_work_back() {
    // no -n pick in a scratch repository reaches an end that does not verify (the carry's own tests), so its answer is handed in
    let not = Applied::NotVerified {
        fails: vec!["a".to_owned(), "b".to_owned()],
        resolved: Vec::new(),
    };
    assert_eq!(of(not), Carry::Back("a; b".to_owned()));
}

// 468 T249 (r266, 2026-12-05): a tree handed out before 468 T247 stood on its lane-made base - develop's tip with main merged in,
// kept at `refs/l7r/base/<feature>-<tasks>` or recorded as the registry's `base` - which `staging`'s chain never held. Its HEAD is
// the handout's, not a commit made by hand: a world whose tree stands on such a base, `staging` holding a line the base lacks.
fn based_world(tag: &str) -> (TempDir, PathBuf, PathBuf, String, String) {
    let (dir, root, tree, staging, _main) = main_world(tag, false);
    let first = git(&root, &["rev-parse", &format!("{staging}^")]);
    let base = on(
        &root,
        &first,
        "develop with main merged",
        &[("rust/dev.rs", "fn d() {}\n")],
    );
    git(&tree, &["checkout", "-q", "-f", "--detach", &base]);
    (dir, root, tree, staging, base)
}

#[test]
fn a_tree_on_its_lane_made_base_ref_carries_its_work_onto_staging_s_tip() {
    let (_dir, root, tree, staging, base) = based_world("integrate-based");
    git(
        &root,
        &[
            "update-ref",
            &builder_pool::base_ref("main", &["r1".to_owned()]),
            &base,
        ],
    );
    put(&tree, "rust/fix.rs", "fn fix() {}\n");
    let said = handed(&tree, "r1", "main");
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    let now = tip(&root);
    assert_eq!(parents(&root, &now), [staging]);
    // the work alone: staging's own line kept, nothing of the base's own commits carried
    assert_eq!(
        git(&root, &["show", "--name-only", "--format=", &now]),
        "rust/fix.rs"
    );
    assert_eq!(
        git(&root, &["show", &format!("{now}:rust/lib.rs")]),
        "fn s() {}"
    );
    answered(&root, "r1");
}

#[test]
fn a_tree_on_its_recorded_base_whose_carry_stops_is_left_for_the_builder() {
    let (_dir, root, tree, staging, base) = based_world("integrate-based-stop");
    let started = builder_pool::Started {
        start: "develop".to_owned(),
        base,
    };
    builder_pool::set_started(&root.join(".git"), &tree, &started).unwrap();
    put(&tree, "rust/lib.rs", "fn fixed() {}\n");
    let said = handed(&tree, "r1", "main");
    assert_eq!(said.code, 2, "{}", said.stdout);
    has(&said.stderr, "stood on its handout base ");
    has(&said.stderr, "stops in conflict: rust/lib.rs");
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), staging);
    assert!(holds(&root, SCRATCH) && held(&root));
    // resolved on staging's tip, the next run commits there
    put(&tree, "rust/lib.rs", "fn s() {}\nfn fixed() {}\n");
    git(&tree, &["add", "-A"]);
    let said = handed(&tree, "r1", "main");
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    assert_eq!(parents(&root, &tip(&root)), [staging]);
    answered(&root, "r1");
}

// 468 T259 (tier finding f290): a taking's conflict's tree on its lane-made base - develop's tip with main merged in - whose entry
// names that tip of main. The work is carried onto `staging`'s tip by MERGING, so the commit that names main its second parent holds
// main's changes; a plain carry brought the builder's diff alone and recorded main merged with none of it.
#[test]
fn a_taking_s_tree_on_its_lane_made_base_merges_main_in_with_its_work() {
    let (_dir, root, tree, staging, main) = main_world("integrate-based-main", true);
    git(&tree, &["merge", "--abort"]);
    let first = git(&root, &["rev-parse", &format!("{staging}^")]);
    let side = root.join("../side");
    git(&side, &["checkout", "-q", "-f", "--detach", &first]);
    git(
        &side,
        &[
            "merge",
            "-q",
            "--no-ff",
            "-m",
            "develop with main merged",
            &main,
        ],
    );
    let base = git(&side, &["rev-parse", "HEAD"]);
    git(&tree, &["checkout", "-q", "-f", "--detach", &base]);
    git(
        &root,
        &[
            "update-ref",
            &builder_pool::base_ref("main", &["r1".to_owned()]),
            &base,
        ],
    );
    put(&tree, "rust/fix.rs", "fn fix() {}\n");
    // main's line meets staging's own: the merge stops there for the builder
    let said = handed(&tree, "r1", "main");
    assert_eq!(said.code, 2, "{}", said.stdout);
    has(&said.stderr, "stops in conflict: rust/lib.rs");
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), staging);
    resolved(&tree);
    let said = handed(&tree, "r1", "main");
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    let now = tip(&root);
    assert_eq!(parents(&root, &now), [staging, main]);
    assert_eq!(
        git(&root, &["show", &format!("{now}:rust/lib.rs")]),
        "fn s() {}\nfn m() {}"
    );
    assert_eq!(
        git(&root, &["show", &format!("{now}:rust/fix.rs")]),
        "fn fix() {}"
    );
    answered(&root, "r1");
}

// 477 T587: an eject whose stacked revert reached past its change's files files a fix on top - nothing reverted, its handout at
// staging's tip keeping nothing - handed in as ONE plain commit there, as a red merge's repair is.
#[test]
fn an_on_top_repair_is_one_plain_commit_on_staging_s_tip() {
    let (_dir, root, tree) = pool("integrate-on-top");
    let base = git(&root, &["rev-parse", "HEAD"]);
    let c = on(
        &root,
        &base,
        "9001 T01: the change",
        &[("rust/lib.rs", "fn c() {}\n")],
    );
    git(&root, &["update-ref", STAGING, &c]);
    put(&root, ".git/l7r-lane/repairs.jsonl", "{\"utc\": \"2026-12-15T01:00:00Z\", \"repair\": \"r2\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"integrate\", \"ejected\": [], \"batch\": \"check-4\", \"why\": \"on-top\", \"units\": [\"rust/lib.rs test\"], \"attempt\": \"a\"}\n");
    put(&root, ".git/l7r-lane/lane.jsonl", &format!("{{\"utc\": \"2026-12-15T01:00:00Z\", \"event\": \"eject\", \"batch\": \"check-4\", \"change\": \"{c}\", \"repair\": \"r2\", \"why\": \"revert\"}}\n"));
    hold(&root, &tree, "9001", "T01", "r2");
    git(&tree, &["checkout", "-q", "-f", "--detach", &c]);
    put(&tree, "rust/lib.rs", "fn c_fixed() {}\n");
    let said = handed(&tree, "T01", "9001");
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    has(
        &said.stdout,
        "hand-in: repair r2 (on-top) committed as the commit ",
    );
    let now = tip(&root);
    assert_eq!(parents(&root, &now), [c]);
    assert!(repairs::open(&root.join(".git")).is_empty());
}

// 494 T53: `staging`'s lock held past the wait puts the repair's work back uncommitted on the HEAD it stood on, so the next run
// commits it. Red before: HEAD stood on the new commit, refused as one made by hand.
#[test]
fn a_swap_git_refuses_on_a_held_lock_leaves_the_repair_for_the_next_run() {
    let (_dir, root, tree, staging, main) = main_world("integrate-lock", true);
    resolved(&tree);
    let lock = root.join(".git/refs/heads/staging.lock");
    let at = lock.clone();
    let seam = Seam::set(move || std::fs::write(&at, "").unwrap());
    let said = handed(&tree, "r1", "main");
    drop(seam);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), staging);
    assert_eq!(said.code, 1, "{}", said.stdout);
    has(&said.stderr, "hand-in: STOPPED - nothing committed: ");
    has(&said.stderr, "staging.lock");
    assert!(holds(&root, SCRATCH) && held(&root));
    std::fs::remove_file(lock).unwrap();
    let said = handed(&tree, "r1", "main");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(parents(&root, &tip(&root)), [staging, main]);
    answered(&root, "r1");
}

// 501 T42: a repair carried off its base onto a tip that altered what its code names is compiled there - refused while it does not
// build, asked again on the next run, which stands on that tip already, and committed once it does.
#[test]
fn a_carried_repair_that_would_not_compile_on_the_tip_is_refused_until_it_does() {
    let (_dir, root, tree, _staging, _main) = main_world("integrate-crossed", false);
    let check = "#!/usr/bin/env bash\n! grep -q 'old()' rust/c/src/new.rs\n";
    let manifest = "[package]\nname = \"c\"\n";
    let files = [
        ("rust/c/Cargo.toml", manifest),
        ("rust/c/src/lib.rs", "pub fn old() {}\n"),
        ("scripts/gates/rust-compiles.sh", ""),
    ];
    on(&root, &tip(&root), "a crate", &files);
    let side = root.join("../side");
    l7r_gate_core::write_executable(&side.join("scripts/gates/rust-compiles.sh"), check);
    commit(&side, "its check", &[]);
    let base = git(&side, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", STAGING, &base]);
    git(&tree, &["checkout", "-q", "-f", "--detach", &base]);
    put(&tree, "rust/c/src/new.rs", "fn n() { crate::old() }\n");
    let once = Rc::new(Cell::new(false));
    let (root_, once_) = (root.clone(), Rc::clone(&once));
    let _seam = Seam::set(move || {
        if !once_.replace(true) {
            let files = [("rust/c/src/lib.rs", "pub fn renamed() {}\n")];
            let other = on(&root_, &tip(&root_), "renamed", &files);
            git(&root_, &["update-ref", STAGING, &other]);
        }
    });
    let said = handed(&tree, "r1", "main");
    assert_eq!(said.code, 2, "{}", said.stdout);
    has(&said.stderr, "does not compile on staging's tip");
    let other = tip(&root);
    assert_ne!(other, base);
    // unmended, the run that stands on the tip already asks it again
    assert_eq!(handed(&tree, "r1", "main").code, 2);
    put(&tree, "rust/c/src/new.rs", "fn n() { crate::renamed() }\n");
    let said = handed(&tree, "r1", "main");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(parents(&root, &tip(&root)), [other]);
    answered(&root, "r1");
}

// 483 T19: would catch a repair that changes a refusal handed in with its decision's files untouched and nothing said.
#[test]
fn a_repair_that_changes_a_refusal_answers_for_its_decision() {
    let code = format!(
        "// {}: NEW_RULE.bites\nfn f() {{\n    refuse(1);\n}}\n",
        "PROCESS"
    );
    let decision = |tree: &Path| {
        let own = "docs/process/NEW_RULE";
        put(
            tree,
            &format!("{own}/CLAUDE.md"),
            "The rule.\n\n- `bites`: it bites.\n",
        );
        put(tree, &format!("{own}/why.md"), "Why.\n");
    };
    let (_dir, root, tree, staging, _main) = main_world("integrate-exits", false);
    decision(&tree);
    put(&tree, "rust/gate/fix.rs", &code);
    let said = handed(&tree, "r1", "main");
    assert_eq!(said.code, 2, "{}", said.stdout);
    has(&said.stderr, "rust/gate/fix.rs:3 (`f`)");
    assert_eq!(tip(&root), staging);
    let msg = "the repair\n\nDecisions: none\nRule unchanged: NEW_RULE - the red's own mend alone";
    let said = said_as(&tree, "r1", "main", msg);
    assert_eq!(said.code, 0, "{}", said.stderr);
}

// The hand-in onto `staging`: two hand-ins racing for one tip (the loser carried and landed on the new tip), a conflict with another
// builder's hand-in (left in the tree, its line written, `staging` unmoved), a build half kept off `staging`, and the bound on lost
// swaps, on scratch clones whose `staging` stands at the clone's HEAD.

use std::cell::Cell;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use l7r_base::builder_pool::{self, Base};
use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use serde_json::Value;

use super::super::super::tests::has;
use super::super::staged::{BETWEEN, HAND_IN_TRIES};
use super::super::{none as clear, run};
use super::phases::{named, steps_of};
use super::{done, handed, holds, landed, nothing_done, pool, DONE, SCRATCH};

const STAGING: &str = "refs/heads/staging";

// [`pool`]'s world with a second tree held by 9001 T02 and `staging` made at the clone's HEAD, as `make tiers-init` makes it.
pub(crate) fn two(tag: &str) -> (TempDir, PathBuf, PathBuf, PathBuf) {
    let (dir, root, t01) = pool(tag);
    let t02 = dir.join("t02");
    git(
        &root,
        &["worktree", "add", "-q", "--detach", &t02.to_string_lossy()],
    );
    let mut trees = builder_pool::read_all(&root.join(".git"));
    trees.push(builder_pool::Tree {
        tree: t02.clone(),
        feature: "9001".to_owned(),
        tasks: vec!["T02".to_owned()],
        since: String::new(),
    });
    builder_pool::write(&root.join(".git"), &trees).unwrap();
    git(&root, &["update-ref", STAGING, "HEAD"]);
    (dir, root, t01, t02)
}

// T02's hand-in at `staged`.
pub(crate) fn second(t02: &Path) -> Reply {
    let args = ["T02".to_owned(), "9001".to_owned()];
    run(
        &args,
        t02,
        ("9001 T02: b", "", ""),
        &Ok(Base::Staged),
        &clear,
    )
}

fn tip(root: &Path) -> String {
    git(root, &["rev-parse", STAGING])
}

// The pool's log lines of `event`.
fn events(root: &Path, event: &str) -> Vec<Value> {
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap_or_default();
    log.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|l| l["event"] == event)
        .collect()
}

// The seam between a commit and its swap set to `seam` for the test's thread, cleared at the end.
pub(crate) struct Seam;

impl Seam {
    pub(crate) fn set(seam: impl Fn() + 'static) -> Self {
        BETWEEN.with(|b| *b.borrow_mut() = Some(Box::new(seam)));
        Self
    }
}

impl Drop for Seam {
    fn drop(&mut self) {
        BETWEEN.with(|b| *b.borrow_mut() = None);
    }
}

#[test]
fn a_hand_in_lands_on_staging_s_tip_and_moves_staging_to_it() {
    let (_dir, root, t01, _t02) = two("staged-plain");
    let was = tip(&root);
    put(&t01, "rust/a.rs", "fn a() {}\n");
    let said = handed(&t01, "staged", &clear);
    landed(&said);
    has(&said.stdout, ", refs/heads/staging moved to it\n");
    assert_eq!(done(&root), (was, "rust/a.rs".to_owned()));
    assert_eq!(tip(&root), git(&root, &["rev-parse", DONE]));
    let line = events(&root, "done").pop().unwrap();
    assert_eq!(
        (&line["handed_in"], &line["base"]),
        (&Value::Bool(true), &Value::from("staged"))
    );
    // the reading of `staging`'s tip has its own line, `base`
    assert_eq!(
        steps_of(&root, Some("T01")),
        named(&[
            ("found", 0),
            ("ready", 0),
            ("base", 0),
            ("apply", 0),
            ("settle", 0),
            ("first-pass", 0),
            ("tick", 0),
            ("commit", 0),
            ("swap", 0),
            ("keep", 0),
            ("end", 0)
        ])
    );
}

#[test]
fn two_hand_ins_racing_one_tip_the_loser_is_carried_and_landed_on_the_new_tip() {
    let (_dir, root, t01, t02) = two("staged-race");
    let base = tip(&root);
    put(&t01, "rust/a.rs", "fn a() {}\n");
    put(&t02, "rust/b.rs", "fn b() {}\n");
    // T02 hands in between T01's commit and its swap: T01's swap is lost
    let once = Rc::new(Cell::new(false));
    let (t02_, once_) = (t02.clone(), Rc::clone(&once));
    let _seam = Seam::set(move || {
        if !once_.replace(true) {
            landed(&second(&t02_));
        }
    });
    let said = handed(&t01, "staged", &clear);
    landed(&said);
    has(
        &said.stdout,
        "(carried onto its new tip 1 time(s) after a lost swap)",
    );
    let b = git(&root, &["rev-parse", "refs/l7r/done/9001-T02"]);
    assert_eq!(git(&root, &["rev-parse", &format!("{b}^")]), base);
    // T01's commit stands on T02's, holds its own work alone, and staging names it
    assert_eq!(done(&root), (b, "rust/a.rs".to_owned()));
    assert_eq!(tip(&root), git(&root, &["rev-parse", DONE]));
    assert!(!holds(&root, SCRATCH));
    // the lost swap's carry onto the new tip has its own line, and its first pass is not asked again
    assert_eq!(
        steps_of(&root, Some("T01")),
        named(&[
            ("found", 0),
            ("ready", 0),
            ("base", 0),
            ("apply", 0),
            ("settle", 0),
            ("first-pass", 0),
            ("tick", 0),
            ("commit", 0),
            ("swap", 1),
            ("carry", 0),
            ("settle", 0),
            ("tick", 0),
            ("commit", 0),
            ("swap", 0),
            ("keep", 0),
            ("end", 0)
        ])
    );
}

// A lost swap's carry does over only what `staging`'s move made new. The formatting hook runs at the one commit that stays, not at the
// scratch commit and not again over files it has formatted, but again where the move changed the work's own file; and the ledger's rows
// are written once.
#[test]
fn a_carry_formats_and_writes_rows_for_nothing_already_done() {
    super::on_git();
    for (path, hooks) in [("rust/other.rs", 1), ("rust/a.rs", 2)] {
        let (dir, root, t01, _t02) = two("staged-once");
        let base = "fn a() {}\n\n\n\n\n\n\n\nfn z() {}\n";
        super::commit(&root, "a file", &[("rust/a.rs", base)]);
        git(&root, &["update-ref", STAGING, "HEAD"]);
        git(&t01, &["checkout", "-q", "--detach", STAGING]);
        put(&t01, "rust/a.rs", &base.replace("fn a() {}", "fn b() {}"));
        let ran = dir.join("ran");
        l7r_gate_core::write_executable(
            &root.join(".git/hooks/pre-commit"),
            &format!("#!/bin/sh\necho ran >> {}\n", ran.display()),
        );
        let once = Cell::new(false);
        let (root_, path_) = (root.clone(), path.to_owned());
        let log = root.join(".git/check-passes.jsonl");
        let ran_ = ran.clone();
        let _seam = Seam::set(move || {
            if !once.replace(true) {
                let so_far = std::fs::read_to_string(&ran_).unwrap_or_default();
                moved(&root_, &path_);
                std::fs::write(&ran_, so_far).unwrap();
                let pass = serde_json::json!({"date": "2026-12-24", "check": "spec-fidelity", "agent": "t01", "segment": 0,
                    "subject": "MODE 4: PLAN REVIEW of one task's section - feature 9001-x, task T01 (one)",
                    "wall": "5 s", "tokens": "1k in (0k cached) / 0.5k out"});
                std::fs::write(&log, format!("{pass}\n")).unwrap();
            }
        });
        let said = handed(&t01, "staged", &clear);
        landed(&said);
        has(&said.stdout, "1 time(s) after a lost swap");
        let count = std::fs::read_to_string(&ran).unwrap().lines().count();
        assert_eq!(count, hooks, "{path}");
        let names = git(&root, &["show", "--name-only", "--format=", STAGING]);
        assert!(!names.contains("review-ledger"), "{names}");
        let text = git(&root, &["show", &format!("{STAGING}:rust/a.rs")]);
        assert!(text.starts_with("fn b() {}\n"), "{text}");
    }
}

#[test]
fn a_conflict_with_another_builder_s_hand_in_is_left_in_the_tree_with_its_line() {
    let (_dir, root, t01, t02) = two("staged-conflict");
    put(&t02, "rust/lib.rs", "fn theirs() {}\n");
    landed(&second(&t02));
    let b = tip(&root);
    put(&t01, "rust/lib.rs", "fn ours() {}\n");
    let said = handed(&t01, "staged", &clear);
    nothing_done(&root, &said, 2, "hand-in: STOPPED - nothing committed: ");
    has(&said.stderr, "rust/lib.rs (");
    // left in the tree on T02's hand-in, staging unmoved, one line on the pool's log
    assert_eq!(
        (git(&t01, &["rev-parse", "HEAD"]), tip(&root)),
        (b.clone(), b)
    );
    assert!(holds(&root, SCRATCH));
    let stop = events(&root, "hand-in-conflict");
    assert_eq!(stop.len(), 1);
    assert_eq!(stop[0]["tasks"], serde_json::json!(["T01"]));
    has(stop[0]["paths"][0].as_str().unwrap(), "rust/lib.rs (");
    // a re-run still stopped writes no second line; resolved, it lands on staging
    nothing_done(&root, &handed(&t01, "staged", &clear), 2, "STOPPED");
    assert_eq!(events(&root, "hand-in-conflict").len(), 1);
    put(&t01, "rust/lib.rs", "fn ours() {}\nfn theirs() {}\n");
    git(&t01, &["add", "--", "rust/lib.rs"]);
    landed(&handed(&t01, "staged", &clear));
    assert_eq!(tip(&root), git(&root, &["rev-parse", DONE]));
}

#[test]
fn a_carry_that_stops_in_conflict_is_the_builder_s_on_the_new_tip() {
    let (_dir, root, t01, t02) = two("staged-race-conflict");
    put(&t01, "rust/lib.rs", "fn ours() {}\n");
    put(&t02, "rust/lib.rs", "fn theirs() {}\n");
    let t02_ = t02.clone();
    let once = Rc::new(Cell::new(false));
    let once_ = Rc::clone(&once);
    let _seam = Seam::set(move || {
        if !once_.replace(true) {
            landed(&second(&t02_));
        }
    });
    let said = handed(&t01, "staged", &clear);
    nothing_done(&root, &said, 2, "hand-in: STOPPED - nothing committed: ");
    let b = git(&root, &["rev-parse", "refs/l7r/done/9001-T02"]);
    assert_eq!(
        (git(&t01, &["rev-parse", "HEAD"]), tip(&root)),
        (b.clone(), b)
    );
    assert_eq!(events(&root, "hand-in-conflict").len(), 1);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_build_half_s_hand_in_stays_off_staging_at_its_done_ref() {
    let (_dir, root, t01, _t02) = two("staged-build-half");
    let start = git(&t01, &["rev-parse", "HEAD"]);
    // staging moves on: a build half still stands on the base its tree started at
    let files = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let later = git(
        &root,
        &["commit-tree", &files, "-p", STAGING, "-m", "later"],
    );
    git(&root, &["update-ref", STAGING, &later]);
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join(".git/builder-pool.log"))
        .unwrap();
    let brief = serde_json::json!({"event": "brief", "tree": t01, "detail": "9001 T01", "kind": "build-half"});
    writeln!(log, "{brief}").unwrap();
    put(&t01, "rust/a.rs", "fn a() {}\n");
    let said = handed(&t01, "staged", &clear);
    landed(&said);
    assert!(!said.stdout.contains("staging moved"));
    assert_eq!(done(&root), (start, "rust/a.rs".to_owned()));
    assert_eq!(tip(&root), later);
    let line = events(&root, "done").pop().unwrap();
    assert_eq!(line["base"], Value::from("start"));
}

// A build half whose message says that it built its whole task hands in as a fix does, onto `staging` with the base word `staged`. Kept
// off `staging`, it would wait for a closing half that nobody briefs.
#[test]
fn a_build_half_that_completes_its_task_lands_on_staging_as_a_fix_does() {
    let (_dir, root, t01, _t02) = two("staged-build-half-whole");
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join(".git/builder-pool.log"))
        .unwrap();
    let brief = serde_json::json!({"event": "brief", "tree": t01, "detail": "9001 T01", "kind": "build-half"});
    writeln!(log, "{brief}").unwrap();
    put(&t01, "rust/a.rs", "fn a() {}\n");
    let args = ["T01".to_owned(), "9001".to_owned()];
    let msg = "9001 T01: the work\n\nCompletes: T01";
    let said = run(&args, &t01, (msg, "", ""), &Ok(Base::Staged), &clear);
    landed(&said);
    has(&said.stdout, ", refs/heads/staging moved to it\n");
    assert_eq!(tip(&root), git(&root, &["rev-parse", DONE]));
    let line = events(&root, "done").pop().unwrap();
    assert_eq!(line["base"], Value::from("staged"));
}

// `staging` moved in `root` by a commit adding a line to `path`.
fn moved(root: &Path, path: &str) {
    let side = root.join("../side");
    if !side.exists() {
        let at = side.to_string_lossy().into_owned();
        git(root, &["worktree", "add", "-q", "--detach", &at]);
    }
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    let was = std::fs::read_to_string(side.join(path)).unwrap_or_default();
    super::commit(&side, "moved", &[(path, &format!("{was}// more\n"))]);
    git(
        root,
        &["update-ref", STAGING, &git(&side, &["rev-parse", "HEAD"])],
    );
}

// A filing for another feature that takes the swap sends the hand-in back to its swap alone: no settle, tick or commit step runs again,
// and its commit is laid onto the filing with its own change and message. There are two such filings, the second meeting the commit as
// laid onto the first.
#[test]
fn a_filing_that_takes_the_swap_costs_the_swap_alone() {
    let (_dir, root, t01, _t02) = two("staged-filing");
    put(&t01, "rust/a.rs", "fn a() {}\n");
    let calls = Rc::new(Cell::new(0));
    let (root_, calls_) = (root.clone(), Rc::clone(&calls));
    let _seam = Seam::set(move || {
        calls_.set(calls_.get() + 1);
        if calls_.get() < 3 {
            moved(&root_, "specs/900-other/tasks.md");
        }
    });
    let said = handed(&t01, "staged", &clear);
    landed(&said);
    has(
        &said.stdout,
        "(carried onto its new tip 2 time(s) after a lost swap)",
    );
    let sha = git(&root, &["rev-parse", DONE]);
    assert_eq!((tip(&root), done(&root).1.as_str()), (sha, "rust/a.rs"));
    assert_eq!(
        git(&root, &["log", "-1", "--format=%s", STAGING]),
        "9001 T01: the work"
    );
    assert_eq!(
        git(&root, &["log", "-1", "--format=%s", &format!("{STAGING}^")]),
        "moved"
    );
    let steps = steps_of(&root, Some("T01"));
    let after: Vec<&str> = steps
        .iter()
        .map(|s| s.0.as_str())
        .skip_while(|s| *s != "commit")
        .collect();
    let want = [
        "commit", "swap", "carry", "swap", "carry", "swap", "keep", "end",
    ];
    assert_eq!(after, want);
}

#[test]
fn lost_swaps_past_the_bound_stop_and_the_next_run_lands() {
    let (_dir, root, t01, _t02) = two("staged-bound");
    put(&t01, "rust/a.rs", "fn a() {}\n");
    // a writer in a loop: staging moved before every swap
    let calls = Rc::new(Cell::new(0));
    let (root_, calls_) = (root.clone(), Rc::clone(&calls));
    let seam = Seam::set(move || {
        calls_.set(calls_.get() + 1);
        moved(&root_, "rust/theirs.rs");
    });
    let said = handed(&t01, "staged", &clear);
    assert_eq!(said.code, 1, "{}", said.stdout);
    has(
        &said.stderr,
        &format!(
            "the swap of refs/heads/staging was lost {} times running",
            HAND_IN_TRIES + 1
        ),
    );
    assert_eq!(calls.get(), HAND_IN_TRIES + 1);
    assert!(!holds(&root, DONE) && holds(&root, SCRATCH));
    // the writer stops: the next run resumes, applies the work onto the tip as it is now and lands
    drop(seam);
    let now = tip(&root);
    let resumed = handed(&t01, "staged", &clear);
    landed(&resumed);
    assert_eq!(done(&root), (now, "rust/a.rs".to_owned()));
    assert_eq!(tip(&root), git(&root, &["rev-parse", DONE]));
}

// At `staged` the hand-in asks no first pass: neither a plan gate that refuses nor the push table is asked, and the work lands on
// `staging`. At `clone` (as at `origin`, the same arm) the same refusal stops it, nothing committed.
#[test]
fn at_staged_the_hand_in_asks_no_first_pass_and_at_clone_it_still_does() {
    let refusing = |tag: &str| {
        let (fx, tree) = super::at_hand_in(tag);
        let base = git(&fx.root, &["rev-parse", "HEAD"]);
        git(&fx.root, &["update-ref", STAGING, "HEAD"]);
        let line = format!("{} {base}", super::tool("gates/plan-gate.sh"));
        fx.answer(&line, "rc", "1");
        fx.answer(
            &line,
            "out",
            "T1's plan review is owed - make plan-delta F=449\n",
        );
        (fx, tree)
    };
    let at = |fx: &super::Fx, tree: &Path, knob: Base| {
        let args = ["T1".to_owned(), "449".to_owned()];
        let msg = "449 T1: the work\n\nDecisions: none";
        run(&args, tree, (msg, "", ""), &Ok(knob), &|a| {
            super::pass(&fx.land, a)
        })
    };
    let (fx, tree) = refusing("staged-no-first-pass");
    let was = tip(&fx.root);
    let said = at(&fx, &tree, Base::Staged);
    landed(&said);
    assert_eq!(
        tip(&fx.root),
        git(&fx.root, &["rev-parse", "refs/l7r/done/449-T1"])
    );
    assert_eq!(git(&fx.root, &["rev-parse", "refs/l7r/done/449-T1^"]), was);
    let log = fx.log();
    assert!(!log.contains("plan-gate.sh"), "{log}");
    let clone = fx.root.display().to_string();
    let push = super::push_call(&fx).replace(&clone, &tree.display().to_string());
    assert!(!log.contains(&push), "{log}");
    let (fx, tree) = refusing("clone-first-pass");
    let said = at(&fx, &tree, Base::Clone);
    super::refused_by_the_first_pass(
        &fx,
        &said,
        "plan-gate.sh: T1's plan review is owed - make plan-delta F=449",
    );
}

#[test]
fn a_lost_swap_whose_carry_cannot_be_placed_puts_the_work_back_on_its_old_base() {
    let (_dir, root, t01, t02) = two("staged-unplaced");
    let base = tip(&root);
    put(&t01, "rust/a.rs", "fn a() {}\n");
    put(&t02, "rust/b.rs", "fn b() {}\n");
    // T02 hands in between T01's commit and its swap, and the file the carry keeps its base in cannot be written
    let once = Rc::new(Cell::new(false));
    let (t01_, t02_, once_) = (t01.clone(), t02.clone(), Rc::clone(&once));
    let _seam = Seam::set(move || {
        if !once_.replace(true) {
            landed(&second(&t02_));
            let dir = git(&t01_, &["rev-parse", "--absolute-git-dir"]);
            let file = Path::new(&dir).join("l7r-hand-in/9001-T01.base");
            let _ = std::fs::remove_file(&file);
            std::fs::create_dir_all(&file).unwrap();
        }
    });
    let said = handed(&t01, "staged", &clear);
    assert_ne!(said.code, 0);
    has(
        &said.stderr,
        " - the work is back in the tree uncommitted, on its old base",
    );
    // T01's work uncommitted on the base it stood on, staging T02's
    assert_eq!(git(&t01, &["rev-parse", "HEAD"]), base);
    has(&git(&t01, &["status", "--porcelain"]), "rust/a.rs");
    assert_eq!(
        tip(&root),
        git(&root, &["rev-parse", "refs/l7r/done/9001-T02"])
    );
}

// A tree the registry records as started at `develop` hands in onto `staging`'s tip although the knob says `origin`, and no fetch is
// asked; a tree started at `origin` keeps the knob's own base.
#[test]
fn a_tree_started_at_develop_hands_in_onto_staging_whatever_the_knob_says() {
    let (_dir, root, t01, t02) = two("staged-start-develop");
    let common = root.join(".git");
    let at = |tree: &Path, start: &str| {
        let s = builder_pool::Started {
            start: start.to_owned(),
            base: git(&root, &["rev-parse", "HEAD"]),
        };
        builder_pool::set_started(&common, tree, &s).unwrap();
    };
    at(&t01, "develop");
    at(&t02, "origin");
    let was = tip(&root);
    put(&t01, "rust/a.rs", "fn a() {}\n");
    let said = handed(&t01, "origin", &clear);
    landed(&said);
    has(&said.stdout, ", refs/heads/staging moved to it\n");
    assert_eq!(done(&root), (was, "rust/a.rs".to_owned()));
    assert_eq!(events(&root, "done").pop().unwrap()["base"], "staged");
    // the tree started at origin keeps the knob's base: origin/main after a fetch, which this clone has no remote to answer
    put(&t02, "rust/b.rs", "fn b() {}\n");
    let args = ["T02".to_owned(), "9001".to_owned()];
    let said = run(
        &args,
        &t02,
        ("9001 T02: b", "", ""),
        &Ok(Base::Origin),
        &clear,
    );
    has(&said.stderr, "git fetch origin failed");
    assert_eq!(tip(&root), git(&root, &["rev-parse", DONE]));
}

// The runner that the binary starts after a hand-in is chosen by the base the hand-in goes to, not by the knob alone. A tree started at
// `develop` hands in onto `staging` at the knob `origin`, so its start owes the correctness tier's runner as the knob `staged` would. A
// tree started at `origin`, tasks that hold no tree and a landing's arguments read the knob, and a refused knob is the same refusal.
#[test]
fn the_runner_start_reads_the_base_a_tree_started_at_develop_hands_in_onto() {
    use super::super::{base_of, followed_base, followed_base_of};
    let (_dir, root, t01, t02) = two("followed-base");
    let common = root.join(".git");
    let at = |tree: &Path, start: &str| {
        let s = builder_pool::Started {
            start: start.to_owned(),
            base: git(&root, &["rev-parse", "HEAD"]),
        };
        builder_pool::set_started(&common, tree, &s).unwrap();
    };
    at(&t01, "develop");
    at(&t02, "origin");
    let words = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    // the knob alone says origin
    assert_eq!(base_of(&root, None), Ok(Base::Origin));
    // from the clone or from the tree, the feature by key or by its directory's name
    for (cwd, feature) in [(&root, "9001"), (&t01, "specs/9001-a-feature")] {
        let args = words(&["--hand-in", "T01", feature]);
        assert_eq!(followed_base_of(&args, cwd, None), Ok(Base::Staged));
    }
    let args = words(&["--hand-in", "T01", "9001"]);
    assert_eq!(followed_base(&args, &root), Ok(Base::Staged));
    // a tree started at staging's tip hands in onto staging too
    at(&t01, "staging");
    assert_eq!(followed_base(&args, &root), Ok(Base::Staged));
    at(&t01, "develop");
    // the knob's own reading wherever the start is not develop
    for args in [
        words(&["--hand-in", "T02", "9001"]),
        words(&["--hand-in", "T09", "9001"]),
        words(&["--hand-in", "T01", "9002"]),
        words(&["--hand-in", "T01"]),
        words(&["F=464", "T01", "9001"]),
    ] {
        assert_eq!(
            followed_base_of(&args, &root, None),
            Ok(Base::Origin),
            "{args:?}"
        );
    }
    let err = followed_base_of(&args, &root, Some("clone")).unwrap_err();
    assert!(err.starts_with("HAND_IN_BASE=clone is no longer read from the environment (461 T130)"));
}

// `staging`'s lock held past the wait by another git process leaves the work as a stop that the next run resumes: HEAD on its base, the
// scratch ref standing. Were HEAD left on the new commit, the rerun would be refused as no longer on its base.
#[test]
fn a_swap_git_refuses_on_a_held_lock_leaves_the_work_for_the_next_run_to_land() {
    let (_dir, root, t01, _t02) = two("staged-lock");
    let was = tip(&root);
    put(&t01, "rust/a.rs", "fn a() {}\n");
    let lock = root.join(".git/refs/heads/staging.lock");
    let held = lock.clone();
    let seam = Seam::set(move || std::fs::write(&held, "").unwrap());
    let said = handed(&t01, "staged", &clear);
    drop(seam);
    assert_eq!(
        (git(&t01, &["rev-parse", "HEAD"]), tip(&root)),
        (was.clone(), was.clone())
    );
    nothing_done(&root, &said, 1, "hand-in: STOPPED - nothing committed: ");
    has(&said.stderr, "staging.lock");
    has(&said.stderr, "run it again: ");
    assert!(holds(&root, SCRATCH));
    // the lock gone, the same command lands it
    std::fs::remove_file(lock).unwrap();
    landed(&handed(&t01, "staged", &clear));
    assert_eq!(done(&root), (was, "rust/a.rs".to_owned()));
    assert_eq!(tip(&root), git(&root, &["rev-parse", DONE]));
    assert!(!holds(&root, SCRATCH));
}

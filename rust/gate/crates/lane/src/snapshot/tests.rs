//! The correctness tier's step (feature 461 T135, plan D20) on a scratch clone: its tree made once by the pool, main taken into
//! `staging`, `staging`'s tip frozen and run, `develop` moved on green with no owed line, a red owed once and never run again, the
//! wait honored, and every line the tier's.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git};
use serde_json::Value;

use super::{lines, step, tree, Seen, Tier, RED, TIER};

const STAGING: &str = "refs/heads/staging";
const DEVELOP: &str = "refs/heads/develop";
const MAIN: &str = "refs/remotes/origin/main";

struct World {
    _dir: l7r_shared::tempdir::TempDir,
    root: PathBuf,
    common: PathBuf,
}

impl World {
    fn new(tag: &str) -> Self {
        // the clone one directory down, so the trees made beside it stay inside the scratch directory
        let dir = l7r_shared::tempdir::TempDir::new(tag);
        let root = dir.join("clone");
        std::fs::create_dir_all(&root).unwrap();
        git(&root, &["init", "-q", "-b", "main"]);
        git(&root, &["config", "user.email", "t@t"]);
        git(&root, &["config", "user.name", "t"]);
        commit(&root, "a.txt", "a\n");
        for r in [STAGING, DEVELOP, MAIN] {
            git(&root, &["update-ref", r, "HEAD"]);
        }
        let common = root.join(".git");
        Self {
            _dir: dir,
            root,
            common,
        }
    }

    /// A hand-in's stand-in: a commit on `staging`'s tip, `staging` moved to it.
    fn hand_in(&self, file: &str) -> String {
        let side = self.root.with_file_name("hand");
        if !side.is_dir() {
            git(
                &self.root,
                &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
            );
        }
        git(&side, &["checkout", "-q", "--detach", STAGING]);
        commit(&side, file, "x\n");
        let sha = git(&side, &["rev-parse", "HEAD"]);
        git(&self.root, &["update-ref", STAGING, &sha]);
        sha
    }

    fn tip(&self, r: &str) -> String {
        git(&self.root, &["rev-parse", r])
    }
}

/// A make stand-in: each target's exit from `codes` (0 where unnamed), its call recorded and a line written to the attempt file.
struct Make {
    codes: Vec<(&'static str, i32)>,
    calls: RefCell<Vec<(PathBuf, String)>>,
}

impl Make {
    fn run(&self, tree: &Path, target: &str, attempt: &Path) -> i32 {
        self.calls
            .borrow_mut()
            .push((tree.to_path_buf(), target.to_owned()));
        let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
        text.push_str(&format!("ran {target}\n"));
        std::fs::write(attempt, text).unwrap();
        self.codes
            .iter()
            .find(|(t, _)| *t == target)
            .map_or(0, |(_, c)| *c)
    }
}

fn checks() -> Vec<String> {
    vec!["rust-test".to_owned(), "hooks-test".to_owned()]
}

fn events(w: &World) -> Vec<String> {
    lines(&w.common)
        .iter()
        .map(|l| l["event"].as_str().unwrap_or_default().to_owned())
        .collect()
}

fn one_step(w: &World, m: &Make, wait_s: f64, now: f64, seen: &mut Option<Seen>) -> bool {
    let checks = checks();
    let clock = move || now;
    let t = |c: &str| tree(&w.common, c);
    let make = |tree: &Path, target: &str, attempt: &Path| m.run(tree, target, attempt);
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s,
        checks: &checks,
        tree: &t,
        make: &make,
    };
    step(&tier, seen).unwrap()
}

#[test]
fn a_green_snapshot_moves_develop_and_owes_no_line() {
    let w = World::new("check-green");
    let m = Make {
        codes: Vec::new(),
        calls: RefCell::new(Vec::new()),
    };
    let mut seen = None;
    // nothing between develop and staging: nothing run, nothing written
    assert!(!one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert!(m.calls.borrow().is_empty());
    assert!(lines(&w.common).is_empty());
    let check_tree = w.root.with_file_name("clone-check");
    assert!(check_tree.is_dir());
    let before = w.tip(DEVELOP);
    let s = w.hand_in("b.txt");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), s);
    assert_eq!(events(&w), ["snapshot", "run", "moved"]);
    let own = lines(&w.common);
    assert!(own.iter().all(|l| l["tier"] == TIER));
    assert_eq!(own[0]["id"], "check-1");
    assert_eq!(own[0]["snapshot"], s.as_str());
    assert_eq!(own[0]["develop"], before.as_str());
    assert_eq!(own[0]["changes"], serde_json::json!([s]));
    assert_eq!(own[1]["code"], 0);
    assert_eq!(own[2]["from"], before.as_str());
    // each check run in the tier's tree at the snapshot, its output the attempt's one file
    let calls = m.calls.borrow();
    let targets: Vec<&str> = calls.iter().map(|(_, t)| t.as_str()).collect();
    assert_eq!(targets, ["rust-test", "hooks-test"]);
    assert!(calls.iter().all(|(t, _)| t == &check_tree));
    assert_eq!(git(&check_tree, &["rev-parse", "HEAD"]), s);
    let attempt = own[1]["attempt"].as_str().unwrap();
    assert!(attempt.ends_with("l7r-lane/attempts/check-1.log"));
    assert_eq!(
        std::fs::read_to_string(attempt).unwrap(),
        "ran rust-test\nran hooks-test\n"
    );
    drop(calls);
    // develop at staging again: nothing more
    assert!(!one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(lines(&w.common).len(), 3);
}

#[test]
fn a_red_snapshot_leaves_develop_owes_one_line_and_is_not_run_again() {
    let w = World::new("check-red");
    let m = Make {
        codes: vec![("hooks-test", 2)],
        calls: RefCell::new(Vec::new()),
    };
    let mut seen = None;
    let before = w.tip(DEVELOP);
    let s = w.hand_in("b.txt");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), before);
    assert_eq!(events(&w), ["snapshot", "run", "owed"]);
    let own = lines(&w.common);
    assert_eq!(own[1]["code"], 2);
    assert_eq!(own[1]["red"], serde_json::json!(["hooks-test"]));
    assert_eq!(own[2]["why"], RED);
    let said = own[2]["line"].as_str().unwrap();
    let head = "lane: the correctness tier's snapshot check-1 (";
    assert!(said.starts_with(head), "{said}");
    assert!(said.contains("is red in hooks-test - develop stays at"));
    // the same tip is not run again
    assert!(!one_step(&w, &m, 0.0, 200.0, &mut seen));
    assert_eq!(lines(&w.common).len(), 3);
    assert_eq!(m.calls.borrow().len(), 2);
    // staging moves on: the next snapshot runs, numbered on
    let s2 = w.hand_in("c.txt");
    let green = Make {
        codes: Vec::new(),
        calls: RefCell::new(Vec::new()),
    };
    assert!(one_step(&w, &green, 0.0, 300.0, &mut seen));
    let own = lines(&w.common);
    assert_eq!(own[3]["id"], "check-2");
    assert_eq!(own[3]["changes"], serde_json::json!([s, s2]));
    assert_eq!(w.tip(DEVELOP), s2);
}

#[test]
fn a_new_tip_waits_its_seconds_before_it_is_frozen() {
    let w = World::new("check-wait");
    let m = Make {
        codes: Vec::new(),
        calls: RefCell::new(Vec::new()),
    };
    let mut seen = None;
    let s = w.hand_in("b.txt");
    assert!(!one_step(&w, &m, 60.0, 100.0, &mut seen));
    assert_eq!(
        seen,
        Some(Seen {
            tip: s.clone(),
            since: 100.0
        })
    );
    assert!(!one_step(&w, &m, 60.0, 159.0, &mut seen));
    assert!(lines(&w.common).is_empty());
    // a second hand-in restarts the clock
    let s2 = w.hand_in("c.txt");
    assert!(!one_step(&w, &m, 60.0, 161.0, &mut seen));
    assert_eq!(seen.as_ref().unwrap().tip, s2);
    assert!(one_step(&w, &m, 60.0, 221.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), s2);
}

#[test]
fn main_is_taken_into_staging_before_the_snapshot() {
    let w = World::new("check-main");
    let m = Make {
        codes: Vec::new(),
        calls: RefCell::new(Vec::new()),
    };
    commit(&w.root, "m.txt", "main\n");
    git(&w.root, &["update-ref", MAIN, "HEAD"]);
    let main = w.tip(MAIN);
    let mut seen = None;
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    let develop = w.tip(DEVELOP);
    assert_eq!(develop, w.tip(STAGING));
    assert_eq!(
        git(&w.root, &["merge-base", "--is-ancestor", &main, &develop]),
        ""
    );
    let all: Vec<Value> = crate::log::read(&w.common);
    assert!(all.iter().any(|l| l["event"] == "take-main"));
}

#[test]
fn a_missing_branch_or_a_tree_that_cannot_be_brought_is_an_error() {
    let w = World::new("check-errors");
    let m = Make {
        codes: Vec::new(),
        calls: RefCell::new(Vec::new()),
    };
    let checks = checks();
    let clock = || 0.0;
    let make = |tree: &Path, target: &str, attempt: &Path| m.run(tree, target, attempt);
    let refused = |_: &str| Err::<PathBuf, String>("no tree".to_owned());
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &refused,
        make: &make,
    };
    assert_eq!(step(&tier, &mut None), Err("no tree".to_owned()));
    git(&w.root, &["update-ref", "-d", DEVELOP]);
    let real = |c: &str| tree(&w.common, c);
    let tier = Tier {
        tree: &real,
        ..tier
    };
    let e = step(&tier, &mut None).unwrap_err();
    assert!(e.contains("refs/heads/develop names no commit"), "{e}");
    // main that cannot be taken: origin/main gone
    git(&w.root, &["update-ref", DEVELOP, "HEAD"]);
    git(&w.root, &["update-ref", "-d", MAIN]);
    let e = step(&tier, &mut None).unwrap_err();
    let took = "the correctness tier could not take main";
    assert!(e.starts_with(took), "{e}");
}

#[test]
fn the_production_make_runs_the_goal_first_and_appends_its_output() {
    let w = World::new("check-make");
    std::fs::write(
        w.root.join("Makefile"),
        "check-tier:\n\t@:\nok:\n\t@echo fine\nbad:\n\t@echo broke >&2; exit 3\n",
    )
    .unwrap();
    let attempt = w.root.join("attempt.log");
    assert_eq!(super::make(&w.root, "ok", &attempt), 0);
    assert_eq!(super::make(&w.root, "bad", &attempt), 2);
    assert_eq!(
        std::fs::read_to_string(&attempt).unwrap(),
        "== make check-tier ok ==\nfine\n== make check-tier bad ==\nbroke\nmake: *** [Makefile:6: bad] Error 3\n"
    );
    assert_eq!(super::make(&w.root, "ok", &w.root.join("no/such/file")), -1);
}

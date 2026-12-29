// Which runs answer a repair's reds, and when nothing is run and the builder is started.

use std::cell::RefCell;
use std::path::PathBuf;

use karo_gate_core::ci::fixtures::commit;
use karo_lane::lane_log::write;

use super::*;
use crate::log;

struct World {
    dir: karo_gate_task_tree::told::Told,
    attempt: PathBuf,
}

// A repository of one commit holding `crate_b`, a package, and `output` as the snapshot's attempt file.
fn world(tag: &str, output: &str) -> World {
    let dir = karo_os::tempdir::TempDir::new(tag);
    let root = dir.path().to_path_buf();
    let dir = karo_gate_task_tree::told::empty(dir, &root);
    commit(dir.path(), "rust/crate_b/Cargo.toml", "[package]\n");
    let attempts = dir.join(".git/karo-lane/attempts");
    std::fs::create_dir_all(&attempts).unwrap();
    let attempt = attempts.join("check-1.log");
    std::fs::write(&attempt, output).unwrap();
    World { dir, attempt }
}

impl World {
    fn common(&self) -> PathBuf {
        self.dir.join(".git")
    }

    fn snap<'a>(&'a self, red: &'a [String]) -> Snap<'a> {
        Snap {
            id: "check-1",
            s: "5a5a5a5a5a",
            d: "d0d0d0d0d0",
            tree: self.dir.path(),
            attempt: &self.attempt,
            span: ("", ""),
            red,
            unrun: &[],
            chain: &[],
            since: None,
            part: None,
            nth: 0,
            from: 0,
            asked: &[],
        }
    }

    // A `develop` repair of `units`, filed.
    fn filed(&self, units: &[String]) -> String {
        let entry = write::Entry {
            feature: String::new(),
            tasks: Vec::new(),
            kind: karo_queue::builder_queue::repairs::INTEGRATE.to_owned(),
            ejected: Vec::new(),
            batch: "check-1".to_owned(),
            why: crate::tier::DEVELOP_RED.to_owned(),
            units: units.to_vec(),
            attempt: String::new(),
        };
        write::file(&self.common(), "2026-12-22T00:00:00Z", &entry).unwrap()
    }

    // [`owe`] of repair `repair` of `units`, the tier's tree as `brought` and each run's exit from `code`: the targets run and the
    // `owed` line written.
    fn owed(
        &self,
        repair: &str,
        units: &[String],
        brought: &Result<PathBuf, String>,
        code: &dyn Fn(&str) -> i32,
    ) -> (Vec<String>, Value) {
        let ran = RefCell::new(Vec::new());
        let make = |_: &Path, target: &str, _: &Path| {
            ran.borrow_mut().push(target.to_owned());
            code(target)
        };
        let common = self.common();
        let t = Tier {
            common: &common,
            now: &|| 100.0,
            wait_s: 0.0,
            checks: &[],
            tree: &|_: &str| brought.clone(),
            make: &make,
            push: &|_: &Path, _: &str| Ok(()),
            mirror: &|_: &Path| Ok(()),
            refresh: &|_: &Path| {},
            env: &|_: &str| None,
            second: None,
        };
        let fields = json!({"id": "check-1", "repair": repair, "line": "red"});
        owe(&t, &self.snap(&words(&["rust-changed"])), units, &fields).unwrap();
        let line = log::read(&common)
            .iter()
            .rfind(|l| l["event"] == "owed")
            .cloned()
            .unwrap();
        (ran.into_inner(), line)
    }
}

fn words(all: &[&str]) -> Vec<String> {
    all.iter().map(|w| (*w).to_owned()).collect()
}

const PANIC: &str = "thread 'a::b' panicked at crate_b/src/a.rs:3:5:\nrust/x.rs is wrong\n\n";
const TEST: &str = "rust/crate_b/src/a.rs test";
const RUN: &str = "rust-test CRATE=rust/crate_b KARO_RUST_FRESH=1";

// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_repair_s_reds_are_run_by_crate_and_by_suite_each_once() {
    let suite = "HOOK TESTS FAILED: karo-gate.sh.5 (whole log kept: /x)\n";
    let w = world("tip-targets", &format!("{PANIC}{suite}"));
    let hooks = "hooks-test HOOKS_OWN=HEAD HOOKS_NAMED=karo-gate.sh";
    let both = words(&["rust-changed", "hooks-changed"]);
    let of = |red: &[String], units: &[&str]| {
        afresh(&w.common(), &w.snap(red), &words(units), &[]).map(|a| a.targets())
    };
    // a unit of its own, then a whole target: every red read of the snapshot
    assert_eq!(of(&both, &[TEST]), Some(words(&[RUN])));
    assert_eq!(of(&both, &["hooks karo-gate.sh"]), Some(words(&[hooks])));
    assert_eq!(
        of(&both, &["rust-changed", "hooks-changed"]),
        Some(words(&[RUN, hooks]))
    );
    // a unit read as no red, and no unit at all
    assert_eq!(of(&both, &["docs/a.md"]), None);
    assert_eq!(of(&both, &[]), None);
}

// Catches a part's crate given to `make` as if it were a check, and a quick check of a part that is no more run whole.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_part_s_quick_check_is_run_whole_and_its_crate_s_unit_by_the_crate_s_tests() {
    let w = world("tip-part", PANIC);
    let recipes = "check-tier:\n\t@:\ntest:\n\t@:\nquick:\n\t@:\n";
    std::fs::write(w.dir.join("Makefile"), recipes).unwrap();
    std::fs::create_dir_all(w.dir.join("rust/crate_b/src")).unwrap();
    std::fs::write(w.dir.join("rust/crate_b/src/a.rs"), "").unwrap();
    let (common, units) = (w.common(), words(&["quick", TEST]));
    let (runs, checks) = (Runs::default(), words(&["quick", "rust-changed"]));
    let snap = Snap {
        part: Some(crate::snapshot::red::Part {
            runs: &runs,
            checks: &checks,
        }),
        ..w.snap(&units)
    };
    let t = Tier {
        common: &common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &|_: &str| Err("not asked".to_owned()),
        make: &|_: &Path, _: &str, _: &Path| 0,
        push: &|_: &Path, _: &str| Ok(()),
        mirror: &|_: &Path| Ok(()),
        refresh: &|_: &Path| {},
        env: &|_: &str| None,
        second: None,
    };
    let asked = again(&t, &snap, &units, None).unwrap();
    assert_eq!(asked.targets(), ["quick", RUN]);
}

// Catches a unit given to `make` as a check: `make` exits 0 for a file or folder that no recipe makes, having run nothing (S2318).
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_target_make_has_no_recipe_for_is_no_pass() {
    let w = world("tip-unmade", "");
    let recipes = "check-tier:\n\t@:\nok:\n\t@echo fine\n";
    std::fs::write(w.dir.join("Makefile"), recipes).unwrap();
    let make = |target: &str| crate::snapshot::make(w.dir.path(), target, &w.attempt);
    assert_eq!(make("rust/crate_b ok"), -1);
    let said = std::fs::read_to_string(&w.attempt).unwrap();
    assert!(said.contains("no recipe for rust/crate_b ok"), "{said}");
    // what an earlier run left in the file is not this one's
    assert_eq!(make("ok"), 0);
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_target_none_of_whose_reds_was_read_or_a_red_no_run_answers_runs_nothing() {
    let w = world("tip-unread", PANIC);
    let red = words(&["rust-changed", "hooks-changed"]);
    let of = |w: &World, units: &[&str]| {
        afresh(&w.common(), &w.snap(&red), &words(units), &[]).map(|a| a.targets())
    };
    // the suites were red and none is named
    assert_eq!(of(&w, &["hooks-changed"]), None);
    // a failing test of no crate the tree holds
    let w = world(
        "tip-no-crate",
        "thread 'a' panicked at gone/src/a.rs:3:5:\n\n",
    );
    assert_eq!(of(&w, &["rust-changed"]), None);
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_develop_repair_green_on_the_tip_is_closed_on_the_run_and_one_red_there_is_owed() {
    let w = world("tip-develop", PANIC);
    let units = words(&[TEST]);
    let r = w.filed(&units);
    let here = || Ok(w.dir.path().to_path_buf());
    // red at the first: the builder's line stands
    let (ran, line) = w.owed(&r, &units, &here(), &|_| 2);
    assert_eq!(ran, [RUN]);
    assert_eq!(
        (&line["line"], &line["info"]),
        (&json!("red"), &json!(null))
    );
    let (ran, line) = w.owed(&r, &units, &here(), &|_| 0);
    assert_eq!(ran, [RUN]);
    assert_eq!(line["info"], true, "{line}");
    let pool = log::pool(&w.common());
    let moot = pool.iter().find(|l| l["event"] == "moot").unwrap();
    assert_eq!(moot["on_main"][0]["on"], "staging");
    // answered already, so the moot is refused and the line is written as it was given
    let (_, line) = w.owed(&r, &units, &here(), &|_| 0);
    assert_eq!(line["info"], json!(null));
}

#[test]
fn a_taken_turn_or_a_tree_that_cannot_be_read_runs_nothing() {
    let w = world("tip-turn", PANIC);
    let units = words(&[TEST]);
    let r = w.filed(&units);
    let (ran, line) = w.owed(&r, &units, &Err("no tree".to_owned()), &|_| 0);
    assert_eq!((ran.len(), &line["info"]), (0, &json!(null)));
    let nowhere = karo_os::tempdir::TempDir::new("tip-nowhere");
    let (ran, _) = w.owed(&r, &units, &Ok(nowhere.path().to_path_buf()), &|_| 0);
    assert!(ran.is_empty());
    let (ran, _) = w.owed(&r, &words(&["docs/a.md"]), &Err(String::new()), &|_| 0);
    assert!(ran.is_empty());
    // the run list briefs it now
    let turn = one_path::turn(&w.common(), &r, 0.0);
    let common = w.common();
    let t = Tier {
        common: &common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &[],
        tree: &|_: &str| Err("not asked".to_owned()),
        make: &|_: &Path, _: &str, _: &Path| 0,
        push: &|_: &Path, _: &str| Ok(()),
        mirror: &|_: &Path| Ok(()),
        refresh: &|_: &Path| {},
        env: &|_: &str| None,
        second: None,
    };
    assert_eq!(answered(&t, &w.snap(&units), &units, &r), Ok(None));
    drop(turn);
}

// Catches a repair closed as mended by tests that promotion left unrun.
#[test]
fn a_repair_whose_tests_were_left_on_the_tip_is_not_closed() {
    let w = world("tip-left", PANIC);
    let units = words(&[TEST]);
    let r = w.filed(&units);
    let common = w.common();
    let make = |_: &Path, _: &str, attempt: &Path| {
        let said = "karo-gate.sh: not run in promotion: 'rust test --crate rust/crate_b' - no \"--crate\"\n";
        std::fs::write(attempt, said).unwrap();
        0
    };
    let t = Tier {
        common: &common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &[],
        tree: &|_: &str| Ok(w.dir.path().to_path_buf()),
        make: &make,
        push: &|_: &Path, _: &str| Ok(()),
        mirror: &|_: &Path| Ok(()),
        refresh: &|_: &Path| {},
        env: &|_: &str| None,
        second: None,
    };
    assert_eq!(answered(&t, &w.snap(&units), &units, &r), Ok(None));
    assert!(log::pool(&common).iter().all(|l| l["event"] != "moot"));
}

// Catches an open repair answered under the builder that works on it: r1's, started by the tier's runner, while its process lives.
#[test]
fn a_repair_is_worked_while_its_own_builder_lives() {
    let w = world("tip-worked", PANIC);
    let common = w.common();
    let owed = json!({"utc": "2026-12-26T00:10:58Z", "event": "owed", "tier": "check", "id": "check-1", "repair": "r1", "moved": true,
        "builder": "/t/b1", "pid": 7, "agent": "check-1-r1"});
    let file = log::path(&common);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, format!("{owed}\n")).unwrap();
    let proc = w.dir.join("proc");
    assert!(!worked(&common, &proc, "r1"));
    std::fs::create_dir_all(proc.join("7")).unwrap();
    std::fs::write(proc.join("7/stat"), "7 (claude) S 1").unwrap();
    std::fs::write(proc.join("7/environ"), "KARO_LANE_AGENT=check-1-r1\0").unwrap();
    assert!(worked(&common, &proc, "r1"));
    assert!(!worked(&common, &proc, "r2"));
}

// Catches a red crate asked of a tree that has no such directory: its run fails there for want of the crate, and reads as the red.
#[test]
fn runs_are_held_by_a_tree_with_every_crate_they_ask() {
    let dir = karo_os::tempdir::TempDir::new("tip-held-by");
    let runs = Runs {
        checks: Vec::new(),
        afresh: Afresh {
            crates: vec!["rust/a".to_owned(), "rust/b".to_owned()],
            ..Afresh::default()
        },
    };
    std::fs::create_dir_all(dir.join("rust/a")).unwrap();
    assert!(!runs.held_by(dir.path()));
    std::fs::create_dir_all(dir.join("rust/b")).unwrap();
    assert!(runs.held_by(dir.path()));
}

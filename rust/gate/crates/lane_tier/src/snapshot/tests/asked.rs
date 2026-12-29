// A test that failed twice asked of `develop` while the run goes on, and run once more on the batch where `develop` passes it
// (`snapshot/asked.rs`).

use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::json;

use super::again::commit_on_develop;
use super::*;
use crate::snapshot::{second_tree, Second};

// How each named test ends in a run that asks it: on `develop`, and on the batch the third time.
struct Case {
    // the tests of `rust/c` that fail twice in the batch's run
    tests: &'static [&'static str],
    develop: fn(&str) -> &'static str,
    third: fn(&str) -> &'static str,
}

// A red run's output: its reruns' line, and what it says of each of `tests`.
fn red(tests: &[&str]) -> String {
    let said: String = tests
        .iter()
        .map(|n| {
            format!(
                "---- {n} stdout ----\nthread '{n}' panicked at rust/c/src/{}.rs:5:9:\nwrong\n\n",
                n.replace("::", "_")
            )
        })
        .collect();
    let list: String = tests.iter().map(|n| format!("    {n}\n")).collect();
    format!("rust-checks: test FAILED on rust/c\n\nfailures:\n\n{said}\nfailures:\n{list}\ntest result: FAILED. 1 passed; {} failed; 0 ignored\n\nrust-checks: 1 crate(s) failed test - fix it\n", tests.len())
}

fn append(attempt: &Path, text: &str) {
    let had = std::fs::read_to_string(attempt).unwrap_or_default();
    std::fs::write(attempt, had + text).unwrap();
}

// A run by name: each test of `target` as `ends` says, `passed`, `failed` or `lacking`.
fn by_name(target: &str, attempt: &Path, ends: fn(&str) -> &'static str) -> i32 {
    let word = target.split(' ').find_map(|w| w.strip_prefix("AGAIN="));
    let names: Vec<&str> = word.unwrap().split(',').collect();
    let of = |end: &str| -> Vec<&str> {
        let all = names.iter().copied();
        all.filter(|n| ends(n) == end).collect()
    };
    let failed = of("failed");
    let said = json!({"crate": "rust/c", "passed": of("passed"), "failed": failed, "lacking": of("lacking")});
    append(attempt, &format!("rust-checks: BY NAME {said}\n"));
    if failed.is_empty() {
        return 0;
    }
    append(attempt, &red(&failed));
    2
}

// The red `test` Phase line of `rust/c` in `tree`.
fn phase(w: &World, tree: &Path) {
    let at = karo_event_log::guards::event_log_hooks::now_stamp(std::time::SystemTime::now());
    let dir = w.common.join("karo-events");
    std::fs::create_dir_all(&dir).unwrap();
    let l = json!({"ev": "Phase", "step": "test", "code": 1, "t0": at, "t1": at,
        "clone": tree.to_string_lossy(), "crates": ["rust/c"]});
    std::fs::write(dir.join("_unassigned.jsonl"), format!("{l}\n")).unwrap();
}

// Whether the log holds a row of `event` before twenty seconds are out.
fn comes(w: &World, event: &str) -> bool {
    let began = Instant::now();
    while began.elapsed() < Duration::from_secs(20) {
        if !of(w, event).is_empty() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

// One step over a hand-in to `rust/c` whose run fails as `case` says; with `second`, the run ends only once `develop` has answered. The
// targets run in the tier's own tree.
fn stepped(w: &World, case: &Case, second: bool) -> Vec<String> {
    commit_on_develop(w, "rust/c/lib.rs", "fn c() {}\n");
    w.hand_in("rust/c/b.rs");
    let checks = vec!["rust-test".to_owned()];
    let first = std::cell::Cell::new(true);
    let targets = RefCell::new(Vec::new());
    let tree = |c: &str| brought(&w.common, c);
    let make = |tree: &Path, target: &str, attempt: &Path| {
        targets.borrow_mut().push(target.to_owned());
        if target.contains("AGAIN=") {
            let batch = tree.join("rust/c/b.rs").exists();
            return by_name(
                target,
                attempt,
                if batch { case.third } else { case.develop },
            );
        }
        if !first.replace(false) {
            return i32::from(tree.join("rust/c/b.rs").exists()) * 2;
        }
        let again = json!({"crate": "rust/c", "passed": [], "failed": case.tests, "first": "", "second": "", "load": "9 8 7", "left": []});
        append(attempt, &format!("rust-checks: AGAIN {again}\n"));
        assert!(!second || comes(w, "asked-develop"));
        append(attempt, &red(case.tests));
        phase(w, tree);
        2
    };
    let asked = Mutex::new(());
    let (common, share) = (w.common.clone(), w.sharing());
    let there = |c: &str| {
        share();
        second_tree(&common, c)
    };
    let ask = |_: &Path, target: &str, attempt: &Path| {
        let _one = asked.lock().unwrap();
        by_name(target, attempt, case.develop)
    };
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &tree,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: second.then_some(Second {
            tree: &there,
            make: &ask,
            look: Duration::from_millis(5),
        }),
    };
    step(&tier, &mut None).unwrap();
    targets.into_inner()
}

fn passes(_: &str) -> &'static str {
    "passed"
}

fn fails(_: &str) -> &'static str {
    "failed"
}

fn lacks(_: &str) -> &'static str {
    "lacking"
}

fn at(w: &World, event: &str) -> usize {
    let all = events(w);
    all.iter().position(|e| e == event).unwrap()
}

// check-4001: three tests failed twice, `develop` passed them, and so did the batch the third time. Would catch the answer told only at
// the run's end, a batch held for a cause that is gone, and a change charged with it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop, RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_failure_whose_cause_is_gone_charges_nobody_and_the_batch_is_promoted() {
    let w = World::new("asked-4001");
    let case = Case {
        tests: &["t::a", "t::b", "t::c"],
        develop: passes,
        third: passes,
    };
    let targets = stepped(&w, &case, true);
    // `develop` answered while the run went on, and was not asked again
    assert!(at(&w, "failed") < at(&w, "asked-develop"));
    assert!(at(&w, "asked-develop") < at(&w, "run"));
    assert_eq!(of(&w, "asked-develop").len(), 1);
    let told = &of(&w, "failed")[0];
    assert_eq!(told["tests"], json!(["t::a", "t::b", "t::c"]));
    // the batch's tree ran its check and the three tests once more, by name
    assert_eq!(targets.len(), 2, "{targets:?}");
    assert!(targets[1].contains("AGAIN=t::a,t::b,t::c"), "{targets:?}");
    assert!(holds(&w, DEVELOP, "rust/c/b.rs"));
    assert_eq!(of(&w, "moved")[0]["reported"], json!(["rust-test"]));
    for none in ["eject", "bisect", "owed", "attribute"] {
        assert!(of(&w, none).is_empty(), "{none}: {:?}", of(&w, none));
    }
    // each is reported once, as a test that passed at last
    let file = w.common.join("karo-lane/attempts/check-1-third.log");
    let text = std::fs::read_to_string(file).unwrap();
    let third = text.lines().find(|l| l.starts_with("rust-checks: AGAIN "));
    assert!(third.unwrap().contains("\"third\":true"), "{text}");
}

// Would catch a promotion with no second tree that charges a change where one with it would not.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn without_a_second_tree_the_questions_are_asked_after_the_run() {
    let w = World::new("asked-one-tree");
    let case = Case {
        tests: &["t::a"],
        develop: passes,
        third: passes,
    };
    let targets = stepped(&w, &case, false);
    assert_eq!(targets.len(), 3, "{targets:?}");
    assert!(of(&w, "asked-develop").is_empty());
    assert_eq!(of(&w, "probe")[0]["tests"], json!(["t::a"]));
    assert!(holds(&w, DEVELOP, "rust/c/b.rs"));
}

// Would catch a batch promoted with a failure of its own, and its repair told of the test that passed at last.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn beside_a_failure_of_the_batch_s_own_only_that_one_is_searched_for() {
    let w = World::new("asked-own");
    let case = Case {
        tests: &["t::a", "t::b"],
        develop: passes,
        third: |n| if n == "t::a" { "passed" } else { "failed" },
    };
    stepped(&w, &case, true);
    assert!(!holds(&w, DEVELOP, "rust/c/b.rs"));
    let again = &of(&w, "asked-again")[0];
    assert_eq!(again["passed"], json!(["t::a"]));
    assert_eq!(again["failed"], json!(["t::b"]));
    assert_eq!(of(&w, "cleared")[0]["promotes"], false);
    let left = w.common.join("karo-lane/attempts/check-1-left.log");
    let left = std::fs::read_to_string(left).unwrap();
    assert!(left.contains("t::b") && !left.contains("t::a"), "{left}");
    assert!(!of(&w, "attribute").is_empty());
}

// Would catch a batch held for a failure `develop` shares because another, whose cause is gone, stood beside it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop, RED_CHARGED_TO_ITS_CAUSE.develop_red_promoted.
#[test]
fn beside_a_failure_develop_shares_the_batch_is_promoted_and_one_repair_owed() {
    let w = World::new("asked-shared");
    let case = Case {
        tests: &["t::a", "t::b"],
        develop: |n| if n == "t::a" { "passed" } else { "failed" },
        third: passes,
    };
    let targets = stepped(&w, &case, true);
    assert!(targets[1].contains("AGAIN=t::a "), "{targets:?}");
    assert!(holds(&w, DEVELOP, "rust/c/b.rs"));
    let owed = of(&w, "owed");
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert_eq!(owed[0]["promotes"], true);
}

// Would catch a test the batch itself brought cleared by a `develop` that never ran it, and a failure that came back a third time.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn a_test_develop_lacks_is_not_run_a_third_time_and_one_that_fails_again_goes_on() {
    let lacking = Case {
        tests: &["t::a"],
        develop: lacks,
        third: passes,
    };
    let w = World::new("asked-lacks");
    stepped(&w, &lacking, true);
    assert!(of(&w, "asked-again").is_empty());
    assert_eq!(of(&w, "asked-develop")[0]["lacking"], json!(["t::a"]));
    assert!(!holds(&w, DEVELOP, "rust/c/b.rs"));
    let real = Case {
        tests: &["t::a"],
        develop: passes,
        third: fails,
    };
    let w = World::new("asked-fails");
    stepped(&w, &real, true);
    assert_eq!(of(&w, "asked-again")[0]["failed"], json!(["t::a"]));
    assert!(of(&w, "cleared").is_empty());
    assert!(!holds(&w, DEVELOP, "rust/c/b.rs"));
}

// Would catch a second tree that cannot be brought ending the run, or its question lost: it is asked in the first.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_second_tree_that_cannot_be_brought_is_said_and_the_first_is_asked() {
    let w = World::new("asked-no-tree");
    commit_on_develop(&w, "rust/c/lib.rs", "fn c() {}\n");
    w.hand_in("rust/c/b.rs");
    let checks = vec!["rust-test".to_owned()];
    let make = |_: &Path, target: &str, attempt: &Path| {
        if target.contains("AGAIN=") {
            return by_name(target, attempt, passes);
        }
        let again = json!({"crate": "rust/c", "passed": [], "failed": ["t::a"]});
        append(
            attempt,
            &format!("rust-checks: AGAIN {again}\n{}", red(&["t::a"])),
        );
        phase(&w, &w.check_tree());
        2
    };
    let tree = |c: &str| brought(&w.common, c);
    let none = |_: &str| Err("no second tree".to_owned());
    let never = |_: &Path, _: &str, _: &Path| 0;
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &tree,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: Some(Second {
            tree: &none,
            make: &never,
            look: Duration::from_millis(5),
        }),
    };
    step(&tier, &mut None).unwrap();
    assert!(holds(&w, DEVELOP, "rust/c/b.rs"));
    let row = &of(&w, "asked-develop")[0];
    assert_eq!(row["why"], "no second tree");
    assert!(row["after"].is_null(), "no answer is none in time: {row}");
    assert_eq!(never(&w.root, "", &w.root), 0);
}

// A batch red in `rust/c` whose question by name every tree refuses, stepped with `second`: what the first tree was asked.
fn refused(w: &World, second: Option<Second>) -> Vec<String> {
    commit_on_develop(w, "rust/c/lib.rs", "fn c() {}\n");
    w.hand_in("rust/c/b.rs");
    let checks = vec!["rust-test".to_owned()];
    let targets = RefCell::new(Vec::new());
    let make = |tree: &Path, target: &str, attempt: &Path| {
        targets.borrow_mut().push(target.to_owned());
        if target.contains("AGAIN=") {
            append(attempt, "usage: karo-gate rust\n");
            return 2;
        }
        if !tree.join("rust/c/b.rs").exists() {
            return 0;
        }
        let again = json!({"crate": "rust/c", "passed": [], "failed": ["t::a"]});
        append(
            attempt,
            &format!("rust-checks: AGAIN {again}\n{}", red(&["t::a"])),
        );
        phase(w, tree);
        2
    };
    let tree = |c: &str| brought(&w.common, c);
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &tree,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second,
    };
    step(&tier, &mut None).unwrap();
    let owed = of(w, "owed");
    assert!(owed.iter().all(|o| o["promotes"] != true), "{owed:?}");
    targets.take()
}

const WHOLE: &str = "rust-test CRATE=rust/c KARO_RUST_FRESH=1";

// Would catch a batch charged, or `develop` held red, on the word of a run that refused the question.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_question_by_name_that_is_refused_is_asked_of_the_whole_crate() {
    let w = World::new("asked-refused");
    let asked = refused(&w, None);
    assert!(asked.iter().any(|t| t == WHOLE), "{asked:?}");
    assert_eq!(of(&w, "probe")[0]["code"], 0);
}

// Would catch a question refused in the second tree counted as an answer in time: its row says why there is none and holds no `after`.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_question_the_second_tree_refuses_is_no_answer_in_time() {
    let w = World::new("asked-refused-second");
    let (common, share) = (w.common.clone(), w.sharing());
    let tree = |c: &str| {
        share();
        second_tree(&common, c)
    };
    let put = Mutex::new(Vec::new());
    let make = |_: &Path, target: &str, attempt: &Path| {
        put.lock().unwrap().push(target.to_owned());
        if target.contains("AGAIN=") {
            append(attempt, "usage: karo-gate rust\n");
            return 2;
        }
        0
    };
    let second = Second {
        tree: &tree,
        make: &make,
        look: Duration::from_millis(5),
    };
    refused(&w, Some(second));
    let row = &of(&w, "asked-develop")[0];
    assert_eq!(row["why"], "the run judged nothing");
    assert!(row["after"].is_null(), "{row}");
    let put = put.lock().unwrap();
    assert!(put.iter().any(|t| t == WHOLE), "{put:?}");
}

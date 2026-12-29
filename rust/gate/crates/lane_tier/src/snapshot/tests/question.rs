// `staging`'s tip asked beside a search and a charge (`red/tip/question.rs`), over the tier's whole step: by the failed tests
// alone, in the second tree, with no change taken out before the answer is in.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::json;

use super::again::commit_on_develop;
use super::*;
use crate::snapshot::{second_tree, Second};

const BAD: &str = "rust/crate_b/m.rs";
const FIX: &str = "rust/crate_b/fix.rs";
// a file of the red's crate that mends nothing
const OTHER: &str = "rust/crate_b/other.rs";

// What a step runs its checks with.
struct Case<'a> {
    // the file the failing test's line names
    at: &'a str,
    // told each whole run's number as it starts
    meanwhile: &'a dyn Fn(usize),
    // the lane row, or the whole run by its number, that the tip's answer waits for: the search goes on meanwhile
    until: (&'a str, usize),
    // whether the second tree lacks the test
    lacks: bool,
    // whether the second tree can be brought to the tip
    brought: bool,
}

const PLAIN: Case = Case {
    at: "rust/crate_b/none.rs",
    meanwhile: &|_| {},
    until: ("", 0),
    lacks: false,
    brought: true,
};

fn append(attempt: &Path, text: &str) {
    let had = std::fs::read_to_string(attempt).unwrap_or_default();
    std::fs::write(attempt, had + text).unwrap();
}

fn bad(tree: &Path) -> bool {
    tree.join(BAD).exists() && !tree.join(FIX).exists()
}

// Waits until `is` holds, twenty seconds at the most.
fn wait(is: &dyn Fn() -> bool) {
    let began = Instant::now();
    while !is() {
        assert!(began.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(5));
    }
}

// The one failing test `t::one` run by `target` in `tree`, its failure at `at`.
fn ran(tree: &Path, target: &str, attempt: &Path, (at, lacks): (&str, bool)) -> i32 {
    let red = bad(tree);
    let named = target.contains("AGAIN=t::one ");
    if named {
        let of = |is: bool| if is { vec!["t::one"] } else { Vec::new() };
        let said = json!({"crate": "rust/crate_b", "passed": of(!red && !lacks), "failed": of(red && !lacks), "lacking": of(lacks)});
        append(attempt, &format!("rust-checks: BY NAME {said}\n"));
    }
    if !red || (named && lacks) {
        return 0;
    }
    if !named {
        let again = json!({"crate": "rust/crate_b", "passed": [], "failed": ["t::one"]});
        append(attempt, &format!("rust-checks: AGAIN {again}\n"));
    }
    // a panic names its file from the workspace's root
    let at = at.trim_start_matches("rust/");
    append(attempt, &format!("rust-checks: test FAILED on rust/crate_b\n\nfailures:\n\n---- t::one stdout ----\nthread 't::one' panicked at {at}:5:9:\nwrong\n\n\nfailures:\n    t::one\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored\n"));
    2
}

// The red `test` Phase line of `crate_b` in `tree`, after what the log holds.
fn phase(w: &World, tree: &Path) {
    let at = karo_event_log::guards::event_log_hooks::now_stamp(std::time::SystemTime::now());
    let dir = w.common.join("karo-events");
    std::fs::create_dir_all(&dir).unwrap();
    let l = json!({"ev": "Phase", "step": "test", "code": 1, "t0": at, "t1": at,
        "clone": tree.to_string_lossy(), "crates": ["rust/crate_b"]});
    append(&dir.join("_unassigned.jsonl"), &format!("{l}\n"));
}

// One step of the tier: how many whole runs there were, and the targets run on `staging`'s tip in the second tree.
fn stepped(w: &World, case: &Case) -> (usize, Vec<String>) {
    let runs = AtomicUsize::new(0);
    let make = |tree: &Path, target: &str, attempt: &Path| {
        if target == "rust-test" {
            (case.meanwhile)(runs.fetch_add(1, Ordering::SeqCst) + 1);
        }
        let code = ran(tree, target, attempt, (case.at, false));
        if target == "rust-test" && code != 0 {
            phase(w, tree);
        }
        code
    };
    let (common, share) = (w.common.clone(), w.sharing());
    let start = w.tip(DEVELOP);
    let brings = case.brought;
    let there = |c: &str| {
        share();
        if c != start && !brings {
            return Err("no tree".to_owned());
        }
        second_tree(&common, c)
    };
    let tip = Mutex::new(Vec::new());
    let ((event, whole), at, lacks) = (case.until, case.at, case.lacks);
    let ask = |tree: &Path, target: &str, attempt: &Path| {
        if git(tree, &["rev-parse", "HEAD"]) == start {
            return ran(tree, target, attempt, (at, false));
        }
        tip.lock().unwrap().push(target.to_owned());
        wait(&|| {
            let rows = crate::log::read(&common);
            let row = event.is_empty() || rows.iter().any(|l| l["event"] == event);
            row && runs.load(Ordering::SeqCst) >= whole
        });
        ran(tree, target, attempt, (at, lacks))
    };
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &["rust-test".to_owned()],
        tree: &|c: &str| brought(&w.common, c),
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: Some(Second {
            tree: &there,
            make: &ask,
            look: Duration::from_millis(5),
        }),
    };
    step(&tier, &mut None).unwrap();
    (runs.into_inner(), tip.into_inner().unwrap())
}

// A clone whose `develop` holds the package `crate_b`.
fn world(tag: &str) -> World {
    let w = World::new(tag);
    commit_on_develop(&w, "rust/crate_b/Cargo.toml", "[package]\n");
    w
}

// Four changes, the third red, two of `crate_b`: searched, the prefix of two green, then of three red.
fn chain(tag: &str) -> World {
    let w = world(tag);
    for f in ["a.txt", "rust/crate_b/l.rs", BAD, "d.txt"] {
        w.hand_in(f);
    }
    w
}

const NAMED: &str = "rust-test CRATE=rust/crate_b AGAIN=t::one KARO_RUST_FRESH=1";
const WHOLE: &str = "rust-test CRATE=rust/crate_b KARO_RUST_FRESH=1";

// The one `recheck` row, its exit and whether it was asked beside the search.
fn rechecked(w: &World) -> (i64, bool) {
    let all = of(w, "recheck");
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(all[0]["checks"][0]["tests"], json!(["t::one"]));
    (
        all[0]["code"].as_i64().unwrap(),
        all[0]["beside"] == json!(true),
    )
}

// The place in the lane's log of the first row of `event`.
fn at(w: &World, event: &str) -> usize {
    let rows = crate::log::read(&w.common);
    rows.iter().position(|l| l["event"] == event).unwrap()
}

// The tip answers only once a prefix is run beside it: a search that waited for it would never end. Its pass ends the search, nothing put
// out, and the crate is not run whole.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_prefix_is_run_while_the_tip_is_asked_and_its_pass_ends_the_search() {
    let w = chain("check-question-green");
    let mend = |n| {
        if n == 1 {
            w.hand_in(FIX);
        }
    };
    let case = Case {
        meanwhile: &mend,
        until: ("", 2),
        ..PLAIN
    };
    let (_, tip) = stepped(&w, &case);
    assert_eq!(tip, [NAMED]);
    assert_eq!(rechecked(&w), (0, true));
    assert!(of(&w, "eject").is_empty());
    let said = of(&w, "owed").pop().unwrap();
    let said = said["line"].as_str().unwrap();
    assert!(said.contains("t::one of rust/crate_b"), "{said}");
}

// The answer comes only once a prefix is run, and it is red: the change is taken out after it, not before.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn no_change_is_taken_out_before_the_tip_has_answered() {
    let w = chain("check-question-red");
    let moves = |n| {
        if n == 1 {
            w.hand_in(OTHER);
        }
    };
    let case = Case {
        meanwhile: &moves,
        until: ("run", 2),
        ..PLAIN
    };
    assert_eq!(stepped(&w, &case).1, [NAMED]);
    assert_eq!(rechecked(&w), (2, true));
    let out = of(&w, "eject")[0]["change"].as_str().unwrap().to_owned();
    assert_eq!(
        git(&w.root, &["show", "-s", "--format=%s", &out]),
        format!("a hand-in of {BAD}")
    );
    assert!(at(&w, "recheck") < at(&w, "eject"));
}

// The tip lacks the failed test: its crate is run whole there. The second tree cannot be brought: the first is asked, by name still.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_test_the_tip_lacks_is_asked_by_its_crate_and_a_missing_second_tree_by_the_first() {
    for brought in [true, false] {
        let w = chain(&format!("check-question-else-{brought}"));
        let mend = |n| {
            if n == 1 {
                w.hand_in(FIX);
            }
        };
        let case = Case {
            meanwhile: &mend,
            lacks: true,
            brought,
            ..PLAIN
        };
        let (_, tip) = stepped(&w, &case);
        let asked: &[&str] = if brought { &[NAMED, WHOLE] } else { &[] };
        assert_eq!(tip, asked);
        assert_eq!(rechecked(&w), (0, brought));
        assert!(of(&w, "eject").is_empty());
    }
}

// The record places the red on its one change: the tip is waited for before the charge.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_placed_change_waits_for_the_tip_and_is_spared_by_its_pass() {
    let w = world("check-question-placed");
    w.hand_in(BAD);
    let mend = |n| {
        if n == 1 {
            w.hand_in(FIX);
        }
    };
    let case = Case {
        at: BAD,
        meanwhile: &mend,
        ..PLAIN
    };
    assert_eq!(stepped(&w, &case).0, 1);
    assert_eq!(of(&w, "attribute")[0]["how"], "record");
    assert_eq!(rechecked(&w), (0, true));
    assert!(of(&w, "eject").is_empty());
}

// The placed change is spared, since the prefix before it is red too, and only then does the tip pass: the other changes are not searched.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_pass_that_comes_as_the_placed_change_is_spared_ends_the_red() {
    let w = world("check-question-spared");
    for f in ["rust/crate_b/l.rs", BAD, "rust/crate_b/t.rs"] {
        w.hand_in(f);
    }
    let mend = |n| {
        if n == 1 {
            w.hand_in(FIX);
        }
    };
    let case = Case {
        at: "rust/crate_b/t.rs",
        meanwhile: &mend,
        until: ("spared", 0),
        ..PLAIN
    };
    assert_eq!(stepped(&w, &case).0, 1);
    assert_eq!(rechecked(&w), (0, true));
    assert!(of(&w, "eject").is_empty());
}

// One step over four hand-ins, `staging` moved in the red suite's guard as the snapshot runs. The suite's runs are each red in the case that
// `case` gives for their number and tree, and on the tip it ends with `answer`, once `after` of them were made: how many there were.
fn suite(
    w: &World,
    case: &dyn Fn(usize, &Path) -> Option<usize>,
    (answer, after): (i32, usize),
) -> usize {
    for i in 0..4 {
        w.hand_in(&format!("f{i}.txt"));
    }
    let runs = AtomicUsize::new(0);
    let make = |tree: &Path, target: &str, attempt: &Path| {
        if target != "hooks-test" {
            return 0;
        }
        let n = runs.fetch_add(1, Ordering::SeqCst);
        if n == 0 {
            w.hand_in("scripts/hooks/karo-gate.sh");
        }
        let Some(red) = case(n, tree) else {
            return 0;
        };
        append(
            attempt,
            &format!(
                "HOOK TESTS FAILED: karo-gate.sh.1 (whole log kept: /x)\n  FAIL  case {red}\n"
            ),
        );
        2
    };
    let (common, share) = (w.common.clone(), w.sharing());
    let there = |c: &str| {
        share();
        second_tree(&common, c)
    };
    let ask = |_: &Path, _: &str, _: &Path| {
        wait(&|| runs.load(Ordering::SeqCst) >= after);
        answer
    };
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks(),
        tree: &|c: &str| brought(&w.common, c),
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: Some(Second {
            tree: &there,
            make: &ask,
            look: Duration::from_millis(5),
        }),
    };
    step(&tier, &mut None).unwrap();
    runs.into_inner()
}

// The search ends on a prefix red in another case of the suite, the tip's answer still to come: its pass ends the red, and the snapshot's
// suites are not run once more. The session is told of no search.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_search_that_ends_on_an_unsteady_suite_waits_for_the_tip() {
    let w = World::new("check-question-stray");
    assert_eq!(suite(&w, &|n, _| Some(n), (0, 2)), 2);
    let row = of(&w, "recheck");
    assert_eq!((row.len(), &row[0]["beside"]), (1, &json!(true)));
    assert!(of(&w, "eject").is_empty());
    assert!(of(&w, "owed").iter().all(|l| l["unnamed"].is_null()));
}

// A red that names no change, its search longer than the tip's answer: the session is told once, after the first prefix at the latest.
// The change is put out only once the tip has failed too.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn the_session_is_told_once_of_a_search_that_goes_on() {
    let w = World::new("check-question-told");
    suite(
        &w,
        &|_, tree| tree.join("f2.txt").exists().then_some(1),
        (2, 2),
    );
    let owed = of(&w, "owed");
    assert_eq!(owed.iter().filter(|l| l["unnamed"] == true).count(), 1);
    assert_eq!(of(&w, "recheck")[0]["code"], 2);
    assert!(at(&w, "recheck") < at(&w, "eject"));
}

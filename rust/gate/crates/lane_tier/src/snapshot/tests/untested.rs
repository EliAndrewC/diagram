// A promotion whose Rust tests `develop`'s kept tool could not run: `develop` moves, one line owes the session the batch and the command,
// and the batches after it test from the commit before that move until one of them did test.

use serde_json::json;

use super::*;
use crate::snapshot::untested::{command, since, words, UNTESTED};

const LEFT_TEST: &str = "karo-gate.sh: not run in promotion: 'rust test --own develop' - develop's kept karo-rust, 0123456789, has no \"--own\"; left to validation\n";

// One step whose checks are `rust-changed` and `hooks-test`: `run` answers each target in the tree with its exit and what it prints.
// The `rust-changed` targets asked, in order.
fn stepped(w: &World, run: &dyn Fn(&Path, &str) -> (i32, &'static str)) -> Vec<String> {
    let asked = RefCell::new(Vec::new());
    let make = |tree: &Path, target: &str, attempt: &Path| {
        if named(target) == "rust-changed" {
            asked.borrow_mut().push(target.to_owned());
        }
        let (code, said) = run(tree, target);
        let text = std::fs::read_to_string(attempt).unwrap_or_default();
        std::fs::write(attempt, format!("{text}ran {target}\n{said}")).unwrap();
        code
    };
    let checks = ["rust-changed".to_owned(), "hooks-test".to_owned()];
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
        second: None,
    };
    step(&tier, &mut None).unwrap();
    asked.into_inner()
}

// The Rust tests left, every other check green.
fn left(_: &Path, target: &str) -> (i32, &'static str) {
    (
        0,
        if named(target) == "rust-changed" {
            LEFT_TEST
        } else {
            ""
        },
    )
}

fn green(_: &Path, _: &str) -> (i32, &'static str) {
    (0, "")
}

// The lines owed for a batch moved untested.
fn owed(w: &World) -> Vec<Value> {
    let mut all = of(w, "owed");
    all.retain(|l| l["why"] == UNTESTED);
    all
}

fn from(commit: &str) -> String {
    format!("rust-changed RUST_OWN={commit}")
}

// Catches a batch that reaches `develop` untested with nobody told, and one the next batch does not test.
// Asserts HOOK_AND_GUARD_BRANCH.left_tests_run_next.
#[test]
fn a_batch_whose_tests_were_left_moves_owes_one_line_and_is_tested_by_the_next() {
    let w = World::new("untested-next");
    let start = w.tip(DEVELOP);
    w.hand_in("a.txt");
    assert_eq!(stepped(&w, &left), ["rust-changed"]);
    let first = w.tip(DEVELOP);
    assert_ne!(first, start, "the batch is not held");
    let checks = &of(&w, "run")[0]["checks"];
    assert_eq!(checks[0][UNTESTED], "rust test --own develop");
    assert_eq!(checks[0]["left"], 1);
    assert!(checks[1][UNTESTED].is_null());
    let lines = owed(&w);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["since"], start.as_str());
    assert!(lines[0]["info"].is_null(), "it wakes the session");
    let said = lines[0]["line"].as_str().unwrap();
    assert!(said.contains("batch check-1 moved develop"), "{said}");
    assert!(said.contains("'rust test --own develop'"), "{said}");
    // left once more, the tests are owed from the same commit
    w.hand_in("b.txt");
    assert_eq!(stepped(&w, &left), [from(&start)]);
    assert_eq!(owed(&w)[1]["since"], start.as_str());
    // tested, and `develop` moved over it: the next batch is taken from `develop` again
    w.hand_in("c.txt");
    assert_eq!(stepped(&w, &green), [from(&start)]);
    w.hand_in("d.txt");
    assert_eq!(stepped(&w, &green), ["rust-changed"]);
    assert_eq!(owed(&w).len(), 2);
}

// Catches a red batch that ends the debt, and a search whose prefixes test from a nearer commit than its snapshot. With the red change
// first, no prefix moves `develop` and the batch without it is still tested from the first commit; with it third, a green prefix that
// did test moves `develop`, and the batch after the search is taken from there.
// Asserts HOOK_AND_GUARD_BRANCH.left_tests_run_next.
#[test]
fn a_red_batch_keeps_the_commit_and_every_run_of_its_search_tests_from_it() {
    let after = |tag: &str, files: &[&str]| {
        let w = World::new(tag);
        let start = w.tip(DEVELOP);
        w.hand_in("a.txt");
        stepped(&w, &left);
        for f in files {
            w.hand_in(f);
        }
        let red = |tree: &Path, target: &str| {
            let bad = named(target) == "rust-changed" && tree.join("bad.txt").exists();
            (2 * i32::from(bad), "")
        };
        let mut asked = stepped(&w, &red);
        assert_eq!(of(&w, "eject").len(), 1);
        let last = asked.pop().unwrap();
        assert!(asked.len() > 1, "{asked:?}");
        assert!(asked.iter().all(|t| *t == from(&start)), "{asked:?}");
        (last, from(&start))
    };
    let (last, start) = after("untested-red-first", &["bad.txt", "b.txt", "c.txt"]);
    assert_eq!(last, start);
    let (last, _) = after(
        "untested-red-third",
        &["b.txt", "c.txt", "bad.txt", "d.txt"],
    );
    assert_eq!(last, "rust-changed");
}

// Catches a bisection that moves `develop` to a prefix with its tests left and says nothing.
// Asserts HOOK_AND_GUARD_BRANCH.left_tests_run_next.
#[test]
fn a_green_prefix_moved_with_its_tests_left_owes_its_line() {
    let w = World::new("untested-prefix");
    let start = w.tip(DEVELOP);
    for f in ["a.txt", "b.txt", "bad.txt", "c.txt"] {
        w.hand_in(f);
    }
    let red = |tree: &Path, target: &str| {
        let bad = named(target) == "hooks-test" && tree.join("bad.txt").exists();
        (2 * i32::from(bad), left(tree, target).1)
    };
    stepped(&w, &red);
    let moved = of(&w, "moved");
    assert!(moved.iter().any(|m| m["prefix"].is_u64()), "{moved:?}");
    let lines = owed(&w);
    assert_eq!(lines.len(), moved.len());
    assert!(lines.iter().all(|l| l["since"] == start.as_str()));
}

// Asserts HOOK_AND_GUARD_BRANCH.left_tests_run_next.
#[test]
fn only_the_rust_tests_left_are_named_and_only_rust_changed_is_asked_from_a_commit() {
    assert_eq!(command(LEFT_TEST), Some("rust test --own develop"));
    let other =
        "karo-gate.sh: not run in promotion: 'rust lint --own develop' - develop's kept karo-rust\n";
    assert_eq!(command(other), None);
    assert_eq!(
        command(&format!("{other}{LEFT_TEST}")),
        Some("rust test --own develop")
    );
    assert_eq!(command("x: not run in promotion: rust test"), None);
    assert_eq!(command("x: not run in promotion: 'rust test"), None);
    assert_eq!(
        words("rust-changed", Some("abc")),
        "rust-changed RUST_OWN=abc"
    );
    assert_eq!(words("rust-changed", None), "rust-changed");
    assert_eq!(words("rust-test", Some("abc")), "rust-test");
}

// Catches a move that no Rust test stands behind ending the debt.
// Asserts HOOK_AND_GUARD_BRANCH.left_tests_run_next.
#[test]
fn a_move_over_a_run_that_asked_no_rust_test_settles_nothing() {
    let run = |id: &str, check: Value| json!({"event": "run", "id": id, "checks": [check]});
    let moved = |id: &str, from: &str| json!({"event": "moved", "id": id, "from": from});
    let mut own = vec![
        run(
            "check-1",
            json!({"target": "rust-changed", UNTESTED: "rust test --own develop"}),
        ),
        moved("check-1", "d0"),
        run("check-2", json!({"target": "hooks-test"})),
        moved("check-2", "d1"),
        moved("check-3", "d2"),
    ];
    assert_eq!(since(&own).as_deref(), Some("d0"));
    own.push(run("check-4", json!({"target": "rust-test"})));
    own.push(moved("check-4", "d3"));
    assert_eq!(since(&own), None);
}

// Catches a move read against another snapshot's run, a prefix's move read against its snapshot's own run, and a run written after a
// move counted as standing behind it.
// Asserts HOOK_AND_GUARD_BRANCH.left_tests_run_next.
#[test]
fn a_move_is_read_against_its_own_snapshots_runs_before_it() {
    let ran = json!({"target": "rust-changed"});
    let left = json!({"target": "rust-changed", UNTESTED: "rust test --own develop"});
    let run = |id: &str, k: Value, check: &Value| json!({"event": "run", "id": id, "k": k, "checks": [check]});
    let moved = |id: &str, prefix: Value, from: &str| json!({"event": "moved", "id": id, "prefix": prefix, "from": from});
    let mut own = vec![
        run("check-1", Value::Null, &left),
        moved("check-1", Value::Null, "d0"),
        // another snapshot's tested run between them, and its own only after the move
        run("check-2", Value::Null, &ran),
        moved("check-3", Value::Null, "d1"),
        run("check-3", Value::Null, &ran),
        // the whole snapshot tested, the prefix it moved to not asked
        run("check-4", Value::Null, &ran),
        run("check-4", json!(2), &json!({"target": "hooks-test"})),
        moved("check-4", json!(2), "d2"),
    ];
    assert_eq!(since(&own).as_deref(), Some("d0"));
    own.push(run("check-5", json!(1), &ran));
    own.push(moved("check-5", json!(1), "d3"));
    assert_eq!(since(&own), None);
}

// Catches a log read again from its top for each move: at this size that took minutes, one pass a fraction of a second.
// Asserts HOOK_AND_GUARD_BRANCH.left_tests_run_next.
#[test]
fn a_long_log_is_read_in_one_pass() {
    let check = json!({"target": "rust-changed"});
    let own: Vec<Value> = (0..20_000)
        .flat_map(|n| {
            let id = format!("check-{n}");
            [
                json!({"event": "run", "id": id, "checks": [check]}),
                json!({"event": "moved", "id": id, "from": "d"}),
            ]
        })
        .collect();
    let began = std::time::Instant::now();
    assert_eq!(since(&own), None);
    assert!(began.elapsed().as_secs() < 20);
}

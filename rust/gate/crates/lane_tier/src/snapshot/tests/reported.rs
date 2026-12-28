// A lint red at the correctness tier is reported, never ejected, since builders' time spent on lint costs throughput: `develop`
// moves over it, the `run` and `moved` lines name it under `reported` so the develop-to-main batch knows, and no `owed` line or
// ejection is made. A test red beside it is still placed and ejected.

use super::*;

fn step_with(w: &World, m: &Make, seen: &mut Option<Seen>) -> bool {
    let checks: Vec<String> = ["rust-changed", "lint-changed", "hooks-changed"]
        .map(str::to_owned)
        .to_vec();
    let clock = || 100.0;
    let t = |c: &str| brought(&w.common, c);
    let make = |tree: &Path, target: &str, attempt: &Path| m.run(tree, target, attempt);
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &|_: &Path, _: &str| Err("no push in this test".to_owned()),
        mirror: &|_: &Path| Ok(()),
        refresh: &refreshed,
        env: &|_: &str| None,
        second: None,
    };
    step(&tier, seen).unwrap()
}

// Asserts CHECK_RUN_AT_LATEST_STAGE.lint_at_validation.
#[test]
fn a_lint_red_alone_is_reported_and_develop_moves() {
    let w = World::new("check-lint-reported");
    let m = Make {
        codes: vec![("lint-changed", 2)],
        calls: RefCell::new(Vec::new()),
    };
    let mut seen = None;
    let s = w.hand_in("b.txt");
    assert!(step_with(&w, &m, &mut seen));
    assert_eq!(w.tip(DEVELOP), s, "a lint red held develop");
    assert_eq!(w.tip(STAGING), s, "a lint red ejected the hand-in");
    assert_eq!(events(&w), ["snapshot", "run", "moved"]);
    let own = lines(&w.common);
    assert_eq!(own[1]["code"], 0);
    assert_eq!(own[1]["red"], serde_json::json!([]));
    assert_eq!(own[1]["reported"], serde_json::json!(["lint-changed"]));
    assert_eq!(own[2]["reported"], serde_json::json!(["lint-changed"]));
    // every target still ran, the lint's output kept in the attempt file
    let targets: Vec<String> = m.calls.borrow().iter().map(|(_, t)| t.clone()).collect();
    assert_eq!(targets, ["rust-changed", "lint-changed", "hooks-changed"]);
    let attempt = std::fs::read_to_string(own[1]["attempt"].as_str().unwrap()).unwrap();
    assert!(attempt.contains("ran lint-changed"), "{attempt}");
}

// Asserts CHECK_RUN_AT_LATEST_STAGE.lint_at_validation.
#[test]
fn a_test_red_beside_a_lint_red_is_ejected_and_the_lint_reported() {
    let w = World::new("check-lint-and-test");
    let m = Make {
        codes: vec![("lint-changed", 2), ("rust-changed", 2)],
        calls: RefCell::new(Vec::new()),
    };
    let mut seen = None;
    w.hand_in("rust/red.rs");
    step_with(&w, &m, &mut seen);
    let own = lines(&w.common);
    let run = own.iter().find(|l| l["event"] == "run").unwrap();
    assert_eq!(run["red"], serde_json::json!(["rust-changed"]));
    assert_eq!(run["reported"], serde_json::json!(["lint-changed"]));
    assert!(own.iter().any(|l| l["event"] == "owed" && l["why"] == RED));
}

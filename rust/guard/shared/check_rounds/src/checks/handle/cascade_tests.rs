// The cascade tripwire: whose dispatches it counts, and what asking costs.

use serde_json::{json, Value};

use super::tests::{agent, setup};
use super::{cascade_check, handle, times};
use crate::checks::{arbiter, save};

#[test]
fn a_count_below_the_cascade_minimum_runs_no_work_tree_diff() {
    // the dispatches since the last ruling are held against CASCADE_MIN before the changed lines are counted, since the count is a
    // work-tree `git diff --numstat`: 9 dispatches count nothing
    let (root, _) = setup("cascade-cheap");
    let path = root.join(".git/checks-open.json");
    let before = crate::checks::rounds::counted();
    cascade_check(&|_| vec![10.0; 9], &root, 20.0);
    assert_eq!(crate::checks::rounds::counted() - before, 0);
    assert!(!root.join(".git/arbiter-owed.json").exists());
    // at the minimum the lines are counted, and 10 dispatches over none trip with their detail
    cascade_check(&|_| vec![10.0; 10], &root, 20.0);
    assert_eq!(crate::checks::rounds::counted() - before, 1);
    let owed = std::fs::read_to_string(root.join(".git/arbiter-owed.json")).unwrap();
    assert!(owed.contains("cascade@1"));
    assert!(owed.contains("10 check dispatches over 0 changed lines"));
    // would catch an ended check no longer counted once its record has left the state: 9 stand there and 1 in the log
    std::fs::remove_file(root.join(".git/arbiter-owed.json")).unwrap();
    let rows: serde_json::Map<String, Value> = (0..9)
        .map(|i| (format!("d{i}"), json!({"t": 10.0, "tree": *root})))
        .collect();
    let state = json!({ "dispatches": rows });
    save(&path, &state).unwrap();
    std::fs::write(
        root.join(".git/checks-ended.jsonl"),
        format!(
            "{}\n",
            json!({"tid": "gone", "row": {"t": 10.0, "tree": *root}})
        ),
    )
    .unwrap();
    let late = 21.0 + crate::checks::store::UNHEARD_S;
    cascade_check(
        &|since| times(&state, &path, &root, since, late),
        &root,
        late,
    );
    let counted = std::fs::read_to_string(root.join(".git/arbiter-owed.json")).unwrap();
    assert!(counted.contains("10 check dispatches over 0 changed lines"));
    // a window inside the times the state keeps is counted from the state alone
    let here = root.to_string_lossy().into_owned();
    let ended = json!({ here.as_str(): [11], "/other": [13] });
    let kept = json!({"dispatches": {"d": {"t": 12.0, "tree": here}}, "ended_in": ended});
    assert_eq!(times(&kept, &path, &root, 10.0, 20.0), [12.0, 11.0]);
}

// Would catch other trees' checks, or those of the task a pool tree held before, tripping the cascade over this tree's few lines, a review
// check left out of the count or let past the trip's hold, and a ruling that does not start the count again.
#[test]
fn the_cascade_counts_the_asking_tree_s_own_checks_the_reviews_among_them() {
    let (root, _) = setup("cascade-own");
    let day = 86400.0;
    let start = 1_767_225_600.0; // 2026-01-01T00:00:00Z
    let owed = root.join(".git/arbiter-owed.json");
    let ask = |check: &str, tid: &str, t: f64| {
        let call = agent(&root, check, "x", tid);
        let said = handle("dispatch", &call, Some(t));
        if said.is_empty() {
            handle("passed", &call, Some(t));
        }
        said
    };
    let rows: serde_json::Map<String, Value> = (0..40)
        .map(|i| {
            // 20 of another tree's, 20 of this tree's made before its builder took it
            let (tree, t) = if i < 20 {
                (json!("/other"), start + day)
            } else {
                (json!(*root), start - 60.0)
            };
            (format!("k{i}"), json!({"t": t, "tree": tree}))
        })
        .collect();
    save(
        &root.join(".git/checks-open.json"),
        &json!({ "dispatches": rows }),
    )
    .unwrap();
    save(
        &root.join(".git/builder-pool.json"),
        &json!({"trees": [
            {"tree": "/other", "since": "2026-01-09T00:00:00Z"},
            {"tree": *root, "since": "2026-01-01T00:00:00Z"},
        ]}),
    )
    .unwrap();
    for i in 0..9 {
        let check = arbiter::REVIEW_CHECKS[i % 5];
        assert_eq!(ask(check, &format!("r{i}"), start + day), "");
    }
    assert!(!owed.exists(), "nine of its own");
    // would catch a check another guard refused, which no pass follows, counted as the tenth
    let stopped = agent(&root, "impl-drift", "x", "stopped");
    assert_eq!(handle("dispatch", &stopped, Some(start + day)), "");
    assert!(!owed.exists(), "nine that ran");
    // a pass of a call that has no row, a check of no kind the state counts, writes nothing
    handle(
        "passed",
        &agent(&root, "Explore", "x", "none"),
        Some(start + day),
    );
    assert!(!owed.exists(), "no row");
    assert_eq!(ask("impl-drift", "r9", start + day), "");
    let said = std::fs::read_to_string(&owed).unwrap();
    assert!(said.contains("10 check dispatches over 0 changed lines"));
    assert!(ask("settlement-review", "r10", start + day).contains("cascade@1"));
    // ruled: the ten before the ruling are behind it, and ten more trip the next
    let dir = arbiter::feature_dir(&root, "").unwrap();
    let ruling =
        json!({"trigger": "cascade@1", "ruling": "continue", "utc": "2026-01-03T00:00:00Z"});
    std::fs::write(dir.join("arbiter.jsonl"), format!("{ruling}\n")).unwrap();
    std::fs::remove_file(&owed).unwrap();
    for i in 0..9 {
        assert_eq!(ask("glyph-check", &format!("s{i}"), start + 3.0 * day), "");
    }
    assert!(!owed.exists(), "nine since the ruling");
    assert_eq!(ask("glyph-check", "s9", start + 3.0 * day), "");
    assert!(std::fs::read_to_string(&owed)
        .unwrap()
        .contains("cascade@2"));
}

// A dispatch's cascade question is asked with the state's lock let go, and a tree's count is kept while it settles the question, so a wave
// over a tree far from `origin/main` runs its work-tree diff once, not at every dispatch.
#[test]
fn a_wave_s_cascade_question_runs_one_diff_and_none_under_the_state_s_lock() {
    let (root, _) = setup("cascade-kept");
    let counted = crate::checks::rounds::counted;
    let git = |args: &[&str]| crate::checks::git_stdout(&root, args);
    git(&["config", "user.name", "t"]);
    git(&["config", "user.email", "t@t"]);
    git(&["commit", "-q", "--allow-empty", "-m", "x"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    std::fs::write(root.join("a.txt"), "1\n".repeat(40)).unwrap();
    git(&["add", "a.txt"]);
    let later = 4_000_000_000.0;
    let rows: serde_json::Map<String, Value> = (0..12)
        .map(|i| (format!("d{i}"), json!({"t": later, "tree": *root})))
        .collect();
    save(
        &root.join(".git/checks-open.json"),
        &json!({ "dispatches": rows }),
    )
    .unwrap();
    let before = counted();
    let dispatch = |tid: &str, prompt: &str| {
        let ask = agent(&root, "impl-drift", prompt, tid);
        assert_eq!(handle("dispatch", &ask, Some(later)), "");
        handle("passed", &ask, Some(later));
        counted() - before
    };
    assert_eq!(dispatch("a", "x"), 1);
    assert_eq!(dispatch("b", "x"), 1, "the kept 40 lines settle 14");
    // 21 dispatches are past half of the 40: counted again, and no trip
    cascade_check(&|_| vec![later; 21], &root, later);
    assert_eq!(counted() - before, 2);
    // another call counting this tree now: this one asks nothing
    let lock = root.join(".git/cascade-lines.lock");
    let held = karo_os::tool::flock_within(&lock, 10.0).unwrap().unwrap();
    cascade_check(&|_| vec![later; 50], &root, later);
    assert_eq!(counted() - before, 2);
    assert!(!root.join(".git/arbiter-owed.json").exists());
    karo_os::tool::flock_released(&held);
    cascade_check(&|_| vec![later; 50], &root, later);
    let owed = std::fs::read_to_string(root.join(".git/arbiter-owed.json")).unwrap();
    assert!(owed.contains("50 check dispatches over 40 changed lines"));
}

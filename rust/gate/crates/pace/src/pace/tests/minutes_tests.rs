// The figures of where a builder's minutes go.

use serde_json::json;

use super::super::minutes::{
    code_lines, sized, Clock, AT_WORK, BETWEEN, CHECKS_REST, CHECK_RUNS, REFUSED, REVIEW, UNNAMED,
};
use super::{figures, line, World, T0};

// A row of the usage log: the task `id` with `wall` minutes, a review of 2 and 3 between two builders in them, and one that nothing names.
fn row(w: &World, id: &str, wall: f64) {
    let by = json!({"compile": wall - 6.0, "plan review: agents": 1.5, "plan review: commands": 0.5, "idle: between two builders": 3.0});
    w.add("usage/usage.jsonl", &json!({"utc": "2026-12-26T07:50:00Z", "feature": "standalone", "tasks": [id], "turns": 9,
        "parts": [{"type": "builder", "activity": {}}], "minutes": {"wall": wall, "by": by, "unattributed": 1.0}}));
}

// Catches a small task's minutes weighed with a large one's, idle time told as work, and a task of no code held to a size.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn minutes_at_work_are_held_by_the_size_of_the_change() {
    let w = World::new("pace-sizes");
    let code = |n: usize| "let x = 1;\n".repeat(n);
    w.file("rust/gate/low/src/a.rs", &code(4));
    // a test's lines and a document's are no code
    w.file("rust/gate/low/src/tests.rs", &code(90));
    w.file("docs/a.md", &code(90));
    w.commit("S1: small");
    w.file("rust/gate/low/src/b.rs", &code(200));
    w.commit("S2: large");
    w.file("docs/b.md", "words\n");
    w.commit("S3: words");
    row(&w, "S1", 14.0);
    // what it did after its hand-in is added
    w.add("usage/usage.jsonl", &json!({"utc": "2026-12-26T07:55:00Z", "after": "2026-12-26T07:50:00Z", "feature": "standalone", "tasks": ["S1"],
        "turns": 1, "parts": [], "minutes": {"wall": 2.0, "by": {"git": 2.0}, "unattributed": 0.0}}));
    row(&w, "S2", 24.0);
    row(&w, "S3", 9.0);
    let look = w.look(T0);
    let of = |n: usize, name: &str| look["tasks"][n]["figures"][name].clone();
    let sizes: Vec<_> = (0..3).map(|n| look["tasks"][n]["lines"].clone()).collect();
    assert_eq!(sizes, [json!(4), json!(200), json!(0)]);
    let (small, large) = (AT_WORK[0].0, AT_WORK[3].0);
    assert_eq!((of(0, small), of(1, large)), (json!(12.0), json!(20.0)));
    assert!(of(0, large).is_null());
    assert!(AT_WORK
        .iter()
        .all(|(name, _)| of(2, name).is_null() && sized(name)));
    assert_eq!((of(2, REVIEW), of(2, BETWEEN)), (json!(2.0), json!(3.0)));
    assert_eq!(look["past"], json!({small: 1}));
    // 8 of compiling in its own row; the git of the row after is a part too, and the review has its own figure
    let went =
        "a task of that size: compile-min 8.0, files-min 2.0, plan-review-min 2.0, tests-min 0.0";
    assert!(w.page(T0).contains(went), "{}", w.page(T0));
    assert!(line(&look).contains("unnamed-min 0.0"));
    // the mean is over those of the size, not over all three
    let page = w.page(T0);
    assert!(
        page.contains("A task, over those of that size: 12.0 now"),
        "{page}"
    );
}

// Catches a check beside a build counted as time of its own, another task's runs, and a refused hand-in that nothing counts.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_task_s_checks_and_refused_hand_ins_are_counted() {
    let w = World::new("pace-checks");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 9);
    w.finished("standalone", "S2", "2026-12-26T07:50:00Z", 9);
    let own = ("S1", "b2");
    let run = |n: u32| json!({"make": "builder-checks", "run": n});
    w.line(own, "reach-pick", 10, &run(1));
    w.line(
        own,
        "check:process-idents",
        11,
        &json!({"src": "check", "make": "builder-checks", "run": 1}),
    );
    // a check beside the build takes no minute of its own
    w.line(own, "build", 11, &run(1));
    w.line(own, "slot-tell", 20, &run(1));
    w.line(
        own,
        "check:md-size",
        30,
        &json!({"src": "check", "make": "builder-checks", "run": 2}),
    );
    w.line(("S9", "b1"), "format", 31, &run(3));
    for (at, code) in [(32, 2), (34, 2), (36, 0)] {
        w.line(
            own,
            "end",
            at,
            &json!({"src": "hand-in", "make": "builder-done", "code": code}),
        );
    }
    let look = w.look(T0);
    let f = figures(&look);
    let of = [CHECK_RUNS, CHECKS_REST, REFUSED].map(|n| f[n].clone());
    assert_eq!(of, [json!(2.0), json!(2.0), json!(2.0)]);
    let none = &look["tasks"][1]["figures"];
    assert!(none[CHECK_RUNS].is_null() && none[REFUSED].is_null() && none[REVIEW].is_null());
    assert_eq!(look["past"], json!({CHECKS_REST: 1, REFUSED: 1}));
}

// Catches a moved file's lines, or a picture's, that spoil the count.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_moved_file_counts_what_changed_in_it() {
    let w = World::new("pace-moved");
    let text = "let x = 1;\n".repeat(30);
    w.file("src/a.rs", &text);
    w.commit("before");
    std::fs::remove_file(w.place.tree.join("src/a.rs")).unwrap();
    w.file("src/b.rs", &format!("{text}let y = 2;\n"));
    std::fs::write(w.place.tree.join("x.rs"), [0, 1, 0]).unwrap();
    let hash = w.commit("moved");
    let of = code_lines(&w.place.common, &[&hash]).unwrap();
    assert_eq!(of[&hash], 1);
    let none = Clock::of(&json!({"minutes": {"wall": 1.0, "by": {}}})).unwrap();
    assert!(
        none.parts.values().all(|m| m.is_sign_positive()),
        "printed as -0.0"
    );
    // a category that no part names is seen
    let clock = Clock::of(
        &json!({"minutes": {"wall": 5.0, "by": {"arbiter: agents": 2.0, "builders: writing code": 3.0}}}),
    );
    let parts = clock.unwrap().parts;
    assert_eq!((parts[UNNAMED], parts["model-min"]), (2.0, 3.0));
    assert_eq!(code_lines(&w.place.common, &[]).unwrap().len(), 0);
}

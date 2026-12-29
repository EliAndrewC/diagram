// The figures of where a builder's minutes go.

use std::path::Path;

use serde_json::json;

use super::super::minutes::{
    code_lines, sized, Clock, Lines, AT_WORK, BETWEEN, CHECKS_REST, CHECK_RUNS, NO_STEP, REFUSED,
    REVIEW, UNNAMED,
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

// Catches a task that rewrote a slow test held to the minutes of the smallest change, as S2308 was, a small fix that only added its tests taken for
// one, and tests alone held to nothing.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_task_whose_work_was_in_its_tests_is_sized_by_them_too() {
    let w = World::new("pace-in-tests");
    let code = |n: usize| "let x = 1;\n".repeat(n);
    w.file("rust/gate/low/src/memory_tests.rs", &code(44));
    w.commit("before");
    w.file("rust/gate/low/src/a.rs", &code(5));
    w.file(
        "rust/gate/low/src/memory_tests.rs",
        &"let y = 2;\n".repeat(97),
    );
    w.commit("S1: a slow test");
    w.file("rust/gate/low/src/b.rs", &code(5));
    w.file("rust/gate/low/src/b_tests.rs", &code(97));
    w.commit("S2: a fix and its tests");
    w.file("rust/gate/low/src/c_tests.rs", &code(20));
    w.commit("S3: tests alone");
    for id in ["S1", "S2", "S3"] {
        row(&w, id, 60.0);
    }
    let look = w.look(T0);
    let sizes = [0, 1, 2].map(|n| {
        let t = &look["tasks"][n];
        (
            t["lines"].clone(),
            t["test_lines"].clone(),
            t["size"].clone(),
        )
    });
    let of = |a, b, c| (json!(a), json!(b), json!(c));
    assert_eq!(sizes, [of(5, 141, 146), of(5, 97, 5), of(0, 20, 20)]);
    let held = [2, 0, 1].map(|size| AT_WORK[size].0);
    for (n, name) in held.iter().enumerate() {
        assert_eq!(look["tasks"][n]["figures"][name], 56.0, "{name}");
    }
    let page = w.page(T0);
    let has = "5 code lines and 141 of tests, sized by both: the work was in the tests\n";
    assert!(page.contains(has), "{page}");
    assert!(page.contains("5 code lines and 97 of tests\n"), "{page}");
    assert!(line(&look).contains("  sized-by-tests-too 2"));
    let old = json!({"tasks": [{"lines": 5}]});
    assert!(!line(&old).contains("sized-by-tests-too"));
    // as many taken out as code changed is no more
    let even = Lines {
        code: 4,
        tests_added: 9,
        tests_taken: 4,
    };
    assert_eq!((even.size(), Lines::default().in_tests()), (4, false));
}

// Catches a check beside a build counted as time of its own, the gaps between a run's steps left out, another task's runs, and a refused hand-in that nothing counts.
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
    // the compile alone of the crates above is a build too
    w.line(own, "check", 12, &run(1));
    w.line(own, "slot-tell", 20, &run(1));
    w.line(
        own,
        "check:md-size",
        30,
        &json!({"src": "check", "make": "builder-checks", "run": 2}),
    );
    // the two minutes to its next step are the run's as well
    w.line(own, "green-tree", 33, &run(2));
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
    assert_eq!(of, [json!(2.0), json!(5.0), json!(2.0)]);
    let none = &look["tasks"][1]["figures"];
    assert!(none[CHECK_RUNS].is_null() && none[REFUSED].is_null() && none[REVIEW].is_null());
    assert_eq!(look["past"], json!({CHECKS_REST: 1, REFUSED: 1}));
}

// Catches a figure printed as -0.0, and minutes under a category that no part names left unsaid.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn minutes_that_no_part_names_are_seen_and_none_is_below_zero() {
    let none = Clock::of(&json!({"minutes": {"wall": 1.0, "by": {}}})).unwrap();
    assert!(none.parts.values().all(|m| m.is_sign_positive()));
    let clock = Clock::of(
        &json!({"minutes": {"wall": 5.0, "by": {"arbiter: agents": 2.0, "builders: writing code": 3.0,
            "tests": 1.0, "checks: steps": 4.0, "checks: no step recorded": 5.0, "shell reads and file edits": 6.0,
            "wait loops (held open, no work)": 7.0, "own scripts (a builder's, run by bash or timeout)": 8.0}}}),
    );
    let parts = clock.unwrap().parts;
    assert_eq!((parts[UNNAMED], parts["model-min"]), (2.0, 3.0));
    // a check's rest is told apart from its tests
    let of_checks = ["tests-min", "checks-min", NO_STEP].map(|p| parts[p]);
    assert_eq!(of_checks, [1.0, 4.0, 5.0]);
    // a wait and a script of its own are each told beside the reading of files
    let beside = ["files-min", "waits-min", "own-scripts-min"].map(|p| parts[p]);
    assert_eq!(beside, [6.0, 7.0, 8.0]);
    assert_eq!(code_lines(Path::new("/no/such"), &[]).unwrap().len(), 0);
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
    assert_eq!((of[&hash].code, of[&hash].tests()), (1, 0));
}

// Catches a task that only measured held to a size by its saved scripts, and a script that became a tool left out for where it stood.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_scripts_of_a_measurement_are_no_change_of_code() {
    let w = World::new("pace-measured");
    let text = "echo a line of it\n".repeat(30);
    w.file("docs/measurements/tool.sh", &text);
    w.file("scripts/old.sh", &text.replace("line", "word"));
    let measured = w.commit("S1: measured");
    std::fs::remove_file(w.place.tree.join("docs/measurements/tool.sh")).unwrap();
    std::fs::remove_file(w.place.tree.join("scripts/old.sh")).unwrap();
    w.file("scripts/tool.sh", &format!("{text}echo more\n"));
    let old = text.replace("line", "word");
    w.file("scripts/measurements/old.sh", &format!("{old}echo more\n"));
    w.file("scripts/count.py", "print(1)\n");
    let moved = w.commit("S2: one made a tool, one kept with its figures");
    let of = code_lines(&w.place.common, &[&measured, &moved]).unwrap();
    // the old script was code when it was written, and its move to the figures is none
    assert_eq!((of[&measured].code, of[&moved].code), (30, 1));
}

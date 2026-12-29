// What a small change's builds compiled, by why.

use serde_json::{json, Value};

use super::super::minutes::{sized, AT_WORK};
use super::super::small::{ABOVE, BASE, OUTSIDE, OWN, PARTS, TESTS, UNUSED};
use super::{figures, line, unit, World, T0};

fn lib(name: &str, secs: f64) -> Value {
    unit(name, "x", "opt 0", secs, "none")
}

fn tests(name: &str, secs: f64) -> Value {
    let mut u = lib(name, secs);
    u["kind"] = json!(format!("test-lib-{name}"));
    u
}

// S1, which changed `lines` lines of `low`.
fn changed(tag: &str, lines: usize) -> World {
    let w = World::new(tag);
    let text = "let x = 1;\n".repeat(lines);
    w.file("rust/gate/low/src/a.rs", &text);
    w.commit("S1: low");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 9);
    w
}

// A build of S1's at the minute `at`, asked for the crates in `asked`.
fn builds(w: &World, at: u32, asked: &[&str], units: &Value) {
    let more = json!({"crates": asked, "units": units});
    w.line(("S1", "b2"), "build", at, &more);
}

// The seconds of each part, in the order of [`PARTS`].
fn parts(look: &Value) -> Vec<Value> {
    PARTS.iter().map(|p| figures(look)[p].clone()).collect()
}

// Catches a compiled crate laid to the wrong cause, one counted twice or in no part, and a crate that the cache served counted at all.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn each_crate_a_small_change_compiles_is_in_one_part() {
    let w = changed("pace-small", 10);
    // it changed no code and built nothing, so it is in no mean
    w.finished("standalone", "S2", "2026-12-26T07:50:00Z", 9);
    let mut served = lib("karo_text", 64.0);
    served["served"] = json!(true);
    let units = json!([
        tests("karo_low", 1.0),
        lib("karo_low", 2.0),
        lib("karo_top", 4.0),
        lib("karo_guard", 8.0),
        lib("serde", 16.0),
        served
    ]);
    // the tests of `top` stand on `low`, so its library was needed
    builds(&w, 1, &["rust/gate/low", "rust/gate/top"], &units);
    let alone = json!([
        tests("karo_low", 0.0),
        tests("karo_low", 1.0),
        lib("karo_low", 32.0)
    ]);
    builds(&w, 2, &["rust/gate/low"], &alone);
    let look = w.look(T0);
    let of = |k: &str| figures(&look)[k].as_f64().unwrap();
    assert_eq!((of(TESTS), of(OWN), of(ABOVE)), (2.0, 2.0, 0.0));
    // nothing asked for stands on `top`
    assert_eq!((of(BASE), of(OUTSIDE), of(UNUSED)), (8.0, 16.0, 36.0));
    assert!(line(&look).contains("small-own-tests-s 2.0"));
    assert!(PARTS.iter().all(|p| sized(p)));
}

// Catches a library called needless that something in its build links, or that was itself what the build was asked for.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_library_that_is_linked_or_asked_for_is_not_unused() {
    let both = json!([tests("karo_low", 1.0), lib("karo_low", 2.0)]);
    for (n, file) in ["src/main.rs", "src/bin/x.rs", "tests/x.rs"]
        .iter()
        .enumerate()
    {
        let w = changed(&format!("pace-program-{n}"), 1);
        w.file(&format!("rust/gate/low/{file}"), "\n");
        w.commit("a program");
        builds(&w, 1, &["rust/gate/low"], &both);
        assert_eq!(figures(&w.look(T0))[OWN], 2.0, "{file}");
    }
    let w = changed("pace-lib-asked", 1);
    // tests within the source are the crate's own, and link nothing
    w.file("rust/gate/low/src/tests/x.rs", "\n");
    w.commit("a test");
    let asked = ["rust/gate/low"];
    builds(&w, 1, &asked, &json!([lib("karo_low", 2.0)]));
    // a library not asked for is there for what was
    builds(
        &w,
        2,
        &asked,
        &json!([tests("karo_low", 1.0), lib("karo_top", 4.0)]),
    );
    builds(&w, 3, &asked, &both);
    let look = w.look(T0);
    let of = |k: &str| figures(&look)[k].as_f64().unwrap();
    assert_eq!((of(OWN), of(ABOVE), of(UNUSED)), (2.0, 4.0, 2.0));
}

// Catches a larger change's builds told as a small one's, and the page of the small changes without what they compiled.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_larger_change_has_no_such_part_and_the_page_tells_the_small_one_s() {
    let units = json!([tests("karo_low", 30.0), lib("karo_text", 5.0)]);
    let w = changed("pace-not-small", 11);
    builds(&w, 1, &["rust/gate/low"], &units);
    assert!(parts(&w.look(T0)).iter().all(Value::is_null));
    let w = changed("pace-small-page", 1);
    let minutes = json!({"wall": 14.0, "by": {"compile": 14.0}, "unattributed": 0.0});
    w.add(
        "usage/usage.jsonl",
        &json!({"utc": "2026-12-26T07:51:00Z", "feature": "standalone", "tasks": ["S1"], "turns": 9,
        "parts": [{"type": "builder", "activity": {}}], "minutes": minutes}),
    );
    builds(&w, 1, &["rust/gate/low"], &units);
    assert_eq!(w.look(T0)["past"][AT_WORK[0].0], 1);
    let page = w.page(T0);
    let has = "What their builds compiled, seconds a task of the 1 that built: small-own-tests-s 30.0, small-base-s 5.0, ";
    assert!(page.contains(has), "{page}");
}

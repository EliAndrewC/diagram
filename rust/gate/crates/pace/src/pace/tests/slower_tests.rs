// The crates whose tests grew slow, over the logs that promotion's runs leave.

use serde_json::{json, Value};

use super::super::{line, mends, slower};
use super::{time, World};

// Leaves the log of a promotion written at `utc`, with these lines.
pub(super) fn attempt(w: &World, name: &str, utc: &str, lines: &[String]) {
    let path = format!(".git/karo-lane/attempts/{name}.log");
    w.file(&path, &(lines.join("\n") + "\n"));
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(time(utc));
    let file = w.place.tree.join(path);
    let file = std::fs::File::options().append(true).open(file).unwrap();
    file.set_modified(at).unwrap();
}

pub(super) fn tested(name: &str, secs: f64) -> String {
    format!("rust-checks: test on rust/{name}: test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in {secs:.2}s")
}

// Ten runs in the week before 2026-12-20: `reviews` at 9 s, `lane` at 40 s, and four small crates; `young`, at 9 s, has nine.
fn week(w: &World) {
    let mut lines = vec![tested("reviews", 9.0), tested("lane", 40.0)];
    lines.extend(["a", "b", "c", "d"].map(|c| tested(c, 2.0)));
    for n in 10..20 {
        if n == 11 {
            lines.push(tested("young", 9.0));
        }
        attempt(
            w,
            &format!("check-{n}"),
            &format!("2026-12-19T{n}:00:00Z"),
            &lines,
        );
    }
}

const SLOW: &str =
    "rust-checks: SLOW: its slowest tests: wait_reply::tests::a_resumed_agent 160.100 s";

// Catches the fault of 2026-12-12: a crate's tests gone from 9 s to 487 s, which no figure said. A part of a crate's tests, a red run and a run
// over a week old count for nothing, and a line of slowest tests goes to no other crate than its own.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_crate_whose_tests_grew_slow_is_named_with_its_slowest_tests() {
    let w = World::new("pace-slower");
    w.says("");
    week(&w);
    let old = [tested("reviews", 900.0), tested("lane", 900.0)];
    for n in 0..20 {
        attempt(&w, &format!("check-0{n}"), "2026-12-12T07:00:00Z", &old);
    }
    let part = tested("lane", 900.0).replace(" 0 filtered", " 7 filtered");
    let red = tested("lane", 900.0).replace("ok.", "FAILED.");
    let lines = [
        tested("reviews", 487.0),
        SLOW.to_owned(),
        tested("lane", 41.0),
        part,
        SLOW.replace("wait_reply", "other"),
        red,
        tested("new", 300.0),
    ];
    attempt(&w, "check-90", "2026-12-20T07:00:00Z", &lines);
    let look = w.look("2026-12-20T08:00:00Z");
    assert_eq!(look["past"], json!({slower::NAME: 0}));
    assert!(line(&look).contains("crates-tests-slower 1.0 (past its limit)"));
    let page = w.page("2026-12-20T08:00:00Z");
    for has in [
        "- rust/reviews: 487.0 s, the fastest of 1 runs; 9.0 s at the median of its week. SLOWER; its slowest tests: wait_reply::tests::a_resumed_agent 160.100 s\n",
        "- rust/lane: 41.0 s, the fastest of 1 runs; 40.0 s at the median of its week\n",
        "A look: 1.0 now",
    ] {
        assert!(page.contains(has), "{page}");
    }
    // a crate with no week behind it is judged by nothing
    assert!(!page.contains("rust/new"));
    let row = json!({"mends": {"S1": {"figure": slower::NAME, "before": 1.0, "after": 1.0}}});
    assert!(mends::said(&row, "S1").contains("1.0 a look up to its landing"));
}

// Catches a busy machine taken for a slow crate, one slow run among quick ones, a small crate's doubling, and one with too few
// runs in its week to judge by.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_busy_machine_and_one_slow_run_name_no_crate() {
    let w = World::new("pace-slower-load");
    week(&w);
    let read = |times: &[(&str, f64)], more: &[(&str, f64)]| {
        let lines = |of: &[(&str, f64)]| of.iter().map(|(c, s)| tested(c, *s)).collect::<Vec<_>>();
        attempt(&w, "check-90", "2026-12-20T06:00:00Z", &lines(times));
        attempt(&w, "check-91", "2026-12-20T07:00:00Z", &lines(more));
        let hours = (time("2026-12-20T04:00:00Z"), time("2026-12-20T08:00:00Z"));
        slower::read(&w.place.common, hours)
    };
    // all of them three times as slow
    let busy = [
        ("lane", 120.0),
        ("a", 6.0),
        ("b", 6.0),
        ("c", 6.0),
        ("d", 6.0),
    ];
    let seen = read(&busy, &[]);
    assert_eq!((&seen["slower"], &seen["load"]), (&json!(0), &json!(3.0)));
    // too few crates to tell the machine's load by, and it is the crate's
    let seen = read(&busy[..1], &[]);
    assert_eq!((&seen["slower"], &seen["load"]), (&json!(1), &json!(1.0)));
    let unnamed = slower::page(&seen);
    assert!(unnamed.contains("SLOWER; its tests by time: make test-times CRATE=rust/lane"));
    assert_eq!(read(&busy[..1], &[("lane", 41.0)])["slower"], 0);
    assert_eq!(read(&[("a", 30.0)], &[])["slower"], 0);
    assert_eq!(read(&[("young", 900.0)], &[])["slower"], 0);
    assert_eq!(read(&[], &[]), Value::Null);
}

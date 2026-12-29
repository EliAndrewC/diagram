// How long promotion stood, what its snapshots were red in, and what was filed in place of a red.

use serde_json::{json, Value};

use super::super::{git, stood};
use super::{line, World};

// The world on a branch `staging`, where its first commit is.
fn staging(tag: &str) -> (World, String) {
    let w = World::new(tag);
    git(&w.place.tree, &["checkout", "-q", "-b", "staging"]).unwrap();
    let base = w.tip();
    (w, base)
}

fn at(clock: &str) -> String {
    format!("2026-12-26T{clock}:00Z")
}

// The stretches of the look `row`, each as its start, its end, its minutes and the changes waiting.
fn stretches(row: &Value) -> Vec<(String, String, f64, u64)> {
    let all = row["promotion"]["stood"]["stretches"].as_array().unwrap();
    let clock = |v: &Value| v.as_str().unwrap()[11..16].to_owned();
    let one = |s: &Value| {
        let (min, waiting) = (s["min"].as_f64().unwrap(), s["waiting"].as_u64().unwrap());
        (clock(&s["from"]), clock(&s["to"]), min, waiting)
    };
    all.iter().map(one).collect()
}

fn stretch(from: &str, to: &str, min: f64, waiting: u64) -> (String, String, f64, u64) {
    (from.to_owned(), to.to_owned(), min, waiting)
}

// Catches a quiet hour with nothing waiting counted as a stop, a stop told as over by a move that carried a filing alone, one begun at the last
// move though the change landed later, and one that still goes on left out.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_stop_runs_from_the_later_of_the_last_move_and_the_oldest_wait() {
    let (w, base) = staging("pace-stood");
    let one = w.lands("rust/a.rs", "S1: a", &at("00:50"));
    w.moves(&at("01:00"), &base, &one);
    // nothing waits until 03:00; a filing goes over at 03:30 and the change at 04:30
    let filing = w.lands("specs/open/S9.md", "S9 filed", &at("02:00"));
    w.moves(&at("03:30"), &one, &filing);
    let two = w.lands("rust/b.rs", "S2: b", &at("03:00"));
    w.lands("rust/c.rs", "S3: c", &at("04:00"));
    w.moves(&at("04:30"), &filing, &two);
    // S3 waited beside it, and the look comes before it is carried
    let look = w.look(&at("06:00"));
    assert_eq!(
        stretches(&look),
        [
            stretch("03:00", "04:30", 90.0, 2),
            stretch("04:30", "06:00", 90.0, 1)
        ]
    );
    let said = line(&look);
    let has =
        "in the day before: promotion-stood-over-an-hour 2 (90 min, 90 min)  snapshots-red 0 of 0";
    assert!(said.contains(has), "{said}");
    let page = stood::part(&look);
    let has = "- `develop` took no code from 2026-12-26T03:00:00Z to 2026-12-26T04:30:00Z, 90 min, with 2 changes waiting at the end";
    assert!(page.contains(has), "{page}");
}

// Catches a mend that `make develop-fix` put onto `develop` not ending a stop, and a part of a red snapshot counted as the whole: its changes as
// carried though they still wait, in the stops and in the minutes a change waits.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_mend_put_on_develop_ends_a_stop_and_a_part_carries_only_itself() {
    let (w, base) = staging("pace-stood-part");
    let one = w.lands("rust/a.rs", "S1: a", &at("01:00"));
    let two = w.lands("rust/b.rs", "S2: b", &at("01:00"));
    w.lane(&at("02:30"), "develop-fix", &json!({"change": "x"}));
    let part = json!({"from": base, "snapshot": two, "to": "merged", "ran": one, "prefix": 1});
    w.lane(&at("03:00"), "moved", &part);
    w.moves(&at("04:10"), &one, &two);
    let look = w.look(&at("04:30"));
    assert_eq!(
        stretches(&look),
        [
            stretch("01:00", "02:30", 90.0, 2),
            stretch("03:00", "04:10", 70.0, 1)
        ]
    );
    let p = &look["promotion"];
    assert_eq!(p["changes"], 2);
    assert_eq!(p[super::TO_DEVELOP], 155.0);
}

// Catches a part whose last commit is not on `staging`, or whose line names no commit it ran at, passed over as no move, and a move carried a second time
// by an older snapshot taken for news.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_move_that_staging_does_not_show_still_took_code() {
    let (w, base) = staging("pace-stood-lost");
    let one = w.lands("rust/a.rs", "S1: a", &at("01:00"));
    let two = w.lands("rust/b.rs", "S2: b", &at("01:00"));
    let part = json!({"from": base, "snapshot": two, "to": "merged", "prefix": 1});
    w.lane(&at("01:50"), "moved", &part);
    w.moves(&at("02:40"), &base, &two);
    w.moves(&at("02:45"), &base, &one);
    let look = w.look(&at("03:00"));
    assert!(stretches(&look).is_empty(), "{look}");
    // two days with no move: what landed since the last one has waited since it landed
    w.lands("rust/c.rs", "S3: c", &at("03:30"));
    let look = w.look("2026-12-30T00:00:00Z");
    assert_eq!(stretches(&look), [stretch("03:30", "00:00", 5550.0, 1)]);
}

// Catches a red told by its check alone, where one check is red for a test, a build or a rule; the runs of a search counted as snapshots; one run again
// after a stop counted twice; and a run of the day before last counted in.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_red_snapshots_are_told_by_what_was_wrong() {
    let (w, _) = staging("pace-stood-red");
    let runs = |clock: &str, id: &str, code: i32, red: &[&str], output: &str| {
        let log = w.place.common.join(format!("karo-lane/{id}.log"));
        if !output.is_empty() {
            std::fs::write(&log, output).unwrap();
        }
        let v = json!({"id": id, "code": code, "red": red, "attempt": log});
        w.lane(clock, "run", &v);
    };
    runs("2026-12-24T01:00:00Z", "check-0", 2, &["rust-changed"], "x");
    let failed = "error: could not compile `x`\ntest result: FAILED. 0 passed; 1 failed\n";
    runs(&at("01:00"), "check-1", 2, &["rust-changed"], failed);
    runs(&at("01:01"), "check-2", 2, &["hooks-changed"], "a suite");
    let unbuilt = "error: could not compile `x`\n";
    runs(&at("01:02"), "check-3", 2, &["rust-changed"], unbuilt);
    let held = "== taken-ids ==\nS1\n";
    runs(&at("01:03"), "check-4", 1, &["taken-ids"], held);
    let list = "8 tests of `x` start the real git, 7 may\n";
    runs(&at("01:04"), "check-5", 2, &["rust-changed"], list);
    runs(&at("01:05"), "check-6", 2, &["builder-steps"], "");
    runs(&at("01:06"), "check-7", 2, &["rust-changed"], failed);
    runs(&at("01:07"), "check-7", 0, &[], "");
    let part = json!({"id": "check-1", "code": 2, "red": ["rust-changed"], "prefix": "abc"});
    w.lane(&at("01:08"), "run", &part);
    let look = w.look(&at("04:00"));
    let said = line(&look);
    let has = "snapshots-red 6 of 7 (a failed test 2, a crate not built 1, a hold of the runner's own 1, a rule's red, no test failed 1, its output is gone 1)";
    assert!(said.contains(has), "{said}");
    let page = stood::part(&look);
    assert!(page.contains("- 6 of 7 whole snapshots red (a failed test 2"));
}

// Catches a task filed for a rule's finding that is open a day later told as new, one closed or young told as old, and a look without these
// figures, or of a day with none, given a part on the page.
// Asserts RED_CHARGED_TO_ITS_CAUSE.no_test_red_filed.
#[test]
fn what_was_filed_in_place_of_a_red_is_counted_and_told_when_it_stands() {
    let (w, _) = staging("pace-stood-filed");
    let task = |path: &str, mark: &str, utc: &str| {
        w.lands(path, &format!("\nwatch: {mark} brief\ntype: Lane"), utc);
    };
    let day = "2026-12-24T01:00:00Z";
    task("specs/open/standalone-tasks/S1.md", "builders-step", day);
    task("specs/closed/standalone-tasks/S2.md", "builders-step", day);
    task("specs/open/standalone-tasks/S3.md", "git-tests", day);
    let new = at("01:00");
    task("specs/open/standalone-tasks/S4.md", "builders-step", &new);
    w.lane(&new, "owed", &json!({"shut_in": true}));
    w.lane(&new, "owed", &json!({"shut_in": false}));
    let look = w.look(&at("04:00"));
    let said = line(&look);
    let has = "steps-filed-or-reds-told 4 (3 tasks for builders' steps, 1 reds told with their command; beside them 1 tasks for tests on the real git)  steps-filed-open-a-day 1";
    assert!(said.contains(has), "{said}");
    assert_eq!(stood::part(&look), "");
    assert_eq!(stood::line(&json!({"promotion": null})), None);
}

// Catches a stop that a change was to end counted against it, since the change's own landing ended it; a look at that change that finds no number
// before a kept look has one; and a word that is no time, or a log that is gone, read as no stop at all.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_stops_since_a_change_landed_leave_out_the_one_it_ended() {
    let (w, base) = staging("pace-stood-since");
    let one = w.lands("rust/a.rs", "S1: a", &at("01:00"));
    w.moves(&at("03:00"), &base, &one);
    let asked = |clock: &str| {
        let since = super::time(&at(clock));
        stood::since(&w.place.common, since, super::time(&at("05:00"))).unwrap()
    };
    let has = "since 2026-12-26T02:59:00Z: promotion-stood-over-an-hour 1 (120 min)  snapshots-red 0 of 0";
    assert!(asked("02:59").starts_with(has));
    assert!(asked("03:00").contains("promotion-stood-over-an-hour 0  "));
    let (said, code) = w.cli(&["report", "2026-12-26T03:00:00Z"]);
    assert!(code == 0 && said.contains("an-hour 0"), "{said}");
    assert_eq!(w.cli(&["report", "noon"]).1, 1);
    assert_eq!(w.cli(&["report", ""]).1, 0);
    std::fs::remove_file(w.place.common.join("karo-lane/lane.jsonl")).unwrap();
    assert!(stood::since(&w.place.common, 0.0, 1.0).is_err());
}

// Would catch a repair staying open while each builder briefed on it is ended, and its end read as handed in, by a report of the
// same name that another builder wrote before it began. A report older than its builder's start is none of its own: it neither
// ends the builder ([`outlived`]) nor answers its end ([`ended`]). And a repair's builder that ends with its entry still open
// handed nothing in: at the second such end the line wakes the session, naming the repair.

use std::path::Path;

use karo_lane::lane_wake::take_unread_split;
use serde_json::json;

use super::super::{ended, outlived, DISPATCHED, ENDED};
use super::{lingering, moves_named, repo};
use crate::dispatch::builder::FIELD;
use crate::dispatch::stand;
use crate::{log, moves};

const NAME: &str = "486 T12 (repair r526)";

// r526's open entry under `common`.
fn open_entry(common: &Path) {
    let dir = common.join("karo-lane");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("repairs.jsonl"),
        "{\"utc\":\"2026-12-15T03:04:45Z\",\"repair\":\"r526\",\"feature\":\"486-one-writer-one-home\",\"tasks\":[\"T12\"],\"kind\":\"fix\",\"ejected\":[],\"batch\":\"lane-484\",\"why\":\"red\",\"units\":[],\"attempt\":\"/l/lane-484-2.log\"}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("lane.jsonl"),
        "{\"utc\":\"2026-12-15T03:04:45Z\",\"event\":\"eject\",\"batch\":\"lane-484\",\"change\":\"ac2bf52ba05901bea1e8ca01446b1e78a0a52674\",\"repair\":\"r526\",\"why\":\"red\"}\n",
    )
    .unwrap();
}

// A report saying `handed in, nothing owed` at `path`, written now.
fn quiet_report(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        path,
        "STATE: 486 T12; handed in: x\nFOR THE SESSION: nothing owed\n",
    )
    .unwrap();
}

// A dispatch of `name` at `utc`, its builder `pid` with marker `mark`, output `out` and report `report`.
fn dispatched(
    common: &Path,
    utc: &str,
    (name, pid, mark): (&str, u32, &str),
    out: &str,
    report: &Path,
) {
    let mv = json!({"move": DISPATCHED, "task": name, "run": "u", "pid": pid, "agent_log": out, FIELD: "/pool/b3", "marker": mark, "report": report.to_string_lossy()});
    log::append(common, utc, moves::MOVE, &mv).unwrap();
}

#[test]
fn a_report_written_before_its_builder_started_is_none_of_its_own() {
    let (t, common) = repo("t543-stale");
    let report = common.join("karo-reports/486-T12.md");
    quiet_report(&report);
    // started after the report was written (a later clock than any test's now)
    let start = "2099-01-01T00:00:00Z";
    let late = "2099-01-01T01:00:00Z";
    let c = lingering("run-486-r526");
    let out = t.path().join("1.log");
    dispatched(
        &common,
        start,
        (NAME, c, "run-486-r526"),
        &out.to_string_lossy(),
        &report,
    );
    // at work: its stale report reaps nothing
    let made = outlived(
        &common,
        late,
        &crate::dispatch::proc(),
        crate::dispatch::reap::REAP_S,
    );
    assert!(made.is_empty(), "{made:?}");
    let pid = u64::from(c);
    stand::end(c);
    assert!(!karo_lane_facts::agent::lives(
        &crate::dispatch::proc(),
        pid,
        "run-486-r526"
    ));
    // its end: read as no report of its own, and it wakes
    let ends = ended(
        &common,
        &crate::dispatch::tests::no_env,
        late,
        &crate::dispatch::proc(),
    );
    assert_eq!(ends.len(), 2, "{ends:?}");
    let line = ends[0]["line"].as_str().unwrap();
    assert!(line.contains("ended - its report predates its start"));
    assert_eq!(ends[0]["info"], serde_json::Value::Null);
}

#[test]
fn a_repair_s_second_end_with_its_entry_still_open_wakes_the_session_naming_it() {
    let (t, common) = repo("t543-empty");
    let proc = t.path().join("proc");
    open_entry(&common);
    let report = common.join("karo-reports/486-T12-r526.md");
    let end = |n: u32, at: &str| {
        quiet_report(&report);
        dispatched(
            &common,
            "2026-12-15T03:00:00Z",
            (NAME, 4000 + n, "run-486-r526"),
            &format!("/a/{n}.log"),
            &report,
        );
        ended(&common, &crate::dispatch::tests::no_env, at, &proc)
    };
    // the first: said, the repair named open, and info
    let first = end(1, "2026-12-15T03:20:00Z");
    let line = first[0]["line"].as_str().unwrap();
    assert!(line.contains("its repair r526 is still open"), "{line}");
    assert_eq!(first[0]["info"], true);
    assert_eq!(first[1]["empty"], "r526");
    let _ = take_unread_split(&common);
    // the second: a stall line that wakes
    let second = end(2, "2026-12-15T03:36:00Z");
    let line = second[0]["line"].as_str().unwrap();
    assert!(
        line.starts_with("lane: STALLED - the runner's builders of 486 T12 (repair r526) ended 2 times with repair r526 still open")
    );
    assert!(line.contains("make repair-moot R=r526"), "{line}");
    let woke: Vec<String> = take_unread_split(&common)
        .into_iter()
        .filter(|(_, info)| !info)
        .map(|(l, _)| l)
        .collect();
    assert_eq!(woke.len(), 1, "{woke:?}");
    assert_eq!(moves_named(&common, ENDED).len(), 2);
}

#[test]
fn a_repair_closed_by_its_hand_in_ends_as_any_quiet_end() {
    let (t, common) = repo("t543-closed");
    let proc = t.path().join("proc");
    let report = common.join("karo-reports/486-T12-r526.md");
    quiet_report(&report);
    dispatched(
        &common,
        "2026-12-15T03:00:00Z",
        (NAME, 4001, "run-486-r526"),
        "/a/1.log",
        &report,
    );
    let made = ended(
        &common,
        &crate::dispatch::tests::no_env,
        "2026-12-15T03:20:00Z",
        &proc,
    );
    let line = made[0]["line"].as_str().unwrap();
    assert!(line.contains("handed in, nothing owed"), "{line}");
    assert!(!line.contains("still open"), "{line}");
    assert_eq!(made[1]["empty"], serde_json::Value::Null);
}

// A repair's light builder that gives it back is no empty end, however often: its task is a Rust builder's, and no one is woken. Its
// other steps are not the runner's to take while the repair stands open.
#[test]
fn a_repair_given_back_by_its_light_builder_is_no_empty_end() {
    let (t, common) = repo("s1785-repair");
    open_entry(&common);
    let report = common.join("karo-reports/486-T12-r526.md");
    std::fs::create_dir_all(report.parent().unwrap()).unwrap();
    let step = "RUNNER: a Rust builder takes it";
    let tick = "RUNNER: make tick F=486 T=T12 NOTE=\"a\"";
    let end = |out: &str, tree: &str, asks: &str| {
        std::fs::write(
            &report,
            format!("STATE: 486 T12; stopped before building: code\nFOR THE SESSION: {asks}\n"),
        )
        .unwrap();
        let mv = json!({"move": DISPATCHED, "task": NAME, "run": "u", "pid": 4001, "agent_log": out, FIELD: tree, "marker": "run-486-r526", "report": report});
        log::append(&common, "2026-12-15T03:10:00Z", moves::MOVE, &mv).unwrap();
        let env = crate::dispatch::tests::no_env;
        ended(
            &common,
            &env,
            "2026-12-15T03:20:00Z",
            &t.path().join("proc"),
        )
    };
    let made = end("/a/1.log", "/pool/light3", step);
    let line = made[0]["line"].as_str().unwrap();
    assert!(
        line.contains("gave it to a Rust builder, nothing owed"),
        "{line}"
    );
    assert_eq!(
        (&made[0]["info"], &made[1]["empty"]),
        (&json!(true), &json!(null))
    );
    let made = end("/a/2.log", "/pool/b3", tick);
    let line = made[0]["line"].as_str().unwrap();
    assert!(line.contains(tick) && !line.contains("could not"), "{line}");
    assert_eq!(made[1]["empty"], "r526");
    let pool = std::fs::read_to_string(common.join(karo_text::names::POOL_LOG)).unwrap();
    assert!(pool.contains("[\"T12\"]"), "{pool}");
}

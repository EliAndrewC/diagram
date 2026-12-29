// A builder's word by `make desk` goes from its file to a helper that the runner's program starts, and from the helper's report to the line
// that wakes the session, once.

use std::time::{Duration, Instant};

use karo_gate_core::record::repo::utc_now;
use karo_gate_lane_watch::watchdog::desk::{live, step, told, Desk};
use karo_gate_lane_watch::watchdog::find::Finding;
use karo_gate_lane_watch::watchdog::idle::IDLE;
use karo_lane::tiers::{set, By, RUN_DISPATCH};

use super::World;
use crate::dispatch::PROGRAM;

// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn a_word_to_the_session_is_answered_by_a_helper_whose_urgent_news_alone_wakes_it() {
    let w = World::new("flow-desk");
    let now = utc_now();
    let by = By {
        why: "the flow of S1844",
        who: "test",
        utc: &now,
    };
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    let stub = w.root.join("stub");
    karo_gate_core::write_executable(
        &stub,
        "#!/bin/sh\necho 'Noted.'\necho 'GM: the page is up'\necho 'GM NOW: it is live'\n",
    );
    let env = |k: &str| match k {
        PROGRAM => Some(stub.to_string_lossy().into_owned()),
        "ASK" => Some("S5: tell the GM it is live".to_owned()),
        _ => None,
    };
    let exe = std::path::Path::new("/no/such/karo-gate");
    let laid = crate::lane::cli(&["desk".to_owned()], &w.coordinator, exe, &env);
    assert_eq!(laid.code, 0, "{}", laid.stderr);
    let d = Desk {
        common: &w.common,
        proc: std::path::Path::new("/proc"),
        start: &|agent, prompt| live(&w.common, &env, agent, prompt),
    };
    let until = Instant::now() + Duration::from_secs(20);
    let mut woke = Vec::new();
    while woke.is_empty() && Instant::now() < until {
        woke = step(&d, karo_gate_lane_base::hold::now(), Vec::new()).unwrap();
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(woke.len(), 1);
    assert_eq!(woke[0].line, "watchdog: news for the GM: it is live");
    // and it stands on the owed list, which no wake that is let go takes it from
    let owed = std::fs::read_to_string(w.common.join(karo_lane::owed_due::FILE)).unwrap();
    assert!(owed.contains(r#""state":"open""#) && owed.contains(r#""gm":"it is live""#));
    // what stops no work stands there too, and woke nobody
    assert!(owed.contains(r#""gm":"the page is up""#));
    told(&w.common);
    let after = step(&d, karo_gate_lane_base::hold::now(), Vec::new()).unwrap();
    assert!(after.is_empty());
}

// Promotion idle for minutes alone starts no helper of the runner's, and idle still past them starts one.
// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
#[test]
fn promotion_idle_starts_a_helper_only_once_it_stands_still() {
    let w = World::new("flow-desk-idle");
    let started = std::cell::Cell::new(0);
    let d = Desk {
        common: &w.common,
        proc: std::path::Path::new("/proc"),
        start: &|_, _| {
            started.set(started.get() + 1);
            Err("the test starts none".to_owned())
        },
    };
    let now = karo_gate_lane_base::hold::now();
    // the first stretch ends within a minute, the second stands
    for (at, since, starts) in [
        (0.0, "A", 0),
        (240.0, "B", 0),
        (300.0, "B", 0),
        (541.0, "B", 1),
    ] {
        let idle = Finding {
            kind: IDLE,
            line: format!("idle since {since}"),
            evidence: serde_json::json!({"key": format!("{since}#0")}),
        };
        let woke = step(&d, now + at, vec![idle]).unwrap();
        assert_eq!((started.get(), woke.len()), (starts, starts));
    }
}

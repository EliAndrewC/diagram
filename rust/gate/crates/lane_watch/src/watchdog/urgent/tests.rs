// The wake for an urgent question, by the list and the watchdog's log.

use karo_os::iso::epoch;
use karo_os::tempdir::TempDir;
use karo_records::gm_questions::{self as list, Level, New};
use serde_json::json;

use super::{Finding, KIND};

// [`super::found`] on the lines `log`, whatever time it asks them from.
fn found(
    common: &std::path::Path,
    env: &dyn Fn(&str) -> Option<String>,
    log: &[serde_json::Value],
    now: f64,
) -> Option<Finding> {
    super::found(common, env, &|_| log.to_vec(), now)
}

const ASKED: &str = "2026-12-25T12:00:00Z";

// Asserts GM_REVIEW_AFTER_LANDING.said_until_answered.
//
// Catches an urgent question left unsaid while the GM is about, one said at every check, and a wake while he is away.
#[test]
fn an_urgent_question_an_hour_unsaid_wakes_the_session_once_an_hour_while_he_is_about() {
    let t = TempDir::new("lane-watchdog-urgent");
    let common = t.path();
    let ask = |level| {
        let q = New {
            question: "Stop the run that spends tokens?",
            source: "a stall",
            level,
            about: "S1",
            waits: "",
        };
        list::ask(common, &q, ASKED).unwrap()
    };
    let urgent = ask(Level::Urgent);
    ask(Level::Normal);
    let none = |_: &str| None;
    let at = |m: f64| epoch(ASKED) + m * 60.0;
    // the prompt hook has recorded nothing of his
    assert_eq!(found(common, &none, &[], at(61.0)), None);
    let state = json!({(list::GM_AT): ASKED}).to_string();
    std::fs::write(common.join("escalation-state.json"), state).unwrap();
    assert_eq!(found(common, &none, &[], at(59.0)), None);
    let said = found(common, &none, &[], at(61.0)).unwrap();
    assert_eq!(said.kind, KIND);
    assert_eq!(said.evidence, json!({"questions": [urgent]}));
    assert!(
        said.line.contains("Q1 (urgent): Stop the run"),
        "{}",
        said.line
    );
    assert!(!said.line.contains("Q2"), "{}", said.line);
    // a wake named it: it waits an hour, and a wake about something else is no naming
    let wake = json!({"event": "wake", "t": at(61.0), "found": [{"kind": KIND, "evidence": said.evidence}]});
    let other =
        json!({"event": "wake", "t": at(61.0), "found": [{"kind": "disk", "evidence": {}}]});
    assert_eq!(found(common, &none, &[wake.clone()], at(100.0)), None);
    assert!(found(common, &none, &[other], at(100.0)).is_some());
    assert!(found(common, &none, &[wake], at(122.0)).is_some());
    // he has been away for as long as a return takes; the knob says how long that is
    assert_eq!(found(common, &none, &[], at(181.0)), None);
    let longer = |k: &str| (k == "KARO_GM_BACK_S").then(|| "36000".to_owned());
    assert!(found(common, &longer, &[], at(181.0)).is_some());
    list::close(common, &urgent, "answered", &[], ASKED).unwrap();
    assert_eq!(found(common, &none, &[], at(61.0)), None);
}

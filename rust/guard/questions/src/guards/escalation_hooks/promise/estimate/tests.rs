// The hour-range Stop rule, on an estimate a session gave and the shapes beside it.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{estimate, rule};
use karo_hooks::protocol::Event;
use karo_os::session::Session;

fn world(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-estimate-{tag}"));
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let held = d.canonicalize().unwrap();
    d.hold(held)
}

fn stop(d: &Path, last: &str) -> Option<String> {
    let event = Event {
        name: "Stop".to_owned(),
        input: json!({"session_id": "t", "last_assistant_message": last}),
    };
    let session = Session::from_input(&event.input);
    rule(&[], &super::super::read(&[]), &event, &session, d)
}

// An hour range on a line of work left is an estimate; one of time spent, or with no work left named, is none.
// Asserts ESTIMATE_LISTS_WHAT_REMAINS.time_left_only.
#[test]
fn what_an_estimate_is() {
    for s in [
        "463 is about 6 to 12 hours from done.",
        "Roughly 6-12h of work remaining.",
        "Between 4 and 8 hours left.",
        "1.5 - 3 hrs to go on step 9.",
    ] {
        assert!(estimate(s), "{s}");
    }
    for s in [
        "The gate took 2 to 3 hours until it finished.",
        "Each landing runs 1 to 2 hours.",
        "Step 11 is left; no figure.",
    ] {
        assert!(!estimate(s), "{s}");
    }
}

// With no list of what remains the Stop is held, its line quoted, the unfiled steps and the escape named.
// Asserts ESTIMATE_LISTS_WHAT_REMAINS.hour_range_held.
// Asserts ESTIMATE_LISTS_WHAT_REMAINS.remaining_pieces_listed.
#[test]
fn an_unlisted_estimate_is_held() {
    let d = world("held");
    for last in [
        "463 is about 6 to 12 hours from done.",
        "463 is about 6 to 12 hours from done.\n- one piece",
        "Landed today:\n- T1\n- T2\n\n463 is about 6 to 12 hours from done.",
        "463 is about 6 to 12 hours from done.\n\nSteps landed today:\n- T1\n- T2",
    ] {
        let got = stop(&d, last).unwrap();
        let head = got.starts_with("AN HOUR RANGE, NO LIST OF WHAT REMAINS:");
        assert!(head, "{got}");
        let quoted = got.contains("  463 is about 6 to 12 hours from done.");
        assert!(quoted, "{got}");
        let unfiled = got.contains("no task box covers") && got.contains("placeholder task");
        assert!(unfiled, "{got}");
        let form = "ESTIMATE_OK: <reason: 2+ words, 8+ characters>";
        assert!(got.contains(form), "{got}");
    }
}

// A list of two or more under the estimate, or under a lead-in naming what remains, passes; so do no estimate, quoted or
// fenced words and the escape with a reason.
// Asserts ESTIMATE_LISTS_WHAT_REMAINS.remaining_pieces_listed.
// Asserts ESTIMATE_LISTS_WHAT_REMAINS.hour_range_held.
#[test]
fn what_passes() {
    let d = world("passes");
    for last in [
        "Roughly 6-12 hours of work remaining:\n- step 9's last unit\n- step 11, ~68 units",
        "463 is 6 to 12 hours from done.\n\nWhat remains:\n1. step 9\n2. step 11",
        "463 is 6 to 12 hours from done.\n\nThe remaining pieces:\n- step 9\n- step 11",
        "463 is 6 to 12 hours from done.\n\nSteps left:\n- step 9\n- step 11",
        "Nothing estimated.",
        "The GM asked: \"is it 6 to 12 hours from done\"",
        "> 6 to 12 hours left",
        "```\n6 to 12 hours left\n```",
        "6 to 12 hours left.\nESTIMATE_OK: the GM asked for the range alone",
    ] {
        assert_eq!(stop(&d, last), None, "{last}");
    }
}

// The escape with no reason is held.
// Asserts ESTIMATE_LISTS_WHAT_REMAINS.hour_range_held.
#[test]
fn a_bare_escape_is_held() {
    let d = world("bare");
    let got = stop(&d, "6 to 12 hours left.\nESTIMATE_OK:").unwrap();
    assert!(got.starts_with("ESTIMATE_OK WITH NO REASON"), "{got}");
}

// Each branch of each pattern still matches through its word check.
#[test]
fn each_branch_of_an_estimate_passes_its_word_check() {
    use crate::guards::escalation_hooks::builds::matched;
    matched(
        &super::RANGE,
        &[
            "6 to 12 hours",
            "6-12h",
            "1.5 - 3 hrs",
            "between 6 and 12 more hours",
            "6 to 12 more  H",
            "2 to 3 hr",
        ],
    );
    matched(
        &super::LEFT,
        &[
            "left",
            "remaining",
            "remains",
            "until",
            "done",
            "to go",
            "finished",
            "complete",
            "completion",
            "rest of",
            "outstanding",
        ],
    );
    matched(
        &super::SPENT,
        &["took", "spent", "lasted", "ran for", "waited"],
    );
    matched(
        &super::REMAINS,
        &[
            "left",
            "remaining",
            "to go",
            "to do",
            "outstanding",
            "still open",
            "not yet",
        ],
    );
}

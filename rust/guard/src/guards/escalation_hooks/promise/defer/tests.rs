//! The deferred-defect Stop rule (461 T229), on the words of 2026-11-30 and on fixture trees.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{deferred, rule};
use crate::protocol::Event;
use crate::shared::session::Session;

fn world(tag: &str) -> crate::shared::tempdir::Held<PathBuf> {
    crate::shared::log::quiet();
    let d = crate::shared::tempdir::TempDir::new(&format!("guard-defer-{tag}"));
    std::fs::create_dir_all(d.join(".git")).unwrap();
    for (dir, tasks) in [
        ("specs/461-landing-lane", "- [ ] T58 a lane bug\n- [ ] T90 [blocking] the lane is down\n- [x] T91 done\n- [ ] T95 briefed\n"),
        ("specs/464-tiers", "- [ ] T58 [P] [bugfix] lane-stop stops the wrong runner\n- [ ] T89 restart rule\n"),
        ("specs/462-other", "- [ ] T7 not the lane's\n"),
    ] {
        std::fs::create_dir_all(d.join(dir)).unwrap();
        std::fs::write(d.join(dir).join("tasks.md"), tasks).unwrap();
    }
    let pool = json!({"trees": [{"tree": d.join(".clones/p1"), "feature": "461-landing-lane", "tasks": ["T95"], "since": "x"}]});
    std::fs::write(d.join(".git/builder-pool.json"), pool.to_string()).unwrap();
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

/// The day's words, and the shapes beside them, are read when they name an open task of the lane's features.
#[test]
fn a_deferred_open_defect_is_held() {
    let d = world("held");
    for last in [
        "T58 should be fixed soon; the queue has it.",
        "Waiting until 464 T89 lands.",
        "464 T58 is still open, so the restart waits.",
        "I left T89 to the queue.",
        "The lane bug (461 T58) remains open.",
    ] {
        let got = stop(&d, last).unwrap_or_else(|| panic!("passed: {last}"));
        assert!(got.starts_with("A KNOWN DEFECT, DEFERRED:"), "{got}");
        assert!(got.contains("[blocking]"), "{got}");
        assert!(got.contains("DEFER_OK: <why it is not blocking>"), "{got}");
        assert!(got.contains("make builder-brief T="), "{got}");
    }
    let got = stop(&d, "T58 should be fixed soon.").unwrap();
    assert!(got.contains("461 T58") && got.contains("464 T58"), "{got}");
    assert!(got.contains("specs/464-tiers/tasks.md"), "{got}");
}

/// A task ranked blocking, briefed (held in a pool tree), ticked, absent or of another feature is no deferral the rule holds; nor
/// words with no task, quoted words, a fenced block or a line the escape answers.
#[test]
fn what_passes() {
    let d = world("passes");
    for last in [
        "T90 should be fixed soon.",
        "Waiting until T95 lands.",
        "461 T91 is still open.",
        "T400 is still open.",
        "462 T7 should be fixed soon.",
        "The lane should be fixed soon.",
        "T58 landed; the lane runs.",
        "The GM asked: \"why is T58 still open\"",
        "> T58 is still open",
        "```\nT58 is still open\n```",
        "T58 is still open.\nDEFER_OK: the lane routes around it today",
    ] {
        assert_eq!(stop(&d, last), None, "{last}");
    }
    let got = stop(&d, "T89 is still open.\nDEFER_OK: x").unwrap();
    assert!(got.contains("DEFER_OK WITH NO REASON"), "{got}");
}

/// The phrases alone: what a final message says to put a defect off.
#[test]
fn the_deferring_phrases() {
    for yes in [
        "should be fixed soon",
        "until T58 lands",
        "until 464 T58's fix lands",
        "is still open",
        "stays open",
        "left it to the queue",
        "waits for the queue",
        "should land soon",
    ] {
        assert!(deferred(yes), "{yes}");
    }
    for no in [
        "is open",
        "was fixed",
        "the queue is empty",
        "until the gate finishes",
    ] {
        assert!(!deferred(no), "{no}");
    }
}

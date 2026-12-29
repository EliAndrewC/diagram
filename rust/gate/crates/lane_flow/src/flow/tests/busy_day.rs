// AN ENDED DAY OF THE COORDINATING SESSION'S PAST ITS LINE, THROUGH THE FLOW: the count of its turns finds the day, T01's hand-in is
// promoted, and the day's task stands on `staging`, nothing left uncommitted in the coordinator's tree. The filing program is `again.rs`'s
// stand-in.

use karo_gate_core::ci::fixtures::git;
use karo_gate_lane_watch::turns;
use karo_lane_facts::busy_day;
use serde_json::json;

use super::again::{file, TASK};
use super::{handed, World, STAGING};

// Asserts COORDINATOR_ONLY_ORCHESTRATES.busy_day_filed.
#[test]
fn a_busy_day_s_task_goes_from_the_count_of_turns_to_staging() {
    let w = World::new("flow-busy-day");
    let gate = w.root.parent().unwrap().join("gate.sh");
    karo_gate_core::write_executable(&gate, "#!/bin/sh\nexit 0\n");
    karo_os::testkit::program("timeout", move |c, words| {
        let said = file(c, &gate, words);
        karo_os::testkit::says(said.code, &said.stdout)
    });
    // 13 wakes within one hour, and the next day's first
    let woken = |at: &str| {
        let content = "<task-notification><task-id>b1</task-id>";
        json!({"type": "user", "timestamp": at, "message": {"role": "user", "content": content}})
            .to_string()
            + "\n"
    };
    let day = woken("2026-12-24T12:00:00Z").repeat(13);
    let transcript = w.root.parent().unwrap().join("session.jsonl");
    std::fs::create_dir_all(w.common.join("karo-lane")).unwrap();
    for text in [day.clone(), day + &woken("2026-12-25T12:00:00Z")] {
        assert_eq!(busy_day::waiting(&w.common), None);
        std::fs::write(&transcript, text).unwrap();
        turns::count(&w.common, &transcript, &|h| Some(h[..10].to_owned())).unwrap();
    }
    assert!(busy_day::waiting(&w.common).is_some());
    handed(&w.hand_in());
    assert!(w.promote_saying(&|_, _| (0, String::new())));
    let filed = git(&w.root, &["show", &format!("{STAGING}:{TASK}")]);
    assert!(filed.contains("\nwatch: coordinator-day\n"), "{filed}");
    assert!(
        filed.contains("2026-12-24      1     13     13.0"),
        "{filed}"
    );
    let left = git(&w.coordinator, &["status", "--porcelain", "--", "specs"]);
    assert_eq!((left.as_str(), busy_day::waiting(&w.common)), ("", None));
}

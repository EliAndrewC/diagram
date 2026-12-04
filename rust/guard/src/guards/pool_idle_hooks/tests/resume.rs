//! 470 T87 through the guard (lane-161's fix-up r210): the coordinator's `SessionStart` after `/clear` and the handover file.
// GUARD_EDIT_OK: lane-161 fix-up r210 - the SessionStart hand-off's guard test

use serde_json::json;

use super::{put, world};
use crate::guards::pool_idle_hooks::GUARD;
use crate::protocol::{run, Event};

/// 470 T87 through the guard (lane-161's fix-up r210): a coordinator's `SessionStart` after `/clear` is handed the latest handover
/// file once, the hand-off recorded; a start with none written, and the second `/clear`, say nothing.
#[test]
fn the_guard_hands_a_fresh_coordinator_its_handover_once_at_session_start() {
    crate::shared::log::quiet();
    let (dir, clone) = world("resume", "");
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    let ask = || {
        let mut event = Event {
            name: "SessionStart".to_owned(),
            input: json!({"hook_event_name": "SessionStart", "session_id": "s2", "source": "clear"}),
        };
        run(&mut event, &[GUARD]).stdout
    };
    let none = ask();
    let file = dir.join("20261204T100000Z.md");
    put(&file, "# handover");
    let log = json!({"session": "s1", "tokens": 250_000, "file": file});
    crate::shared::handover::logged(&clone.join(".git"), &log).unwrap();
    let seen = crate::shared::handover::Seen {
        session: "s1".to_owned(),
        transcript: "x".to_owned(),
        tokens: 250_000,
        utc: String::new(),
    };
    crate::shared::handover::note(&clone.join(".git"), &seen);
    let handed = ask();
    let again = ask();
    crate::shared::env::unset("POOL_IDLE_ROOT");
    assert_eq!(none, "");
    assert!(handed.contains(&file.display().to_string()), "{handed}");
    assert_eq!(again, "");
}

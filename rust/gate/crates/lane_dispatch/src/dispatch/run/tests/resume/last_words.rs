// The builder briefed again is told of the handoff the one before it left under its session's id, and is not sent to hand in what
// that one left open. The output below is a real builder's, cut short.

use std::path::PathBuf;

use serde_json::json;

use super::last_check::{keeps, GREEN, WHERE};
use super::{dispatch, held, moves_named, swept, Held, DISPATCHED, ENDED};
use crate::dispatch::run::{restart, resume};
use crate::{log, moves};

const ID: &str = "877e6b34-2338-441b-b5cf-7ab15374e157";

// `h` with no report, its builder's final message `said` (`HANDOFF` standing for its handoff's path), a handoff on file where
// `handed`, and its tree keeping a first-tier green whose code stands.
fn stopped(h: &Held, said: &str, handed: bool) -> PathBuf {
    std::fs::remove_file(&h.report).unwrap();
    let dir = h.common.join("karo-handoffs");
    std::fs::create_dir_all(&dir).unwrap();
    let handoff = dir.join(format!("{ID}.md"));
    if handed {
        std::fs::write(&handoff, "# Owed, in order\n").unwrap();
    }
    keeps(h, &format!("{GREEN}stands{WHERE}"));
    let out = h.t.path().join("1.log");
    let said = said.replace("HANDOFF", &handoff.to_string_lossy());
    std::fs::write(&out, said).unwrap();
    // the dispatch `held` made is an end already read: this one is the builder's
    let mv = json!({"move": ENDED, "task": h.name, "agent_log": "/a/1.log", "owes": true});
    log::append(&h.common, "2026-12-14T08:02:00Z", moves::MOVE, &mv).unwrap();
    dispatch(h, &out.to_string_lossy(), "2026-12-14T08:03:00Z");
    handoff
}

// The lines the builder after `h`'s reads from `RESUME:` on.
fn told(h: &Held) -> String {
    let _ = swept(h);
    let d = moves_named(&h.common, DISPATCHED);
    let out = PathBuf::from(d.last().unwrap()["agent_log"].as_str().unwrap());
    let read = || std::fs::read_to_string(&out).unwrap_or_default();
    assert!(read().contains("LAST CHECK:"), "{}", read());
    let all = read();
    all[all.find("RESUME:").unwrap()..].to_owned()
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
// Asserts CHECK_OUTLIVES_ITS_CALL.resumed_builder_told.
#[test]
fn the_handoff_its_final_message_ends_with_is_named_and_the_hand_in_is_not() {
    let h = held("t66-named", "unread");
    let said = "STATE: 477 T16; STOP POINT NOT met: the context cap stopped me with one call site owed\nFOR THE SESSION: see /x/karo-handoffs/gone.md\nREPORT: `HANDOFF`.\n";
    let handoff = stopped(&h, said, true);
    let text = told(&h);
    let want = format!("read its handoff {} first", handoff.display());
    assert!(text.contains(&want), "{text}");
    assert!(!text.contains("left no report or handoff"), "{text}");
    assert!(
        text.contains("left work open, so finish that first"),
        "{text}"
    );
    assert!(!text.contains("hand in next"), "{text}");
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
// Asserts CHECK_OUTLIVES_ITS_CALL.resumed_builder_told.
#[test]
fn a_handoff_no_final_message_names_is_found_by_its_session_s_id() {
    let h = held("t66-session", "unread");
    let handoff = stopped(&h, "", true);
    let tree = h.tree.to_string_lossy().replace(['/', '.'], "-");
    let dir = h.t.path().join(".claude/projects").join(tree);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{ID}.jsonl")), "").unwrap();
    let text = told(&h);
    let want = format!("read its handoff {} first", handoff.display());
    assert!(text.contains(&want), "{text}");
    // a handoff with no word of its stop point is work left open
    assert!(!text.contains("hand in next"), "{text}");
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
// Asserts CHECK_OUTLIVES_ITS_CALL.resumed_builder_told.
#[test]
fn the_hand_in_is_next_only_where_nothing_says_work_is_open() {
    for (said, next) in [
        ("", true),
        ("The check is green.", true),
        ("**STATE:** 477 T16; STOP POINT met; nothing staged", true),
        (
            "**STATE:** 477 T16; STOP POINT **NOT** met: the review",
            false,
        ),
        ("I stop here, the STOP POINT NOT met.", false),
    ] {
        let h = held("t66-next", "unread");
        let _ = stopped(&h, said, false);
        let text = told(&h);
        assert_eq!(text.contains("hand in next"), next, "{said}: {text}");
    }
    // its report says it where its final message does not
    let h = held("t66-report", "unread");
    let _ = stopped(&h, "", false);
    std::fs::write(&h.report, "STATE: 477 T16; NOT met: plan review BLOCKED\n").unwrap();
    let text = told(&h);
    assert!(!text.contains("hand in next"), "{text}");
    // and a stop point met is believed beside a handoff
    let h = held("t66-met", "unread");
    let _ = stopped(
        &h,
        "STATE: 477 T16; STOP POINT met\nREPORT: HANDOFF\n",
        true,
    );
    assert!(told(&h).contains("hand in next"));
}

// What the restart review's bundle lists too.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_handoff_an_earlier_attempt_named_is_among_those_of_every_attempt() {
    let h = held("t66-tries", "unread");
    let handoff = stopped(&h, "STOP POINT NOT met\nREPORT: HANDOFF\n", true);
    let first = moves_named(&h.common, DISPATCHED).pop().unwrap();
    let mut last = first.clone();
    last["agent_log"] = json!("/a/3.log");
    let at = restart::At {
        common: &h.common,
        env: &|_| None,
        now: "2026-12-14T09:00:00Z",
    };
    assert_eq!(resume::handoffs(at, &[&first, &last]), [handoff]);
    assert!(resume::handoffs(at, &[&last]).is_empty());
}

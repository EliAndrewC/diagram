//! The reviewer's reply awaited (468 T26), red first: lane-71's fix-up check, where the reviewer's first notice was an interim stop
//! ("I'll wait for the background task's completion notification.") and its reply came only later, after the tier-cycle had
//! ended its turn on it.

use std::path::Path;
use std::time::Duration;

use serde_json::json;

use super::{await_reply, final_reply};
use crate::review::cli;

fn said(id: &str, text: &str) -> String {
    json!({"type": "assistant", "message": {"id": id, "content": [{"type": "text", "text": text}]}})
        .to_string()
}

fn used(id: &str) -> String {
    json!({"type": "assistant", "message": {"id": id, "content": [{"type": "tool_use", "name": "Bash", "input": {}}]}}).to_string()
}

const REPLY: &str = "OPEN f110 | stops: no | left alone on purpose\n\nVERDICT: FINDINGS\nSTOPS: no";

#[test]
fn an_interim_stop_is_no_reply_and_the_final_message_is_the_whole_reply() {
    let interim = [
        used("m1"),
        said(
            "m2",
            "I'll wait for the background task's completion notification.",
        ),
    ]
    .join("\n");
    assert_eq!(final_reply(&interim), None);
    let done = [
        interim.clone(),
        "{not json".to_owned(),
        used("m3"),
        said("m4", "OPEN f110 | stops: no | left alone on purpose"),
        said("m4", "VERDICT: FINDINGS\nSTOPS: no"),
    ]
    .join("\n");
    assert_eq!(
        final_reply(&done).as_deref(),
        Some("OPEN f110 | stops: no | left alone on purpose\n\nVERDICT: FINDINGS\nSTOPS: no")
    );
    // a VERDICT line in an earlier message is not the reply while a later one holds none
    let later = [said("m1", REPLY), said("m2", "one more look")].join("\n");
    assert_eq!(final_reply(&later), None);
    // a record with no id stands alone
    let bare =
        json!({"type": "assistant", "message": {"content": [{"type": "text", "text": REPLY}]}})
            .to_string();
    assert_eq!(final_reply(&bare).as_deref(), Some(REPLY));
    // a record that is no assistant's (the user's, a tool result) is read past
    let user = json!({"type": "user", "message": {"content": "go"}}).to_string();
    let after_user = format!("{bare}\n{user}");
    assert_eq!(final_reply(&after_user).as_deref(), Some(REPLY));
}

#[test]
fn the_reply_is_saved_whole_once_it_comes_and_owed_with_the_command_again_until_then() {
    let dir = l7r_gate_core::ci::fixtures::repo("lane-reply");
    let out = dir.path().join("agent.output");
    let reply = dir.path().join("lane-71-fixup.reply.md");
    std::fs::write(
        &out,
        said(
            "m1",
            "I'll wait for the background task's completion notification.",
        ),
    )
    .unwrap();
    let (text, code) = await_reply(
        &out,
        &reply,
        Duration::from_millis(30),
        Duration::from_millis(10),
    )
    .unwrap();
    assert_eq!(code, 3, "{text}");
    let owed = [
        "no final reply yet",
        "run the same command again",
        "I'll wait",
    ];
    let missing: Vec<_> = owed.iter().filter(|w| !text.contains(*w)).collect();
    assert!(missing.is_empty(), "{text}");
    assert!(text.contains("never end your turn"), "{text}");
    assert!(!reply.exists());
    // the transcript not yet written reads as no reply
    let (text, code) = await_reply(
        &dir.path().join("none.output"),
        &reply,
        Duration::ZERO,
        Duration::ZERO,
    )
    .unwrap();
    assert_eq!(code, 3, "{text}");
    std::fs::write(
        &out,
        [said("m1", "I'll wait."), said("m2", REPLY)].join("\n"),
    )
    .unwrap();
    let (text, code) = await_reply(&out, &reply, Duration::ZERO, Duration::ZERO).unwrap();
    assert_eq!(code, 0, "{text}");
    let saved = text.contains("saved to") && text.contains("make tier-review DO=");
    assert!(saved, "{text}");
    assert_eq!(
        std::fs::read_to_string(&reply).unwrap(),
        format!("{REPLY}\n")
    );
    // the file that cannot be written
    let err = await_reply(
        &out,
        &dir.path().join("no/such/dir/r.md"),
        Duration::ZERO,
        Duration::ZERO,
    )
    .unwrap_err();
    assert!(err.contains("cannot write"), "{err}");
}

#[test]
fn the_command_line_awaits_through_the_lane_review() {
    let dir = l7r_gate_core::ci::fixtures::repo("lane-reply-cli");
    let tree = dir.path();
    let out = tree.join("agent.output");
    let reply = tree.join("r.reply.md");
    std::fs::write(&out, said("m1", REPLY)).unwrap();
    let r = cli(
        &["reply", out.to_str().unwrap(), reply.to_str().unwrap()],
        &tree.join(".git"),
        tree,
        "now",
    );
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    assert!(reply.exists());
    let r = cli(
        &["reply", out.to_str().unwrap(), "/no/such/dir/r.md"],
        &tree.join(".git"),
        tree,
        "now",
    );
    assert_eq!(r.code, 1);
}

/// The agent file says the rule this command serves (468 T26): the tier-cycle waits in its turn, never ends it on the reviewer.
#[test]
fn the_tier_cycle_agent_file_waits_for_its_reviewer_in_its_own_turn() {
    let file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../.claude/agents/tier-cycle.md");
    let text = std::fs::read_to_string(&file).unwrap();
    for rule in [
        "make tier-review DO=reply OUTPUT=",
        "Never end your turn while the reviewer runs",
        "468 T26",
    ] {
        assert!(text.contains(rule), "{} lost {rule:?}", file.display());
    }
    let promised = text.contains("in the FOREGROUND - never `run_in_background`");
    assert!(!promised, "a foreground dispatch promised");
}

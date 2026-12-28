// What is drawn unasked: each kind, the turns of the GM's own, and the turn that runs as the window opens.

use serde_json::{json, Value};

use super::cli;
use crate::turns::screen::tests::{at, call, from, quiet, sent, world, wrote, JOB, NOON};

const WAKE: &str =
    "<task-notification>\n<summary>Stop hook feedback</summary>\n</task-notification>";

fn queued(kind: &str, said: &str) -> Value {
    json!({"type": "attachment", "attachment": {"type": "queued_command", "origin": {"kind": kind}, "prompt": said}})
}

fn held_stop() -> Value {
    json!({"type": "user", "isMeta": true, "message": {"content": "Stop hook feedback:\nno"}})
}

// The kinds that `records` drew any of, as `<all> <within the GM's turns> <name>`, and the last line.
fn drew(tag: &str, since: &str, records: &[Value]) -> (Vec<String>, String) {
    let said = cli(&world(tag, records), (since, "2026-12-25T13:00:00Z"), "");
    let mut lines: Vec<&str> = said.stdout.lines().collect();
    let last = lines.pop().unwrap().to_owned();
    lines.pop();
    let kinds = lines.iter().filter_map(|l| {
        let (name, n) = l.strip_suffix(" in the GM's own turns")?.split_once(": ")?;
        let (all, within) = n.split_once(", ")?;
        (all != "0").then(|| format!("{all} {within} {name}"))
    });
    (kinds.collect(), last)
}

// Would catch a mark taking its turn out of the count, by which the session could draw as much and the figure fall to 0.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_marked_message_takes_nothing_out() {
    let (kinds, last) = drew(
        "drawn-marked",
        NOON,
        &[
            at(1, sent(JOB)),
            at(1, quiet()),
            at(1, call()),
            at(1, wrote("CHANGED: the map is up.\n\nIt has a mill.")),
        ],
    );
    assert_eq!(
        kinds,
        [
            "1 0 notices of a command's end",
            "2 0 lines of text",
            "1 0 tool calls"
        ]
    );
    assert_eq!(last, "NUMBER 4.0 WORK 1");
}

// Would catch a held text counted as drawn, a text of one character left out where it is shown, and a wake's verdict missed or counted twice.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn a_held_text_is_not_drawn_and_a_wake_s_verdict_is() {
    let (kinds, _) = drew(
        "drawn-held",
        NOON,
        &[
            at(1, sent(JOB)),
            at(1, quiet()),
            at(1, wrote("Nothing to do.")),
            at(1, wrote("NOT NEEDED: no hook woke it")),
            at(2, woke()),
            at(2, quiet()),
            at(2, wrote("NEEDED: a repair\nand more")),
            at(2, wrote("NEEDED: again")),
            // no hold on this one
            at(3, from("peer")),
            at(3, wrote(".")),
        ],
    );
    assert_eq!(
        kinds,
        [
            "1 0 notices of a command's end",
            "1 0 messages of other sessions and agents",
            "1 0 Stop hook labels, another hook's wake",
            "2 0 lines of text",
        ]
    );
}

// A hook's wake that opens a turn.
fn woke() -> Value {
    json!({"type": "user", "origin": {"kind": "task-notification"}, "message": {"content": WAKE}})
}

// Would catch the wakes hidden by one turn kept running, and their work not counted.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_notice_into_a_running_turn_counts() {
    let agent = "<task-notification>\n<task-id>a3396b3c040a4f2c9</task-id>";
    let (kinds, last) = drew(
        "drawn-queued",
        NOON,
        &[
            at(1, sent(JOB)),
            at(2, queued("task-notification", agent)),
            at(3, queued("task-notification", WAKE)),
            at(4, queued("peer", "hello")),
            at(5, queued("", "a check")),
        ],
    );
    assert_eq!(
        kinds,
        [
            "1 0 notices of a command's end",
            "1 0 notices of an agent's end",
            "1 0 messages of other sessions and agents",
            "1 0 other notices",
            "1 0 Stop hook labels, another hook's wake",
        ]
    );
    assert_eq!(last, "NUMBER 5.0 WORK 2");
}

// Would catch the answer to the GM counted against the session, a hook's label in their turn missed, and what follows a notice there missed,
// or counted on after they wrote again.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_gm_s_own_turn_counts_its_labels_and_what_follows_a_notice() {
    let hook = json!({"type": "attachment", "attachment": {"type": "hook_system_message",
        "hookEvent": "UserPromptSubmit", "content": "Woken: a red"}});
    let own = [
        at(1, from("human")),
        at(1, call()),
        at(1, wrote("Yes.")),
        at(1, held_stop()),
        at(1, call()),
    ];
    let (kinds, last) = drew("drawn-own", NOON, &own);
    assert_eq!(kinds, ["1 1 Stop hook labels, a Stop held"]);
    assert_eq!(last, "NUMBER 1.0 WORK 0");
    let mut after = own.to_vec();
    after.extend([
        at(2, queued("task-notification", JOB)),
        at(2, hook),
        at(2, call()),
        at(2, wrote("It ended.")),
        at(3, queued("human", "and now?")),
        at(3, call()),
        at(3, wrote("Now this.")),
    ]);
    let (kinds, _) = drew("drawn-after", NOON, &after);
    assert_eq!(
        kinds,
        [
            "1 1 notices of a command's end",
            "1 1 Stop hook labels, a Stop held",
            "1 1 lines of text",
            "1 1 tool calls",
            "1 1 lines of a hook's own",
        ]
    );
}

// Would catch a turn that runs as the window opens left out of it, what it drew before counted, or a line from before the window that the
// transcript holds after one within it wiping the count (it did, four labels of 2026-12-20 lost).
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_turn_that_runs_as_the_window_opens_is_known() {
    let result = json!({"type": "user", "message": {"content": [{"type": "tool_result", "content": "done"}]}});
    let records = [
        at(1, sent(JOB)),
        at(1, quiet()),
        at(1, call()),
        at(2, result),
        at(31, wrote("held")),
        at(31, call()),
        at(3, sent(JOB)),
    ];
    let (kinds, last) = drew("drawn-before", "2026-12-25T12:30:00Z", &records);
    assert_eq!(kinds, ["1 0 tool calls"]);
    assert_eq!(last, "NUMBER 2.0 WORK 0");
}

// Would catch a figure given for no stretch of time, or a refusal under the other target's name.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn no_stretch_of_time_is_refused() {
    let said = cli(
        &world("drawn-refused", &[]),
        ("", ""),
        "2026-12-25T14:00:00Z",
    );
    assert_eq!(said.code, 2);
    assert!(said.stderr.starts_with("screen-drawn: SINCE="));
}

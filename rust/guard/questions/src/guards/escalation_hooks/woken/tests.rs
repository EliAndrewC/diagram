// What the GM is shown of a hook's wake, over the texts of real ones (2026-12-26, 02:44 to 04:06 UTC).

use super::{said, woken};

fn wake(text: &str) -> String {
    format!(
        "<task-notification>\n<summary>Stop hook feedback</summary>\n</task-notification>\n<system-reminder>\nStop hook blocking error from \
         command \"Stop\": {text}\nwatchdog: act on it - this turn's end starts it again (the Stop's watchdog entry)\n\n</system-reminder>"
    )
}

// Would catch a heading or the restart's words shown for the news, an explanation in brackets that crowds it out, and a second item unsaid.
// Asserts GM_ESCALATIONS_FILTERED.wake_said.
#[test]
fn a_wake_is_said_by_the_first_thing_it_asks() {
    let owed = "watchdog: woke on the lane's owed line(s) - the 2 below, each opening \"lane:\" or \"owed:\"";
    for (text, shown) in [
        (
            format!("{owed}\nlane: meanwhile, owing nothing: 489 T95 handed in\nowed: #576 503 T54: put them back (when: x) is due"),
            "Woken: #576 503 T54: put them back (when: x) is due",
        ),
        (
            format!("{owed}\nlane: quiet job FAILED (exit 1): a tag\nlane: S9 ended"),
            "Woken: quiet job FAILED (exit 1): a tag (+1 more)",
        ),
        (
            "Memory watch (automatic notice from the laptop's memwatch hook, not from the user):\n\nMEMGUARD KILLED ONE at 23:05".to_owned(),
            "Woken: Memory watch: MEMGUARD KILLED ONE at 23:05",
        ),
        (String::new(), "Woken: nothing that asks for anything"),
    ] {
        assert_eq!(said(&wake(&text)).as_deref(), Some(shown));
    }
    let long = said(&wake(&format!("watchdog: {}", "x".repeat(400)))).unwrap();
    assert_eq!(long, format!("Woken: {}...", "x".repeat(160)));
}

// Would catch a line said over a prompt that no hook sent: the GM's, a job's end, whose label says what ended, or a text with the label alone.
// Asserts GM_ESCALATIONS_FILTERED.wake_said.
#[test]
fn no_other_prompt_is_a_wake() {
    let bare = "<task-notification>\n<summary>Stop hook feedback</summary>\n</task-notification>";
    let job = "<task-notification>\n<summary>Agent \"x\" finished</summary>\n</task-notification>";
    for prompt in [
        "Why the <summary>Stop hook feedback</summary>?",
        bare,
        job,
        "",
    ] {
        assert!(!woken(prompt) && said(prompt).is_none(), "{prompt}");
    }
    assert!(woken(&wake("watchdog: x")));
}

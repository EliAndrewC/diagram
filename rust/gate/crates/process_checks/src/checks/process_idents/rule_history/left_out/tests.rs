// The entries that a task's answers do not name, on the scratch tree of the tests above.

use super::super::tests::{asked, world};
use super::FLAG;

// Would catch an entry that an answer names by its task, its note or its day still asked for; one it does not name passed over; the task's
// own entry asked for; and an entry of another decision, near by the files' citations alone, listed too.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.block_asked.
#[test]
fn only_the_entries_no_answer_names_are_listed() {
    let dir = world("rule-history-left-out");
    let root = dir.display().to_string();
    l7r_gate_core::ci::fixtures::git(&dir, &["init", "-q"]);
    let left = |task: &str, said: &str| {
        let out = asked(&[FLAG, task, said, "WOKEN.only_to_act", &root, "src"]);
        assert_eq!(out.code, 0, "{}", out.stderr);
        out.stdout
    };
    let all = left("S2", "");
    assert!(all.starts_with("FIRST: 5\n- WOKEN: Wakes that asked nothing (2026-12-25, 526 T20; the GM, RN-7) docs/process/WOKEN/history.md:1\n"), "{all}");
    let near = "NEAR: 1\n- WOKEN: The watchdog (2026-12-26, S9) docs/process/WOKEN/history.md:10\n";
    assert!(all.ends_with(near), "{all}");
    // by a note, a dotted task, a list's later task and a standalone one
    let said = "RN-7; F524.T13; 477 T546; another trouble: S153";
    assert_eq!(left("S2", said), near);
    assert_eq!(left("S9", said), "");
    // one whose heading gives no task, by its day
    let put = |text: &str| {
        crate::checks::tests::put(&dir, "docs/process/WOKEN/history/02.md", text);
    };
    put("## By the GM alone (2026-11-01)\n\n- **Taken**: `only_to_act`.\n");
    assert!(left("S9", said).starts_with("FIRST: 1\n- WOKEN: By the GM alone"));
    assert_eq!(left("S9", &format!("{said}, 2026-11-01")), "");
}

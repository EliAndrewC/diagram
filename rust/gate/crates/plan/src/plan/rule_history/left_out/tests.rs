// The entries that a task's answers do not name, on the scratch tree of the tests above.

use karo_gate_core::ci::fixtures::put;

use super::super::tests::world;
use super::{left_out, Left};

// Would catch an entry that an answer names by its task, its note or its day still asked for; one it does not name passed over; the task's
// own entry asked for; and an entry of another decision, near by the files' citations alone, listed too.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.block_asked.
#[test]
fn only_the_entries_no_answer_names_are_listed() {
    let dir = world("rule-history-left-out");
    karo_gate_core::ci::fixtures::git(&dir, &["init", "-q"]);
    let rule = ("WOKEN", "only_to_act");
    let left = |task: &str, said: &str| left_out(&dir, rule, &["src".to_owned()], (task, said));
    let all = left("S2", "");
    assert_eq!(all.first.len(), 5);
    assert_eq!(all.first[0], "WOKEN: Wakes that asked nothing (2026-12-25, 526 T20; the GM, RN-7) docs/process/WOKEN/history.md:1");
    let near = ["WOKEN: The watchdog (2026-12-26, S9) docs/process/WOKEN/history.md:10"];
    assert_eq!(all.near, near);
    // by a note, a dotted task, a list's later task and a standalone one
    let said = "RN-7; F524.T13; 477 T546; another trouble: S153";
    let some = left("S2", said);
    assert!(some.first.is_empty() && some.near == near);
    assert_eq!(left("S9", said), Left::default());
    // one whose heading gives no task, by its day
    put(
        &dir,
        "docs/process/WOKEN/history/02.md",
        "## By the GM alone (2026-11-01)\n\n- **Taken**: `only_to_act`.\n",
    );
    let some = left("S9", said).first;
    assert!(some.len() == 1 && some[0].starts_with("WOKEN: By the GM alone"));
    assert_eq!(left("S9", &format!("{said}, 2026-11-01")), Left::default());
}

// The forms of a waiter that a report can book, and those it cannot.

use super::waiter;

// Catches a brief let through with a line that books its time to no task: the template unfilled, words, a task without its feature.
// Asserts GATE_TIME_ATTRIBUTED.research_waiter_named.
#[test]
fn a_waiter_is_none_or_one_task_named_by_its_feature() {
    for said in ["none", "451 T243", "451 T5b", "standalone S1720"] {
        let got = waiter(&format!("Do X.\nBlocks: {said} \nmore"));
        assert_eq!(got.as_deref(), Some(said));
    }
    for said in [
        "<feature> T<n>",
        "T5",
        "S5",
        "451 T5;",
        "461 T6 T7",
        "the landing of 451 T3",
    ] {
        assert_eq!(waiter(&format!("Blocks: {said}")), None, "{said}");
    }
    assert_eq!(waiter("it blocks nothing"), None);
}

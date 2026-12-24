// THE DISPATCHES STILL OPEN: those of the lane's log whose end no line says.

use serde_json::{json, Value};

use crate::dispatch::run::{open, DISPATCHED, ENDED};
use crate::moves;

// A dispatch is open until an end names its own output file, wherever that end stands; a second dispatch of the task is open by itself,
// and a line that is no move, or an end of another file, answers nothing.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_dispatch_is_open_until_an_end_names_its_output_file() {
    let mv = |m: &str, log: &str| json!({"event": moves::MOVE, "move": m, "task": "477 T1", "agent_log": log});
    let lines = [
        mv(DISPATCHED, "a"),
        mv(DISPATCHED, "b"),
        mv(ENDED, "a"),
        json!({"event": "owed", "move": ENDED, "agent_log": "b"}),
        mv(ENDED, "c"),
        mv(DISPATCHED, "d"),
    ];
    let logs: Vec<&Value> = open(&lines).into_iter().map(|d| &d["agent_log"]).collect();
    assert_eq!(logs, ["b", "d"]);
    assert!(open(&[]).is_empty());
}

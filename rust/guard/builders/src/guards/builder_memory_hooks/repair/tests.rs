// The word of a repair filed for a builder's task, as its next Bash call prints it.

use serde_json::json;

use super::super::tests::ask;
use crate::guards::builder_confine_hooks::tests::{put, world};
use karo_lane_facts::repair_note;

// Would catch: the word of a filed repair lost, said twice, or said to a later builder of the same hold.
// Asserts REPAIR_TREE_AT_ITS_REF.told_at_next_call.
#[test]
fn a_repair_filed_for_the_task_is_said_once_to_the_builder_it_was_written_for() {
    let w = world("repair-note", &["T06"], "");
    let file = repair_note::file(&w.clone.join(".git"), "470 T06");
    let note = json!({"utc": "u", "marker": "run-470-T06", "repair": "r729",
        "brief": "make builder-brief T=T06 F=470 KIND=fix REPAIR=r729"})
    .to_string();
    put(&file, &note);
    // no marker of its own, then another builder's: the note is stale
    assert!(ask(&w, "a1").is_empty() && !file.exists());
    karo_text::env::set("KARO_LANE_AGENT", "run-470-r729");
    put(&file, &note);
    assert!(ask(&w, "a1").is_empty());
    karo_text::env::set("KARO_LANE_AGENT", "run-470-T06");
    put(&file, &note);
    let said = ask(&w, "a1");
    assert_eq!(said.len(), 1);
    assert!(said[0].starts_with(
        "builder-repair: the lane filed repair r729 for your task while you worked, and changes wait on it. Take it up now, before more \
         work: `make builder-brief T=T06 F=470 KIND=fix REPAIR=r729`."
    ));
    assert!(ask(&w, "a1").is_empty());
}

// The brief missed at a gate's end, made from the log alone: a scratch clone, no `git` and no gate.

use serde_json::json;

use super::super::tests::{dispatching, entry, of};
use super::*;
use crate::log::{self, BatchState};

const AT: &str = "/a/lane-9.beside-1.log";

// Batch lane-9 with `lines` on the lane's log and its own.
fn batch(l: &Lane, lines: &[(&str, Value)]) -> Batch {
    for (event, fields) in lines {
        l.append(event, fields).unwrap();
    }
    Batch {
        id: "lane-9".to_owned(),
        changes: Vec::new(),
        lines: log::read(l.common).to_vec(),
        state: BatchState::Fixing,
    }
}

// A fix-up of repair `r` whose brief was put off: its early line, its every `owed` line deferred.
fn early(r: &str) -> Vec<(&'static str, Value)> {
    let asked = json!({"batch": "lane-9", "n": 1, "repair": r, "early": true, "attempt": AT, "ref": "refs/karo/batch/lane-9", FOLDED: "; folded"});
    let owed =
        json!({"batch": "lane-9", "repair": r, "line": "x", "moved": true, "deferred": true});
    vec![("fixup", asked), ("owed", owed)]
}

#[test]
fn a_fix_up_every_line_of_which_is_deferred_is_briefed_once_its_gate_has_ended_and_once_only() {
    let d = dispatching("lane-unbriefed", "#!/bin/sh\necho started\n");
    let env = d.env();
    let l = d.lane(&env);
    let r = entry(&d.common, &["lib lint"]);
    // its gate still running
    assert_eq!(brief(&l, &batch(&l, &early(&r))), Ok(false));
    let end = ("beside", json!({"batch": "lane-9", "attempt": AT}));
    assert_eq!(brief(&l, &batch(&l, &[end])), Ok(true));
    let owed = of(&d.common, "owed").pop().unwrap();
    assert_eq!(owed["builder"], d.pool.to_string_lossy().as_ref());
    assert_eq!(owed["moved"], true);
    assert!(owed.get("deferred").is_none());
    let said = owed["line"].as_str().unwrap();
    assert!(said.starts_with("lane: batch lane-9's fix-up (repair r1), its gate ended (lib lint) with no builder briefed"), "{said}");
    assert!(said.contains(&format!("refs/karo/batch/lane-9 the batch's next attempt: {AT} - brief it: make builder-brief T=T01")), "{said}");
    assert!(said.ends_with("; folded"), "{said}");
    assert_eq!(of(&d.common, "move").len(), 1);
    // briefed: a later poll starts no second builder
    assert_eq!(brief(&l, &batch(&l, &[])), Ok(false));
}

// At the knob's `session` the early line woke the session already; a fix-up the attempt's end asked was briefed there.
#[test]
fn at_the_knob_s_session_or_for_a_fix_up_not_owed_early_the_poll_briefs_nothing() {
    let t = karo_os::tempdir::TempDir::new("lane-unbriefed-session");
    let l = super::super::tests::lane(t.path());
    let end = ("beside", json!({"batch": "lane-9", "attempt": AT}));
    let lines = [early("r1"), vec![end.clone()]].concat();
    assert_eq!(brief(&l, &batch(&l, &lines)), Ok(false));
    let d = dispatching("lane-unbriefed-late", "#!/bin/sh\n");
    let env = d.env();
    let l = d.lane(&env);
    let asked = json!({"batch": "lane-9", "repair": "r1", "attempt": AT});
    let late = batch(&l, &[("fixup", asked), end]);
    assert_eq!(brief(&l, &late), Ok(false));
}

// Would catch an early line that names no attempt read as ended by any gate line that names none either.
#[test]
fn a_gate_has_ended_only_by_a_line_naming_the_early_line_s_attempt() {
    let named = json!({"attempt": AT});
    let end = |at: Value| [json!({"event": "beside", "attempt": at})];
    assert!(ended(&end(json!(AT)), &named));
    assert!(!ended(&end(json!("/a/other.log")), &named));
    assert!(!ended(&end(Value::Null), &json!({})));
}

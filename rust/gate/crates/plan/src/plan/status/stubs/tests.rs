// A stub's leaving after a CLEAR owes no review; a written block's does.

use l7r_gate_core::ci::fixtures::task_files;
use std::collections::BTreeSet;

use serde_json::{json, Map, Value};

use super::super::super::history::History;
use super::super::super::record::{record, record_task};
use super::super::super::sections::{block_digest, blocks, digest, task_sections};
use super::super::super::template::stubs;
use super::super::super::tests::{current, feature, git};
use super::super::{block_status, delta_keys, owed_for, section_clear};

const WRITTEN: &str = "### T05 (the bath's door)\n\n- **Approach**: the door moves 3 ft.\n\n### T05 Approach (checklist part A)\n\n1. **The goal, in the world.** A door by the bath.\n";
const TITLE: &str = "### T05 (<why: the finding or measurement that files it>)";
const APPROACH: &str = "### T05 Approach (checklist part A)";

// The unfilled stub's block under `heading`.
fn stub_under(heading: &str) -> String {
    let [_, stub, ..] = stubs("T05");
    let all = blocks(&stub);
    all.into_iter().find(|(k, ..)| k == heading).unwrap().1
}

// `plan` reviewed whole, each block's text kept beside its `verdict`.
fn judged(plan: &str, verdict: &str) -> Value {
    let all: Map<String, Value> = blocks(plan)
        .into_iter()
        .map(|(k, b, _)| {
            let entry = json!({"sha256": block_digest(&b), "verdict": verdict, "text": b});
            (k, entry)
        })
        .collect();
    json!({ "blocks": all })
}

fn owed(review: &Value, plan: &str, done: &str) -> Vec<String> {
    block_status(review, plan, &BTreeSet::new(), None, done).0
}

// The shapes a leftover stub stands in: the first heading's stub beside the written one, a second Approach heading, and the stub above its
// written copy, whose key the copy takes.
// Asserts PLAN_REVIEWED_BEFORE_TICK.stub_removal_owes_nothing.
#[test]
fn a_stub_removed_beside_its_task_s_written_section_owes_no_review() {
    let now = format!("# p\n\n{WRITTEN}");
    let approach = stub_under(APPROACH);
    let shapes = [
        format!("# p\n\n{}{WRITTEN}", stub_under(TITLE)),
        format!("{now}\n{approach}"),
        now.replace(APPROACH, &format!("{approach}\n{APPROACH}")),
    ];
    let none = Vec::<String>::new();
    let (mut live, mut archived) = (Vec::new(), Vec::new());
    for was in &shapes {
        let review = judged(was, "CLEAR");
        assert_eq!(owed(&review, was, ""), none);
        live.push(owed(&review, &now, ""));
        // the written section archived at its tick: the stub's removal is owed no more than before it
        archived.push(owed(&review, "# p\n\n", WRITTEN));
    }
    assert_eq!(live, [none.clone(), none.clone(), none.clone()]);
    assert_eq!(archived, [none.clone(), none.clone(), none]);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.stub_removal_owes_nothing.
#[test]
fn a_removal_that_may_take_a_decision_is_owed_still() {
    let now = format!("# p\n\n{WRITTEN}");
    let gone = format!("(removed) {APPROACH}#2");
    let gone = [gone.as_str()];
    let stub = stub_under(APPROACH);
    let second = |body: &str| format!("{now}\n{body}");
    // a second copy somebody wrote in
    let filled = stub.replace("<the place as it should be>", "a second bath");
    assert_eq!(owed(&judged(&second(&filled), "CLEAR"), &now, ""), gone);
    // a stub in a round that was BLOCKED: that round's to answer
    assert_eq!(owed(&judged(&second(&stub), "BLOCKED"), &now, ""), gone);
    // the stub's text not found: not known to be one
    let mut unread = judged(&second(&stub), "CLEAR");
    unread["blocks"][format!("{APPROACH}#2")]["text"] = json!("");
    assert_eq!(owed(&unread, &now, ""), gone);
    // the task's whole section removed, all of it a stub: nothing written stands
    let [_, whole, ..] = stubs("T05");
    let all = judged(&format!("# p\n\n{whole}"), "CLEAR");
    assert_eq!(owed(&all, "# p\n\n", "").len(), 2);
    // a written first copy gone, the second's text in its place: the first's decision is lost
    let swapped = now.replace("A door by the bath.", "Two baths.");
    let two = second(&format!(
        "{APPROACH}\n\n1. **The goal, in the world.** Two baths.\n"
    ));
    assert_eq!(owed(&judged(&two, "CLEAR"), &swapped, ""), [APPROACH]);
    // the stub above gone and the written copy edited with it
    let above = now.replace(APPROACH, &format!("{stub}\n{APPROACH}"));
    let edited = owed(&judged(&above, "CLEAR"), &swapped, "");
    assert!(edited.contains(&APPROACH.to_owned()));
    // a bundle's heading is no task's stub
    let both = judged(&second("### T05, T06 (bundle)\n\nboth\n"), "CLEAR");
    assert_eq!(owed(&both, &now, ""), ["(removed) ### T05, T06 (bundle)"]);
}

// The line 528 T68 took out: the template's Approach line, left under the section its builder wrote.
const LEFT: &str = "- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.\n";

// Asserts PLAN_REVIEWED_BEFORE_TICK.stub_removal_owes_nothing.
#[test]
fn an_unfilled_line_removed_from_a_written_block_owes_no_review() {
    let now = format!("# p\n\n{WRITTEN}");
    let review = judged(&format!("{now}\n{LEFT}"), "CLEAR");
    assert_eq!(owed(&review, &now, ""), Vec::<String>::new());
    // archived without it at the tick
    assert_eq!(owed(&review, "# p\n\n", WRITTEN), Vec::<String>::new());
    // one of two copies taken out
    let two = judged(&format!("{now}\n{LEFT}{LEFT}"), "CLEAR");
    let one = format!("{now}\n{LEFT}");
    assert_eq!(owed(&two, &one, ""), Vec::<String>::new());
    // a whole section's blocks asked together
    assert!(section_clear(&review, WRITTEN, None));
}

// Would catch a verdict kept where the edit took or changed more than the template's own words.
// Asserts PLAN_REVIEWED_BEFORE_TICK.stub_removal_owes_nothing.
#[test]
fn a_line_somebody_wrote_changed_or_gone_is_owed_still() {
    let now = format!("# p\n\n{WRITTEN}");
    let was = format!("{now}\n{LEFT}");
    let review = judged(&was, "CLEAR");
    // the line filled in, and another decision changed as it went
    let filled = format!("{now}\n- **Approach**: a second bath.\n");
    assert_eq!(owed(&review, &filled, ""), [APPROACH]);
    let moved = now.replace("A door by the bath.", "Two baths, no door.");
    assert_eq!(owed(&review, &moved, ""), [APPROACH]);
    // a filled line of the template's form gone
    assert_eq!(owed(&judged(&filled, "CLEAR"), &now, ""), [APPROACH]);
    // a round that was BLOCKED stays so
    let blocked = judged(&was, "BLOCKED");
    let (_, still) = block_status(&blocked, &now, &BTreeSet::new(), None, "");
    assert!(still.contains(&APPROACH.to_owned()));
}

// After a whole review's CLEAR and after `make decide`'s, `make plan-delta` and the task's own tick answer alike, the stub's text read from
// the plan's history.
// Asserts PLAN_REVIEWED_BEFORE_TICK.stub_removal_owes_nothing.
#[test]
fn plan_delta_and_the_tick_owe_nothing_for_a_removed_stub() {
    for left in [stub_under(APPROACH), LEFT.to_owned()] {
        owes_nothing_once_gone(&left);
    }
}

// The plan reviewed with `left` under its written section, then `left` taken out.
fn owes_nothing_once_gone(left: &str) {
    let was = format!("# p\n\n{WRITTEN}\n{left}");
    let dir = feature(Some(&was), None);
    let root = dir.parent().unwrap().parent().unwrap().to_owned();
    git(&root, &["init", "-q", "-b", "main"]);
    task_files(&dir, "- [ ] T05 the bath\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the plan as reviewed"]);
    let after = || {
        std::fs::write(dir.join("plan.md"), format!("# p\n\n{WRITTEN}")).unwrap();
        let history = History::new(&dir.join("plan.md"), "HEAD");
        let got = (delta_keys(&dir, &history), owed_for(&dir, &["T05"]));
        std::fs::write(dir.join("plan.md"), &was).unwrap();
        got
    };
    record(&dir, &current(&[], "CLEAR", &was), "spec-fidelity", None).unwrap();
    assert_eq!(after(), (Vec::new(), None));
    let sha = digest(task_sections(&was)["T05"].as_bytes());
    let verdict = json!({"section_sha256": sha, "decisions": []});
    record_task(&dir, "T05", &verdict, "spec-fidelity", None).unwrap();
    assert_eq!(after(), (Vec::new(), None));
}

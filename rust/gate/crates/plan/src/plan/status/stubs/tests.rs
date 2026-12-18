// A stub's leaving after a CLEAR owes no review (489 T90); a written block's does.

use std::collections::BTreeSet;

use serde_json::{json, Map, Value};

use super::super::super::history::History;
use super::super::super::record::{record, record_task};
use super::super::super::sections::{block_digest, blocks, digest, task_sections};
use super::super::super::template::stubs;
use super::super::super::tests::{current, feature, git};
use super::super::{block_status, delta_keys, owed_for};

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

// RED FIRST: the shapes of the 5 reviews asked again for a stub alone - the first heading's stub left beside the written one (477 T547,
// 489 T03), a second Approach heading (477 T443, 485 T122) - and the stub above its written copy, whose key the copy takes.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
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

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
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

// RED FIRST: after a whole review's CLEAR and after `make decide`'s, `make plan-delta` and the task's own tick answer alike (477 T388),
// the stub's text read from the plan's history.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn plan_delta_and_the_tick_owe_nothing_for_a_removed_stub() {
    let was = format!("# p\n\n{WRITTEN}\n{}", stub_under(APPROACH));
    let dir = feature(Some(&was), None);
    let root = dir.parent().unwrap().parent().unwrap().to_owned();
    git(&root, &["init", "-q", "-b", "main"]);
    std::fs::write(dir.join("tasks.md"), "- [ ] T05 the bath\n").unwrap();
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

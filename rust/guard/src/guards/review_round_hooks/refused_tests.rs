//! A ROUND IS SPENT ONLY ON A DISPATCH THAT GOES (477 T566): the guard's decision writes nothing; its snapshot, round and pass
//! wait for the call to pass every guard (the protocol's `Answer::OnPass`).

use serde_json::json;

use super::tests::{passed, plain, rewritten, round_file, spec, subagent, world};
use super::verdict;

/// 477 T566: a dispatch another guard refuses spends no round - the decision writes nothing, its count and snapshot held for the
/// call's passing every guard (483's 2026-12-15 round 6, refused by agent-prefix-hooks, came back as round 7).
#[test]
fn a_refused_dispatch_spends_no_round() {
    let d = world("refused");
    let c = plain(&d);
    spec("MODE 2 of specs/301-x", &d, &c);
    std::fs::write(d.join("specs/301-x/spec.md"), "# 301\n\nFR-001 changed.\n").unwrap();
    let tr = subagent(
        &d,
        "agent-1.jsonl",
        "MODE 2 of specs/301-x",
        "**CHANGES REQUIRED**",
        1000,
    );
    let input = json!({"session_id": "t", "transcript_path": tr, "tool_input": {"subagent_type": "spec-fidelity", "prompt": "MODE 3 of specs/301-x", "description": "x"}});
    let o = verdict(&input, "Agent", &d.to_string_lossy(), &c).unwrap();
    assert_eq!(o.event, "rewrote");
    assert_eq!(
        std::fs::read_to_string(round_file(&d, "301-x")).unwrap(),
        "1\n"
    );
    let snap = d.join(".git/review-round/301-x/snapshot/spec.md");
    assert_eq!(
        std::fs::read_to_string(&snap).unwrap(),
        "# 301\n\nFR-001 stands.\n"
    );
    // the same decision with the dispatch gone: round 2 written, the snapshot retaken
    let again = passed(verdict(&input, "Agent", &d.to_string_lossy(), &c).unwrap());
    assert!(rewritten(&again)["prompt"]
        .as_str()
        .unwrap()
        .contains("round 2 of feature 301-x"));
    assert_eq!(
        std::fs::read_to_string(round_file(&d, "301-x")).unwrap(),
        "2\n"
    );
    assert_eq!(
        std::fs::read_to_string(&snap).unwrap(),
        "# 301\n\nFR-001 changed.\n"
    );
}

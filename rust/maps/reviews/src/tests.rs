// The command line reaches each tool. Catches a verb whose arm is lost or answers with another tool's words.

use super::{dispatch, NAME};

fn run(a: &[&str]) -> karo_gate_core::Reply {
    dispatch(&a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>()).unwrap()
}

#[test]
fn every_verb_reaches_its_own_tool_and_no_other_is_answered() {
    let _none = karo_gate_core::ci::fixtures::no_repo("maps-reviews");
    let usage = run(&[]);
    assert_eq!(usage.code, 2);
    assert!(usage.stderr.starts_with(&format!("usage: {NAME}")));
    for other in [&["reviews"][..], &["reviews", "census"], &["owed", "x"]] {
        assert_eq!(run(other), usage, "{other:?}");
    }
    for (verb, own) in [
        ("owed", "reviews owed"),
        ("deferred", "deferred"),
        ("discharge", "discharge"),
        ("prereq", "prereq"),
        ("snapshot", "snapshot"),
        ("agent-sync", "reviews agent-sync"),
    ] {
        let r = run(&["reviews", verb, "--nope"]);
        let held = r.code == 2 && r.stderr.contains(own) && r != usage;
        assert!(held, "{verb}: {r:?}");
    }
}

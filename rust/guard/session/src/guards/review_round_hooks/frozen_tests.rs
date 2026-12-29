// A spec-cycle's ask frozen at its start: a later round whose prompt names `REQUEST_AT=<sha>` is handed no hunk of `request.md`
// or its `request/` parts, since the words added there meanwhile are the next amendment's. A reviewer handed such a hunk reads it
// as part of the round.

use serde_json::json;

use super::{verdict, Ctx};

// The prompt a later round is rewritten to, its feature's request changed since the first round; `frozen` is appended to both
// rounds' prompts.
fn later_prompt(tag: &str, frozen: &str) -> String {
    karo_os::log::quiet();
    let held = karo_os::tempdir::TempDir::new(&format!("guard-round-frozen-{tag}"));
    let dir = held.canonicalize().unwrap();
    let feat = dir.join("specs/open/features/301-x");
    std::fs::create_dir_all(feat.join("request")).unwrap();
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    std::fs::create_dir_all(dir.join("scripts/gates")).unwrap();
    karo_os::testkit::launcher(&dir.join("scripts/gates/karo-gate.sh"), |_| {
        karo_os::testkit::says(0, "")
    });
    std::fs::write(feat.join("spec.md"), "# 301\n\nFR-001 stands.\n").unwrap();
    std::fs::write(feat.join("request.md"), "# Request\n\n> the ask\n").unwrap();
    std::fs::write(feat.join("request/01-a.md"), "> part a\n").unwrap();
    let ctx = Ctx { tree: dir.clone() };
    let send = |prompt: &str| {
        let input = json!({"session_id": "t", "transcript_path": "", "tool_input": {"subagent_type": "spec-fidelity", "prompt": prompt, "description": "x"}});
        super::tests::passed(verdict(&input, "Agent", &dir.to_string_lossy(), &ctx).unwrap())
    };
    send(&format!("MODE 2 of specs/open/features/301-x{frozen}"));
    std::fs::write(
        feat.join("spec.md"),
        "# 301\n\nFR-001 stands.\nFR-002 added.\n",
    )
    .unwrap();
    std::fs::write(
        feat.join("request.md"),
        "# Request\n\n> the ask\n> the GM's later words\n",
    )
    .unwrap();
    std::fs::write(feat.join("request/01-a.md"), "> part a, widened\n").unwrap();
    std::fs::write(feat.join("request/02-b.md"), "> a new part\n").unwrap();
    let out = send(&format!(
        "MODE 3 round 2 of specs/open/features/301-x{frozen}"
    ));
    super::tests::rewritten(&out)["prompt"]
        .as_str()
        .unwrap()
        .to_owned()
}

// Asserts SPEC_AMENDMENT_ONE_CYCLE.request_frozen.
#[test]
fn a_frozen_cycle_s_later_round_is_handed_no_request_hunk() {
    let sent = later_prompt("frozen", " REQUEST_AT=abc1234");
    assert!(sent.contains("+FR-002 added."));
    assert!(
        !sent.contains("later words") && !sent.contains("widened") && !sent.contains("a new part")
    );
    assert!(!sent.contains("a/request"));
    assert!(sent.contains("frozen at abc1234"));
}

// Asserts SPEC_AMENDMENT_ONE_CYCLE.request_frozen.
#[test]
fn an_unfrozen_round_still_shows_the_request_s_change() {
    let sent = later_prompt("open", "");
    assert!(sent.contains("+> the GM's later words") && sent.contains("+> a new part"));
    assert!(!sent.contains("frozen at"));
}

//! A spec-cycle's ask frozen at its start (477 T389; RN-187, the GM 2026-12-12): a later round whose prompt names
//! `REQUEST_AT=<sha>` is handed no hunk of `request.md` or its `request/` parts, the words the GM added since being the next
//! amendment's. Measured: 483 T29-T31's round-3 reviewer read an uncommitted request.md hunk "because the preamble's diff
//! includes it" (/diagram/.git/l7r-spec-cycle/483-t29-r3-fidelity.md).

use serde_json::json;

use super::{verdict, Ctx};
use crate::protocol::Answer;

/// The prompt a later round is rewritten to, its feature's request changed since the first round; `frozen` is appended to both
/// rounds' prompts.
fn later_prompt(tag: &str, frozen: &str) -> String {
    crate::shared::log::quiet();
    let held = crate::shared::tempdir::TempDir::new(&format!("guard-round-frozen-{tag}"));
    let d = held.canonicalize().unwrap();
    let f = d.join("specs/301-x");
    std::fs::create_dir_all(f.join("request")).unwrap();
    std::fs::create_dir_all(d.join(".git")).unwrap();
    std::fs::create_dir_all(d.join("scripts/gates")).unwrap();
    crate::guards::write_executable(&d.join("scripts/gates/l7r-gate.sh"), "#!/bin/sh\ntrue\n");
    std::fs::write(f.join("spec.md"), "# 301\n\nFR-001 stands.\n").unwrap();
    std::fs::write(f.join("request.md"), "# Request\n\n> the ask\n").unwrap();
    std::fs::write(f.join("request/01-a.md"), "> part a\n").unwrap();
    let c = Ctx { tree: d.clone() };
    let send = |prompt: &str| {
        let input = json!({"session_id": "t", "transcript_path": "", "tool_input": {"subagent_type": "spec-fidelity", "prompt": prompt, "description": "x"}});
        verdict(&input, "Agent", &d.to_string_lossy(), &c).unwrap()
    };
    send(&format!("MODE 2 of specs/301-x{frozen}"));
    std::fs::write(
        f.join("spec.md"),
        "# 301\n\nFR-001 stands.\nFR-002 added.\n",
    )
    .unwrap();
    std::fs::write(
        f.join("request.md"),
        "# Request\n\n> the ask\n> the GM's later words\n",
    )
    .unwrap();
    std::fs::write(f.join("request/01-a.md"), "> part a, widened\n").unwrap();
    std::fs::write(f.join("request/02-b.md"), "> a new part\n").unwrap();
    let o = send(&format!("MODE 3 round 2 of specs/301-x{frozen}"));
    let rewrite = o.answer.iter().find_map(|a| match a {
        Answer::Rewrite(v) => v["prompt"].as_str().map(str::to_owned),
        _ => None,
    });
    rewrite.unwrap()
}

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

#[test]
fn an_unfrozen_round_still_shows_the_request_s_change() {
    let sent = later_prompt("open", "");
    assert!(sent.contains("+> the GM's later words") && sent.contains("+> a new part"));
    assert!(!sent.contains("frozen at"));
}

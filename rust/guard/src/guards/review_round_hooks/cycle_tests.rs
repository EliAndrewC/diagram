//! A later round's previous verdict is a REVIEWER's (477 T431): the session's subagent directory also holds the spec-cycle that
//! dispatches the rounds, and the cycle's transcript names the feature and is the newest file while it waits on the round. Measured:
//! 485's first plan, round 2 (2026-12-12 19:38:49Z), was handed the cycle's own "spec-cycle 485: FAITHFUL at round 3" as its
//! previous verdict, called round 1 of a new pass, and returned unreviewed; re-sent with `REVIEW_ROUND_OK` 3.5 minutes later
//! (docs/records/measurements/2026-12-12/477-t391-frozen-spec-cycles/record.md).

use std::path::Path;

use serde_json::json;

use super::{verdict, Ctx};

/// A subagent transcript `name`, its `.meta.json` naming `agent_type`, of `prompt` ending in `last`, written at `when` seconds.
fn agent(sub: &Path, name: &str, agent_type: &str, prompt: &str, last: &str, when: u64) {
    let lines = [
        json!({"message": {"role": "user", "content": prompt}}).to_string(),
        json!({"message": {"role": "assistant", "content": [{"type": "text", "text": last}]}})
            .to_string(),
    ];
    let path = sub.join(format!("{name}.jsonl"));
    std::fs::write(&path, lines.join("\n")).unwrap();
    let meta = json!({"agentType": agent_type}).to_string();
    std::fs::write(sub.join(format!("{name}.meta.json")), meta).unwrap();
    let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(when);
    let file = std::fs::File::options().write(true).open(&path).unwrap();
    file.set_modified(time).unwrap();
}

/// Round 2 of a spec-cycle's plan review, the cycle's own transcript the newest: the prompt it is rewritten to.
fn round_two() -> String {
    crate::shared::log::quiet();
    let held = crate::shared::tempdir::TempDir::new("guard-round-cycle");
    let dir = held.canonicalize().unwrap();
    let feat = dir.join("specs/301-x");
    let sub = dir.join("sess/subagents");
    std::fs::create_dir_all(&feat).unwrap();
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    std::fs::create_dir_all(dir.join("scripts/gates")).unwrap();
    crate::guards::write_executable(&dir.join("scripts/gates/l7r-gate.sh"), "#!/bin/sh\ntrue\n");
    std::fs::write(feat.join("plan.md"), "# Plan\n\nD1 stands.\n").unwrap();
    let ctx = Ctx { tree: dir.clone() };
    let transcript = dir.join("sess.jsonl").to_string_lossy().into_owned();
    let send = |prompt: &str| {
        let input = json!({"session_id": "t", "transcript_path": transcript, "tool_input": {"subagent_type": "spec-fidelity", "prompt": prompt, "description": "x"}});
        verdict(&input, "Agent", &dir.to_string_lossy(), &ctx).unwrap()
    };
    let first = "MODE 2: SPECIFICATION REVIEW of feature specs/301-x, the first plan.";
    send(&format!(
        "{first} REVIEW_ROUND_OK=\"a new plan never read\""
    ));
    agent(
        &sub,
        "agent-r1",
        "spec-fidelity",
        first,
        "D1 narrows FR-001.\n\nCHANGES REQUIRED",
        1000,
    );
    let cycle = "Feature 301 in the tree: its first plan, specs/301-x.";
    let said = "spec-cycle 301: FAITHFUL at round 3, abc1234";
    agent(&sub, "agent-cycle", "spec-cycle", cycle, said, 2000);
    std::fs::write(feat.join("plan.md"), "# Plan\n\nD1 stands, FR-001 kept.\n").unwrap();
    let o = send("MODE 2: SPECIFICATION REVIEW of feature specs/301-x, plan round 1 applied.");
    o.answer
        .iter()
        .find_map(|a| match a {
            crate::protocol::Answer::Rewrite(v) => v["prompt"].as_str().map(str::to_owned),
            _ => None,
        })
        .unwrap()
}

#[test]
fn a_cycles_own_transcript_is_no_previous_verdict() {
    let prompt = round_two();
    assert!(prompt.starts_with("MODE 3 (VERIFY) - round 2 of feature 301-x"));
    assert!(prompt.contains("D1 narrows FR-001") && !prompt.contains("spec-cycle 301: FAITHFUL"));
    assert!(!prompt.contains("NEW PASS"));
}

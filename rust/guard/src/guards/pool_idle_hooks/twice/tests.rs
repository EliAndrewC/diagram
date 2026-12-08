//! 477 T216: a `tier-cycle` dispatch for a batch whose runner-started tier-cycle still runs, or whose reply is recorded, is refused
//! at `PreToolUse`; a stranded or session-owed line, another type, another batch and the escape pass.

use std::path::Path;

use serde_json::{json, Value};

use super::super::GUARD;
use crate::protocol::{run, Event, Reply};
use crate::shared::tempdir::TempDir;

fn put(path: &Path, lines: &[Value]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let text: Vec<String> = lines.iter().map(ToString::to_string).collect();
    std::fs::write(path, format!("{}\n", text.join("\n"))).unwrap();
}

fn process(proc: &Path, pid: u64, batch: &str) {
    let at = proc.join(pid.to_string());
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("stat"), format!("{pid} (claude) S 1 2 3")).unwrap();
    std::fs::write(
        at.join("environ"),
        format!("HOME=/h\0L7R_LANE_AGENT={batch}\0"),
    )
    .unwrap();
}

fn dispatch(kind: &str, prompt: &str) -> Reply {
    let input = json!({"hook_event_name": "PreToolUse", "tool_name": "Agent", "cwd": "/elsewhere",
        "tool_input": {"subagent_type": kind, "description": "tier review", "prompt": prompt}});
    let mut event = Event {
        name: "PreToolUse".to_owned(),
        input,
    };
    run(&mut event, &[GUARD])
}

const REVIEW: &str = "/c/.git/l7r-lane/reviews/lane-9.md";
const FIXUP: &str = "/c/.git/l7r-lane/reviews/lane-9-fixup.md";

fn owed(bundle: &str, moved: Option<u64>, fixup: Option<&str>) -> Value {
    let mut l = json!({"utc": "2026-12-08T17:56:14Z", "event": "owed", "batch": "lane-9", "review": bundle,
        "line": "lane: batch lane-9 waits - its tier review is owed"});
    if let Some(pid) = moved {
        l["moved"] = json!(true);
        l["pid"] = json!(pid);
        l["agent_log"] = json!(format!("/c/.git/l7r-lane/agents/lane-9-{pid}.log"));
    }
    if let Some(c) = fixup {
        l["fixup"] = json!(c);
    }
    l
}

/// RED FIRST (477 T216, lane-331 on 2026-12-08): the runner's tier-cycle for lane-331 ran from 17:56:14Z and recorded its reply at
/// 18:11:01Z; the session's own, dispatched meanwhile, reviewed the batch again and recorded a second reply at 18:18:15Z. A session's
/// dispatch while the runner's agent lives is refused naming its pid and output, and one after the reply is recorded is refused
/// naming the record; an ended agent with no reply (the runner writes the line again for the session), a line the runner did not move,
/// another agent type and another batch pass; the escape passes with its reason and is refused bare.
#[test]
fn a_session_tier_cycle_over_the_runner_s_running_or_recorded_one_is_refused() {
    crate::shared::log::quiet();
    let dir = TempDir::new("guard-pool-idle-twice");
    let clone = dir.join("c");
    std::fs::create_dir_all(clone.join(".git")).unwrap();
    let proc = dir.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    crate::shared::env::set("POOL_IDLE_PROC", &proc);
    let lane = clone.join(".git/l7r-lane");
    let batch = json!({"utc": "2026-12-08T17:55:55Z", "event": "batch", "batch": "lane-9", "changes": ["a"]});
    let review = format!("MODE review: TREE=/t BATCH=lane-9 BUNDLE={REVIEW}");
    let check = format!("MODE check: TREE=/t BATCH=lane-9 COMMIT=cbadd88f4e BUNDLE={FIXUP}");

    // the runner's agent runs the review
    put(
        &lane.join("lane.jsonl"),
        &[batch.clone(), owed(REVIEW, Some(65213), None)],
    );
    process(&proc, 65213, "lane-9");
    let running = dispatch("tier-cycle", &review);
    assert_eq!(running.code, 2, "{}", running.stderr);
    assert!(running.stderr.contains("batch lane-9's tier review is already dispatched: the lane's runner started its tier-cycle (pid 65213, output /c/.git/l7r-lane/agents/lane-9-65213.log)"), "{}", running.stderr);
    assert_eq!(dispatch("spec-fidelity", &review).code, 0);
    assert_eq!(
        dispatch(
            "tier-cycle",
            "MODE review: TREE=/t BATCH=lane-8 BUNDLE=/r/lane-8.md"
        )
        .code,
        0
    );
    assert_eq!(
        dispatch("tier-cycle", "MODE review: no batch named").code,
        0
    );
    let escaped = dispatch(
        "tier-cycle",
        &format!("{review}\nTIER_CYCLE_OK: the runner's agent is wedged"),
    );
    assert_eq!((escaped.code, escaped.stderr.as_str()), (0, ""));
    let bare = dispatch("tier-cycle", &format!("{review}\nTIER_CYCLE_OK: x"));
    assert!(
        bare.code == 2 && bare.stderr.contains("TIER_CYCLE_OK with no reason given"),
        "{}",
        bare.stderr
    );

    // the agent ended with no reply recorded: the runner writes the line again, and the session's dispatch is the one asked
    std::fs::remove_dir_all(proc.join("65213")).unwrap();
    assert_eq!(dispatch("tier-cycle", &review).code, 0);
    // a line the runner did not move is the session's own to dispatch
    put(
        &lane.join("lane.jsonl"),
        &[batch.clone(), owed(REVIEW, None, None)],
    );
    assert_eq!(dispatch("tier-cycle", &review).code, 0);

    // the reply recorded: a second review would record a second reply
    put(
        &lane.join("findings.jsonl"),
        &[json!({"utc": "2026-12-08T18:11:01Z", "event": "reviewed", "batch": "lane-9"})],
    );
    let recorded = dispatch("tier-cycle", &review);
    assert_eq!(recorded.code, 2, "{}", recorded.stderr);
    assert!(
        recorded
            .stderr
            .contains("batch lane-9's tier review reply is already recorded"),
        "{}",
        recorded.stderr
    );

    // the fix-up's check, its bundle chosen by the prompt's BUNDLE: running, then recorded
    put(
        &lane.join("lane.jsonl"),
        &[
            batch,
            owed(REVIEW, Some(65213), None),
            owed(FIXUP, Some(4_095_389), Some("cbadd88f4e13a7907ef6")),
        ],
    );
    process(&proc, 4_095_389, "lane-9");
    let checking = dispatch("tier-cycle", &check);
    assert!(
        checking.code == 2
            && checking
                .stderr
                .contains("batch lane-9's fix-up check is already dispatched"),
        "{}",
        checking.stderr
    );
    std::fs::remove_dir_all(proc.join("4095389")).unwrap();
    assert_eq!(dispatch("tier-cycle", &check).code, 0);
    put(
        &lane.join("findings.jsonl"),
        &[
            json!({"utc": "2026-12-08T19:19:41Z", "event": "fixed", "batch": "lane-9", "commit": "cbadd88f4e13a7907ef6"}),
        ],
    );
    assert!(dispatch("tier-cycle", &check)
        .stderr
        .contains("batch lane-9's fix-up check reply is already recorded"));
    // its review's own line, named by its bundle, has no reply now: the review passes
    assert_eq!(dispatch("tier-cycle", &review).code, 0);
    crate::shared::env::unset("POOL_IDLE_ROOT");
    crate::shared::env::unset("POOL_IDLE_PROC");
}

// A builder dispatched as a TOP-LEVEL session (499 T74): no `agent_id`, no lane runner's marker, its own transcript's first prompt
// a `BUILDER-BRIEF` block. On 2026-12-21 499 T68's measurement builder in a held pool tree was refused its scripts over
// `.git/l7r-events` as the coordinator's; these cases would catch that refusal coming back, and a coordinator that pastes a brief
// later in its own conversation passing as a builder.

use std::fmt::Write as _;
use std::path::Path;

use serde_json::json;

use super::{ask, event, pool_tree, put, refused, world};
use l7r_hooks::protocol::Answer;

// The script over the event logs the measurement builder was refused.
const SCRIPT: &str = "python3 - <<'PY'\nimport json\nrows=[json.loads(l) for l in open('.git/l7r-events/461-landing-lane.jsonl')]\nprint(len(rows))\nPY";

// A headless transcript at `path`: the sdk-cli preamble rows that carry no message, then `rows` as user prompts in order.
fn transcript(path: &Path, rows: &[&str]) {
    let mut text = String::new();
    for kind in ["agent-setting", "queue-operation"] {
        let _ = writeln!(text, "{}", json!({ "type": kind }));
    }
    for r in rows {
        let row = json!({"type": "user", "message": {"role": "user", "content": r}});
        let _ = writeln!(text, "{row}");
    }
    put(path, &text);
}

// A top-level session's Bash call of `cmd` in `cwd`, its transcript `own`.
fn top_level(clone: &Path, cwd: &Path, own: &Path, cmd: &str) -> Vec<Answer> {
    let mut e = event("Bash", &json!({ "command": cmd }), cwd);
    e.input["transcript_path"] = json!(own);
    e.input["session_id"] = json!("f84519a3");
    ask(&e, clone, 1000.0)
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.main_session_alone.
#[test]
fn a_top_level_session_briefed_as_a_builder_is_not_the_coordinator() {
    let (dir, clone) = world("briefed");
    let tree = pool_tree(&dir);
    let own = dir.path().join("sess-builder.jsonl");
    let brief = format!(
        "BUILDER-BRIEF 499 T68 KIND=measurement JOBS=1 TREE={}\nBlocks: none",
        tree.display()
    );
    transcript(&own, &[&brief]);
    assert!(top_level(&clone, &tree, &own, SCRIPT).is_empty());
    let edit_code = "echo x > rust/guard/src/lib.rs";
    assert!(top_level(&clone, &clone, &own, edit_code).is_empty());
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.main_session_alone.
#[test]
fn the_coordinator_is_held_whatever_brief_its_later_prompts_carry() {
    let (dir, clone) = world("unbriefed-top");
    let own = dir.path().join("sess-main.jsonl");
    let later = "BUILDER-BRIEF 499 T68 KIND=measurement JOBS=1 TREE=/x/b1";
    transcript(&own, &["what is the lane doing?", later]);
    assert!(refused(
        &top_level(&clone, &clone, &own, SCRIPT),
        "a script over the lane's logs"
    ));
    // a transcript that is missing or not given holds no brief
    let gone = dir.path().join("none.jsonl");
    assert!(refused(
        &top_level(&clone, &clone, &gone, SCRIPT),
        "BLOCKED"
    ));
    assert!(refused(
        &ask(
            &event("Bash", &json!({ "command": SCRIPT }), &clone),
            &clone,
            1000.0
        ),
        "BLOCKED"
    ));
}

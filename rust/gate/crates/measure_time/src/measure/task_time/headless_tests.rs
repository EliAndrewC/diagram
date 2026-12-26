// A headless run-list builder - the lane runner's own `claude` session in a pool tree, its lines logged with no task under
// whatever feature the tree's hooks fell back to - is booked to the task its brief's marker names, its turns a builder's and
// its span the task's builder minutes.

use std::fmt::Write as _;
use std::path::Path;

use serde_json::{json, Value};

use super::super::events::ts;
use super::tests::args;
use super::*;

fn put(dir: &Path, rel: &str, lines: &[Value]) {
    let p = dir.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    let text = lines.iter().fold(String::new(), |mut t, v| {
        let _ = writeln!(t, "{v}");
        t
    });
    std::fs::write(p, text).unwrap();
}

// The headless session `h`'s line at 10:<mm:ss>, logged under feature 491 with no task, as the hooks write a runner builder's.
fn line(at: &str, ev: &str, tool: &str, id: &str) -> Value {
    let mut v =
        json!({"t": format!("2026-11-25T10:{at}Z"), "sid": "h", "ev": ev, "fallback": true});
    if !tool.is_empty() {
        v["tool"] = json!(tool);
        v["id"] = json!(id);
    }
    v
}

fn world(first: &Value) -> (l7r_os::tempdir::TempDir, String) {
    let d = l7r_gate_core::ci::fixtures::no_repo("task-time-headless");
    put(
        &d,
        "root/.git/l7r-events/477-x.jsonl",
        &[
            json!({"t": "2026-11-25T10:05:00Z", "ev": "Phase", "src": "land", "step": "end", "t0": "2026-11-25T10:04:30Z",
            "t1": "2026-11-25T10:05:00Z", "sid": "s", "tasks": ["T9"], "landed": true}),
        ],
    );
    put(
        &d,
        "root/.git/l7r-events/491-y.jsonl",
        &[
            line("01:00", "UserPromptSubmit", "", ""),
            line("01:10", "PreToolUse", "Read", "r1"),
            line("01:11", "PostToolUse", "Read", "r1"),
            // 20 s waiting on a prompt, no builder minute
            line("01:30", "Stop", "", ""),
            line("01:50", "UserPromptSubmit", "", ""),
            line("03:00", "PreToolUse", "Edit", "e1"),
            line("03:01", "PostToolUse", "Edit", "e1"),
            line("04:00", "Stop", "", ""),
        ],
    );
    put(
        &d,
        "home/-diagram--worktrees-b7/h.jsonl",
        &[
            json!({"type": "agent-setting", "agentSetting": "builder", "sessionId": "h"}),
            json!({"type": "user", "message": {"role": "user", "content": first}}),
        ],
    );
    crate::layout_world::coordinator_of(&d.join("root"));
    let root = d.join("root").display().to_string();
    (d, root)
}

fn report(first: &Value) -> String {
    let (d, root) = world(first);
    let r = cli(
        &args(&[
            "--root",
            &root,
            "--since",
            "2026-11-25T10:00:00Z",
            "--until",
            "2026-11-25T10:06:00Z",
        ]),
        &d.join("home"),
        ts("2026-11-25T10:30:00Z").unwrap(),
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    r.stdout
}

const BRIEF: &str =
    "BUILDER-BRIEF 477 T9 KIND=fix JOBS=1 TREE=/diagram/.worktrees/b7\nBlocks: none";

#[test]
fn a_headless_builder_is_booked_to_its_briefs_task() {
    // the prompt as a string, and as the blocks a `claude -p` transcript may hold
    for first in [json!(BRIEF), json!([{"type": "text", "text": BRIEF}])] {
        let out = report(&first);
        assert!(out.contains("| 477-x T9 | 10:05 | 1 | 2.7 |"), "{out}");
        let section = out.split("## 477-x T9").nth(1).unwrap_or_default();
        // its own path is its builder minutes, the 20 s it waited on a prompt in neither
        for want in [
            "| builders: reading code |",
            "| builders: writing code |",
            "Its own path (451 T512): 2.7 min.",
            "its builders stopped (451 T512): 0.0 min",
        ] {
            assert!(section.contains(want), "{want}\n---\n{out}");
        }
        assert!(!out.contains("main session: reading code"), "{out}");
    }
}

// A session whose first prompt is no brief's marker - the coordinator's, one that only mentions the marker, or none - stays its log's.
#[test]
fn a_session_with_no_marker_is_left_as_logged() {
    for first in [
        json!("work the lane"),
        json!("about BUILDER-BRIEF 477 T9 lines"),
        json!(7),
    ] {
        let out = report(&first);
        let left = out.contains("| 477-x T9 | 10:05 | 0 | 0.0 |");
        assert!(left, "{first}\n---\n{out}");
    }
}

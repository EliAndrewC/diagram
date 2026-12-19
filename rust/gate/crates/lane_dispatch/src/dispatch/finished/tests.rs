// 494 T90: what reads as a builder's final message ([`super::last_word`]), and the tier's repair builder ended on it; the run
// list's and the fix-up's own cases, red first, are `dispatch/run/tests/finished.rs`.

use std::path::Path;
use std::process::Command;

use l7r_base::tempdir::TempDir;
use serde_json::{json, Value};

use super::{last_word, reap, FINAL, TAIL};
use crate::dispatch::builder::FIELD;
use crate::log;

const TREE: &str = "/diagram/.worktrees/b4";
const DIR: &str = ".claude/projects/-diagram--worktrees-b4";

fn said(at: &str, text: &str) -> Value {
    json!({"type": "assistant", "timestamp": at, "message": {"stop_reason": "end_turn", "content": [{"type": "text", "text": text}]}})
}

fn put(home: &Path, name: &str, text: &str) {
    let dir = home.join(DIR);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(name), text).unwrap();
}

#[test]
fn the_final_message_is_read_past_a_sub_agent_s_lines_and_from_a_long_transcript_s_end() {
    let t = TempDir::new("t90-last-word");
    let read = |since: f64| last_word(t.path(), t.path(), TREE, since);
    // no transcript, then an empty one
    assert_eq!(read(0.0), None);
    put(t.path(), "s.jsonl", "");
    assert_eq!(read(0.0), None);
    let at = l7r_base::iso::parse("2026-12-19T14:50:55Z").unwrap();
    let mut side = said("2026-12-19T14:50:56Z", "a sub-agent's word");
    side["isSidechain"] = json!(true);
    let long = "x".repeat(usize::try_from(TAIL).unwrap());
    let text = format!(
        "{long}\n{}\n{side}\n",
        said("2026-12-19T14:50:55Z", "Done.\n**STATE: 496 T34**")
    );
    put(t.path(), "s.jsonl", &text);
    // a file that is no transcript beside it is passed over
    put(t.path(), "note.txt", "x\n");
    assert_eq!(read(at), Some(at));
    assert_eq!(read(at + 1.0), None);
    // a time that does not read
    put(
        t.path(),
        "s.jsonl",
        &format!("{}\n", said("soon", "STATE: x")),
    );
    assert_eq!(read(0.0), None);
}

// The correctness tier's repair builder, its marker its line's own, ended on its final message, its move keyed by its repair.
#[test]
fn a_tier_s_repair_builder_is_ended_on_its_final_message() {
    use std::os::unix::process::CommandExt as _;
    let t = TempDir::new("t90-tier");
    let common = t.path().join("common");
    std::fs::create_dir_all(&common).unwrap();
    let mut child = Command::new("sleep")
        .arg("300")
        .env(l7r_lane::lane_wake::agent::ENV, "check-7-r1")
        .process_group(0)
        .spawn()
        .unwrap();
    let pid = child.id();
    let proc = Path::new("/proc");
    let lives = l7r_base::poll::until(
        std::time::Duration::from_secs(15),
        std::time::Duration::from_millis(10),
        || l7r_lane::lane_wake::agent::lives(proc, u64::from(pid), "check-7-r1"),
    );
    let out = t.path().join("7.log").to_string_lossy().into_owned();
    let line = json!({"tier": "check", "id": "check-7", "repair": "r1", "line": "x", "moved": true, "pid": pid, "agent_log": out, "agent": "check-7-r1", FIELD: TREE});
    log::append(&common, "2026-12-19T14:00:00Z", "owed", &line).unwrap();
    put(
        t.path(),
        "s.jsonl",
        &format!("{}\n", said("2026-12-19T14:50:55Z", "STATE: r1")),
    );
    let none = reap(&common, "no time", proc, t.path(), 30.0);
    let made = reap(&common, "2026-12-19T14:51:30Z", proc, t.path(), 30.0);
    // the test's own child, ended by the reap or here
    let _ = child.kill();
    let _ = child.wait();
    assert!(lives && none.is_empty(), "{lives} {none:?}");
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["why"], FINAL);
    assert_eq!(made[0]["repair"], "r1");
}

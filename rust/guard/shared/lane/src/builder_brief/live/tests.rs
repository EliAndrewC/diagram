// GUARD_EDIT_OK: 477 T489 - the live builders' own tests
use std::path::Path;
use std::time::{Duration, SystemTime};

use super::{live, prompt, session_dir, Live, LIVE_SECS};

fn agent(dir: &Path, id: &str, first: &str, ago: u64) {
    let file = dir.join(format!("agent-{id}.jsonl"));
    std::fs::write(&file, format!("{first}\n{{}}\n")).unwrap();
    let at = SystemTime::now() - Duration::from_secs(ago);
    std::fs::File::options()
        .append(true)
        .open(file)
        .unwrap()
        .set_modified(at)
        .unwrap();
}

// A briefed agent moved within the bound is live, with its marker and silence; one past it, one with no marker, a meta file and
// an unreadable directory are not.
#[test]
fn a_briefed_agent_whose_transcript_moved_within_the_bound_is_live() {
    let d = l7r_base::tempdir::TempDir::new("live-builders");
    let dir = d.join("s1/subagents");
    std::fs::create_dir_all(&dir).unwrap();
    let marked = |tree: &str| {
        serde_json::json!({"type": "user", "message": {"content": [{"type": "text",
            "text": format!("AGENT_PREFIX_OK: x\nBUILDER-BRIEF 477 T440 KIND=fix JOBS=1 TREE={tree}")}]}})
        .to_string()
    };
    agent(&dir, "b", &marked("/w/b4"), 30);
    agent(&dir, "a", &marked("/w/b1"), 0);
    agent(&dir, "old", &marked("/w/b2"), 2_000);
    agent(&dir, "plain", r#"{"message":{"content":"a review"}}"#, 0);
    std::fs::write(dir.join("agent-b.meta.json"), "{}").unwrap();
    let found = live(&dir, Duration::from_secs(LIVE_SECS), SystemTime::now());
    let ids: Vec<&str> = found.iter().map(|l| l.id.as_str()).collect();
    assert_eq!(ids, ["a", "b"]);
    let b: &Live = &found[1];
    assert_eq!(b.marker.tree, Path::new("/w/b4"));
    let (line, want) = (
        b.line(),
        "- b 477 T440: live in /w/b4, its transcript moved 3",
    );
    assert!(line.starts_with(want), "{line}");
    assert!(live(&d.join("none"), Duration::from_secs(1), SystemTime::now()).is_empty());
    assert_eq!(prompt(&d.join("none.jsonl")), "");
    assert_eq!(prompt(&dir.join("agent-plain.jsonl")), "a review");
    // the session's directory, by its id under any project
    std::fs::create_dir_all(d.join("projects/-p/s1/subagents")).unwrap();
    assert_eq!(
        session_dir(&d, "s1"),
        Some(d.join("projects/-p/s1/subagents"))
    );
    assert_eq!(session_dir(&d, "s2"), None);
    assert_eq!(session_dir(&d, ""), None);
    assert_eq!(session_dir(&d.join("none"), "s1"), None);
}

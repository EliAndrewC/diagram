//! A page session booked as a builder's family is (471 T08): the sessions its runner's log started, their lines and open calls,
//! their task and the open session's context; its agents are its own, never the session's.

use super::*;

fn page_world() -> l7r_shared::tempdir::TempDir {
    let d = crate::checks::scratch("task-progress-paged");
    let of = |v: Value, sid: &str| with(v, &json!({"sid": sid}));
    let lines = vec![
        // the main session's own call: never the page session's
        call("PreToolUse", "05:00", "Read", "m1", "", "T1"),
        call("PostToolUse", "05:10", "Read", "m1", "", "T1"),
        // the first brief's session, ended
        of(
            json!({"t": at("10:00"), "ev": "UserPromptSubmit", "task": "T3"}),
            "ps1",
        ),
        of(call("PreToolUse", "11:00", "Read", "a1", "", "T3"), "ps1"),
        of(call("PostToolUse", "11:30", "Read", "a1", "", "T3"), "ps1"),
        // the open session: a make run, an agent of its own, and a Bash call open now
        of(
            json!({"t": at("20:00"), "ev": "UserPromptSubmit", "task": "T3"}),
            "ps2",
        ),
        of(
            with(
                call("PreToolUse", "21:00", "Bash", "q1", "", "T3"),
                &json!({"make": "quick"}),
            ),
            "ps2",
        ),
        of(
            with(
                call("PostToolUse", "23:00", "Bash", "q1", "", "T3"),
                &json!({"make": "quick"}),
            ),
            "ps2",
        ),
        of(
            agent("SubagentStart", "24:00", "rrrrrrrr9", "research-pass", "T3"),
            "ps2",
        ),
        of(
            call("PreToolUse", "29:00", "Bash", "open1", "", "T3"),
            "ps2",
        ),
    ];
    put(&d, "root/.git/l7r-events/451-x.jsonl", &lines);
    std::fs::create_dir_all(d.join("root/.git/page-sessions")).unwrap();
    std::fs::write(
        d.join("root/.git/page-sessions/run-p3.log"),
        "started ps1 p3-write.md\nended ps1 rc=0\nstarted ps2 p3-check.md\n",
    )
    .unwrap();
    let cmd = |id: &str, c: &str| json!({"message": {"content": [{"type": "tool_use", "id": id, "name": "Bash", "input": {"command": c}}]}});
    let usage = json!({"type": "assistant", "message": {"role": "assistant", "usage": {"input_tokens": 1000, "cache_read_input_tokens": 50_000, "cache_creation_input_tokens": 9000}}});
    put(
        &d,
        "home/p/ps2.jsonl",
        &[cmd("q1", "make quick"), cmd("open1", "ls"), usage],
    );
    crate::layout_world::coordinator_of(&d.join("root"));
    d
}

#[test]
fn a_page_session_is_booked_by_its_sessions_lines() {
    let d = page_world();
    let v = seen(&d);
    assert_eq!(v.pages.len(), 1, "{:?}", v.pages);
    let p = &v.pages[0];
    assert!(
        p.line.starts_with("page session run-p3: in p3-check.md, "),
        "{}",
        p.line
    );
    assert!(p.line.ends_with("1 of its briefs ended"), "{}", p.line);
    assert_eq!(p.task, "451 T3");
    assert_eq!(p.open.as_deref(), Some("ps2"));
    assert_eq!(p.ctx, Some((60_000, "its transcript's last call")));
    let row = |cat: &str| p.rows.iter().find(|r| r.0 == cat).map(|r| r.1);
    // its make run, its agent to the moment, and its call open now closed at the moment: the booking's own categories
    assert_eq!(row("tests"), Some(120.0));
    assert_eq!(row("research and page sessions"), Some(360.0));
    assert_eq!(row("shell reads and file edits"), Some(60.0));
    // its agent is its own, not one the session dispatched
    assert!(v.others.is_empty(), "{:?}", v.others);
    let text = render::render(&v);
    for part in [
        "## Page session: 451 T3\n\n- page session run-p3: in p3-check.md, ",
        "- its session ps2 now: context 60k of the 300k cap (20%, its transcript's last call)",
        "Its minutes so far, from its sessions' lines:",
        "- no review agent of the session's own",
    ] {
        assert!(text.contains(part), "{part}\n{text}");
    }
}

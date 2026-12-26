// The soft cap's stop and its raise written as `Phase` lines of `src` `soft-cap` beside a main session's `Stop` or `UserPromptSubmit`
// line, each once, from the cap's own state (`soft_cap.rs`).

use serde_json::{json, Value};

use super::super::append;
use super::clone;

fn lines(log: &std::path::Path) -> Vec<Value> {
    std::fs::read_to_string(log)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn capped(lines: &[Value]) -> Vec<(String, Value)> {
    lines
        .iter()
        .filter(|l| l["src"] == "soft-cap")
        .map(|l| (l["step"].as_str().unwrap().to_owned(), l["cap"].clone()))
        .collect()
}

// The wind-down note's file is a `stop` at its own time with its cap, week end and account; each account's cap set a `cap` line at
// its `set_at`; a second turn edge with nothing new writes nothing; a raise writes its new cap; a subagent's line and a tool call's
// read nothing; no cap state, no line.
// Asserts HOOK_EVENTS_LOGGED.other_lines_kept.
#[test]
fn the_soft_caps_stop_and_raise_are_lines_of_the_log_each_once() {
    let d = clone("soft-cap");
    let cwd = d.to_string_lossy().into_owned();
    let caps = d.join("cap-state");
    std::fs::create_dir_all(&caps).unwrap();
    let dir = caps.to_string_lossy().into_owned();
    let env = move |k: &str| (k == "USAGE_CAP_DIR").then(|| dir.clone());
    let ev = |e: &str| json!({"hook_event_name": e, "session_id": "s:1", "cwd": cwd});
    // nothing in the cap's state: the session's own line alone
    let log = append(&ev("Stop"), "2026-12-01T12:24:30.000Z", &d, &env).unwrap();
    assert!(capped(&lines(&log)).is_empty());
    std::fs::write(
        caps.join("warned-s_1.json"),
        r#"{"cap": 70, "resets_at": 1765000000.0}"#,
    )
    .unwrap();
    std::fs::write(
        caps.join("latest-s_1.json"),
        r#"{"account": {"uuid": "u1"}}"#,
    )
    .unwrap();
    std::fs::write(
        caps.join("caps.json"),
        r#"{"u1": {"cap": 70, "set_at": 1764590000.0}}"#,
    )
    .unwrap();
    // a tool call and a subagent's stop read nothing
    append(
        &json!({"hook_event_name": "PreToolUse", "session_id": "s:1", "cwd": cwd, "tool_name": "Read", "tool_use_id": "x"}),
        "T",
        &d,
        &env,
    );
    let mut sub = ev("Stop");
    sub["agent_id"] = json!("a1");
    append(&sub, "T", &d, &env);
    assert!(capped(&lines(&log)).is_empty());
    append(&ev("Stop"), "2026-12-01T12:24:31.000Z", &d, &env);
    append(
        &ev("UserPromptSubmit"),
        "2026-12-01T12:59:47.000Z",
        &d,
        &env,
    );
    let all = lines(&log);
    assert_eq!(
        capped(&all),
        [
            ("stop".to_owned(), json!(70)),
            ("cap".to_owned(), json!(70))
        ]
    );
    let stop = all.iter().find(|l| l["step"] == "stop").unwrap();
    assert_eq!(
        (&stop["ev"], &stop["sid"], &stop["account"], &stop["resets"]),
        (
            &json!("Phase"),
            &json!("s:1"),
            &json!("u1"),
            &json!(1_765_000_000.0)
        )
    );
    assert_eq!(stop["t0"], stop["t"]);
    let set = all.iter().find(|l| l["step"] == "cap").unwrap();
    assert_eq!(
        (&set["t"], &set["account"]),
        (&json!("2025-12-01T11:53:20.000Z"), &json!("u1"))
    );
    // the cap raised; an account's cap with no time it was set is no line
    std::fs::write(
        caps.join("caps.json"),
        r#"{"u1": {"cap": 80, "set_at": 1764594720.0}, "u2": {"cap": 90}}"#,
    )
    .unwrap();
    append(
        &ev("UserPromptSubmit"),
        "2026-12-01T13:15:01.000Z",
        &d,
        &env,
    );
    assert_eq!(
        capped(&lines(&log)).last().unwrap(),
        &("cap".to_owned(), json!(80))
    );
    assert_eq!(capped(&lines(&log)).len(), 3);
    // the cap switched off is a cap set too, a number left beside it or not
    std::fs::write(
        caps.join("caps.json"),
        r#"{"u1": {"off": true, "cap": 80, "set_at": 1764595000.0}}"#,
    )
    .unwrap();
    append(&ev("Stop"), "2026-12-01T13:20:00.000Z", &d, &env);
    assert_eq!(
        capped(&lines(&log)).last().unwrap(),
        &("cap".to_owned(), json!("off"))
    );
    assert_eq!(capped(&lines(&log)).len(), 4);
}

// A tool built in a builder's tree that had not changed it is said once.

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::{found, KIND, SHOWN, WINDOW_S};

fn at(t: &str) -> f64 {
    karo_os::iso::parse(&format!("2026-12-25T{t}Z")).unwrap()
}

// A build's `Phase` line that ended at `to` after a minute, its reason `why`.
fn line(to: &str, why: &str, task: &Value) -> String {
    let from = super::super::stamp(at(to) - 60.0);
    json!({"ev": "Phase", "step": "tool-build", "t0": from, "t1": format!("2026-12-25T{to}Z"), "clone": "/d/.worktrees/b7",
        "name": "karo-gate", "kept_why": why, "task": task})
    .to_string()
}

// Asserts TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built.
#[test]
fn a_needless_build_is_said_once_and_a_needed_one_never() {
    let events = TempDir::new("watchdog-needless");
    // the logs' own times are the clock's, so the checks stand before them
    let write = |lines: &[String]| {
        std::fs::write(events.join("standalone.jsonl"), lines.join("\n")).unwrap();
    };
    let now = at("18:00:00");
    assert_eq!(found(&events.join("none"), &[], now), None);
    let spare = "own build asked (tool unchanged)";
    let needed = line("17:30:00", "own build asked", &json!("S1"));
    let torn = r#"{"ev":"Phase","t0":"x","kept_why":"a (tool unchanged)"}"#.to_owned();
    let told = line("17:31:00", "(tool unchanged) told of", &json!("S1"));
    let old = line("15:00:00", spare, &json!("S1"));
    // one its builder gave a reason for, a reason that ends as an unreasoned line does among them
    let because = |why: &str| {
        let kept = format!("own build asked (tool unchanged, built for: {why})");
        line("17:32:00", &kept, &json!("S1736"))
    };
    let given = because("the timing needs the changed guard beside the old one");
    let odd = because("a line saying (tool unchanged)");
    write(&[needed.clone(), torn, told, old, given, odd]);
    assert_eq!(found(&events, &[], now), None);
    write(&[needed, line("17:40:00", spare, &json!("S9"))]);
    let one = found(&events, &[], now).unwrap();
    assert_eq!(one.kind, KIND);
    let want = "karo-gate in b7 (S9), 60 s: own build asked -";
    assert!(one.line.contains(want), "{}", one.line);
    let all = super::super::filing::of(&one);
    assert_eq!(
        (all.len(), all[0].header().as_str()),
        (1, "watch: needless-tool-build")
    );
    let note = &all[0].note;
    assert!(note.ends_with("(S9), 60 s: own build asked"), "{note}");
    let said = [
        json!({"event": "start"}),
        json!({"event": "wake", "found": [{"kind": KIND, "evidence": one.evidence}]}),
    ];
    assert_eq!(found(&events, &said, now), None);
    // one that ends later is said, the first left out
    let next = line("17:50:00", "no kept build (tool unchanged)", &Value::Null);
    write(&[line("17:40:00", spare, &json!("S9")), next]);
    let two = found(&events, &said, now).unwrap();
    assert_eq!(two.evidence["builds"], 1);
    assert!(two.line.contains("(no task named)"), "{}", two.line);
}

// Asserts TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built.
#[test]
fn many_are_counted_past_the_first_few_and_an_old_log_is_not_read() {
    let events = TempDir::new("watchdog-needless-many");
    let all: Vec<String> = (10..16)
        .map(|m| line(&format!("17:{m}:00"), "x (tool unchanged)", &json!("S1")))
        .collect();
    let file = events.join("standalone.jsonl");
    std::fs::write(&file, all.join("\n")).unwrap();
    let got = found(&events, &[], at("18:00:00")).unwrap();
    let more = format!("; {} more -", 6 - SHOWN);
    assert!(got.line.contains(&more), "{}", got.line);
    let old =
        std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(at("18:00:00") - WINDOW_S - 1.0);
    let f = std::fs::File::options().write(true).open(&file).unwrap();
    f.set_modified(old).unwrap();
    assert_eq!(found(&events, &[], at("18:00:00")), None);
}

// The within-log rule on a scratch clone. A builder described `449 sheet bundle (fresh 3): ...`, whose prompt opens `449 bundle T312,
// T313: ...`, has its lines booked to the mark, T317, and so has a review it launched; all are re-booked to T312. Left as they are: its
// own later step's T313, a line from when T317 was not the mark, a main-session line, a builder whose description names a task, one whose
// reading names another feature, and a session with no `subagents` directory. A dry run writes nothing, a second run changes nothing, and
// the plain re-file (no `--by-builder`) re-tasks none.

use karo_gate_core::ci::fixtures::task_files;
use std::path::Path;

use serde_json::Value;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn ids(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|l| match serde_json::from_str::<Value>(l) {
            Ok(v) => format!(
                "{}:{}",
                v["id"].as_str().unwrap_or("-"),
                v["task"].as_str().unwrap_or("-")
            ),
            Err(_) => "junk".into(),
        })
        .collect()
}

fn prompt(path: &Path, first: &str) {
    put(
        path,
        &format!(
            "{}\n",
            serde_json::json!({"type": "user", "message": {"role": "user", "content": first}})
        ),
    );
}

const LOG: &str = concat!(
    // the bundle builder's lines on the mark: its own, its start, its dispatch, and a review it launched
    "{\"t\":\"2026-11-23T01:10:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"b1\",\"by\":\"abund\",\"task\":\"T317\"}\n",
    "{\"t\":\"2026-11-23T01:06:32Z\",\"sid\":\"s1\",\"ev\":\"SubagentStart\",\"id\":\"b2\",\"aid\":\"abund\",\"task\":\"T317\"}\n",
    "{\"t\":\"2026-11-23T01:06:32Z\",\"sid\":\"s1\",\"ev\":\"PostToolUse\",\"tool\":\"Agent\",\"id\":\"b3\",\"aid\":\"abund\",\"task\":\"T317\"}\n",
    "{\"t\":\"2026-11-23T01:20:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"b4\",\"by\":\"arev\",\"task\":\"T317\"}\n",
    // left: its own later step's task, a T317 line from before T317 was the mark, the main session's own, a briefed builder's,
    // another feature's builder, a session with no subagents directory, no time, no task, junk
    "{\"t\":\"2026-11-23T01:30:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"k1\",\"by\":\"abund\",\"task\":\"T313\"}\n",
    "{\"t\":\"2026-11-22T00:00:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"k2\",\"by\":\"abund\",\"task\":\"T317\"}\n",
    "{\"t\":\"2026-11-23T01:10:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"k3\",\"task\":\"T317\"}\n",
    "{\"t\":\"2026-11-23T01:10:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"k4\",\"by\":\"anamed\",\"task\":\"T317\"}\n",
    "{\"t\":\"2026-11-23T01:10:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"k5\",\"by\":\"aother\",\"task\":\"T317\"}\n",
    "{\"t\":\"2026-11-23T01:10:00Z\",\"sid\":\"s2\",\"ev\":\"PreToolUse\",\"id\":\"k6\",\"by\":\"abund\",\"task\":\"T317\"}\n",
    "{\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"k7\",\"by\":\"abund\",\"task\":\"T317\"}\n",
    "{\"t\":\"2026-11-23T01:10:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"k8\",\"by\":\"abund\"}\n",
    "junk\n",
);

fn world(d: &Path) -> std::path::PathBuf {
    task_files(
        &d.join("specs/open/features/449-b"),
        "- [ ] T300 a\n- [ ] T312 b\n- [ ] T313 c\n- [ ] T317 d\n",
    );
    task_files(&d.join("specs/open/features/451-a"), "- [ ] T26 y\n");
    put(
        &d.join(".git/task-starts.jsonl"),
        concat!(
            "{\"feature\": \"449-b\", \"task\": \"T300\", \"utc\": \"2026-11-21T00:00:00Z\"}\n",
            "{\"feature\": \"449-b\", \"task\": \"T317\", \"utc\": \"2026-11-23T00:00:00Z\"}\n",
        ),
    );
    let sub = d.join("projects/p/s1/subagents");
    put(
        &sub.join("agent-abund.meta.json"),
        r#"{"description":"449 sheet bundle (fresh 3): verify, closing","toolUseId":"tub","spawnDepth":1}"#,
    );
    prompt(
        &sub.join("agent-abund.jsonl"),
        "449 bundle T312, T313, a fresh builder\nthe rest",
    );
    put(
        &sub.join("agent-arev.meta.json"),
        r#"{"description":"spec-fidelity of the sheet","spawnDepth":2,"parentAgentId":"abund"}"#,
    );
    put(
        &sub.join("agent-anamed.meta.json"),
        r#"{"description":"449 T300: the bridge","spawnDepth":1}"#,
    );
    put(
        &sub.join("agent-aother.meta.json"),
        r#"{"description":"451 bundle: two","spawnDepth":1}"#,
    );
    prompt(&sub.join("agent-aother.jsonl"), "451 bundle T26");
    let log = d.join("events/449-b.jsonl");
    put(&log, LOG);
    log
}

fn run(d: &Path, extra: &[&str]) -> crate::Reply {
    let root = d.display().to_string();
    let dir = d.join("events").display().to_string();
    let projects = d.join("projects").display().to_string();
    let mut a = vec!["--root", &root, "--dir", &dir, "--projects", &projects];
    a.extend_from_slice(extra);
    super::super::cli_in(&args(&a), karo_text::env::Rooted::with(".", &[]).reader())
}

#[test]
fn a_builders_lines_on_the_mark_go_to_its_readings_task_once() {
    let d = karo_gate_core::ci::fixtures::no_repo("measure-refile-by-builder");
    let log = world(&d);
    // the plain re-file re-tasks nothing within a log
    let plain = run(&d, &["--dry-run"]);
    assert!(!plain.stdout.contains("re-tasked"), "{}", plain.stdout);
    let dry = run(&d, &["--by-builder", "--dry-run"]);
    assert_eq!(dry.code, 0, "{}", dry.stderr);
    assert!(
        dry.stdout.contains(
            "refile: 449-b: 4 lines re-tasked within the log to their builder's task (471 T01)\n"
        ),
        "{}",
        dry.stdout
    );
    assert_eq!(std::fs::read_to_string(&log).unwrap(), LOG);
    let r = run(&d, &["--by-builder"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        ids(&log),
        [
            "b1:T312", "b2:T312", "b3:T312", "b4:T312", "k1:T313", "k2:T317", "k3:T317", "k4:T317",
            "k5:T317", "k6:T317", "k7:T317", "k8:-", "junk"
        ]
    );
    let again = run(&d, &["--by-builder"]);
    assert!(!again.stdout.contains("re-tasked"), "{}", again.stdout);
}

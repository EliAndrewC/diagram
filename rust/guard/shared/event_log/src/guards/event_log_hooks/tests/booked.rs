// An edit is booked to the task that the editing agent's own brief names, and only the main session's own lines to the clone's last
// started task (the mark, below). An agent described by its bundle alone, with its tasks on its prompt's first line, would
// otherwise have its edits booked to whatever task was started last, and its own landing would be refused for carrying another
// task's edits.

use std::path::Path;

use serde_json::{json, Value};

use super::super::append;
use super::{clone, last_line, none, session_files};
use crate::agents::{agent_builder, page_session_brief};

// A clone at work on 451-a, its last started task T09; a bundle builder `abun`, whose description names no task and whose prompt's
// first line names T05 and T06; a review `arev` that this builder launched; and an agent `aloose` for which nothing names a task.
struct World {
    d: karo_os::tempdir::TempDir,
    transcript: String,
}

impl World {
    fn new(tag: &str) -> Self {
        let d = clone(tag);
        std::fs::create_dir_all(d.join("specs/open/features/451-a")).unwrap();
        std::fs::write(
            d.join(".tooling/feature.json"),
            r#"{"feature_directory": "specs/open/features/451-a"}"#,
        )
        .unwrap();
        std::fs::write(
            d.join(".git/task-starts.jsonl"),
            concat!(
                "{\"feature\": \"451-a\", \"task\": \"T05\", \"utc\": \"2026-11-22T01:00:00Z\"}\n",
                "{\"feature\": \"451-a\", \"task\": \"T09\", \"utc\": \"2026-11-22T02:00:00Z\"}\n",
            ),
        )
        .unwrap();
        let transcript = session_files(
            &d,
            "abun",
            r#"{"description":"451 sheet bundle (fresh 3): verify, the reviews, closing","spawnDepth":1}"#,
        );
        let first = json!({"type": "user", "message": {"role": "user", "content": "451 bundle T05, T06, a fresh builder\nT09 is another's"}});
        std::fs::write(
            d.join("projects/s1/subagents/agent-abun.jsonl"),
            format!("{first}\n"),
        )
        .unwrap();
        session_files(
            &d,
            "arev",
            r#"{"description":"building-review of the sheet","spawnDepth":2,"parentAgentId":"abun"}"#,
        );
        session_files(
            &d,
            "aloose",
            r#"{"description":"read the log","spawnDepth":1}"#,
        );
        Self { d, transcript }
    }

    fn call(&self, by: Option<&str>, tool: &str, input: &Value) -> Value {
        let mut p = json!({"hook_event_name": "PostToolUse", "cwd": self.d.to_string_lossy(), "session_id": "s1",
            "transcript_path": self.transcript, "tool_name": tool, "tool_use_id": "tu", "tool_input": input});
        if let Some(a) = by {
            p["agent_id"] = json!(a);
        }
        p
    }

    fn edit(&self, by: Option<&str>) -> Value {
        self.call(
            by,
            "Edit",
            &json!({"file_path": self.d.join("src/a.rs"), "old_string": "a", "new_string": "b"}),
        )
    }

    // The log `p`'s line went to and its task, with the environment `env`.
    fn booked(&self, p: &Value, env: &dyn Fn(&str) -> Option<String>) -> (String, Option<String>) {
        let log = append(p, "2026-11-22T03:00:00.000Z", &self.d, env).unwrap();
        let row = last_line(&log);
        (
            log.file_stem().unwrap().to_string_lossy().into_owned(),
            row.get("task").and_then(Value::as_str).map(str::to_owned),
        )
    }
}

fn at(task: Option<&str>) -> (String, Option<String>) {
    ("451-a".to_owned(), task.map(str::to_owned))
}

// A bundle builder's edit, made while the mark names T09, is booked by its prompt's first line, and an edit of a review that it
// launched by its builder's. An agent for which nothing names a task carries none, never the mark's; the main session's own edit is
// the mark's.
// Asserts HOOK_EVENTS_LOGGED.own_task_filed.
#[test]
fn an_edit_is_booked_to_its_editors_brief_not_the_mark() {
    let w = World::new("booked");
    assert_eq!(w.booked(&w.edit(Some("abun")), &none), at(Some("T05")));
    assert_eq!(w.booked(&w.edit(Some("arev")), &none), at(Some("T05")));
    let env = |k: &str| (k == "SPECIFY_FEATURE").then(|| "451-a".to_owned());
    assert_eq!(w.booked(&w.edit(Some("aloose")), &env), at(None));
    assert_eq!(w.booked(&w.edit(Some("agone")), &env), at(None));
    assert_eq!(w.booked(&w.edit(None), &env), at(Some("T09")));
    // a bundle member's own closing step is its own, no correction: its later lines stay T05's
    let decide = w.call(
        Some("abun"),
        "Bash",
        &json!({"command": "make decide F=451 T=T06"}),
    );
    let mut pre = decide.clone();
    pre["hook_event_name"] = json!("PreToolUse");
    w.booked(&pre, &none);
    assert_eq!(w.booked(&w.edit(Some("abun")), &none), at(Some("T05")));
}

// A page session's lines are booked to its brief's task, never to the mark's: the one its first line names, else its file name's. A
// session that the index does not hold carries none.
// Asserts HOOK_EVENTS_LOGGED.own_task_filed.
#[test]
fn a_page_sessions_edit_is_booked_to_its_brief() {
    let w = World::new("booked-page");
    let briefs = w.d.join("specs/open/features/451-a/briefs");
    std::fs::create_dir_all(&briefs).unwrap();
    std::fs::write(
        briefs.join("t05-write.md"),
        "# Brief - feature 451 task T05, the page\n",
    )
    .unwrap();
    std::fs::write(briefs.join("t07-checks.md"), "# Brief - the checks\n").unwrap();
    std::fs::create_dir_all(w.d.join(".git/page-sessions")).unwrap();
    std::fs::write(
        w.d.join(".git/page-sessions/index.txt"),
        format!(
            "ps1 {0}/t05-write.md\nps2 {0}/t07-checks.md\n",
            briefs.display()
        ),
    )
    .unwrap();
    let page = |sid: &'static str| {
        move |k: &str| match k {
            "KARO_PAGE_SESSION" => Some(sid.to_owned()),
            "KARO_FEATURE_DIRECTORY" => Some("specs/open/features/451-a/".to_owned()),
            _ => None,
        }
    };
    assert_eq!(w.booked(&w.edit(None), &page("ps1")), at(Some("T05")));
    assert_eq!(w.booked(&w.edit(None), &page("ps2")), at(Some("T07")));
    assert_eq!(w.booked(&w.edit(None), &page("ps3")), at(None));
    // an agent of a page session, with no task of its own: its session's
    assert_eq!(
        w.booked(&w.edit(Some("aloose")), &page("ps1")),
        at(Some("T05"))
    );
}

// A page session's line is booked by its session id in the index where its environment has no `KARO_PAGE_SESSION`. A listed session
// whose brief names no task carries none, never the mark's; a session that the index does not list is the main session and takes
// the mark's.
// Asserts HOOK_EVENTS_LOGGED.own_task_filed.
#[test]
fn a_page_sessions_line_is_booked_by_its_session_id() {
    let w = World::new("booked-sid");
    let briefs = w.d.join("specs/open/features/451-a/briefs");
    std::fs::create_dir_all(&briefs).unwrap();
    std::fs::write(
        briefs.join("t05a-checks.md"),
        "# Brief - feature 451 T05 and T07.5 (0101, 0104), session 2: check and apply\n",
    )
    .unwrap();
    std::fs::write(briefs.join("notes.md"), "# Brief - the checks\n").unwrap();
    std::fs::create_dir_all(w.d.join(".git/page-sessions")).unwrap();
    let index = |brief: &str| {
        std::fs::write(
            w.d.join(".git/page-sessions/index.txt"),
            format!("other {0}/notes.md\ns1 {0}/{brief}\n", briefs.display()),
        )
        .unwrap();
    };
    let env = |k: &str| (k == "SPECIFY_FEATURE").then(|| "451-a".to_owned());
    index("t05a-checks.md");
    assert_eq!(w.booked(&w.edit(None), &env), at(Some("T05")));
    // an agent of its own, with no task: its session's
    assert_eq!(w.booked(&w.edit(Some("aloose")), &env), at(Some("T05")));
    index("notes.md");
    assert_eq!(w.booked(&w.edit(None), &env), at(None));
    std::fs::write(w.d.join(".git/page-sessions/index.txt"), "other x\n").unwrap();
    assert_eq!(w.booked(&w.edit(None), &env), at(Some("T09")));
}

// Everything that a page session's brief can lack: a place in the index, `specs/` in its path, a feature after that, a task in its
// first line or its name.
// Asserts HOOK_EVENTS_LOGGED.own_task_filed.
#[test]
fn a_page_session_brief_names_its_feature_and_task_or_nothing() {
    let w = World::new("booked-reader");
    let root: &Path = &w.d;
    assert_eq!(page_session_brief(root, "ps1"), None);
    std::fs::create_dir_all(w.d.join(".git/page-sessions")).unwrap();
    std::fs::write(
        w.d.join(".git/page-sessions/index.txt"),
        format!(
            "ps1 /tmp/no/brief.md\nps2 {0}/specs\nps3 {0}/specs/open/features/451-a/notes.md\nps4 {0}/specs/open/features/451-a/t08-x.md\nps5 {0}/specs/open/features/451-a/t09-x.md\n",
            w.d.display()
        ),
    )
    .unwrap();
    assert_eq!(page_session_brief(root, "ps1"), None);
    assert_eq!(page_session_brief(root, "ps2"), None);
    assert_eq!(page_session_brief(root, "ps3"), None);
    // a brief under `specs/open/features/`
    assert_eq!(
        page_session_brief(root, "ps5"),
        Some(("451-a".to_owned(), "T09".to_owned()))
    );
    assert_eq!(
        page_session_brief(root, "ps4"),
        Some(("451-a".to_owned(), "T08".to_owned()))
    );
}

// What gives no builder: a missing meta file, and one that names none.
// Asserts HOOK_EVENTS_LOGGED.own_task_filed.
#[test]
fn an_agents_builder_is_its_own_or_its_dispatchers() {
    let w = World::new("booked-builder");
    let dir = w.d.join("projects/s1/subagents");
    let both = Some(("451".to_owned(), vec!["T05".to_owned(), "T06".to_owned()]));
    assert_eq!(agent_builder(&dir, "abun"), both);
    assert_eq!(agent_builder(&dir, "arev"), both);
    assert_eq!(agent_builder(&dir, "aloose"), None);
    assert_eq!(agent_builder(&dir, "agone"), None);
    // a line with no transcript reads no builder
    let mut p = w.edit(Some("abun"));
    p.as_object_mut().unwrap().remove("transcript_path");
    assert_eq!(w.booked(&p, &none), at(None));
}

// A correction to a bundle builder whose description names no task is read against the task that its prompt gives it: "T07, not
// T05" moves it, and its later lines are T07's.
// Asserts HOOK_EVENTS_LOGGED.correction_followed.
#[test]
fn a_bundle_builder_is_corrected_from_its_builder_readings_task() {
    let w = World::new("booked-corrected");
    let send = w.call(
        None,
        "SendMessage",
        &json!({"to": "abun", "summary": "Your task is T07, not T05", "message": ""}),
    );
    w.booked(&send, &none);
    assert_eq!(w.booked(&w.edit(Some("abun")), &none), at(Some("T07")));
}

// One more agent of the world: its meta, and its prompt as its transcript's first record.
fn agent(w: &World, aid: &str, meta: &str, prompt: &str) {
    session_files(&w.d, aid, meta);
    let first = json!({"type": "user", "message": {"role": "user", "content": [{"type": "text", "text": prompt}]}});
    std::fs::write(
        w.d.join(format!("projects/s1/subagents/agent-{aid}.jsonl")),
        format!("{first}\n"),
    )
    .unwrap();
}

// A pool builder is read by the marker line of its brief (`BUILDER-BRIEF 451 T340 KIND=... TREE=...`), so that a check it launches
// whose own description names no task is booked to the builder's. The description alone would not do: it may open with a word
// (`Fix: 451 T340 orphaned sleeps`), and a description must open with its feature number to be read.
// Asserts HOOK_EVENTS_LOGGED.own_task_filed.
#[test]
fn a_pool_builders_check_is_booked_by_its_brief_marker() {
    let w = World::new("booked-marker");
    let meta = |d: &str| json!({"description": d, "spawnDepth": 1}).to_string();
    agent(
        &w,
        "apool",
        &meta("Fix: 451 T340 orphaned sleeps"),
        "BUILDER-BRIEF 451 T340 KIND=fix JOBS=1 TREE=/c/karo-backlog-t270\nBlocks: none\nT09 is another's",
    );
    agent(
        &w,
        "aplan",
        r#"{"description":"Plan review of 451 changed blocks","spawnDepth":2,"parentAgentId":"apool"}"#,
        "Review the changed blocks",
    );
    agent(
        &w,
        "apair",
        &meta("Fix: 451 T370 T372 temp directory listings"),
        "the brief\n  BUILDER-BRIEF 451 T370,T372 KIND=fix JOBS=2 TREE=/c/b1\n",
    );
    let dir = w.d.join("projects/s1/subagents");
    let one = Some(("451".to_owned(), vec!["T340".to_owned()]));
    assert_eq!(agent_builder(&dir, "apool"), one);
    assert_eq!(agent_builder(&dir, "aplan"), one);
    let pair = vec!["T370".to_owned(), "T372".to_owned()];
    assert_eq!(agent_builder(&dir, "apair"), Some(("451".to_owned(), pair)));
    assert_eq!(w.booked(&w.edit(Some("aplan")), &none), at(Some("T340")));
    // a marker that is only mentioned, or that names no task, is no marker: the description is read, and `Fix: ...` names no
    // builder
    agent(
        &w,
        "asaid",
        &meta("Fix: 451 T5 x"),
        "read `BUILDER-BRIEF 451 T5 KIND=fix JOBS=1 TREE=/c/x` first",
    );
    assert_eq!(agent_builder(&dir, "asaid"), None);
    agent(
        &w,
        "anone",
        &meta("451 T7: the old form"),
        "BUILDER-BRIEF 451 x KIND=fix JOBS=1 TREE=/c/x",
    );
    let seven = Some(("451".to_owned(), vec!["T7".to_owned()]));
    assert_eq!(agent_builder(&dir, "anone"), seven);
}

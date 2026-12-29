// The dropped-dispatch rule over a fixture transcript and clone; `tests/hooks/test-pair-hooks.sh` drives it through the Stop event.

use std::path::Path;

use serde_json::{json, Value};

use karo_os::testkit::git;

use karo_lane_facts::context::PAST_CAP;

use super::{calls, cli, held, key_of, refusal_for, rows_of};

fn clone(tag: &str) -> karo_os::tempdir::TempDir {
    let dir = karo_os::tempdir::TempDir::new(&format!("guard-dropped-{tag}"));
    git::run(&dir.to_string_lossy(), &["init", "-q"]);
    dir
}

fn agent(t: &str, id: &str, kind: &str, prompt: &str) -> Value {
    json!({"timestamp": t, "message": {"content": [{"type": "tool_use", "name": "Agent", "id": id, "input": {"subagent_type": kind, "prompt": prompt, "description": "d"}}]}})
}

fn refused(id: &str) -> Value {
    json!({"message": {"content": [{"type": "tool_result", "tool_use_id": id, "is_error": true, "content": "PreToolUse:Agent hook error: x\nBLOCKED: not decided\nmore"}]}})
}

fn turn_end(t: &str) -> Value {
    json!({"type": "system", "subtype": "turn_duration", "timestamp": t})
}

fn transcript(dir: &Path, rows: &[Value]) -> Value {
    let path = dir.join("t.jsonl");
    let body: Vec<String> = rows
        .iter()
        .map(Value::to_string)
        .chain(["not json".to_owned()])
        .collect();
    std::fs::write(&path, body.join("\n")).unwrap();
    json!({"transcript_path": path})
}

const BUN: &str = "read /tmp/karo-check/b/MANIFEST.md";

// Asserts REVIEW_OWED_ON_OCCASION.dispatch_answered.
#[test]
fn a_refused_dispatch_blocks_until_sent_again() {
    let dir = clone("resent");
    let first = [
        turn_end("1"),
        agent("2", "a", "impl-drift", BUN),
        refused("a"),
    ];
    let why = refusal_for(&dir, &transcript(&dir, &first)).unwrap();
    assert!(why.starts_with("BLOCKED: 1 dispatch(es)"));
    assert!(why.contains("impl-drift on /tmp/karo-check/b/MANIFEST.md - refused: not decided"));
    assert!(why.contains(
        "make dispatch-dropped TYPE=impl-drift BUNDLE=\"/tmp/karo-check/b/MANIFEST.md\""
    ));
    let mut sent = first.to_vec();
    sent.push(agent("3", "b", "impl-drift", BUN));
    assert_eq!(refusal_for(&dir, &transcript(&dir, &sent)), None);
}

// Asserts REVIEW_OWED_ON_OCCASION.dispatch_answered.
#[test]
fn an_earlier_turns_refusal_and_a_twin_count_once_or_not_at_all() {
    let dir = clone("window");
    let old = [agent("2", "a", "x", BUN), refused("a"), turn_end("3")];
    assert_eq!(refusal_for(&dir, &transcript(&dir, &old)), None);
    let twins = [
        agent("2", "a", "x", BUN),
        refused("a"),
        agent("3", "b", "x", BUN),
        refused("b"),
    ];
    assert!(refusal_for(&dir, &transcript(&dir, &twins))
        .unwrap()
        .starts_with("BLOCKED: 1 "));
    let no_session_end = [agent("2", "a", "x", "no bundle here"), refused("a")];
    assert!(refusal_for(&dir, &transcript(&dir, &no_session_end))
        .unwrap()
        .contains("x on d"));
}

// Asserts REVIEW_OWED_ON_OCCASION.dispatch_answered.
#[test]
fn a_recorded_drop_answers_it_and_needs_a_reason() {
    let dir = clone("drop");
    let rows = [agent("2", "a", "x", BUN), refused("a")];
    let payload = transcript(&dir, &rows);
    let args = |why: &str| {
        [
            "drop",
            "--root",
            dir.to_str().unwrap(),
            "--type",
            "x",
            "--bundle",
            "/tmp/karo-check/b/MANIFEST.md",
            "--why",
            why,
        ]
        .map(str::to_owned)
    };
    assert_eq!(cli(&args("short")).code, 2);
    assert!(refusal_for(&dir, &payload).is_some());
    let done = cli(&args("the round was folded"));
    assert_eq!(done.code, 0);
    assert!(done.stdout.contains("recorded - the round was folded"));
    assert_eq!(refusal_for(&dir, &payload), None);
    assert_eq!(cli(&["bogus".to_owned()]).code, 2);
    assert_eq!(
        cli(&["drop".to_owned(), "--why".to_owned(), "x".to_owned()]).code,
        2
    );
}

// The window is read from the transcript's end back to its last turn end, never the turns before it, since a transcript can reach
// hundreds of megabytes; a refusal inside the window still blocks.
// Asserts REVIEW_OWED_ON_OCCASION.dispatch_answered.
#[test]
fn only_the_last_turn_is_read() {
    let dir = clone("tail");
    let filler = json!({"type": "assistant", "message": {"content": [{"type": "text", "text": "x".repeat(2000)}]}});
    let mut rows = vec![agent("0", "z", "x", BUN), refused("z")];
    rows.extend(std::iter::repeat_n(filler, 2000));
    rows.extend([
        turn_end("1"),
        agent("2", "a", "impl-drift", BUN),
        refused("a"),
    ]);
    let input = transcript(&dir, &rows);
    let path = Path::new(input["transcript_path"].as_str().unwrap());
    let size = std::fs::metadata(path).unwrap().len();
    let (kept, read) = rows_of(path);
    assert_eq!((kept.len(), read < size / 2), (3, true), "{read} of {size}");
    assert!(refusal_for(&dir, &input)
        .unwrap()
        .starts_with("BLOCKED: 1 dispatch(es)"));
}

#[test]
fn what_it_cannot_read_passes() {
    let dir = clone("unread");
    assert_eq!(
        refusal_for(&dir, &json!({"transcript_path": "/no/such"})),
        None
    );
    assert_eq!(refusal_for(&dir, &json!({})), None);
    assert!(rows_of(&dir.join("absent")).0.is_empty());
    let lines = [
        r#"{"type":"user","message":{"content":[{"type":"text","text":"mentions \"Agent\" and is_error"}]}}"#,
        "not json with turn_duration",
        r#"{"type":"assistant","message":{"content":[{"type":"text","text":"nothing kept"}]}}"#,
        r#"{"type":"system","subtype":"turn_duration","timestamp":"t"}"#,
        r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Agent","id":"a","input":{}}]}}"#,
        r#"{"type":"user","message":{"content":[{"type":"tool_result","is_error":true,"tool_use_id":"a","content":"no"}]}}"#,
        r#"{"type":"user","message":{"content":[{"type":"tool_result","is_error":false,"tool_use_id":"a","content":"ok"}]}}"#,
    ];
    std::fs::write(dir.join("mixed.jsonl"), lines.join("\n")).unwrap();
    assert_eq!(rows_of(&dir.join("mixed.jsonl")).0.len(), 3);
    assert_eq!(key_of(&json!({"prompt": "x", "description": "y"})), "y");
    let not_refused = [
        json!({"message": {"content": [{"type": "tool_result", "tool_use_id": "a", "is_error": true, "content": [{"text": "other"}]}]}}),
    ];
    assert!(calls(&not_refused).is_empty());
    let other_error = [
        agent("2", "a", "x", BUN),
        json!({"message": {"content": [{"type": "tool_result", "tool_use_id": "a", "is_error": true, "content": [{"text": "other"}]}]}}),
    ];
    assert!(!calls(&other_error)[0].refused);
    let no_block = [
        agent("2", "a", "x", BUN),
        json!({"message": {"content": [{"type": "tool_result", "tool_use_id": "a", "is_error": true, "content": "PreToolUse:Agent hook error"}]}}),
    ];
    assert_eq!(calls(&no_block)[0].why, "");
    assert!(refusal_for(&dir, &transcript(&dir, &no_block))
        .unwrap()
        .contains("x on /tmp/karo-check/b/MANIFEST.md\n"));
    assert!(calls(&[json!({"message": {"content": [{"type": "text"}]}})]).is_empty());
    let not_list = [json!({"message": {"content": "text"}})];
    assert!(calls(&not_list).is_empty());
}

#[test]
fn a_directory_that_is_no_repository_still_answers() {
    let dir = karo_os::tempdir::TempDir::new("guard-dropped-plain");
    assert_eq!(super::gitdir(&dir), dir.join(".git"));
}

// The refusal grows with the dispatches left; past the first few it names the file holding them all.
// Asserts GUARD_MESSAGE_TERSE.list_capped.
// Asserts REVIEW_OWED_ON_OCCASION.dispatch_answered.
#[test]
fn many_dispatches_left_name_the_first_few_and_the_files_holding_them_all() {
    let dir = clone("many");
    let mut rows = vec![turn_end("1")];
    for i in 0..10 {
        let id = format!("a{i}");
        rows.push(agent(
            "2",
            &id,
            "impl-drift",
            &format!("read /tmp/karo-check/b{i}/MANIFEST.md"),
        ));
        rows.push(refused(&id));
    }
    let why = refusal_for(&dir, &transcript(&dir, &rows)).unwrap();
    assert!(why.starts_with("BLOCKED: 10 dispatch(es)"), "{why}");
    assert_eq!(why.matches("    and 8 more: `cat ").count(), 1, "{why}");
    assert!(why.contains("b1/MANIFEST.md") && !why.contains("b2/MANIFEST.md"));
    assert!(why.ends_with("make dispatch-dropped TYPE=<type> BUNDLE=\"<its key, as listed above>\" WHY=\"<why it is not owed>\""));
    let kept: Vec<String> = why
        .split("more: `cat ")
        .skip(1)
        .map(|s| std::fs::read_to_string(s.split('`').next().unwrap()).unwrap())
        .collect();
    assert!(kept[0].contains("b9/MANIFEST.md - refused: not decided"));
}

// In the develop branch layout a tree's `.git` is a file, so the drops are recorded in, and read from, the common directory the
// layout resolver names, never `<tree>/.git`. No git is started: the world here is files alone, which a `git rev-parse` cannot
// read.
#[test]
fn in_the_develop_branch_layout_a_drop_is_kept_in_the_checkouts_common_directory() {
    let d = karo_os::tempdir::TempDir::new("guard-dropped-layout");
    let root = std::fs::canonicalize(d.path()).unwrap();
    let common = root.join("diagram/.git");
    let tree = root.join("diagram/.worktrees/coordinator");
    let private = common.join("worktrees/coordinator");
    std::fs::create_dir_all(&private).unwrap();
    std::fs::create_dir_all(&tree).unwrap();
    std::fs::write(private.join("commondir"), "../..\n").unwrap();
    std::fs::write(
        tree.join(".git"),
        format!("gitdir: {}\n", private.display()),
    )
    .unwrap();
    assert_eq!(super::gitdir(&tree), common);
    let payload = transcript(&root, &[agent("2", "a", "x", BUN), refused("a")]);
    assert!(refusal_for(&tree, &payload).is_some());
    let args = [
        "drop",
        "--root",
        tree.to_str().unwrap(),
        "--type",
        "x",
        "--bundle",
        "/tmp/karo-check/b/MANIFEST.md",
        "--why",
        "the round was folded",
    ]
    .map(str::to_owned);
    assert_eq!(cli(&args).code, 0);
    assert!(
        std::fs::read_to_string(common.join("dropped-dispatches.jsonl"))
            .unwrap()
            .contains("the round was folded")
    );
    assert_eq!(refusal_for(&tree, &payload), None);
}

fn capped(id: &str) -> Value {
    let said = format!("PreToolUse:Agent hook error: x\nBLOCKED: {PAST_CAP}340045 tokens, past the cap of 300000.\nmore");
    json!({"message": {"content": [{"type": "tool_result", "tool_use_id": id, "is_error": true, "content": said}]}})
}

// Would catch S2225's builder held at its turn's end for a review the cap had refused, its record then refused too.
// Asserts REVIEW_OWED_ON_OCCASION.dispatch_answered.
#[test]
fn a_dispatch_the_context_cap_refused_is_asked_nothing() {
    let dir = clone("capped");
    let said = |rows: &[Value]| refusal_for(&dir, &transcript(&dir, rows));
    let alone = [agent("2", "a", "plan-review", BUN), capped("a")];
    assert_eq!(said(&alone), None);
    // one refused for another reason, then sent again past the cap
    let again = [
        agent("2", "a", "plan-review", BUN),
        refused("a"),
        agent("3", "b", "plan-review", BUN),
        capped("b"),
    ];
    assert_eq!(said(&again), None);
    // another check refused beside it is still held, and alone named
    let beside = [
        agent("2", "a", "plan-review", BUN),
        capped("a"),
        agent("3", "b", "impl-drift", BUN),
        refused("b"),
    ];
    let why = said(&beside).unwrap();
    assert!(why.starts_with("BLOCKED: 1 ") && why.contains("impl-drift on"));
}

// Would catch a builder past the ceiling held for a dispatch that another guard refused before it, or the hold lost to the main session
// and to a builder in its band, both of which can answer.
// Asserts REVIEW_OWED_ON_OCCASION.dispatch_answered.
#[test]
fn a_builder_past_the_ceiling_is_asked_nothing() {
    let dir = clone("ceiling");
    let at = |tokens: u64, lane: bool| {
        let rows = [
            json!({"type": "user", "message": {"content": "BUILDER-BRIEF 468 T92 KIND=fix JOBS=1 TREE=/pool/b1"}}),
            agent("2", "a", "x", BUN),
            refused("a"),
            json!({"type": "assistant", "message": {"usage": {"input_tokens": tokens}}}),
        ];
        let mut payload = transcript(&dir, &rows);
        payload["session_id"] = json!("s");
        held(&dir, &payload, lane).is_some()
    };
    assert!(!at(340_001, true));
    assert!(at(340_000, true));
    assert!(at(340_001, false));
}

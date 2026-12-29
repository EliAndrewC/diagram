// `measure fixup-builders` over a fixture git common directory and transcripts, each figure worked by hand below.

use super::transcript::{crates, named_clean, phases, runs, steps, union, Lint, Phase, Run};
use super::{cli, report};
use karo_check_rounds::checks::arbiter::epoch_iso;
use serde_json::{json, Value};
use std::path::Path;

// The lane's log: r0's fix-up dispatched before the window; r1's in it (tree /w/b9), a red `fixed` line then its green one; r3 a
// repair of another kind (no `fixup` line); a move that is no dispatch; r2's fix-up in the window, its tree with no transcripts and
// no `fixed` line.
const LANE: &str = r#"{"utc":"2026-12-05T08:00:00Z","event":"fixup","batch":"lane-0","repair":"r0"}
{"utc":"2026-12-05T08:01:00Z","event":"move","move":"dispatch","batch":"lane-0","repair":"r0","pid":5,"builder":"/w/b7"}
{"utc":"2026-12-05T09:50:00Z","event":"fixup","batch":"lane-1","repair":"r1"}
{"utc":"2026-12-05T10:00:00Z","event":"move","move":"dispatch","batch":"lane-1","repair":"r1","pid":7,"builder":"/w/b9"}
{"utc":"2026-12-05T10:01:00Z","event":"move","move":"dispatch","batch":"take-main","repair":"r3","pid":8,"builder":"/w/b8"}
{"utc":"2026-12-05T10:02:00Z","event":"move","move":"moot","repair":"r1"}
{"utc":"2026-12-05T10:30:00Z","event":"fixed","batch":"lane-1","commit":"bad","code":1}
{"utc":"2026-12-05T10:40:00Z","event":"fixed","batch":"lane-1","commit":"good","code":0}
not json
{"utc":"2026-12-05T10:50:00Z","event":"fixup","batch":"lane-2","repair":"r2"}
{"utc":"2026-12-05T11:00:00Z","event":"move","move":"dispatch","batch":"lane-2","repair":"r2","pid":9,"builder":"/w/b6"}
"#;

// The pool's log: r1 briefed twice before its dispatch (the later read) and once after (not read).
const POOL: &str = r#"{"utc":"2026-12-05T09:00:00Z","event":"brief","repair":"r1"}
{"utc":"2026-12-05T09:59:55Z","event":"brief","repair":"r1"}
{"utc":"2026-12-05T10:05:00Z","event":"brief","repair":"r1"}
{"utc":"2026-12-05T10:00:00Z","event":"done","repair_of":"r1"}
"#;

// A Bash call at `t`.
fn bash(t: &str, id: &str, cmd: &str) -> Value {
    json!({"type": "assistant", "timestamp": t, "message": {"content": [
        {"type": "tool_use", "id": id, "name": "Bash", "input": {"command": cmd}}
    ]}})
}

// A call's result at `t`, `extra` its `toolUseResult`.
fn result(t: &str, id: &str, content: &Value, error: bool, extra: &Value) -> Value {
    json!({"type": "user", "timestamp": t, "toolUseResult": extra, "message": {"content": [
        {"type": "tool_result", "tool_use_id": id, "is_error": error, "content": content}
    ]}})
}

// A task notification at `t`.
fn notice(t: &str, id: &str, status: &str) -> Value {
    let text = format!("<task-notification>\n<task-id>bg</task-id>\n<tool-use-id>{id}</tool-use-id>\n<status>{status}</status>\n</task-notification>");
    json!({"type": "queue-operation", "operation": "enqueue", "timestamp": t, "content": text})
}

// r1's transcript, session s1, first stamped 10:00:03. Its runs:
// 1. u1 lint-fix (x/a x/b) 10:01-10:05, 240 s, done; beside it a Read and a plain `ls`, neither a run.
// 2. u2 crate-checks (x/a x/b) 10:06, moved to the background at its timeout (10:16), its notice 10:20 completed: 840 s.
// 3. u3 the same, started in the background, killed at 10:31: 600 s, a repeat of 2 (a later notice of it not read).
// 4. u4 the same again, in the background, no notice: no end, a repeat of 3 after a kill.
// 5. u5 builder-done 10:33-10:34, an error (its result a list of parts).
// -  u6 builder-done blocked by a hook; u7 tick with no result; a call and a result with no stamp: none a run.
// 6. u8 builder-done 10:38-10:39, done, a repeat of 5.
//
// Its edits: 10:05:30 an Edit of x/b; 10:05:40 an Edit of x/a its result refused (none); 10:05:45 a `NotebookEdit` under
// the tree in no crate; 10:05:50 a Write outside the tree (none); 10:06:10 a `MultiEdit` with no result (none); 10:24 a `sed -i` of
// x/a a hook blocked (none); 10:25 a `sed -i` of x/a.
fn transcript() -> Vec<Value> {
    let none = json!({});
    let mut rows = vec![
        json!({"type": "agent-setting", "sessionId": "s1"}),
        json!({"type": "queue-operation", "operation": "enqueue", "timestamp": "2026-12-05T10:00:03Z"}),
        json!({"type": "assistant", "timestamp": "2026-12-05T10:01:00Z", "message": {"content": [
            {"type": "tool_use", "id": "r", "name": "Read", "input": {"file_path": "make"}},
            {"type": "tool_use", "id": "l", "name": "Bash", "input": {"command": "ls"}},
            {"type": "tool_use", "id": "u1", "name": "Bash", "input": {"command": "make lint-fix CRATE=\"x/b x/a\" > log 2>&1"}}
        ]}}),
        json!({"type": "user", "timestamp": "2026-12-05T10:05:00Z", "message": {"content": [
            {"type": "text", "text": "a note"},
            {"type": "tool_result", "tool_use_id": "u1", "content": "exit 0"}
        ]}}),
        bash(
            "2026-12-05T10:06:00Z",
            "u2",
            "make crate-checks CRATE='x/a x/b'",
        ),
        result(
            "2026-12-05T10:16:00Z",
            "u2",
            &json!("moved"),
            false,
            &json!({"backgroundTaskId": "b2", "timedOutAfterMs": 600_000}),
        ),
        notice("2026-12-05T10:20:00Z", "u2", "completed"),
        bash(
            "2026-12-05T10:21:00Z",
            "u3",
            "make crate-checks CRATE=\"x/a x/b\"",
        ),
        result(
            "2026-12-05T10:21:01Z",
            "u3",
            &json!("running"),
            false,
            &json!({"backgroundTaskId": "b3"}),
        ),
        notice("2026-12-05T10:31:00Z", "u3", "killed"),
        notice("2026-12-05T10:31:30Z", "u3", "completed"),
        bash(
            "2026-12-05T10:32:00Z",
            "u4",
            "make crate-checks CRATE=\"x/b x/a\"",
        ),
        result(
            "2026-12-05T10:32:01Z",
            "u4",
            &json!("running"),
            false,
            &json!({"backgroundTaskId": "b4"}),
        ),
        bash("2026-12-05T10:33:00Z", "u5", "make builder-done T=T1"),
        result(
            "2026-12-05T10:34:00Z",
            "u5",
            &json!([{"type": "text", "text": "refused"}]),
            true,
            &none,
        ),
        bash("2026-12-05T10:35:00Z", "u6", "make builder-done T=T1"),
        result(
            "2026-12-05T10:35:01Z",
            "u6",
            &json!("PreToolUse:Bash hook error: BLOCKED"),
            true,
            &none,
        ),
        bash("2026-12-05T10:36:00Z", "u7", "make tick T=T1"),
        json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "u9", "name": "Bash", "input": {"command": "make x"}}]}}),
        json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "u9"}]}}),
        json!({"type": "queue-operation", "operation": "enqueue", "timestamp": "2026-12-05T10:37:00Z", "content": "no id"}),
        json!({"type": "queue-operation", "operation": "enqueue", "timestamp": "2026-12-05T10:37:01Z", "content": "<tool-use-id>u0</tool-use-id>"}),
        bash("2026-12-05T10:38:00Z", "u8", "make builder-done T=T1"),
        result(
            "2026-12-05T10:39:00Z",
            "u8",
            &json!("handed in"),
            false,
            &none,
        ),
    ];
    rows.extend(edit_rows());
    rows
}

// The transcript's edits, after its runs.
fn edit_rows() -> Vec<Value> {
    let none = json!({});
    let edit = |t: &str, id: &str, name: &str, input: Value| {
        json!({"type": "assistant", "timestamp": t, "message": {"content": [
            {"type": "tool_use", "id": id, "name": name, "input": input}
        ]}})
    };
    let ok = |t: &str, id: &str| result(t, id, &json!("ok"), false, &json!({}));
    vec![
        edit(
            "2026-12-05T10:05:30Z",
            "e1",
            "Edit",
            json!({"file_path": "/w/b9/x/b/src/lib.rs"}),
        ),
        ok("2026-12-05T10:05:31Z", "e1"),
        edit(
            "2026-12-05T10:05:40Z",
            "e2",
            "Edit",
            json!({"file_path": "/w/b9/x/a/src/lib.rs"}),
        ),
        result(
            "2026-12-05T10:05:41Z",
            "e2",
            &json!("no match"),
            true,
            &none,
        ),
        edit(
            "2026-12-05T10:05:45Z",
            "e3",
            "NotebookEdit",
            json!({"notebook_path": "/w/b9/notes/n.ipynb"}),
        ),
        ok("2026-12-05T10:05:46Z", "e3"),
        edit(
            "2026-12-05T10:05:50Z",
            "e4",
            "Write",
            json!({"file_path": "/w/b7/x/a/src/lib.rs"}),
        ),
        ok("2026-12-05T10:05:51Z", "e4"),
        edit(
            "2026-12-05T10:06:10Z",
            "e5",
            "MultiEdit",
            json!({"file_path": "/w/b9/x/a/src/lib.rs"}),
        ),
        bash(
            "2026-12-05T10:24:00Z",
            "e6",
            "cd /w/b9 && sed -i 's/a/b/' x/a/src/lib.rs",
        ),
        result(
            "2026-12-05T10:24:01Z",
            "e6",
            &json!("PreToolUse:Bash hook error: BLOCKED"),
            true,
            &none,
        ),
        bash(
            "2026-12-05T10:25:00Z",
            "e7",
            "cd /w/b9 && sed -i 's/a/b/' x/a/src/lib.rs",
        ),
        ok("2026-12-05T10:25:01Z", "e7"),
    ]
}

// A `Phase` line of session `sid`.
fn phase(sid: &str, make: &str, step: &str, t0: &str, t1: &str, krate: &str) -> String {
    json!({"ev": "Phase", "sid": sid, "make": make, "step": step, "t0": format!("2026-12-05T{t0}Z"),
        "t1": format!("2026-12-05T{t1}Z"), "crates": [krate]})
    .to_string()
}

// s1's `Phase` lines. Run 1's lint: from its first slot-small (10:01:30) to the run's end (10:05), 3.5 min - x/a 10:01:30-10:03 and
// 10:04-10:05 (2.5), x/b 10:03-10:04 (1.0) - and its slot wait 0.5. Run 2's: lint 10:06:30 to its first build (10:08), 1.5 (a
// slot-small after the build not counted), builds 10:08-10:10 and 10:09-10:12 (4.0 as a union), test 1.0, cover-build 2.0, cover-run
// 0.5; a rust-test line inside it not its own. Run 4's (no end): lint 10:32:10 to its build 10:33 (0.8), the build 1.5. Beside them
// another session's line, a line naming `"Phase"` that is no Phase line, a torn one, and one of a session whose id holds s1's.
fn events() -> String {
    let s = "s1";
    [
        phase(s, "lint-fix", "slot-wait", "10:01:00", "10:01:30", ""),
        phase(s, "lint-fix", "slot-small", "10:01:30", "10:01:30", "x/a"),
        phase(s, "lint-fix", "slot-small", "10:02:00", "10:02:00", "x/a"),
        phase(s, "lint-fix", "slot-small", "10:03:00", "10:03:00", "x/b"),
        phase(s, "lint-fix", "slot-small", "10:04:00", "10:04:00", "x/a"),
        phase(
            s,
            "crate-checks",
            "slot-small",
            "10:06:30",
            "10:06:30",
            "x/a",
        ),
        phase(s, "rust-test", "build", "10:07:00", "10:07:30", "x/a"),
        phase(s, "crate-checks", "build", "10:08:00", "10:10:00", "x/a"),
        phase(s, "crate-checks", "build", "10:09:00", "10:12:00", "x/b"),
        phase(
            s,
            "crate-checks",
            "slot-small",
            "10:09:30",
            "10:09:30",
            "x/b",
        ),
        phase(s, "crate-checks", "test", "10:12:00", "10:13:00", "x/a"),
        phase(
            s,
            "crate-checks",
            "cover-build",
            "10:13:00",
            "10:15:00",
            "x/a",
        ),
        phase(
            s,
            "crate-checks",
            "cover-run",
            "10:15:00",
            "10:15:30",
            "x/a",
        ),
        phase(
            s,
            "crate-checks",
            "slot-small",
            "10:32:10",
            "10:32:10",
            "x/a",
        ),
        phase(s, "crate-checks", "build", "10:33:00", "10:34:30", "x/a"),
        phase("s2", "crate-checks", "build", "10:33:00", "10:34:30", "x/a"),
        phase(
            "s1x",
            "crate-checks",
            "build",
            "10:33:00",
            "10:34:30",
            "x/a",
        ),
        r#"{"ev":"Stop","sid":"s1","note":"\"Phase\""}"#.to_owned(),
        r#"{"ev":"Phase","sid":"s1""#.to_owned(),
    ]
    .join("\n")
}

// The fixture: the common directory under `dir`, and the projects directory with r1's tree's transcripts - s1, one first stamped
// later inside the launch's 5 minutes, one past them, one before the dispatch, one with no stamp and a file that is no transcript.
fn world(dir: &Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let common = dir.join("common");
    let projects = dir.join("projects");
    std::fs::create_dir_all(common.join("karo-lane")).unwrap();
    std::fs::create_dir_all(common.join("karo-events")).unwrap();
    std::fs::write(common.join("karo-lane/lane.jsonl"), LANE).unwrap();
    std::fs::write(common.join("builder-pool.log"), POOL).unwrap();
    std::fs::write(common.join("karo-events/468.jsonl"), events()).unwrap();
    std::fs::write(
        common.join("karo-events/notes.txt"),
        phase("s1", "lint-fix", "build", "10:01:00", "10:02:00", ""),
    )
    .unwrap();
    let tree = projects.join("-w-b9");
    std::fs::create_dir_all(&tree).unwrap();
    let text: Vec<String> = transcript().iter().map(Value::to_string).collect();
    std::fs::write(tree.join("s1.jsonl"), text.join("\n")).unwrap();
    let first = |t: &str| json!({"type": "user", "timestamp": t, "sessionId": "other"}).to_string();
    std::fs::write(tree.join("later.jsonl"), first("2026-12-05T10:00:04Z")).unwrap();
    std::fs::write(tree.join("late.jsonl"), first("2026-12-05T10:05:01Z")).unwrap();
    std::fs::write(tree.join("before.jsonl"), first("2026-12-05T09:59:59Z")).unwrap();
    std::fs::write(tree.join("bare.jsonl"), "{\"type\":\"x\"}\n").unwrap();
    std::fs::write(tree.join("s1.txt"), first("2026-12-05T10:00:01Z")).unwrap();
    // the crate graph: x/a builds on x/b, which names x/a back (a dev-dependency), x/c by a dotted path, and a `path` outside any
    // dependency table
    for (krate, manifest) in [
        ("x/a", "[package]\nname = \"a\"\n[dependencies]\nb = { path = \"../b\" }\n"),
        (
            "x/b",
            "[package]\nreadme = { path = \"../z\" }\n[dev-dependencies]\na = { path = \"../a\" }\nc = { path = \"./../c/\" }\n",
        ),
    ] {
        std::fs::create_dir_all(dir.join(krate)).unwrap();
        std::fs::write(dir.join(krate).join("Cargo.toml"), manifest).unwrap();
    }
    (common, projects)
}

const WANT: &str = "fix-up builders 2026-12-05T09:00:00Z..2026-12-05T12:00:00Z (a lane dispatch of a fix-up repair in the window; 468 T252's method): 2
r1  batch lane-1  tree /w/b9  pid 7
  briefed 09:59:55, dispatched 10:00:00, fixed 10:40:00: 40.0 min
  transcript TRANSCRIPT
  run  target  crates  start-end  s  how  steps (min)
  1  lint-fix  a,b  10:01:00-10:05:00  240  done  lint --fix 3.5 (a 2.5 first, b 1.0 first), wait 0.5
  2  crate-checks  a,b  10:06:00-10:20:00  840  moved at its timeout, completed  lint --fix 1.5 (a 1.5 UNCHANGED since 1 (dep edited)), build 4.0, test 1.0, cover-build 2.0, cover-run 0.5
  3 (= 2)  crate-checks  a,b  10:21:00-10:31:00  600  background, killed  -
  4 (= 3)  crate-checks  a,b  10:32:00-?  -  background, no end seen  lint --fix 0.8 (a 0.8 changed), build 1.5
  5  builder-done  -  10:33:00-10:34:00  60  error  -
  6 (= 5)  builder-done  -  10:38:00-10:39:00  60  done  -
  by target, min (runs): builder-done 2.0 (2), crate-checks 24.0 (3), lint-fix 4.0 (1)
  the model's rest: 10.0 min of 40.0 (dispatch to fixed less the runs' union)
  killed 1 (3), again 3 (an earlier run's targets and crates), 1 of them after a kill, blocked by a hook 1
  lint --fix by crate, against its last clean lint --fix: first 2 (3.5 min), changed 1 (0.8 min), UNCHANGED 1 (1.5 min), 1 (1.5 min) of them with a crate it builds on edited
r2  batch lane-2  tree /w/b6  pid 9
  briefed -, dispatched 11:00:00, fixed -: - min
  transcript: none found in the tree's project directory
window, over 1 builder fixed with their transcript read (1 left out): 40.0 min dispatch to fixed; by target, min (runs): builder-done 2.0 (2), crate-checks 24.0 (3), lint-fix 4.0 (1); the model's rest 10.0 min; killed 1, again 3 (1 after a kill)
window lint --fix by crate, over the same builders, against its builder's last clean lint --fix: first 2 (3.5 min), changed 1 (0.8 min), UNCHANGED 1 (1.5 min), 1 (1.5 min) of them with a crate it builds on edited
";

#[test]
fn the_report_reads_each_builder() {
    let dir = crate::checks::scratch("fixup-builders");
    let (common, projects) = world(&dir);
    let window = (
        epoch_iso("2026-12-05T09:00:00Z"),
        epoch_iso("2026-12-05T12:00:00Z"),
    );
    let got = report(&common, &projects, &dir, window);
    let path = projects.join("-w-b9/s1.jsonl").display().to_string();
    assert_eq!(got, WANT.replace("TRANSCRIPT", &path));
}

#[test]
fn a_builder_with_no_runs_says_so() {
    let dir = crate::checks::scratch("fixup-builders-empty");
    let (common, projects) = world(&dir);
    std::fs::write(
        projects.join("-w-b9/s1.jsonl"),
        "{\"type\":\"x\",\"timestamp\":\"2026-12-05T10:00:03Z\"}\n",
    )
    .unwrap();
    let window = (
        epoch_iso("2026-12-05T09:00:00Z"),
        epoch_iso("2026-12-05T12:00:00Z"),
    );
    let got = report(&common, &projects, &dir, window);
    let (own, all) = (
        "  by target, min (runs): -\n  the model's rest: 40.0 min of 40.0",
        "by target, min (runs): -; the model's rest 40.0 min",
    );
    assert!(got.contains(own), "{got}");
    assert!(got.contains("killed 0, again 0"), "{got}");
    assert!(got.contains(all), "{got}");
}

#[test]
fn a_builder_not_yet_fixed_has_no_rest() {
    let dir = crate::checks::scratch("fixup-builders-unfixed");
    let (common, projects) = world(&dir);
    let lane = LANE.replace("\"code\":0", "\"code\":1");
    std::fs::write(common.join("karo-lane/lane.jsonl"), lane).unwrap();
    let window = (
        epoch_iso("2026-12-05T09:00:00Z"),
        epoch_iso("2026-12-05T12:00:00Z"),
    );
    let got = report(&common, &projects, &dir, window);
    assert!(got.contains("fixed -: - min\n  transcript /"), "{got}");
    let rest = "the model's rest: - min of - (dispatch";
    assert!(got.contains(rest), "{got}");
}

// The window's sums cover only builders fixed with their transcript read; an unfixed builder's runs and crate lints stay on its own rows,
// and the window lines say how many builders they cover.
#[test]
fn the_window_adds_up_finished_builders_only() {
    let dir = crate::checks::scratch("fixup-builders-window-finished");
    let (common, projects) = world(&dir);
    let lane = LANE.replace("\"code\":0", "\"code\":1");
    std::fs::write(common.join("karo-lane/lane.jsonl"), lane).unwrap();
    let window = (
        epoch_iso("2026-12-05T09:00:00Z"),
        epoch_iso("2026-12-05T12:00:00Z"),
    );
    let got = report(&common, &projects, &dir, window);
    let own = "  by target, min (runs): builder-done 2.0 (2), crate-checks";
    assert!(got.contains(own), "{got}");
    let all = "window, over 0 builders fixed with their transcript read (2 left out): 0.0 min dispatch to fixed; \
by target, min (runs): -; the model's rest 0.0 min; killed 0, again 0 (0 after a kill)\n\
window lint --fix by crate, over the same builders, against its builder's last clean lint --fix: first 0 (0.0 min), changed 0 (0.0 min), \
UNCHANGED 0 (0.0 min), 0 (0.0 min) of them with a crate it builds on edited\n";
    assert!(got.ends_with(all), "{got}");
}

#[test]
fn an_unchanged_crate_with_no_dependency_edited_is_said_so() {
    use super::edits::Was;
    let plain = Was::Unchanged { at: 2, dep: false };
    assert_eq!(super::was_text(&plain), "UNCHANGED since 2");
}

#[test]
fn crates_are_read_in_each_quoting() {
    assert_eq!(crates("make lint-fix CRATE=\"b a\""), ["a", "b"]);
    assert_eq!(crates("make lint-fix CRATE='b'"), ["b"]);
    assert_eq!(crates("make rust-test CRATE=x/c ONLY=y"), ["x/c"]);
    assert!(crates("make builder-done").is_empty());
}

#[test]
fn spans_are_joined() {
    assert!((union(vec![(5.0, 6.0), (0.0, 2.0), (1.0, 3.0)]) - 4.0).abs() < 1e-9);
    assert!(union(Vec::new()).abs() < 1e-9);
}

#[test]
fn phases_skip_a_stale_file_and_a_missing_directory() {
    let dir = crate::checks::scratch("fixup-builders-phases");
    let (common, _) = world(&dir);
    let sids = vec!["s1".to_owned()];
    assert!(phases(&common.join("karo-events"), &sids, f64::MAX).is_empty());
    assert!(phases(&dir.join("nowhere"), &sids, 0.0).is_empty());
    let got = phases(&common.join("karo-events"), &sids, 0.0);
    assert_eq!(got["s1"].len(), 15);
}

#[test]
fn a_run_with_no_end_and_no_lines_has_no_steps() {
    let run = Run {
        start: 10.0,
        end: None,
        targets: "lint-fix".to_owned(),
        crates: Vec::new(),
        how: String::new(),
        killed: false,
        green: false,
        named_clean: vec!["x/b".to_owned()],
    };
    let seen = Phase {
        step: "slot-small".to_owned(),
        t0: 12.0,
        t1: 13.0,
        krate: "x/a".to_owned(),
        make: "lint-fix".to_owned(),
        verdict: None,
    };
    let s = steps(&run, std::slice::from_ref(&seen));
    // x/a's one line is there but the run was never seen to end, so it is not clean; x/b, named clean, has no line and is no lint of the
    // run
    let want = Lint {
        krate: "x/a".to_owned(),
        secs: 1.0,
        start: 12.0,
        end: 13.0,
        clean: false,
        kept: false,
    };
    assert_eq!(s.lint, Some((1.0, vec![want])));
    // the same run with its result naming x/a clean
    let named = Run {
        named_clean: vec!["x/a".to_owned()],
        ..run.clone()
    };
    let lint = steps(&named, std::slice::from_ref(&seen)).lint.unwrap().1;
    assert!(lint[0].clean);
    assert_eq!(steps(&run, &[]), super::transcript::Steps::default());
}

#[test]
fn the_door() {
    let dir = crate::checks::scratch("fixup-builders-door");
    let (common, projects) = world(&dir);
    let ask = |words: &[&str], now: f64| {
        cli(
            &words.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
            &dir,
            &dir,
            now,
        )
    };
    let now = epoch_iso("2026-12-05T12:00:00Z");
    let (c, p) = (common.display().to_string(), projects.display().to_string());
    assert_eq!(ask(&["--nope"], now).code, 2);
    let bad = ask(&["--common", &c, "--since", "2026-12-06T00:00:00Z"], now);
    assert!(bad.stderr.contains("--since the earlier"), "{}", bad.stderr);
    let none = ask(&["--common", &p], now).stderr;
    assert!(none.contains("no karo-lane/lane.jsonl there"), "{none}");
    let got = ask(&["--common", &c, "--projects", &p], now);
    assert_eq!(got.code, 0);
    let (out, head) = (
        got.stdout,
        "fix-up builders 2026-12-04T12:00:00Z..2026-12-05T12:00:00Z",
    );
    assert!(out.starts_with(head), "{out}");
    assert!(out.contains("  1  lint-fix  a,b"), "{out}");
    // the home's own projects directory, which holds no transcript of the fixture's trees
    let home = ask(&["--common", &c, "--until", "2026-12-05T12:00:00Z"], 0.0).stdout;
    assert!(home.contains("transcript: none found"), "{home}");
    // the crate graph read from a --root given
    let r = dir.display().to_string();
    let rooted = ask(&["--common", &c, "--projects", &p, "--root", &r], now);
    assert_eq!(rooted.stdout, out);
}

// A crate's lint over `start`..`end`.
fn lint(krate: &str, start: f64, end: f64, clean: bool) -> Lint {
    Lint {
        krate: krate.to_owned(),
        secs: end - start,
        start,
        end,
        clean,
        kept: false,
    }
}

#[test]
fn a_crate_is_marked_against_its_last_clean_lint() {
    use super::edits::{judge, Was};
    // run 1: x clean, y red, z clean but ending after run 2's z starts; run 2: each again
    let one = [
        lint("x", 0.0, 10.0, true),
        lint("y", 0.0, 10.0, false),
        lint("z", 0.0, 30.0, true),
    ];
    let two = [
        lint("x", 20.0, 25.0, true),
        lint("y", 20.0, 25.0, true),
        lint("z", 25.0, 28.0, true),
    ];
    // an edit of the crate nested in x is that crate's, not x's
    let edits = vec![(15.0, "x/in/src/a.rs".to_owned())];
    let deps = |k: &str| match k {
        "x" => ["x/in".to_owned()].into_iter().collect(),
        _ => std::collections::BTreeSet::new(),
    };
    let got = judge(&[&one, &two], &edits, &deps);
    let same = Was::Unchanged { at: 1, dep: true };
    assert_eq!(
        got,
        [vec![Was::First; 3], vec![same, Was::First, Was::First]]
    );
    let none = judge(&[&one, &two], &[], &deps);
    assert_eq!(none[1][0], Was::Unchanged { at: 1, dep: false });
}

#[test]
fn a_run_is_green_only_where_it_ended_so() {
    let none = json!({});
    let bg = json!({"backgroundTaskId": "b"});
    let rows = vec![
        // cut by `timeout`, its exit echoed: no error to the harness, but make said it failed
        bash(
            "2026-12-05T10:00:00Z",
            "a",
            "timeout 9 make lint-fix CRATE=x; echo exit=$?",
        ),
        result(
            "2026-12-05T10:01:00Z",
            "a",
            &json!("make: *** [Makefile:1: lint-fix] Terminated\nexit=124"),
            false,
            &none,
        ),
        bash("2026-12-05T10:02:00Z", "b", "make lint-fix CRATE=x"),
        result("2026-12-05T10:02:01Z", "b", &json!("running"), false, &bg),
        notice("2026-12-05T10:03:00Z", "b", "failed"),
        bash("2026-12-05T10:04:00Z", "c", "make lint-fix CRATE=x"),
        result("2026-12-05T10:04:01Z", "c", &json!("running"), false, &bg),
        notice("2026-12-05T10:05:00Z", "c", "completed"),
        bash("2026-12-05T10:06:00Z", "d", "make lint-fix CRATE=x"),
        result(
            "2026-12-05T10:07:00Z",
            "d",
            &json!("lints clean\nexit 0"),
            false,
            &none,
        ),
        // its output sent to a file, its exit echoed
        bash(
            "2026-12-05T10:08:00Z",
            "e",
            "make lint-fix CRATE=x > f 2>&1; echo exit $?",
        ),
        result(
            "2026-12-05T10:09:00Z",
            "e",
            &json!("exit 1\nexits soon"),
            false,
            &none,
        ),
        bash("2026-12-05T10:10:00Z", "g", "make lint-fix CRATE=x"),
        result(
            "2026-12-05T10:11:00Z",
            "g",
            &json!("rust-checks: lint --fix FAILED on x (red)"),
            false,
            &none,
        ),
    ];
    let (got, _) = runs(&rows);
    let green: Vec<bool> = got.iter().map(|r| r.green).collect();
    assert_eq!(green, [false, false, true, true, false, false]);
    // a red run's result naming one crate clean and another red (the lines `rust/gate/crates/rustc/src/rustc/lint/fix.rs` writes), and a
    // line naming no crate
    let text = "rust-checks: lint --fix on x/a: clippy's machine fixes applied, then formatted, and the crate lints clean\n\
        rust-checks: lint --fix FAILED on x/b (still red)\nit lints clean";
    assert_eq!(named_clean(text), ["x/a"]);
}

#[test]
fn edits_follow_the_shell_s_directory() {
    use super::edits::edits;
    let ok = |t: &str, id: &str| result(t, id, &json!("ok"), false, &json!({}));
    let bg = |t: &str, id: &str, cmd: &str| {
        json!({"type": "assistant", "timestamp": t, "message": {"content": [
            {"type": "tool_use", "id": id, "name": "Bash", "input": {"command": cmd, "run_in_background": true}}
        ]}})
    };
    let rows = vec![
        bash("2026-12-05T10:00:00Z", "a", "cd /w/b9/x/a && ls"),
        ok("2026-12-05T10:00:01Z", "a"),
        // the shell still stands in x/a
        bash("2026-12-05T10:01:00Z", "b", "sed -i 's/a/b/' src/lib.rs"),
        ok("2026-12-05T10:01:01Z", "b"),
        // a background call's cd moves no later call
        bg(
            "2026-12-05T10:02:00Z",
            "c",
            "cd /w/b9/x/b && make lint-fix CRATE=x/b",
        ),
        bash("2026-12-05T10:03:00Z", "d", "sed -i 's/a/b/' src/two.rs"),
        // a cd out of the tree: the next call stands at its top again
        bash("2026-12-05T10:04:00Z", "e", "cd /elsewhere"),
        bash(
            "2026-12-05T10:05:00Z",
            "f",
            "sed -i 's/a/b/' x/b/src/lib.rs",
        ),
    ];
    let got: Vec<String> = edits(&rows, "/w/b9").into_iter().map(|(_, p)| p).collect();
    // the directory the background make runs in, x/b, is listed too; it is no crate's edit, since a crate owns only paths beneath its
    // directory
    assert_eq!(
        got,
        ["x/a/src/lib.rs", "x/b", "x/a/src/two.rs", "x/b/src/lib.rs"]
    );
}

// A `Phase` line at `t0`..`t1` seconds, its step, crate and verdict.
fn said(step: &str, t0: f64, t1: f64, krate: &str, verdict: Option<&str>) -> Phase {
    Phase {
        step: step.to_owned(),
        t0,
        t1,
        krate: krate.to_owned(),
        make: "lint-fix".to_owned(),
        verdict: verdict.map(str::to_owned),
    }
}

#[test]
fn a_crate_s_verdict_line_tells_it_clean_in_a_red_run_and_shows_a_kept_crate() {
    // a red lint-only run, its output not in the transcript: x/a's verdict line says clean, x/b's red, and x/c, skipped, ran no pass (no
    // slot-small line) and is seen by its verdict line alone
    let run = Run {
        start: 0.0,
        end: Some(100.0),
        targets: "lint-fix".to_owned(),
        crates: Vec::new(),
        how: "done".to_owned(),
        killed: false,
        green: false,
        named_clean: Vec::new(),
    };
    let lines = [
        said("slot-small", 10.0, 10.0, "x/a", None),
        said("lint-fix", 9.0, 40.0, "x/a", Some("clean")),
        said("lint-fix", 40.0, 41.0, "x/c", Some("kept")),
        said("slot-small", 42.0, 42.0, "x/b", None),
        said("lint-fix", 41.0, 90.0, "x/b", Some("red")),
    ];
    let (whole, by) = steps(&run, &lines).lint.unwrap();
    let got: Vec<(&str, bool, bool)> = by
        .iter()
        .map(|l| (l.krate.as_str(), l.clean, l.kept))
        .collect();
    assert_eq!(
        got,
        [
            ("x/a", true, false),
            ("x/c", true, true),
            ("x/b", false, false)
        ]
    );
    assert!((whole - 91.0).abs() < 1e-9);
    assert!((by[0].secs - 31.0).abs() < 1e-9);
    assert!((by[1].secs - 1.0).abs() < 1e-9);
    // a run that kept every crate ran no pass at all, and its lint is still seen
    let kept = steps(&run, &lines[2..3]).lint.unwrap();
    assert_eq!(kept.1.len(), 1);
    assert!(kept.1[0].kept && kept.1[0].clean);
}

#[test]
fn a_kept_crate_is_named_kept_in_its_run_s_steps() {
    use super::edits::Was;
    let kept = Lint {
        kept: true,
        ..lint("x/c", 0.0, 60.0, true)
    };
    let s = super::transcript::Steps {
        lint: Some((120.0, vec![lint("x/a", 0.0, 60.0, true), kept])),
        parts: Vec::new(),
    };
    let marks = [Was::First, Was::Unchanged { at: 1, dep: false }];
    assert_eq!(
        super::steps_text(&s, &marks),
        "lint --fix 2.0 (a 1.0 first, c 1.0 kept UNCHANGED since 1)"
    );
}

// 470 T33: a background `make lane-wait` of the clone that the transcript says still runs passes the lane rule, `/proc` empty.

use std::path::Path;

use serde_json::{json, Value};

use super::super::{judge_lane, Lane};
use super::launched;
use crate::shared::tempdir::TempDir;

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// The Bash call's record, as the harness writes it: the assistant's `tool_use`, its working directory `cwd`.
fn call(id: &str, command: &str, background: bool, cwd: &Path) -> String {
    json!({"type": "assistant", "cwd": cwd, "message": {"role": "assistant", "content": [
        {"type": "tool_use", "id": id, "name": "Bash",
         "input": {"command": command, "description": "Wait on the lane", "run_in_background": background}}
    ]}})
    .to_string()
}

// Its background result, the task's id in `toolUseResult`.
fn result(id: &str, task: &str) -> String {
    json!({"type": "user", "message": {"role": "user", "content": [
        {"tool_use_id": id, "type": "tool_result", "content": format!("Command running in background with ID: {task}.")}
    ]}, "toolUseResult": {"stdout": "", "stderr": "", "backgroundTaskId": task}})
    .to_string()
}

// The task's completion notice.
fn notice(task: &str) -> String {
    json!({"type": "queue-operation", "operation": "enqueue", "content": format!(
        "<task-notification>\n<task-id>{task}</task-id>\n<status>completed</status>\n<summary>Background command completed (exit code 0)</summary>\n</task-notification>"
    )})
    .to_string()
}

fn stop_in(transcript: &Path) -> Value {
    json!({"hook_event_name": "Stop", "last_assistant_message": "done", "transcript_path": transcript})
}

// RED FIRST (470 T33): the lane holds an open batch, `/proc` shows no wait (it has just exited), and the transcript holds the
// background `make -C <clone> -s lane-wait 2>&1 | tail -3` with no notice yet - the Stop passes; with its notice, it is held.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn a_background_lane_wait_with_no_notice_yet_passes_the_lane_rule() {
    let dir = TempDir::new("guard-pool-idle-launched");
    let clone = dir.join("c");
    let batch = json!({"event": "batch", "batch": "470-1", "changes": ["abcdef1"]});
    put(
        &clone.join(".git/l7r-lane/lane.jsonl"),
        &format!("{batch}\n"),
    );
    let proc = dir.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    let transcript = dir.join("t.jsonl");
    let command = format!("make -C {} -s lane-wait 2>&1 | tail -3", clone.display());
    let launch = format!(
        "{}\n{}\n",
        call("toolu_1", &command, true, Path::new("/elsewhere")),
        result("toolu_1", "bdiqxf6em")
    );
    put(&transcript, &launch);
    assert_eq!(
        judge_lane(&stop_in(&transcript), Some(&clone), &proc),
        Lane::Quiet
    );
    put(&transcript, &format!("{launch}{}\n", notice("bdiqxf6em")));
    assert!(matches!(
        judge_lane(&stop_in(&transcript), Some(&clone), &proc),
        Lane::Held { .. }
    ));
}

// Which calls count: the clone's wait by `-C` or by the record's working directory (or a `cd` before it), in the background, its
// result's task with no notice; never another clone's, a foreground call, another target, or a call with no background result.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn only_a_running_background_wait_of_this_clone_counts() {
    let dir = TempDir::new("guard-pool-idle-launched-which");
    let clone = dir.join("c");
    let t = dir.join("t.jsonl");
    let c = clone.display();
    let here = clone.join("sub");
    let there = Path::new("/elsewhere");
    let one = |command: &str, background: bool, cwd: &Path| {
        format!(
            "{}\n{}\n",
            call("toolu_9", command, background, cwd),
            result("toolu_9", "b9")
        )
    };
    for (text, want) in [
        (
            one(
                &format!("make -C {c} -s lane-wait 2>&1 | tail -3"),
                true,
                there,
            ),
            true,
        ),
        (
            one(&format!("make -s --directory {c} lane-wait"), true, there),
            true,
        ),
        (one("make lane-wait", true, &here), true),
        (
            one("L7R_X=1 make -s lane-wait > /dev/null", true, &here),
            true,
        ),
        (one(&format!("cd {c} && make lane-wait"), true, there), true),
        (one("make -C sub lane-wait", true, &clone), true),
        (one("make -C /other lane-wait", true, &here), false),
        (one("make lane-wait", true, there), false),
        // a command its quotes leave unparsed runs no wait it can name
        (one("make lane-wait 'unclosed", true, &here), false),
        (one(&format!("make -C {c} lane-wait"), false, there), false),
        (one(&format!("make -C {c} static"), true, there), false),
        (
            one(&format!("make -C {c} lane-wait lane-status"), true, there),
            false,
        ),
        (
            format!(
                "{}\n",
                call("toolu_9", &format!("make -C {c} lane-wait"), true, there)
            ),
            false,
        ),
        (
            format!(
                "{}{}\n",
                one(&format!("make -C {c} lane-wait"), true, there),
                notice("b9")
            ),
            false,
        ),
    ] {
        put(&t, &text);
        assert_eq!(launched(&t, &clone, &dir.join("proc")), want, "{text}");
    }
    // a blob's re-emitted copy of a call is not read, and no transcript at all is no wait
    let blob = json!({"type": "api-request-blob", "message": {"role": "assistant", "content": [
        {"type": "tool_use", "id": "toolu_9", "name": "Bash", "input": {"command": "make lane-wait", "run_in_background": true}}
    ]}, "cwd": here});
    put(&t, &format!("{blob}\n{}\n", result("toolu_9", "b9")));
    assert!(!launched(&t, &clone, &dir.join("proc")));
    assert!(!launched(
        &dir.join("none.jsonl"),
        &clone,
        &dir.join("proc")
    ));
}

#[test]
fn a_brief_make_is_make_with_builder_brief_its_one_target() {
    let argv = |s: &str| s.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
    assert!(super::brief_make(&argv("make -s builder-brief T=T1 F=477")));
    assert!(super::brief_make(&argv("/usr/bin/make builder-brief")));
    assert!(!super::brief_make(&argv("make builder-brief lane-wait")));
    assert!(!super::brief_make(&argv("cargo builder-brief")));
    // no words at all is no make
    assert!(!super::brief_make(&[]));
}

// `lines` lines of an assistant's text, about 1 KB each, naming no wait and no background task.
fn filler(lines: usize) -> String {
    let line = json!({"type": "assistant", "message": {"role": "assistant", "content": [
        {"type": "text", "text": "x".repeat(1000)}
    ]}})
    .to_string();
    format!("{line}\n").repeat(lines)
}

// RED FIRST (477 T300): the newest launch is read from the transcript's end - the coordinator's 770 MB transcript was read whole
// from its start every Stop (1.6-7.2 s of a 3.1-15 s pool-idle Stop, 14.3G of its 16.3G instructions, 2026-12-09) - and past the
// newest launches asked (`NEWEST`), an older one still running is not asked. Since 477 T373 the newest calls are kept by the
// transcript's growth, its bytes read once (`a_second_reading_scans_only_the_bytes_appended`).
#[test]
fn the_newest_launch_is_read_from_the_transcript_s_end() {
    let dir = TempDir::new("guard-pool-idle-launched-end");
    let clone = dir.join("c");
    let t = dir.join("t.jsonl");
    let wait = format!("make -C {} -s lane-wait", clone.display());
    let there = Path::new("/elsewhere");
    let wanted = |call: &Value, cwd: &Path| {
        call["input"]["run_in_background"] == true
            && super::runs_wait(super::command(call), cwd, &clone)
    };
    let launch =
        |id: &str, task: &str| format!("{}\n{}\n", call(id, &wait, true, there), result(id, task));
    put(&t, &format!("{}{}", filler(3000), launch("toolu_1", "b1")));
    let (task, _) = super::newest_read(&t, ("lane-wait", &clone), &wanted, None);
    assert_eq!(task.as_deref(), Some("b1"));
    // an older wait still running, behind three newer ones that ended: none asked past the three, its part of the file unread
    let ended = |n: u8| {
        format!(
            "{}{}\n",
            launch(&format!("toolu_{n}"), &format!("b{n}")),
            notice(&format!("b{n}"))
        )
    };
    put(
        &t,
        &format!(
            "{}{}{}{}{}{}",
            launch("toolu_0", "b0"),
            filler(3000),
            ended(2),
            ended(3),
            ended(4),
            filler(10)
        ),
    );
    let (task, _) = super::newest_read(&t, ("lane-wait", &clone), &wanted, None);
    assert_eq!(task, None);
    // a line naming the wait that is no JSON, not even UTF-8, is read past
    let mut bytes = launch("toolu_5", "b5").into_bytes();
    bytes.extend_from_slice(b"lane-wait \xff not json\n");
    std::fs::write(&t, bytes).unwrap();
    let (task, _) = super::newest_read(&t, ("lane-wait", &clone), &wanted, None);
    assert_eq!(task.as_deref(), Some("b5"));
}

// 477 T300: a call stamped before the session's own process began is not asked - a wait launched before it is no call of this
// session - and without that floor (a suite's `/proc`) it is asked as before.
#[test]
fn the_reading_stops_where_the_session_s_process_began() {
    let dir = TempDir::new("guard-pool-idle-launched-since");
    let clone = dir.join("c");
    let t = dir.join("t.jsonl");
    let wait = format!("make -C {} -s lane-wait", clone.display());
    let wanted = |call: &Value, cwd: &Path| {
        call["input"]["run_in_background"] == true
            && super::runs_wait(super::command(call), cwd, &clone)
    };
    let old = json!({"type": "assistant", "timestamp": "2026-12-01T10:00:00.000Z", "message": {"role": "assistant", "content": [
        {"type": "text", "text": "x".repeat(1000)}
    ]}});
    // the call's record carries its time, as the harness writes every record (477 T373: the floor is read from the call's own)
    let stamped = call("toolu_0", &wait, true, Path::new("/elsewhere")).replacen(
        r#""type":"assistant""#,
        r#""timestamp":"2026-12-01T10:00:00.000Z","type":"assistant""#,
        1,
    );
    let launch = format!("{stamped}\n{}\n", result("toolu_0", "b0"));
    put(&t, &format!("{launch}{}", format!("{old}\n").repeat(3000)));
    let (task, _) = super::newest_read(
        &t,
        ("lane-wait", &clone),
        &wanted,
        Some("2026-12-09T11:00:00"),
    );
    assert_eq!(task, None);
    assert_eq!(
        super::newest_read(
            &t,
            ("lane-wait", &clone),
            &wanted,
            Some("2026-12-01T09:00:00")
        )
        .0
        .as_deref(),
        Some("b0")
    );
    assert_eq!(
        super::newest_read(&t, ("lane-wait", &clone), &wanted, None)
            .0
            .as_deref(),
        Some("b0")
    );
}

// 477 T300: the session's process start is its nearest `claude` above the hook's process, its start ticks past the boot second.
#[test]
fn the_session_began_when_its_claude_process_started() {
    let proc = TempDir::new("guard-pool-idle-launched-began");
    let stat = |pid: u32, text: String| {
        put(&proc.join(pid.to_string()).join("stat"), &text);
    };
    put(&proc.join("stat"), "cpu 1 2 3\nbtime 1796000000\n");
    // after the name: the state, the parent, seventeen fields, then the start in ticks
    stat(20, format!("20 (claude) S 1 {}5000 x", "0 ".repeat(17)));
    stat(21, format!("21 (bash) S 20 {}9 x", "0 ".repeat(17)));
    assert_eq!(
        super::session_began(&proc, 21).as_deref(),
        Some("2026-11-30T00:54:10")
    );
    // no claude above it, no stat of the system or no start: no floor
    stat(30, format!("30 (bash) S 1 {}9 x", "0 ".repeat(17)));
    assert_eq!(super::session_began(&proc, 30), None);
    stat(22, "22 (claude) S 1".to_owned());
    assert_eq!(super::session_began(&proc, 22), None);
    std::fs::remove_file(proc.join("stat")).unwrap();
    assert_eq!(super::session_began(&proc, 21), None);
}

// A Bash call's foreground result: no background task (it ended in the call).
fn ended_here(id: &str) -> String {
    json!({"type": "user", "message": {"role": "user", "content": [
        {"tool_use_id": id, "type": "tool_result", "content": "BUILDER-BRIEF 451 T3"}
    ]}, "toolUseResult": {"stdout": "BUILDER-BRIEF 451 T3", "stderr": ""}})
    .to_string()
}

// RED FIRST (477 T346): a brief run in the foreground has ended, and counts among the newest launches asked. The coordinator runs
// its `make builder-brief` in the foreground, so no brief call had a background task to ask, `NEWEST` was never reached, and every
// pool-idle Stop over a free tree read its transcript back to the session's start (2.75G of a 4.69G-instruction Stop, callgrind
// 2026-12-10, the 784 MB transcript read from 2026-12-06).
#[test]
fn a_brief_ended_in_the_foreground_counts_among_the_newest_asked() {
    let dir = TempDir::new("guard-pool-idle-launched-fg");
    let clone = dir.join("c");
    let t = dir.join("t.jsonl");
    let brief = format!("make -C {} builder-brief T=T3 F=451", clone.display());
    let there = Path::new("/elsewhere");
    let wanted = |call: &Value, cwd: &Path| {
        super::runs_make(super::command(call), cwd, &clone, super::brief_make)
    };
    let here = |n: u8| {
        let id = format!("toolu_{n}");
        format!("{}\n{}\n", call(&id, &brief, false, there), ended_here(&id))
    };
    // an old background brief with no notice, behind three newer ones that ended in the foreground: not read for
    put(
        &t,
        &format!(
            "{}\n{}\n{}{}{}{}",
            call("toolu_0", &brief, true, there),
            result("toolu_0", "b0"),
            filler(3000),
            here(1),
            here(2),
            here(3)
        ),
    );
    let (task, _) = super::newest_read(&t, ("builder-brief", &clone), &wanted, None);
    assert_eq!(task, None);
    // behind two, it is still asked
    put(
        &t,
        &format!(
            "{}\n{}\n{}{}{}",
            call("toolu_0", &brief, true, there),
            result("toolu_0", "b0"),
            filler(30),
            here(1),
            here(2)
        ),
    );
    let (task, _) = super::newest_read(&t, ("builder-brief", &clone), &wanted, None);
    assert_eq!(task.as_deref(), Some("b0"));
}

// RED FIRST (477 T346): a `;` written against a word (`... >> log.md; S=...; make builder-brief ...`) splits the command as bash
// splits it. The coordinator's own brief calls are written so (2026-12-10 13:43Z: `echo ... >> <file>; S=<dir>; SCHED_OK="the
// GM's run: 477 T353, ..." make builder-brief T=T353 F=477 KIND=fix > $S/brief-477-T353.txt 2>&1; echo rc=$?`), and the old matcher
// read the whole line as one command headed by `echo`: no brief call was ever met, and the Stop read the transcript to its start.
#[test]
fn a_semicolon_against_a_word_ends_its_command() {
    let clone = Path::new("/c");
    let brief = "echo \"- 13:43 handed in\" >> /s/timings.md; S=/s; SCHED_OK=\"the GM's run: 477 T353; tonight\" make builder-brief T=T353 F=477 KIND=fix > $S/brief.txt 2>&1; echo rc=$?";
    assert!(super::runs_make(brief, clone, clone, super::brief_make));
    assert!(super::runs_wait(
        "cd /c/rust; make -C .. -s lane-wait 2>&1| tail -3",
        Path::new("/"),
        clone
    ));
    assert!(super::runs_wait(
        "true&&make -C /c lane-wait&",
        Path::new("/"),
        clone
    ));
    // a `;` inside quotes splits nothing, and a redirect's `&` is the redirect's
    assert!(!super::runs_make(
        "echo 'x; make builder-brief'",
        clone,
        clone,
        super::brief_make
    ));
    assert!(!super::runs_wait(
        "echo a\\;make -C /c lane-wait",
        Path::new("/"),
        clone
    ));
    assert!(super::runs_wait(
        "make -C /c lane-wait 2>&1 >/dev/null",
        Path::new("/"),
        clone
    ));
    assert!(!super::runs_wait(
        "make -C /elsewhere lane-wait;",
        Path::new("/c"),
        clone
    ));
}

// RED FIRST (477 T373): a reading after the transcript grew scans only the bytes appended since the last - the coordinator's
// pool-idle Stop read it back to the newest launches every Stop (`launched::newest` 347M of a 1.93G-instruction Stop, callgrind
// 2026-12-10) - and answers as a whole reading does: the launch still running, then its notice ending it.
#[test]
fn a_second_reading_scans_only_the_bytes_appended() {
    let dir = TempDir::new("guard-pool-idle-launched-grown");
    let clone = dir.join("c");
    let t = dir.join("t.jsonl");
    let wait = format!("make -C {} -s lane-wait", clone.display());
    let wanted = |call: &Value, cwd: &Path| {
        call["input"]["run_in_background"] == true
            && super::runs_wait(super::command(call), cwd, &clone)
    };
    let size = |p: &Path| std::fs::metadata(p).unwrap().len();
    let launch = format!(
        "{}\n{}\n",
        call("toolu_0", &wait, true, Path::new("/elsewhere")),
        result("toolu_0", "b0")
    );
    put(&t, &format!("{launch}{}", filler(3000)));
    assert_eq!(
        super::newest_read(&t, ("lane-wait", &clone), &wanted, None)
            .0
            .as_deref(),
        Some("b0")
    );
    let grow = |text: &str| {
        use std::io::Write as _;
        let mut f = std::fs::OpenOptions::new().append(true).open(&t).unwrap();
        f.write_all(text.as_bytes()).unwrap();
    };
    let before = size(&t);
    grow(&filler(1));
    let (task, read) = super::newest_read(&t, ("lane-wait", &clone), &wanted, None);
    assert_eq!((task.as_deref(), read), (Some("b0"), size(&t) - before));
    grow(&format!("{}\n", notice("b0")));
    assert_eq!(
        super::newest_read(&t, ("lane-wait", &clone), &wanted, None).0,
        None
    );
}

// The newest calls kept in the session's directory (477 T373) are read back by a new process - each call with its time and its
// background task, or none - and answer as the reading that kept them, folding no byte again.
#[test]
fn the_kept_calls_are_read_back_by_a_new_process() {
    let dir = TempDir::new("guard-pool-idle-launched-kept");
    let clone = dir.join("c");
    let t = dir.join("t.jsonl");
    std::fs::create_dir_all(dir.join("t")).unwrap();
    let wait = format!("make -C {} -s lane-wait", clone.display());
    let wanted = |call: &Value, cwd: &Path| {
        call["input"]["run_in_background"] == true
            && super::runs_wait(super::command(call), cwd, &clone)
    };
    let mut timed: Value =
        serde_json::from_str(&call("toolu_0", &wait, true, Path::new("/elsewhere"))).unwrap();
    timed["timestamp"] = json!("2026-12-10T10:00:00Z");
    put(
        &t,
        &format!(
            "{timed}\n{}\n{}\n",
            result("toolu_0", "b0"),
            call("toolu_1", &wait, true, Path::new("/elsewhere"))
        ),
    );
    let read = || super::newest_read(&t, ("lane-wait", &clone), &wanted, None);
    assert_eq!(read().0.as_deref(), Some("b0"));
    let kept = std::fs::read_dir(dir.join("t"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.to_string_lossy().contains("l7r-kept-lane-wait-"))
        .unwrap();
    let text = std::fs::read_to_string(&kept).unwrap();
    assert!(text.contains("\ntoolu_0 2026-12-10T10:00:00Z b0 -\ntoolu_1 - - -\nend\n"));
    // a new thread is a new process's memory: the kept file read, no byte folded again
    let again = std::thread::scope(|s| s.spawn(read).join().unwrap());
    assert_eq!((again.0.as_deref(), again.1), (Some("b0"), 0));
}

// Its background result naming the file the task's output is written to, as the harness gives it (`backgroundOutputPath`).
fn result_at(id: &str, task: &str, output: &Path) -> String {
    json!({"type": "user", "message": {"role": "user", "content": [
        {"tool_use_id": id, "type": "tool_result", "content": format!("Command running in background with ID: {task}.")}
    ]}, "toolUseResult": {"stdout": "", "stderr": "", "backgroundTaskId": task, "backgroundOutputPath": output}})
    .to_string()
}

// RED FIRST (477 T543): on 2026-12-15 the pool-idle hook named background task bgd1vetek as the session's running lane-wait,
// its process long gone (its output last written 2026-12-14T10:25Z), so no wait was started and the session's wake-up was down
// unnoticed. With no wait in `/proc`, a launch the transcript reads as running counts only while its output file was written
// within `launched::GONE_S` - the moment 470 T33 kept (the make just exited, its notice on its way); an output file stale or
// gone is a dead wait, and the Stop is held. A result naming no output file reads as before.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn a_launch_whose_output_is_stale_or_gone_with_no_wait_in_proc_is_no_wait() {
    let dir = TempDir::new("guard-pool-idle-launched-dead");
    let clone = dir.join("c");
    let batch = json!({"event": "batch", "batch": "470-1", "changes": ["abcdef1"]});
    put(
        &clone.join(".git/l7r-lane/lane.jsonl"),
        &format!("{batch}\n"),
    );
    let proc = dir.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    let output = dir.join("tasks/bgd1vetek.output");
    let command = format!("make -C {} -s lane-wait", clone.display());
    let judged = |n: usize| {
        let transcript = dir.join(format!("t{n}.jsonl"));
        put(
            &transcript,
            &format!(
                "{}\n{}\n",
                call("toolu_1", &command, true, Path::new("/elsewhere")),
                result_at("toolu_1", "bgd1vetek", &output)
            ),
        );
        judge_lane(&stop_in(&transcript), Some(&clone), &proc)
    };
    // just written: the wait has just exited, its notice on its way
    put(&output, "lane: lane-84 owes\n");
    assert_eq!(judged(1), Lane::Quiet);
    // last written a day ago
    let day_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(86_400);
    std::fs::File::options()
        .write(true)
        .open(&output)
        .unwrap()
        .set_modified(day_ago)
        .unwrap();
    assert!(matches!(judged(2), Lane::Held { .. }), "{:?}", judged(2));
    // gone
    std::fs::remove_file(&output).unwrap();
    assert!(matches!(judged(3), Lane::Held { .. }));
}

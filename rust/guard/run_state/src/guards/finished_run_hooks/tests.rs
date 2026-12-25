// The guard on a stand-in `/proc`; `tests/hooks/test-finished-run-hooks.sh` runs the binary.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::runs::Procs;
use super::{cli, decide, hold, human, judge, report, with, Ctx};
use l7r_base::session::Session;
use l7r_hooks::protocol::{Answer, Event};

// A clone with a `.git`, and an empty stand-in process table.
pub(super) struct World {
    pub root: l7r_base::tempdir::TempDir,
    pub clone: PathBuf,
    pub proc: PathBuf,
}

pub(super) fn world(tag: &str) -> World {
    l7r_base::log::quiet();
    let root = l7r_base::tempdir::TempDir::new(&format!("guard-finished-{tag}"));
    let clone = root.join("clone");
    std::fs::create_dir_all(clone.join(".git")).unwrap();
    std::fs::create_dir_all(root.join("proc")).unwrap();
    std::fs::create_dir_all(root.join("tree/scripts/hooks/lib")).unwrap();
    std::fs::write(
        root.join("tree/scripts/hooks/lib/writer-alive.sh"),
        "exit 1\n",
    )
    .unwrap();
    let clone = clone.canonicalize().unwrap();
    World {
        proc: root.join("proc"),
        clone,
        root,
    }
}

impl World {
    // A process: its name, parent, cwd, argv and stdout.
    pub(super) fn add(
        &self,
        pid: u32,
        comm: &str,
        parent: u32,
        cwd: &Path,
        argv: &[&str],
        stdout: Option<&Path>,
    ) {
        let d = self.proc.join(pid.to_string());
        std::fs::create_dir_all(d.join("fd")).unwrap();
        std::fs::write(d.join("comm"), format!("{comm}\n")).unwrap();
        std::fs::write(d.join("stat"), format!("{pid} ({comm}) S {parent} 0 0")).unwrap();
        std::fs::write(d.join("cmdline"), argv.join("\0") + "\0").unwrap();
        std::os::unix::fs::symlink(cwd, d.join("cwd")).unwrap();
        if let Some(out) = stdout {
            std::os::unix::fs::symlink(out, d.join("fd/1")).unwrap();
        }
    }

    pub(super) fn procs(&self) -> Procs {
        Procs {
            root: self.proc.clone(),
            mine: 99_999,
        }
    }

    fn ctx(&self) -> Ctx {
        Ctx {
            procs: self.procs(),
            tree: self.root.join("tree"),
            now: 1_000_000_000,
            pwd: "/".to_owned(),
        }
    }

    fn run(&self, name: &str) -> Vec<Answer> {
        let input = json!({"session_id": "t", "cwd": self.clone.to_string_lossy()});
        let s = Session::from_input(&input);
        judge(
            &Event {
                name: name.to_owned(),
                input,
            },
            &s,
            &self.ctx(),
        )
    }

    fn record(&self, name: &str, utc: &str, result: &str) {
        let log = l7r_records::records::log_dir(&self.clone, "run-log").join("2026-11");
        std::fs::create_dir_all(&log).unwrap();
        std::fs::write(
            log.join(name),
            json!({"utc": utc, "target": "done", "seconds": 47, "result": result}).to_string(),
        )
        .unwrap();
        // the gate names its run in the tree's git dir (`l7r-gate log run`); `report` reads only that
        std::fs::write(
            l7r_event_log::guards::event_log_hooks::own_git_dir(&self.clone)
                .join("last-run-record"),
            log.join(name).display().to_string(),
        )
        .unwrap();
    }
}

// The context a minute after `World::ctx`'s.
fn later(w: &World) -> Ctx {
    Ctx {
        now: 1_000_000_060,
        ..w.ctx()
    }
}

impl World {
    // A Stop over runs that will wake the session says nothing. Returns the lines made for those runs' passes.
    fn quiet_stop(&self, transcript: Option<&Path>) -> String {
        let tr = transcript.unwrap_or_else(|| Path::new(""));
        let got = transcript.map_or_else(|| self.run("Stop"), |t| self.stop_in(t));
        assert_eq!(got, Vec::new());
        let mut waits = Vec::new();
        let held = hold(
            &self.clone,
            &self.ctx(),
            (tr, "t"),
            &mut waits,
            &|_, _, _| {},
        );
        assert_eq!(held, None);
        waits.join("\n")
    }
}

fn printed(got: &[Answer]) -> String {
    match got {
        [Answer::Print(t), Answer::OnPass(_)] => t.clone(),
        other => format!("{other:?}"),
    }
}

// The context a Stop adds, its marks after it.
fn noticed(got: &[Answer]) -> String {
    match got {
        [Answer::Notice(t), Answer::OnPass(_), ..] => t.clone(),
        other => format!("{other:?}"),
    }
}

// Applies the writes an event's answers keep for its passing, as the protocol does where no guard refuses or holds it.
fn passed(got: Vec<Answer>) -> Vec<Answer> {
    for a in &got {
        if let Answer::OnPass(w) = a {
            (w.apply)(&w.with);
        }
    }
    got
}

fn refused(got: &[Answer]) -> String {
    match got {
        [Answer::Refuse(t)] => t.clone(),
        other => format!("{other:?}"),
    }
}

#[test]
fn a_duration_reads_as_a_person_would_say_it() {
    assert_eq!(
        (printed(&[]), refused(&[]), noticed(&[])),
        ("[]".to_owned(), "[]".to_owned(), "[]".to_owned())
    );
    assert_eq!(
        (human(30), human(600), human(14_400)),
        ("30s".to_owned(), "10 min".to_owned(), "4 h".to_owned())
    );
}

// Asserts FINISHED_RUN_REPORTED.told_once.
// Asserts FINISHED_RUN_REPORTED.report_only.
#[test]
fn a_finished_run_is_surfaced_once_with_its_age() {
    let w = world("report");
    assert!(w.run("UserPromptSubmit").is_empty());
    w.record("a.json", "2001-09-09T01:46:40Z", "failed");
    std::fs::write(
        l7r_records::records::log_dir(&w.clone, "run-log").join("2026-11/note.txt"),
        "",
    )
    .unwrap();
    assert!(report(&w.clone, Some("t"), &later(&w))
        .unwrap()
        .line
        .contains("finished 60s ago and it is failed (47s) - NOT still running."));
    // a call that another guard refuses or holds drops the line, so the mark waits for the call to pass
    assert!(printed(&w.run("UserPromptSubmit")).contains("failed"));
    assert!(noticed(&w.run("Stop")).contains("failed"));
    // a turn's end says it as context, the one form there that the model reads, and once
    let end = noticed(&passed(w.run("Stop")));
    assert!(end.contains("it is failed (47s) - NOT still running"));
    assert!(w.run("Stop").is_empty() && w.run("UserPromptSubmit").is_empty());
    std::thread::sleep(std::time::Duration::from_millis(5));
    w.record("b.json", "not a time", "green");
    let green = printed(&passed(w.run("UserPromptSubmit")));
    assert!(green.contains("finished 0s ago: green (47s). It is NOT still running."));
    assert!(w.run("Stop").is_empty());
}

// A run whose output goes to `/dev/null` leaves nothing to grep: a loop on it would never end, so it is waited on by its pid.
// Asserts LIVE_RUN_NOT_ABANDONED.wait_named.
#[test]
fn a_gate_whose_output_is_thrown_away_is_waited_on_by_its_pid() {
    assert_eq!(
        super::run_said(7, "done", "/dev/null"),
        "  pid 7 `make done`, no output file: wait on it in the background: tail --pid=7 -f /dev/null"
    );
}

// A refusal reaches the session, so a finished run is said in it and marked, its line outside the text that a repeat shortens.
// Asserts FINISHED_RUN_REPORTED.told_once.
#[test]
fn a_finished_run_rides_on_the_refusal_of_a_live_one() {
    let w = world("rides");
    let log = w.root.join("run.log");
    std::fs::write(&log, "").unwrap();
    w.add(100, "make", 1, &w.clone, &["make", "done"], Some(&log));
    w.record("a.json", "2001-09-09T01:46:40Z", "failed");
    let first = refused(&w.run("Stop"));
    assert!(
        first.contains("IS STILL RUNNING")
            && first.contains("Another run, `make done`, finished 0s ago: failed (47s). Read it")
    );
    assert!(w.run("UserPromptSubmit").is_empty());
    std::fs::remove_file(w.clone.join(".git/live-run.told")).unwrap();
    w.record("b.json", "2001-09-09T01:46:40Z", "green");
    let again = refused(&w.run("Stop"));
    assert!(again.contains("green (47s)") && again.len() < first.len());
    assert!(w.run("UserPromptSubmit").is_empty());
}

// Asserts FINISHED_RUN_REPORTED.own_tree_run.
#[test]
fn outside_a_working_tree_and_with_no_cwd_it_says_nothing() {
    let w = world("outside");
    let input = json!({"cwd": "/nonexistent"});
    let s = Session::from_input(&input);
    assert!(judge(
        &Event {
            name: "Stop".to_owned(),
            input
        },
        &s,
        &w.ctx()
    )
    .is_empty());
    let e = Event {
        name: "UserPromptSubmit".to_owned(),
        input: json!({"cwd": "/"}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
    let none = Event {
        name: "UserPromptSubmit".to_owned(),
        input: json!({}),
    };
    assert!(judge(&none, &Session::from_input(&none.input), &w.ctx()).is_empty());
}

// Asserts LIVE_RUN_NOT_ABANDONED.unwatched_refused.
// Asserts LIVE_RUN_NOT_ABANDONED.once_per_root.
// Asserts LIVE_RUN_NOT_ABANDONED.wait_named.
#[test]
fn an_unwatched_run_refuses_the_turn_once_per_root() {
    let w = world("refuse");
    let log = w.root.join("run.log");
    std::fs::write(&log, "").unwrap();
    w.add(
        100,
        "make",
        1,
        &w.clone,
        &["make", "-j2", "X=1", "done"],
        Some(&log),
    );
    w.add(101, "make", 100, &w.clone, &["make", "child"], Some(&log));
    let first = refused(&w.run("Stop"));
    assert!(
        // the wait names the output, so the run line says it once
        first.contains("IS STILL RUNNING; NOTHING WILL WAKE THIS SESSION FOR IT:")
            && first.contains(&format!(
                "pid 100 `make done`: wait on it in the background: until grep -qE \"gate green|GATE NOT GREEN|GATE FAILED\" {}; do sleep 20; done",
                log.display()
            ))
            && first.contains("GATE FAILED")
    );
    assert!(!first.contains("pid 101") && w.run("Stop").is_empty());
    std::fs::write(w.clone.join(".git/live-run.told"), "7,8").unwrap();
    assert!(!refused(&w.run("Stop")).is_empty());
}

// Asserts LIVE_RUN_NOT_ABANDONED.wait_named.
#[test]
fn a_verify_gate_is_told_to_wait_with_make() {
    let w = world("verify");
    let log = w.root.join("verify-gate-1.log");
    std::fs::write(&log, "").unwrap();
    w.add(100, "gmake", 1, &w.clone, &["make", "done"], Some(&log));
    let text = refused(&w.run("Stop"));
    assert!(text.contains("pid 100 `make done`") && text.contains("make verify-wait"));
}

// Asserts LIVE_RUN_NOT_ABANDONED.tracked_passes.
// Asserts LIVE_RUN_NOT_ABANDONED.watched_passes.
#[test]
fn a_run_the_harness_tracks_or_a_waiter_watches_lets_the_turn_close() {
    let w = world("tracked");
    let out = w.root.join("task.output");
    std::fs::write(&out, "").unwrap();
    w.add(50, "claude", 1, Path::new("/"), &["claude"], None);
    w.add(60, "bash", 50, Path::new("/"), &["bash"], Some(&out));
    w.add(100, "make", 60, &w.clone, &["make", "done"], None);
    let got = w.quiet_stop(None);
    assert!(
        got.contains("the harness will wake this session")
            && got.contains(&out.to_string_lossy().into_owned())
    );
    let direct = world("direct");
    direct.add(50, "claude", 1, Path::new("/"), &["claude"], None);
    direct.add(100, "make", 50, &direct.clone, &["make", "done"], None);
    assert!(direct
        .quiet_stop(None)
        .contains("(its output: the harness)"));
    let w2 = world("watched");
    let log = w2.root.join("watched.log");
    std::fs::write(&log, "").unwrap();
    w2.add(100, "make", 1, &w2.clone, &["make", "done"], Some(&log));
    let loop_cmd = format!("until grep -q X {}; do sleep 3; done", log.display());
    w2.add(
        200,
        "bash",
        1,
        Path::new("/"),
        &["bash", "-c", &loop_cmd],
        None,
    );
    let said = w2.quiet_stop(None);
    assert!(
        said.contains("a waiter (pid 200) is watching") && said.contains("will wake this session")
    );
}

// A task's notification in the session's transcript, as Claude Code writes it.
fn notice(id: &str, summary: &str) -> String {
    format!(
        r#"{{"type":"user","message":{{"role":"user","content":"<task-notification>\n<task-id>{id}</task-id>\n<status>completed</status>\n<summary>{summary}</summary>\n</task-notification>"}}}}"#
    )
}

impl World {
    // The harness as a background session's process is: its `comm` is its executable's name, a version number, and its first
    // argument is `claude bg-spare`.
    fn versioned_harness(&self, pid: u32) {
        self.add(
            pid,
            "2.1.325",
            1,
            Path::new("/"),
            &["claude bg-spare", "--bg-spare", "/tmp/x.claim.sock"],
            None,
        );
    }

    // A run the harness `harness` holds: the shell it ran (pid 60) writing `tasks/<task>.output`, and `make <target>` (pid 100)
    // under it in the clone; the output file.
    fn held_run(&self, harness: u32, task: &str, target: &str) -> PathBuf {
        let tasks = self.root.join("tmp/-diagram/s/tasks");
        std::fs::create_dir_all(&tasks).unwrap();
        let out = tasks.join(format!("{task}.output"));
        std::fs::write(&out, "").unwrap();
        self.add(
            60,
            "bash",
            harness,
            Path::new("/"),
            &["bash", "-c", "make"],
            Some(&out),
        );
        self.add(100, "make", 60, &self.clone, &["make", target], Some(&out));
        out
    }

    // The event log's line for a background launch, as `event_log_hooks` writes it: `bg` the task, `by` the calling agent.
    fn launched(&self, task: &str, by: Option<&str>) {
        self.launched_in("t", task, by);
    }

    // [`Self::launched`] by session `sid`.
    fn launched_in(&self, sid: &str, task: &str, by: Option<&str>) {
        let dir = self.clone.join(".git/l7r-events");
        std::fs::create_dir_all(&dir).unwrap();
        let by = by.map_or_else(String::new, |a| format!(r#","by":"{a}""#));
        let line = format!(
            r#"{{"t":"T","sid":"{sid}","ev":"PostToolUse","tool":"Bash","id":"u"{by},"ms":4,"bg":"{task}"}}"#
        );
        let log = dir.join("451-x.jsonl");
        let had = std::fs::read_to_string(&log).unwrap_or_default();
        std::fs::write(&log, had + &line + "\n").unwrap();
    }

    // A Stop whose payload names the session's transcript.
    fn stop_in(&self, transcript: &Path) -> Vec<Answer> {
        let input = json!({"session_id": "t", "cwd": self.clone.to_string_lossy(), "transcript_path": transcript.to_string_lossy()});
        let s = Session::from_input(&input);
        let e = Event {
            name: "Stop".to_owned(),
            input,
        };
        judge(&e, &s, &self.ctx())
    }

    // A `SessionStart` of `source`: `compact` after a compaction.
    fn start_in(&self, source: &str) -> Vec<Answer> {
        let input =
            json!({"session_id": "t", "cwd": self.clone.to_string_lossy(), "source": source});
        let s = Session::from_input(&input);
        let e = Event {
            name: "SessionStart".to_owned(),
            input,
        };
        judge(&e, &s, &self.ctx())
    }

    fn transcript(&self, lines: &[String]) -> PathBuf {
        let tr = self.root.join("session.jsonl");
        std::fs::write(&tr, lines.join("\n") + "\n").unwrap();
        tr
    }
}

// A background session's harness is named by its version and known by its first argument, so the run that the session's own
// background call started is tracked.
// Asserts LIVE_RUN_NOT_ABANDONED.tracked_passes.
#[test]
fn a_harness_named_by_its_version_tracks_the_session_s_own_run() {
    let w = world("versioned");
    w.versioned_harness(50);
    let out = w.held_run(50, "bmain", "land");
    w.launched("bmain", None);
    let tr = w.transcript(&[]);
    let said = w.quiet_stop(Some(&tr));
    let woke = said.contains("the harness will wake this session")
        && said.contains(&out.to_string_lossy().into_owned());
    assert!(woke); // said names the harness's wake and the run's output
    let args = vec!["judge".to_owned(), w.clone.to_string_lossy().into_owned()];
    assert!(with(&args, &w.ctx()).stdout.contains(" land tracked "));
}

// A run a builder started is the builder's to wait on while the builder runs, since its own notice wakes the session. By
// `set_down_hooks`' reading a builder runs once launched or resumed, or between turns with work of its own going. Once its final
// notice is in, nothing will wake the session, so the run is refused like a detached one, and a waiter on its output lets the turn
// close.
// Asserts LIVE_RUN_NOT_ABANDONED.starter_waits.
#[test]
fn a_run_its_still_running_builder_started_lets_the_turn_close_until_the_builder_stops() {
    let w = world("builder");
    w.versioned_harness(50);
    let out = w.held_run(50, "bbuild", "rust-test");
    w.launched("bbuild", Some("abuild"));
    let launched = r#"{"toolUseResult": {"agentId": "abuild"}}"#.to_owned();
    let tr = w.transcript(&[launched.clone()]);
    let said = w.quiet_stop(Some(&tr));
    assert!(
        said.contains(
            "`make rust-test` (pid 100) is still going; its builder abuild is still running"
        ) && said.contains(&out.to_string_lossy().into_owned())
    );
    // interim: the builder ended its turn waiting on its own background work, this run
    let own = tr.with_extension("").join("subagents");
    std::fs::create_dir_all(&own).unwrap();
    std::fs::write(
        own.join("agent-abuild.jsonl"),
        r#"{"isSidechain":true,"agentId":"abuild","toolUseResult":{"backgroundTaskId":"bbuild"}}"#
            .to_owned()
            + "\n",
    )
    .unwrap();
    let waiting = notice(
        "abuild",
        r#"Agent \"T85\" is waiting on its own background work"#,
    );
    let tr = w.transcript(&[launched.clone(), waiting.clone()]);
    assert!(w
        .quiet_stop(Some(&tr))
        .contains("its builder abuild is still running"));
    // its final notice: the builder has stopped, and nothing will wake the session for its run
    let tr = w.transcript(&[
        launched,
        waiting,
        notice("abuild", r#"Agent \"T85\" completed"#),
    ]);
    let text = refused(&w.stop_in(&tr));
    let named = format!(
        "pid 100 `make rust-test`: wait on it in the background: tail --pid=100 -f /dev/null; tail -20 {}",
        out.display()
    );
    assert!(text.contains(&named));
    assert!(w.stop_in(&tr).is_empty(), "once per root run");
    std::fs::remove_file(w.clone.join(".git/live-run.told")).unwrap();
    let wait = format!("until grep -q X {}; do sleep 3; done", out.display());
    w.add(200, "bash", 1, Path::new("/"), &["bash", "-c", &wait], None);
    assert!(w
        .quiet_stop(Some(&tr))
        .contains("a waiter (pid 200) is watching"));
}

// Under a harness named `claude` too, a stopped builder's run is refused. A launch whose agent neither the session's transcript nor
// a running dispatcher accounts for, or a transcript that cannot be read, is no running builder either. A run whose launch no log
// names (a foreground call, or a background one whose `PostToolUse` line has not come) is held by an agent mid-call and stays the
// harness's.
// Asserts LIVE_RUN_NOT_ABANDONED.starter_waits.
#[test]
fn a_stopped_or_unknown_builder_s_run_refuses_and_an_unlogged_one_stays_tracked() {
    let w = world("stopped");
    w.add(50, "claude", 1, Path::new("/"), &["claude"], None);
    w.held_run(50, "bgone", "static");
    w.launched("bother", Some("aother"));
    let tr = w.transcript(&[
        r#"{"toolUseResult": {"agentId": "agone"}}"#.to_owned(),
        notice("agone", r#"Agent \"T84\" completed"#),
    ]);
    assert!(w
        .quiet_stop(Some(&tr))
        .contains("the harness will wake this session"));
    w.launched("bgone", Some("agone"));
    assert!(refused(&w.stop_in(&tr)).contains("pid 100 `make static`"));
    std::fs::remove_file(w.clone.join(".git/live-run.told")).unwrap();
    let nested = world("nested");
    nested.versioned_harness(50);
    nested.held_run(50, "bsub", "static");
    nested.launched("bsub", Some("asub"));
    let empty = nested.transcript(&[]);
    assert!(refused(&nested.stop_in(&empty)).contains("pid 100 `make static`"));
    std::fs::remove_file(nested.clone.join(".git/live-run.told")).unwrap();
    // no transcript: refused all the same and, the block unchanged, in one line
    assert_eq!(
        refused(&nested.run("Stop")),
        "still: A MAKE RUN THIS SESSION STARTED IS STILL - unchanged since 01:46"
    );
}

// A run that ended while it was read is no run: gone before its ancestors are read, it has none and would read as a root with no
// output. A zombie's run has ended too.
// Asserts LIVE_RUN_NOT_ABANDONED.runs_by_tree.
#[test]
fn a_run_that_ends_while_it_is_read_is_no_run() {
    let w = world("gone");
    w.add(100, "make", 1, &w.clone, &["make", "quick"], None);
    std::fs::remove_file(w.proc.join("100/stat")).unwrap();
    assert!(w.run("Stop").is_empty());
    std::fs::write(w.proc.join("100/stat"), "100 (make) Z 1 0 0").unwrap();
    assert!(w.run("Stop").is_empty());
    std::fs::write(w.proc.join("100/stat"), "100 (make) S 1 0 0").unwrap();
    assert!(refused(&w.run("Stop")).contains(
        "pid 100 `make quick`, no output file: wait on it in the background: tail --pid=100 -f /dev/null"
    ));
}

// A run is its starter's to wait on. One whose launch line has another session's `sid` is that session's run, its own Stop's to
// name. One that a builder's own sub-agent made (`by` names an agent the session's transcript never does, and its meta's
// `parentAgentId` a running builder whose own transcript launched it) waits on the sub-agent while it runs, and is refused once it
// has stopped: in full, then, unchanged, in one line, and in full again after a Stop that passed without it.
// Asserts LIVE_RUN_NOT_ABANDONED.starter_waits.
#[test]
fn another_session_s_run_or_a_builder_s_sub_agent_s_is_left_to_its_starter() {
    let w = world("starter");
    w.versioned_harness(50);
    let out = w.held_run(50, "bpage", "lines");
    w.launched_in("page", "bpage", Some("apage"));
    let tr = w.transcript(&[]);
    let said = w.quiet_stop(Some(&tr));
    assert!(said.contains(
        "`make lines` (pid 100) is still going; session page started it, and that session's own Stop names it"
    ) && said.contains(&out.to_string_lossy().into_owned()));
    let args = vec!["judge".to_owned(), w.clone.to_string_lossy().into_owned()];
    assert!(with(&args, &w.ctx()).stdout.contains(" lines tracked "));
    let sub = world("sub-agent");
    sub.versioned_harness(50);
    sub.held_run(50, "bsub", "rust-test");
    sub.launched("bsub", Some("asub"));
    let tr = sub.transcript(&[r#"{"toolUseResult": {"agentId": "abuild"}}"#.to_owned()]);
    let own = tr.with_extension("").join("subagents");
    std::fs::create_dir_all(&own).unwrap();
    let meta = json!({"spawnDepth": 2, "parentAgentId": "abuild"}).to_string();
    std::fs::write(own.join("agent-asub.meta.json"), meta).unwrap();
    let launch = "{\"agentId\":\"abuild\",\"toolUseResult\":{\"agentId\":\"asub\"}}\n";
    std::fs::write(own.join("agent-abuild.jsonl"), launch).unwrap();
    let said = sub.quiet_stop(Some(&tr));
    let waits = "`make rust-test` (pid 100) is still going; its builder asub is still running";
    assert!(said.contains(waits), "{said}");
    // the sub-agent has stopped: refused in full, and again in one line
    let ended = notice("asub", r#"Agent \"review\" completed"#);
    std::fs::write(own.join("agent-abuild.jsonl"), format!("{launch}{ended}\n")).unwrap();
    assert!(refused(&sub.stop_in(&tr))
        .contains("pid 100 `make rust-test`: wait on it in the background"));
    std::fs::remove_file(sub.clone.join(".git/live-run.told")).unwrap();
    assert!(refused(&sub.stop_in(&tr)).starts_with("still: A MAKE RUN THIS SESSION"));
    // a Stop that passes without the block - a waiter on the run's output - and its return is said in full
    std::fs::remove_file(sub.clone.join(".git/live-run.told")).unwrap();
    let out = sub.root.join("tmp/-diagram/s/tasks/bsub.output");
    let wait = format!("until grep -q X {}; do sleep 3; done", out.display());
    sub.add(200, "bash", 1, Path::new("/"), &["bash", "-c", &wait], None);
    assert!(sub
        .quiet_stop(Some(&tr))
        .contains("a waiter (pid 200) is watching"));
    std::fs::remove_dir_all(sub.proc.join("200")).unwrap();
    assert!(refused(&sub.stop_in(&tr))
        .contains("pid 100 `make rust-test`: wait on it in the background"));
}

// A compaction forgets what was said: a run refused in full, then in one line, is refused in full again, its command with it, after
// a `SessionStart` whose source is `compact`. The `SessionStart` itself says nothing.
#[test]
fn after_a_compaction_the_run_refusal_is_said_in_full_again() {
    let w = world("forget");
    w.versioned_harness(50);
    w.held_run(50, "bgone", "rust-test");
    w.launched("bgone", Some("agone"));
    let tr = w.transcript(&[]);
    let first = refused(&w.stop_in(&tr));
    let named = first.contains("pid 100 `make rust-test`: wait on it in the background");
    assert!(named, "{first}");
    std::fs::remove_file(w.clone.join(".git/live-run.told")).unwrap();
    assert!(refused(&w.stop_in(&tr)).starts_with("still: A MAKE RUN THIS SESSION"));
    assert!(w.start_in("compact").is_empty());
    std::fs::remove_file(w.clone.join(".git/live-run.told")).unwrap();
    assert_eq!(refused(&w.stop_in(&tr)), first);
}

// Asserts WAIT_BOUNDED_BY_PRODUCER.dead_waiter_reported.
#[test]
fn a_waiter_on_a_dead_producer_is_reported_and_the_marker_cleared() {
    let w = world("stale");
    let dead = w.root.join("dead.log");
    std::fs::write(&dead, "").unwrap();
    std::fs::write(w.clone.join(".git/live-run.told"), "9").unwrap();
    let cmd = format!("until grep -q X {}; do sleep 3; done", dead.display());
    w.add(300, "bash", 1, &w.clone, &["bash", "-c", &cmd], None);
    // said as context, and once for each waiter, since said at every Stop it would never let the turn end
    let said = noticed(&passed(w.run("Stop")));
    assert!(
        said.contains("SPINNING ON A DEAD PRODUCER")
            && said.contains(&format!("  pid 300 {}", dead.display()))
            && said.ends_with("then: kill 300")
    );
    assert!(!w.clone.join(".git/live-run.told").exists());
    assert!(w.run("Stop").is_empty());
    w.add(301, "bash", 1, &w.clone, &["bash", "-c", &cmd], None);
    let second = noticed(&passed(w.run("Stop")));
    assert!(second.contains("  pid 301 ") && !second.contains("  pid 300 "));
    assert!(w.run("Stop").is_empty());
    // with the waiters gone the mark goes too
    for pid in ["300", "301"] {
        std::fs::remove_dir_all(w.procs().root.join(pid)).unwrap();
    }
    assert!(w.clone.join(".git/dead-waiter.told").exists());
    assert!(w.run("Stop").is_empty());
    assert!(!w.clone.join(".git/dead-waiter.told").exists());
}

#[test]
fn the_command_line_answers_each_mode() {
    let w = world("cli");
    let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let c = w.clone.to_string_lossy().into_owned();
    let ctx = w.ctx();
    assert_eq!(with(&args(&["check", &c]), &ctx).stdout, "");
    w.record("a.json", "2001-09-09T01:46:40Z", "green");
    assert!(with(&args(&["check", &c]), &ctx)
        .stdout
        .starts_with("finished-run:"));
    assert_eq!(with(&args(&["seen", &c]), &ctx).stdout, "");
    assert_eq!(with(&args(&["check", &c]), &ctx).stdout, "");
    let log = w.root.join("l");
    std::fs::write(&log, "").unwrap();
    w.add(100, "make", 1, &w.clone, &["make", "x"], Some(&log));
    assert_eq!(with(&args(&["live", &c]), &ctx).stdout, "100 x\n");
    assert_eq!(
        with(&args(&["judge", &c]), &ctx).stdout,
        format!("100 x unwatched {}\n", log.display())
    );
    assert_eq!(with(&args(&["stale"]), &ctx).code, 0);
    assert_eq!(with(&args(&["stale", &c]), &ctx).code, 0);
    assert_eq!(with(&args(&["live"]), &ctx).code, 2);
    let l = log.to_string_lossy().into_owned();
    assert_eq!(with(&args(&["alive", &l]), &ctx).code, 1);
    w.add(
        101,
        "bash",
        1,
        &w.clone,
        &["bash", "-c", &format!("sleep 9; echo x >> {l}")],
        None,
    );
    let alive = with(&args(&["alive", &l]), &ctx);
    assert_eq!(
        (alive.stdout.as_str(), alive.code),
        ("alive 101 writes it\n", 0)
    );
    assert_eq!(with(&args(&["alive"]), &ctx).code, 2);
    assert_eq!(cli(&args(&[])).code, 2);
}

// The idle check's process table: a session's background shell is the one whose stdout or stderr is its
// `<session>/tasks/<id>.output`; another session's, or a file elsewhere, is none. A waiter on a dead producer is given as its pid
// and file. A table with no process cannot be read.
// Asserts WAIT_BOUNDED_BY_PRODUCER.dead_waiter_reported.
#[test]
fn the_idle_check_reads_which_shells_run_and_which_wait_on_the_dead() {
    use l7r_set_down::guards::set_down_hooks::Procs as _;
    let w = world("idle-procs");
    assert_eq!(w.ctx().writers("s1"), None, "an empty table");
    let tasks = w.root.join("tmp/s1/tasks");
    std::fs::create_dir_all(&tasks).unwrap();
    let dead = w.root.join("run.log");
    std::fs::write(&dead, "").unwrap();
    let cmd = format!(
        "until grep -q '^ALL DONE' {}; do sleep 60; done",
        dead.display()
    );
    w.add(
        300,
        "bash",
        1,
        &w.clone,
        &["bash", "-c", &cmd],
        Some(&tasks.join("bw1.output")),
    );
    std::os::unix::fs::symlink(tasks.join("bw1.output"), w.proc.join("300/fd/2")).unwrap();
    w.add(
        301,
        "sleep",
        300,
        &w.clone,
        &["sleep", "60"],
        Some(&tasks.join("bw1.output")),
    );
    w.add(
        302,
        "bash",
        1,
        &w.clone,
        &["bash"],
        Some(&w.root.join("tmp/s2/tasks/bo.output")),
    );
    w.add(
        303,
        "bash",
        1,
        &w.clone,
        &["bash"],
        Some(&w.root.join("tmp/s1/other/bq.output")),
    );
    w.add(
        304,
        "bash",
        1,
        &w.clone,
        &["bash"],
        Some(&w.root.join("tmp/s1/tasks/bq.log")),
    );
    w.add(305, "bash", 1, &w.clone, &["bash"], None);
    let held = w.ctx().writers("s1").unwrap();
    assert_eq!(held.len(), 1, "{held:?}");
    assert_eq!(held["bw1"], vec![300, 301]);
    assert_eq!(w.ctx().stale(), vec![(300, dead.display().to_string())]);
}

// A Monitor known by its command line: a live process holding the fragment, never this one, an ancestor or a zombie.
#[test]
fn a_running_command_is_found_by_its_command_line() {
    use l7r_set_down::guards::set_down_hooks::Procs as _;
    let w = world("idle-running");
    let line = "until grep -q '\"'\"'^ALL DONE'\"'\"' /c/run.log; do sleep 60; done";
    w.add(
        400,
        "bash",
        1,
        &w.clone,
        &["bash", "-c", &format!("eval '{line}'")],
        None,
    );
    w.add(
        401,
        "bash",
        1,
        &w.clone,
        &["bash", "-c", &format!("eval '{line}'")],
        None,
    );
    std::fs::write(w.proc.join("401/stat"), "401 (bash) Z 1 0 0").unwrap();
    w.add(
        99_999,
        "l7r-guard",
        1,
        &w.clone,
        &["l7r-guard", "/c/run.log; do sleep 60; done"],
        None,
    );
    assert_eq!(w.ctx().running("/c/run.log; do sleep 60; done"), vec![400]);
    assert!(w.ctx().running("nothing runs this").is_empty());
}

// In a linked worktree (a pool tree) `.git` is a file, so no mark can be written under it; without its mark a finished run would be
// told on every turn and an unwatched run refused on every Stop. Each mark is the tree's, since the run it names or the runs it
// lists are that tree's, so it lives in the tree's own git dir, apart from the clone's marks.
// Asserts LIVE_RUN_NOT_ABANDONED.once_per_root.
// Asserts FINISHED_RUN_REPORTED.told_once.
// Asserts FINISHED_RUN_REPORTED.own_tree_run.
#[test]
fn in_a_linked_worktree_each_mark_is_kept_in_the_trees_own_git_dir() {
    let mut w = world("linked");
    let (clone, tree) = l7r_base::testkit::held_linked_worktree(&w.root.join("git"));
    let own = l7r_event_log::guards::event_log_hooks::own_git_dir(&tree);
    w.clone = tree.clone();
    w.record("a.json", "2001-09-09T01:46:40Z", "green");
    super::told(&report(&tree, Some("t"), &later(&w)).unwrap().mark);
    assert!(report(&tree, Some("t"), &later(&w)).is_none());
    assert_eq!(
        std::fs::read_to_string(own.join("finished-run.seen")).unwrap(),
        "a.json"
    );
    // one store for the clone and its trees: the clone's newer run, a record of its own, is not the tree's, whose gate named its
    // own last run in the tree's git dir
    let log = l7r_records::records::log_dir(&clone, "run-log").join("2026-11");
    assert_eq!(
        log,
        l7r_records::records::log_dir(&tree, "run-log").join("2026-11")
    );
    std::fs::write(
        own.join("last-run-record"),
        log.join("a.json").display().to_string(),
    )
    .unwrap();
    std::fs::write(log.join("b.json"), r#"{"result": "green"}"#).unwrap();
    std::fs::write(
        l7r_event_log::guards::event_log_hooks::own_git_dir(&clone).join("last-run-record"),
        log.join("b.json").display().to_string(),
    )
    .unwrap();
    let other = report(&clone, Some("t"), &later(&w)).unwrap();
    assert!(other.line.contains("green"));
    super::told(&other.mark);
    assert_eq!(
        std::fs::read_to_string(
            l7r_event_log::guards::event_log_hooks::own_git_dir(&clone).join("finished-run.seen")
        )
        .unwrap(),
        "b.json"
    );
    assert!(report(&tree, Some("t"), &later(&w)).is_none());
    let out = w.root.join("run.log");
    std::fs::write(&out, "").unwrap();
    w.add(100, "make", 1, &tree, &["make", "done"], Some(&out));
    assert!(!refused(&w.run("Stop")).is_empty());
    assert!(w.run("Stop").is_empty());
    assert_eq!(
        std::fs::read_to_string(own.join("live-run.told")).unwrap(),
        "100"
    );
    assert!(!clone.join(".git/live-run.told").exists());
}

// The store of run records holds every tree's runs, so a tree that names no last run of its own, such as a fresh pool tree, is told
// of none, never of the store's newest, which is another tree's.
// Asserts FINISHED_RUN_REPORTED.own_tree_run.
#[test]
fn a_tree_that_names_no_run_of_its_own_is_told_of_none() {
    let w = world("unnamed");
    let (clone, tree) = l7r_base::testkit::held_linked_worktree(&w.root.join("git"));
    let log = l7r_records::records::log_dir(&clone, "run-log").join("2026-11");
    std::fs::create_dir_all(&log).unwrap();
    std::fs::write(
        log.join("other.json"),
        r#"{"utc": "2001-09-09T01:46:40Z", "target": "done", "result": "green"}"#,
    )
    .unwrap();
    assert_eq!(report(&tree, Some("t"), &later(&w)), None);
    assert_eq!(report(&clone, Some("t"), &later(&w)), None);
}

// In the develop branch layout every tree is nested in the main checkout and its `.git` is a file. A run is the nearest tree's, the
// main checkout's common directory is the one that the refusal and the said-once mark are kept under, and the tree's own marks stay
// in its own git dir.
// Asserts LIVE_RUN_NOT_ABANDONED.runs_by_tree.
// Asserts LIVE_RUN_NOT_ABANDONED.once_per_root.
#[test]
fn in_the_develop_branch_layout_a_run_is_its_own_tree_s_and_the_common_dir_the_checkout_s() {
    use l7r_base::layout::{Layout, Shape};
    let mut w = world("layout");
    let (main, coordinator, land) = l7r_base::testkit::layout_trees(&w.root.join("diagram"));
    assert_eq!(Layout::of(&coordinator).unwrap().shape(), Shape::Layout);
    assert_eq!(super::common_of(&coordinator), main.join(".git"));
    assert_eq!(super::common_of(&land), main.join(".git"));
    assert_eq!(super::common_of(&main), main.join(".git"));
    assert_eq!(
        super::clone_of(&coordinator.display().to_string()),
        Some(coordinator.clone())
    );
    assert_eq!(super::runs::owner(&land.join("a.md")), Some(land.clone()));
    assert_eq!(super::runs::owner(&main.join("a.md")), Some(main.clone()));
    // the lane's run is the lane's, never the coordinator's nor the main checkout's that holds both
    let out = w.root.join("run.log");
    std::fs::write(&out, "").unwrap();
    w.add(100, "make", 1, &land, &["make", "done"], Some(&out));
    w.clone = coordinator.clone();
    assert!(w.run("Stop").is_empty());
    w.clone = main.clone();
    assert!(w.run("Stop").is_empty());
    // the coordinator's own run refuses its Stop once, the mark in its own git dir
    w.add(101, "make", 1, &coordinator, &["make", "done"], Some(&out));
    w.clone = coordinator.clone();
    assert!(refused(&w.run("Stop")).contains("`make done`"));
    let own = l7r_event_log::guards::event_log_hooks::own_git_dir(&coordinator);
    assert_eq!(own, main.join(".git/worktrees/coordinator"));
    assert_eq!(
        std::fs::read_to_string(own.join("live-run.told")).unwrap(),
        "101"
    );
    assert!(!main.join(".git/live-run.told").exists());
    assert!(w.run("SessionStart").is_empty());
    // a `.git` file naming no `gitdir:` is its own answer
    let odd = w.root.join("odd");
    std::fs::create_dir_all(&odd).unwrap();
    std::fs::write(odd.join(".git"), "not a pointer\n").unwrap();
    assert_eq!(super::common_of(&odd), odd.join(".git"));
}

// The real context's tree comes from the test's own environment. Read from the process's, it would have a test ask the main
// checkout's `writer-alive.sh` about every real waiter on the host, and where that checkout's guard is stale its wrapper would
// start a build that outlives the test run.
#[test]
fn the_real_context_reads_its_tree_from_the_test_s_own_environment() {
    l7r_base::env::set("L7R_GUARD_TREE", "/t145-tree");
    let tree = Ctx::real().tree;
    l7r_base::env::unset("L7R_GUARD_TREE");
    assert_eq!(tree, Path::new("/t145-tree"));
    assert_eq!(Ctx::real().tree, Path::new("/diagram"));
}

// A run that will wake the session asks nothing, so a Stop says nothing of it: the line would ride on every other hook's block. The
// pass is still recorded under its own rule. Only an unwatched run, which nothing will wake the session for, is said.
// Asserts LIVE_RUN_NOT_ABANDONED.pass_silent.
#[test]
fn a_run_that_will_wake_the_session_is_silent_at_stop() {
    let w = world("silent-tracked");
    let out = w.root.join("task.output");
    std::fs::write(&out, "").unwrap();
    w.add(50, "claude", 1, Path::new("/"), &["claude"], None);
    w.add(60, "bash", 50, Path::new("/"), &["bash"], Some(&out));
    w.add(100, "make", 60, &w.clone, &["make", "done"], None);
    assert_eq!(w.run("Stop"), Vec::new());
    let watched = world("silent-watched");
    let log = watched.root.join("watched.log");
    std::fs::write(&log, "").unwrap();
    watched.add(
        100,
        "make",
        1,
        &watched.clone,
        &["make", "done"],
        Some(&log),
    );
    let wait = format!("until grep -q X {}; do sleep 3; done", log.display());
    watched.add(200, "bash", 1, Path::new("/"), &["bash", "-c", &wait], None);
    assert_eq!(watched.run("Stop"), Vec::new());
}

// A run's launch line is looked for only in the event logs written since its output was made. A log last written before cannot hold
// it, and a launch no log names would otherwise have every log of the clone read, hundreds of megabytes, at each Stop. With no such
// time every log is read.
#[test]
fn a_log_last_written_before_the_run_began_is_not_read() {
    let w = world("launch-since");
    w.launched("k1", Some("a1"));
    let logs = w.clone.join(".git/l7r-events");
    let log = std::fs::File::options()
        .append(true)
        .open(logs.join("451-x.jsonl"))
        .unwrap();
    let now = std::time::SystemTime::now();
    log.set_modified(now - std::time::Duration::from_secs(3600))
        .unwrap();
    assert_eq!(super::launch_of(&logs, "k1", Some(now)), None);
    assert_eq!(
        super::launch_of(&logs, "k1", None),
        Some((Some("a1".to_owned()), "t".to_owned()))
    );
    log.set_modified(now).unwrap();
    assert!(super::launch_of(&logs, "k1", Some(now)).is_some());
}

mod detached;
mod ended;
mod quiet;
mod runner;

// The idle check's table is the machine's own: a process this test starts is found in it by its command line.
#[test]
fn the_idle_check_s_table_is_the_real_one() {
    use l7r_set_down::guards::set_down_hooks::Procs as _;
    let length = format!("60.{}", std::process::id());
    let mut child = std::process::Command::new("sleep")
        .arg(&length)
        .spawn()
        .unwrap();
    let found = super::idle_procs().running(&length);
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(found.contains(&child.id()), "{found:?}");
}

// The runs of other targets, and the older of two, said once each.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::super::background::{launched, Launch};
use super::{judge, passed, printed, report, world, World};
use karo_hooks::protocol::Answer;
use karo_hooks::protocol::Event;
use karo_os::session::Session;

impl World {
    // A prompt whose lines reach the session.
    fn prompt(&self) -> Vec<Answer> {
        passed(self.run("UserPromptSubmit"))
    }

    fn launch(&self, id: &str, command: &str) {
        self.launch_by("t", id, command);
    }

    fn launch_by(&self, session: &str, id: &str, command: &str) {
        let input = json!({"session_id": session, "cwd": self.clone, "tool_name": "Bash", "duration_ms": 180_000,
            "tool_input": {"command": command}, "tool_response": {"backgroundTaskId": id}});
        let s = Session::from_input(&input);
        let event = Event {
            name: "PostToolUse".to_owned(),
            input,
        };
        assert_eq!(judge(&event, &s, &self.ctx()), Vec::new());
    }

    // A background shell, its output written.
    fn shell(&self, pid: u32, id: &str, said: &str) -> PathBuf {
        let dir = self.root.join("s/tasks");
        std::fs::create_dir_all(&dir).unwrap();
        let out = dir.join(format!("{id}.output"));
        std::fs::write(&out, said).unwrap();
        stamp(&out, 1_000_000_000 - 60);
        self.add(
            pid,
            "bash",
            1,
            &self.clone,
            &["bash", "-c", "x"],
            Some(&out),
        );
        out
    }

    fn end(&self, pid: u32) {
        std::fs::remove_dir_all(self.proc.join(pid.to_string())).unwrap();
    }
}

fn stamp(file: &Path, at: u64) {
    let f = std::fs::File::options().write(true).open(file).unwrap();
    f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(at))
        .unwrap();
}

// Would catch a background run of a target other than `done` ending unsaid, or said while it still runs, or said twice.
// Asserts FINISHED_RUN_REPORTED.told_once.
#[test]
fn a_background_run_of_any_target_is_said_once_when_it_has_ended() {
    let w = world("ended");
    w.add(9, "bash", 1, &w.clone, &["bash"], None);
    let red = w.shell(
        100,
        "b1",
        "x\nmake: *** [Makefile:3: static] Error 2\nmake: *** Waiting for unfinished jobs....\n",
    );
    w.launch("b1", "make static");
    let green = w.shell(101, "b2", "fine\n");
    w.launch("b2", "make claims-owed && make quick; make quick");
    assert!(w.prompt().is_empty());
    w.end(100);
    assert_eq!(
        printed(&w.prompt()),
        format!("finished-run: `make static` finished 60s ago and it failed: make: *** [Makefile:3: static] Error 2 (120s) - NOT still running. Read it before you report on it: {}", red.display())
    );
    assert!(w.prompt().is_empty());
    w.end(101);
    assert_eq!(
        printed(&w.prompt()),
        format!("finished-run: `make claims-owed`, `make quick` finished 60s ago: no make error in its output (120s). It is NOT still running. Its output: {}", green.display())
    );
    assert!(passed(w.run("Stop")).is_empty());
}

// Would catch a result read from the empty output of a make whose words went to a log.
// Asserts FINISHED_RUN_REPORTED.told_once.
#[test]
fn a_run_s_result_is_read_from_the_log_its_command_writes() {
    let w = world("ended-log");
    w.add(9, "bash", 1, &w.clone, &["bash"], None);
    let log = w.root.join("run.log");
    std::fs::write(&log, "make: *** No rule to make target 'x'.  Stop.\n").unwrap();
    stamp(&log, 1_000_000_000);
    w.launch("b1", &format!("make x > {} 2>&1", log.display()));
    let said = printed(&w.prompt());
    assert!(
        said.contains(
            "finished 0s ago and it failed: make: *** No rule to make target 'x'.  Stop. (180s)"
        ) && said.ends_with(log.to_str().unwrap()),
        "{said}"
    );
}

// Would catch a run with no output found going unsaid, or being called ended while its make still runs.
// Asserts FINISHED_RUN_REPORTED.told_once.
#[test]
fn a_run_whose_output_was_not_found_is_said_once_no_make_of_it_runs() {
    let w = world("ended-unknown");
    w.add(9, "bash", 1, &w.clone, &["bash"], None);
    w.launch("b1", "make quick");
    w.add(200, "make", 1, &w.clone, &["make", "quick"], None);
    assert!(w.prompt().is_empty());
    w.end(200);
    assert_eq!(
        printed(&w.prompt()),
        "finished-run: `make quick`, launched 3 min ago, has finished, its result unknown: no output of it is left. It is NOT still running."
    );
}

// Would catch a `make done` said twice, by its record and by its launch, and one killed before it wrote a record going unsaid.
// Asserts FINISHED_RUN_REPORTED.told_once.
#[test]
fn a_background_gate_is_said_by_its_record_or_where_it_left_none() {
    let w = world("ended-done");
    w.add(9, "bash", 1, &w.clone, &["bash"], None);
    // each gate's last word is at 01:45:40
    w.shell(100, "b1", "GATE\n");
    w.launch("b1", "make done");
    w.end(100);
    w.record("a.json", "2001-09-09T01:45:42Z", "green");
    assert!(
        printed(&w.prompt()).ends_with("finished 58s ago: green (47s). It is NOT still running.")
    );
    assert!(w.prompt().is_empty());
    // killed, and a later gate recorded before the next report: both are said
    w.shell(101, "b2", "GATE\n");
    w.launch("b2", "make done");
    w.end(101);
    w.record("b.json", "2001-09-09T01:46:30Z", "green");
    let said = printed(&w.prompt());
    assert!(
        said.contains("finished 10s ago: green")
            && said.contains("`make done` finished 60s ago: no make error in its output"),
        "{said}"
    );
}

// Would catch a session's own run used up by the report of another session in its tree, and a session told of another's run.
// Asserts FINISHED_RUN_REPORTED.told_once.
// Asserts FINISHED_RUN_REPORTED.own_tree_run.
#[test]
fn the_session_that_launched_a_run_is_told_whoever_reports_first() {
    let w = world("ended-session");
    w.add(9, "bash", 1, &w.clone, &["bash"], None);
    w.shell(100, "b1", "fine\n");
    w.launch_by("other", "b1", "make quick");
    w.shell(101, "b2", "GATE\n");
    w.launch_by("other", "b2", "make done");
    w.end(100);
    w.end(101);
    w.record("a.json", "2001-09-09T01:45:42Z", "green");
    // the tree's record goes to the first session to ask, the launches to their own
    let first = printed(&w.prompt());
    assert!(
        first.contains("`make done`") && !first.contains("`make quick`"),
        "{first}"
    );
    assert!(w.prompt().is_empty());
    let own = report(&w.clone, Some("other"), &w.ctx()).unwrap().line;
    assert!(
        own.contains("`make quick` finished") && own.contains("`make done` finished"),
        "{own}"
    );
    // by hand, every session's is asked for
    assert!(report(&w.clone, None, &w.ctx()).is_some());
    // a session that never asks again leaves no note for good
    let week = super::Ctx {
        now: 1_000_000_000 + 8 * 24 * 3600,
        ..w.ctx()
    };
    assert_eq!(report(&w.clone, Some("t"), &week), None);
    assert_eq!(report(&w.clone, Some("other"), &week), None);
}

// Would catch a gate said twice where its record is told before the gate itself has ended, and a gate refused for another's running
// passed over as that other's.
// Asserts FINISHED_RUN_REPORTED.told_once.
#[test]
fn a_gate_told_by_its_record_before_it_ended_is_not_said_again_and_a_refused_one_is() {
    let w = world("ended-early");
    w.shell(100, "b1", "GATE\n");
    w.launch("b1", "make done");
    w.shell(
        101,
        "b2",
        "GATE REFUSED: a `make done` is already running\nmake: *** [Makefile:9: done] Error 1\n",
    );
    w.launch("b2", "make done");
    w.end(101);
    w.record("a.json", "2001-09-09T01:45:42Z", "green");
    let said = printed(&w.prompt());
    assert!(
        said.contains("58s ago: green") && said.contains("it failed: make: *** [Makefile:9: done]"),
        "{said}"
    );
    assert!(w.prompt().is_empty());
    w.end(100);
    w.add(9, "bash", 1, &w.clone, &["bash"], None);
    assert!(w.prompt().is_empty());
    assert!(!w.clone.join(".git/background-runs/b1.json").exists());
}

// Would catch a failed run passed off as clean, its log written over by a later run or by a call that is no launch.
// Asserts FINISHED_RUN_REPORTED.told_once.
#[test]
fn a_run_whose_log_was_written_over_has_no_known_result() {
    let w = world("ended-over");
    w.add(9, "bash", 1, &w.clone, &["bash"], None);
    let log = w.root.join("run.log");
    std::fs::write(&log, "fine\n").unwrap();
    stamp(&log, 1_000_000_000);
    let to = |target: &str| format!("make {target} > {} 2>&1", log.display());
    w.launch("b1", &to("static"));
    w.launch("b2", &to("quick"));
    let said = printed(&w.prompt());
    assert!(
        said.contains("`make static`, launched 3 min ago, has finished, its result unknown: a later command wrote over its log.")
            && said.contains("`make quick` finished 0s ago: no make error"),
        "{said}"
    );
    w.launch("b3", &to("static"));
    let input = json!({"session_id": "t", "cwd": w.clone, "tool_input": {"command": to("maps")}});
    let s = Session::from_input(&input);
    let event = Event {
        name: "PostToolUseFailure".to_owned(),
        input,
    };
    assert!(judge(&event, &s, &w.ctx()).is_empty());
    assert!(printed(&w.prompt()).contains("wrote over its log"));
}

// Would catch the older of two runs that end between two reports going unsaid, or passing for the tree's state.
// Asserts FINISHED_RUN_REPORTED.told_once.
#[test]
fn each_recorded_run_since_the_last_report_is_said_newest_first() {
    let w = world("ended-two");
    let list = w.clone.join(".git/last-run-record");
    let mut paths = Vec::new();
    for (name, utc, result) in [
        ("a.json", "2001-09-09T01:40:00Z", "green"),
        ("b.json", "2001-09-09T01:45:00Z", "failed: tests"),
        ("c.json", "2001-09-09T01:46:00Z", "green"),
    ] {
        w.record(name, utc, result);
        paths.push(std::fs::read_to_string(&list).unwrap());
    }
    std::fs::write(&list, &paths[0]).unwrap();
    assert!(!w.prompt().is_empty());
    std::fs::write(&list, paths.join("\n")).unwrap();
    let said = printed(&w.prompt());
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines.len(), 2, "{said}");
    assert!(lines[0].contains("green") && lines[0].ends_with("NOT still running."));
    assert!(
        lines[1].contains("an earlier run, finished 1 min ago: failed: tests (47s)")
            && lines[1].ends_with("b.json")
    );
    assert!(w.prompt().is_empty());
}

// Would catch a subagent's run told to its session, a foreground call or a call of no make noted, and an id used as a path.
// Asserts FINISHED_RUN_REPORTED.own_tree_run.
#[test]
fn only_the_session_s_own_background_makes_are_noted() {
    let call = |id: &str, command: &str, agent: &str| {
        launched(
            &json!({"agent_id": agent, "tool_input": {"command": command}, "tool_response": {"backgroundTaskId": id}}),
        )
    };
    assert_eq!(
        call("b1", "make quick", ""),
        Some(Launch {
            id: "b1".to_owned(),
            targets: vec!["quick".to_owned()],
            held: true,
            detached: false,
        })
    );
    for (id, command, agent) in [
        ("b1", "make quick", "a7"),
        ("b1", "sleep 9", ""),
        ("", "make quick", ""),
        ("../b1", "make quick", ""),
    ] {
        assert_eq!(call(id, command, agent), None);
    }
    assert_eq!(launched(&Value::Null), None);
    let w = world("ended-none");
    let ctx = w.ctx();
    super::super::background::note(&w.clone, &Value::Null, &w.clone, &ctx);
    assert!(!w.clone.join(".git/background-runs").exists());
    assert_eq!(report(&w.clone, Some("t"), &ctx), None);
    // with no process table, a noted run is kept unsaid
    w.launch("b1", "make quick");
    assert_eq!(report(&w.clone, Some("t"), &ctx), None);
    assert!(w.clone.join(".git/background-runs/b1.json").exists());
    let foreground =
        json!({"session_id": "t", "cwd": w.clone, "tool_input": {"command": "make quick"}});
    let session = Session::from_input(&foreground);
    let event = Event {
        name: "PostToolUse".to_owned(),
        input: foreground,
    };
    assert!(judge(&event, &session, &ctx).is_empty());
}

impl World {
    // A foreground call's end.
    fn call(&self, event: &str, id: &str, agent: &str, command: &str) {
        let input = json!({"session_id": "t", "cwd": self.clone, "tool_name": "Bash", "duration_ms": 180_000,
            "tool_use_id": id, "agent_id": agent, "tool_input": {"command": command}, "tool_response": {"stdout": ""}});
        let s = Session::from_input(&input);
        let event = Event {
            name: event.to_owned(),
            input,
        };
        assert_eq!(judge(&event, &s, &self.ctx()), Vec::new());
    }

    // A log a detached make wrote last 60 s ago, and the make (pid `pid`) that writes it.
    fn detached_make(&self, pid: u32, target: &str, said: &str) -> PathBuf {
        let log = self.root.join(format!("{target}.log"));
        std::fs::write(&log, said).unwrap();
        stamp(&log, 1_000_000_000 - 60);
        let argv = ["make", target];
        self.add(pid, "make", 1, &self.clone, &argv, Some(&log));
        log
    }

    fn noted(&self, id: &str) -> bool {
        let runs = self.clone.join(".git/background-runs");
        runs.join(format!("{id}.json")).exists()
    }
}

// Would catch a make a foreground call detaches, whether the call passed or failed, ending unsaid, or said while it still goes.
// Asserts FINISHED_RUN_REPORTED.told_once.
#[test]
fn a_make_detached_in_a_foreground_call_is_said_once_when_it_has_ended() {
    let w = world("ended-detached");
    w.add(9, "bash", 1, &w.clone, &["bash"], None);
    let log = w.detached_make(100, "static", "make: *** [Makefile:3: static] Error 2\n");
    let detach = |starter: &str, target: &str| {
        let dir = w.root.display();
        format!(
            "J={dir}; make x; {starter} make {target} > $J/{target}.log 2>&1 < /dev/null & sleep 4"
        )
    };
    let command = detach("setsid nohup", "static");
    w.call("PostToolUse", "toolu_1", "", &command);
    assert!(w.prompt().is_empty() && w.noted("toolu_1"));
    w.end(100);
    assert_eq!(
        printed(&w.prompt()),
        format!("finished-run: `make static` finished 60s ago and it failed: make: *** [Makefile:3: static] Error 2 (120s) - NOT still running. Read it before you report on it: {}", log.display())
    );
    assert!(w.prompt().is_empty());
    w.detached_make(101, "quick", "fine\n");
    w.call("PostToolUseFailure", "toolu_2", "", &detach("", "quick"));
    assert!(w.prompt().is_empty());
    w.end(101);
    assert!(printed(&w.prompt()).contains("`make quick` finished 60s ago: no make error"));
}

// Would catch a detached make said to have ended where only a `tee` writes its log, or where nothing is on disk to follow it by.
// Asserts FINISHED_RUN_REPORTED.told_once.
#[test]
fn a_detached_make_goes_while_its_make_lives_and_one_nothing_follows_is_not_noted() {
    let w = world("ended-followed");
    w.add(9, "bash", 1, &w.clone, &["bash"], None);
    let log = w.root.join("tee.log");
    std::fs::write(&log, "fine\n").unwrap();
    w.add(100, "make", 1, &w.clone, &["make", "static"], None);
    let command = format!("make static 2>&1 | tee {} &", log.display());
    w.call("PostToolUse", "toolu_1", "", &command);
    assert!(w.prompt().is_empty());
    w.end(100);
    // the make of another tree (`make -C`): the `tee` alone shows it
    let tee = ["tee", &log.display().to_string()];
    w.add(102, "tee", 1, &w.clone, &tee, None);
    assert!(w.prompt().is_empty());
    w.end(102);
    assert!(printed(&w.prompt()).contains("`make static` finished"));
    // no log on disk: the live make is what follows it
    w.add(101, "make", 1, &w.clone, &["make", "static"], None);
    w.call(
        "PostToolUse",
        "toolu_2",
        "",
        "nohup make static > no/a.log &",
    );
    w.end(101);
    assert!(printed(&w.prompt()).contains("its result unknown: no output of it is left"));
    w.call(
        "PostToolUse",
        "toolu_3",
        "",
        "nohup make static > no/a.log &",
    );
    assert!(!w.noted("toolu_3"));
}

// Would catch a finished make kept unsaid by a daemon it left on its log, and one said while its own shell, or a make of it in another
// tree, still writes there.
// Asserts FINISHED_RUN_REPORTED.told_once.
#[test]
fn a_detached_make_s_end_is_not_held_by_a_daemon_it_left_on_its_log() {
    let w = world("ended-daemon");
    let log = w.detached_make(100, "restart", "fine\n");
    let command = format!("(make restart; make quick) > {} 2>&1 &", log.display());
    w.call("PostToolUse", "toolu_1", "", &command);
    let add =
        |pid, comm: &str, cwd: &Path, argv: &[&str]| w.add(pid, comm, 1, cwd, argv, Some(&log));
    add(101, "karo-gate", &w.clone, &["karo-gate", "watch"]);
    w.end(100);
    // between the two makes, their shell alone writes
    add(102, "bash", &w.clone, &["bash", "-c", &command]);
    assert!(w.prompt().is_empty());
    w.end(102);
    add(103, "make", Path::new("/"), &["make", "quick"]);
    assert!(w.prompt().is_empty());
    w.end(103);
    let said = printed(&w.prompt());
    assert!(said.contains("`make restart`, `make quick` finished 60s ago"));
}

// Would catch a background call whose shell ends at once, its make detached inside, said to have ended while the make goes.
// Asserts FINISHED_RUN_REPORTED.told_once.
#[test]
fn a_background_call_that_detaches_its_make_goes_until_the_make_ends() {
    let w = world("ended-inside");
    w.add(9, "bash", 1, &w.clone, &["bash"], None);
    w.shell(50, "b1", "");
    let log = w.detached_make(100, "static", "fine\n");
    w.launch("b1", &format!("nohup make static > {} &", log.display()));
    w.end(50);
    assert!(w.prompt().is_empty());
    w.end(100);
    assert!(printed(&w.prompt()).contains("`make static` finished 60s ago"));
}

// Would catch a subagent's detached make told to its session, and a call that detaches none, or has no id of its own, noted.
// Asserts FINISHED_RUN_REPORTED.own_tree_run.
#[test]
fn a_subagent_s_detached_make_and_a_waited_one_are_not_noted() {
    let w = world("ended-not");
    let log = w.detached_make(100, "static", "fine\n");
    let command = format!("make static > {} 2>&1 &", log.display());
    w.call("PostToolUse", "toolu_1", "a7", &command);
    w.call("PostToolUse", "toolu_2", "", &format!("{command} wait"));
    w.call("PostToolUse", "", "", &command);
    w.call("PostToolUse", "../x", "", &command);
    assert!(!w.clone.join(".git/background-runs").exists());
}

// Would catch a run's log taken for written over because a later call, like its own, sends words to `/dev/null`.
// Asserts FINISHED_RUN_REPORTED.told_once.
#[test]
fn a_later_call_that_writes_dev_null_leaves_a_run_s_log_its_own() {
    let w = world("ended-null");
    w.add(9, "bash", 1, &w.clone, &["bash"], None);
    let log = w.root.join("run.log");
    std::fs::write(&log, "fine\n").unwrap();
    stamp(&log, 1_000_000_000);
    let command = format!("make static > {} 2> /dev/null", log.display());
    w.launch("b1", &command);
    w.call("PostToolUse", "toolu_1", "", "ls x 2> /dev/null");
    assert!(printed(&w.prompt()).contains("`make static` finished 0s ago: no make error"));
}

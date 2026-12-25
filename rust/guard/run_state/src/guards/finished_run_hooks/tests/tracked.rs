// Whose run a Stop is held for: a run the harness tracks, a builder's own, and another session's.

use super::*;

// A task's notification in the session's transcript, as Claude Code writes it.
fn notice(id: &str, summary: &str) -> String {
    format!(
        r#"{{"type":"user","message":{{"role":"user","content":"<task-notification>\n<task-id>{id}</task-id>\n<status>completed</status>\n<summary>{summary}</summary>\n</task-notification>"}}}}"#
    )
}

impl World {
    // The harness as a background session's process is: its `comm` is its executable's name, a version number, and its first
    // argument is `claude bg-spare`.
    pub(super) fn versioned_harness(&self, pid: u32) {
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
    pub(super) fn held_run(&self, harness: u32, task: &str, target: &str) -> PathBuf {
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
    pub(super) fn launched(&self, task: &str, by: Option<&str>) {
        self.launched_in("t", task, by);
    }

    // [`Self::launched`] by session `sid`.
    pub(super) fn launched_in(&self, sid: &str, task: &str, by: Option<&str>) {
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
    pub(super) fn stop_in(&self, transcript: &Path) -> Vec<Answer> {
        let input = json!({"session_id": "t", "cwd": self.clone.to_string_lossy(), "transcript_path": transcript.to_string_lossy()});
        let s = Session::from_input(&input);
        let e = Event {
            name: "Stop".to_owned(),
            input,
        };
        judge(&e, &s, &self.ctx())
    }

    // A `SessionStart` of `source`: `compact` after a compaction.
    pub(super) fn start_in(&self, source: &str) -> Vec<Answer> {
        let input =
            json!({"session_id": "t", "cwd": self.clone.to_string_lossy(), "source": source});
        let s = Session::from_input(&input);
        let e = Event {
            name: "SessionStart".to_owned(),
            input,
        };
        judge(&e, &s, &self.ctx())
    }

    pub(super) fn transcript(&self, lines: &[String]) -> PathBuf {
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
        "pid 100 `make rust-test`: tail --pid=100 -f /dev/null; tail -20 {}",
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
    assert!(refused(&w.run("Stop"))
        .contains("pid 100 `make quick`, no output file: tail --pid=100 -f /dev/null"));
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
    assert!(refused(&sub.stop_in(&tr)).contains("pid 100 `make rust-test`: tail --pid=100 "));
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
    assert!(refused(&sub.stop_in(&tr)).contains("pid 100 `make rust-test`: tail --pid=100 "));
}

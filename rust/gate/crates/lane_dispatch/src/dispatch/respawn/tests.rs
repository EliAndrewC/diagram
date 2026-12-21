// The coordinating session's restart onto an update (494 T91): made once an update, only at a quiet moment, logged, off by default.

use std::path::{Path, PathBuf};

use l7r_base::iso;
use l7r_base::tempdir::TempDir;
use l7r_lane::{handover, respawn, tiers};
use serde_json::{json, Value};

use super::{look, sweep, Ask};

// 2026-12-19T19:00:00Z
const NOW: f64 = 1_797_706_800.0;

// A clone, its session's home and a stand-in `claude` that answers `2.1.353` and writes each respawn's words beside it.
struct World {
    dir: TempDir,
    common: PathBuf,
}

impl World {
    fn new(tag: &str) -> Self {
        let dir = TempDir::new(tag);
        let common = dir.path().join("c/.git");
        std::fs::create_dir_all(&common).unwrap();
        std::fs::create_dir_all(dir.path().join("proc")).unwrap();
        let w = Self { dir, common };
        w.claude("2.1.353 (Claude Code)", 0);
        w.said_at(NOW - 900.0);
        let seen = handover::Seen {
            session: "s1".to_owned(),
            transcript: w.at("t.jsonl").display().to_string(),
            tokens: 1,
            utc: String::new(),
        };
        handover::note(&w.common, &seen);
        w.state("other", &json!({"sessionId": "s0"}));
        w.state("job1", &quiet());
        w
    }

    fn at(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn claude(&self, version: &str, code: i32) {
        let text = format!(
            "#!/bin/sh\n[ \"$1\" = --version ] && {{ echo '{version}'; exit 0; }}\necho \"$* ${{CLAUDE_JOB_DIR-unset}}\" >> {}\necho 'no such job' >&2\nexit {code}\n",
            self.at("ran").display()
        );
        l7r_gate_core::write_executable(&self.at("claude"), &text);
    }

    fn state(&self, job: &str, state: &Value) {
        let dir = self.at("home/.claude/jobs").join(job);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("state.json"), state.to_string()).unwrap();
    }

    // The transcript: the GM's message at `t`, a notice and the session's reply after it.
    fn said_at(&self, t: f64) {
        let rec = |t: f64, kind: &str, origin: &str| {
            json!({"type": kind, "timestamp": stamp(t), "origin": {"kind": origin}, "message": {"content": "words"}}).to_string()
        };
        let old = rec(t - 5.0, "assistant", "");
        let lines = [
            old,
            rec(t, "user", "human"),
            rec(t + 1.0, "assistant", ""),
            "torn {".to_owned(),
            rec(NOW - 5.0, "user", "task-notification"),
        ];
        std::fs::write(self.at("t.jsonl"), lines.join("\n") + "\n").unwrap();
    }

    // A process of `pid` under the fake `/proc`.
    fn process(&self, pid: u32, parent: u32, argv: &[&str], session: &str) {
        let dir = self.at("proc").join(pid.to_string());
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("stat"), format!("{pid} (a) b) S {parent} 1 1\n")).unwrap();
        std::fs::write(dir.join("cmdline"), argv.join("\0") + "\0").unwrap();
        std::fs::write(
            dir.join("environ"),
            format!("A=1\0CLAUDE_CODE_SESSION_ID={session}\0"),
        )
        .unwrap();
    }

    fn look(&self) -> Option<Value> {
        look(&Ask {
            common: &self.common,
            home: &self.at("home"),
            proc: &self.at("proc"),
            program: &self.at("claude").display().to_string(),
            now: NOW,
        })
    }

    fn ran(&self) -> String {
        std::fs::read_to_string(self.at("ran")).unwrap_or_default()
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a test's epoch seconds"
)]
fn stamp(t: f64) -> String {
    iso::utc(t as u64)
}

// The state of a session whose turn is over, a background shell running, one version behind.
fn quiet() -> Value {
    json!({"sessionId": "s1", "cliVersion": "2.1.352", "state": "working", "tempo": "idle",
        "inFlight": {"tasks": 1, "queued": 0, "kinds": ["local_bash"]},
        "fan": [{"id": "b1", "kind": "shell", "label": "df alarm"}, {"id": "b2", "kind": "shell", "label": "over", "doneAt": 5}]})
}

// Asserts COORDINATOR_KEPT_AWAKE.restart_on_update.
#[test]
fn a_quiet_session_behind_the_installed_version_is_restarted_once() {
    let w = World::new("respawn-due");
    let tried = w.look().expect("a restart");
    assert_eq!(w.ran(), "respawn job1 unset\n");
    assert_eq!(
        (
            &tried["session"],
            &tried["job"],
            &tried["from"],
            &tried["to"]
        ),
        (
            &json!("s1"),
            &json!("job1"),
            &json!("2.1.352"),
            &json!("2.1.353")
        )
    );
    assert_eq!(
        tried["running"],
        json!([{"kind": "shell", "label": "df alarm"}])
    );
    let lines = respawn::lines(&w.common);
    assert_eq!(
        (lines.len(), &lines[1]["event"], &lines[1]["ok"]),
        (2, &json!("done"), &json!(true))
    );
    // one try an update, the state still behind
    assert_eq!(w.look(), None);
    assert_eq!(w.ran(), "respawn job1 unset\n");
    assert!(crate::log::read(&w.common).is_empty());
}

// Asserts COORDINATOR_KEPT_AWAKE.restart_on_update.
#[test]
fn a_failed_restart_is_said_owing_nothing_and_not_tried_again() {
    let w = World::new("respawn-failed");
    w.claude("2.1.353 (Claude Code)", 3);
    assert!(w.look().is_some());
    assert_eq!(respawn::lines(&w.common)[1]["ok"], false);
    let owed = crate::log::read(&w.common);
    let line = owed[0]["line"].as_str().unwrap();
    for want in ["2.1.353", "no such job", "claude respawn job1"] {
        assert!(line.contains(want), "{want}: {line}");
    }
    assert_eq!(
        (&owed[0]["event"], &owed[0]["info"]),
        (&json!("owed"), &json!(true))
    );
    assert_eq!(w.look(), None);
    assert_eq!(respawn::untold(&w.common, "s1"), None);
}

// Asserts COORDINATOR_KEPT_AWAKE.restart_on_update.
#[test]
fn a_session_at_work_is_never_restarted() {
    let w = World::new("respawn-busy");
    let with = |k: &str, v: Value| {
        let mut s = quiet();
        s[k] = v;
        s
    };
    let flight = |queued: u32, kind: &str| json!({"tasks": 1, "queued": queued, "kinds": ["local_bash", kind]});
    for state in [
        with("tempo", json!("active")),
        with("state", json!("blocked")),
        with("inFlight", Value::Null),
        with("inFlight", flight(0, "local_agent")),
        with("inFlight", flight(0, "local_workflow")),
        with("inFlight", flight(1, "local_bash")),
        with("cliVersion", json!("2.1.353")),
        with("cliVersion", Value::Null),
        with("sessionId", json!("s9")),
    ] {
        w.state("job1", &state);
        assert_eq!(w.look(), None, "{state}");
    }
    w.state("job1", &quiet());
    // the GM wrote within ten minutes, or his messages cannot be read
    w.said_at(NOW - 300.0);
    assert_eq!(w.look(), None);
    std::fs::remove_file(w.at("t.jsonl")).unwrap();
    assert_eq!(w.look(), None);
    w.said_at(NOW - 900.0);
    // a make run of its own; the lane's runner's, another session's and the session's own wake-up are none
    w.process(20, 1, &["/bin/l7r-gate", "lane", "--work", "/c/.git"], "s1");
    w.process(21, 20, &["sh", "-c", "make land"], "s1");
    w.process(22, 21, &["make", "land"], "s1");
    w.process(23, 1, &["make", "quick"], "s2");
    w.process(24, 1, &["make", "-C", "/c", "watchdog"], "s1");
    w.process(25, 1, &["/usr/bin/make", "quick"], "s1");
    assert_eq!(w.look(), None);
    std::fs::remove_dir_all(w.at("proc/25")).unwrap();
    // a version that cannot be read, then a record that cannot be written: no restart is made
    w.claude("", 0);
    assert_eq!(w.look(), None);
    w.claude("2.1.353 (Claude Code)", 0);
    let record = l7r_base::names::lane_dir(&w.common).join(respawn::LOG);
    std::fs::create_dir_all(&record).unwrap();
    assert_eq!(w.look(), None);
    assert_eq!(w.ran(), "");
    std::fs::remove_dir_all(&record).unwrap();
    assert!(w.look().is_some());
}

// Asserts COORDINATOR_KEPT_AWAKE.restart_on_update.
#[test]
fn the_runner_looks_only_with_the_switch_on() {
    let w = World::new("respawn-switch");
    let home = w.at("home").display().to_string();
    let claude = w.at("claude").display().to_string();
    let named = [("HOME", &home), (super::super::PROGRAM, &claude)];
    let env = |k: &str| {
        named
            .iter()
            .find(|(n, _)| *n == k)
            .map(|(_, v)| (*v).clone())
    };
    assert_eq!(sweep(&w.common, &env), None);
    assert_eq!(w.ran(), "");
    let by = || tiers::By {
        why: "a test",
        who: "t",
        utc: "2026-12-19T19:00:00Z",
    };
    tiers::set(&w.dir.path().join("c"), tiers::SESSION_RESTART, "on", by()).unwrap();
    assert!(sweep(&w.common, &env).is_some());
    assert_eq!(w.ran(), "respawn job1 unset\n");
    // no home and no program named: nothing to look at
    assert_eq!(sweep(&w.common, &|_: &str| None), None);
    assert_eq!(
        sweep(&w.common, &|k: &str| (k == "HOME").then(|| home.clone())),
        None
    );
}

// Asserts COORDINATOR_KEPT_AWAKE.restart_on_update: only the session the handover note names is restarted.
#[test]
fn a_clone_with_no_coordinator_noted_is_left_alone() {
    let w = World::new("respawn-unseen");
    std::fs::remove_dir_all(handover::dir(&w.common)).unwrap();
    assert_eq!(w.look(), None);
    assert!(!Path::new(&w.at("ran")).exists());
}

// Asserts COORDINATOR_KEPT_AWAKE.restart_on_update: a terminal attached to the session holds its restart, which would close it
// (499 T25; the GM 2026-12-20 of a tab a restart closed: "I don't want that to happen in the future").
#[test]
fn an_attached_terminal_holds_the_restart() {
    let w = World::new("respawn-attached");
    // `claude attach <id>`, as a throwaway's client showed in /proc on 2026-12-21, by the program's name or its path; a name or
    // part of one is counted as this session's
    for argv in [
        ["claude", "attach", "job1"],
        ["/home/a/.local/bin/claude", "attach", "job1"],
        ["claude", "attach", "coordinator"],
    ] {
        w.process(30, 1, &argv, "");
        assert_eq!(w.look(), None, "{argv:?}");
    }
    assert_eq!(w.ran(), "");
    // another session's client, another claude command and another program's `attach` hold nothing
    w.process(30, 1, &["claude", "attach", "other"], "");
    w.process(31, 1, &["claude", "agents"], "");
    w.process(32, 1, &["tmux", "attach", "job1"], "");
    w.process(33, 1, &[], "");
    assert!(w.look().is_some());
}

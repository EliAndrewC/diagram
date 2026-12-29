// A command that stands still, on a stand-in `/proc`: said past the bound with its owner and its kill, once an hour. One that
// spends CPU, writes or waits by design is not.

use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::{commands, given, owner, since, still, STILL_S};

const SID: &str = "5e55";

struct World {
    t: TempDir,
    common: PathBuf,
    proc: PathBuf,
    output: PathBuf,
}

// One stand-in process: its name, its parent, its CPU ticks, its arguments, its cwd and where its output goes.
struct P<'a>(u32, &'a str, u32, u64, &'a [&'a str], &'a Path, &'a Path);

fn link(to: &Path, at: &Path) {
    let _ = std::fs::remove_file(at);
    std::os::unix::fs::symlink(to, at).unwrap();
}

impl World {
    // A hung pipeline: the session's `claude` (10), its agent's shell (20), a subshell of it (21), and the `find` and `head`
    // under it, with `head`'s output the harness's task file. Beside them stands a hook's process, which is no command.
    fn new(tag: &str) -> Self {
        let t = TempDir::new(tag);
        let common = t.path().join("m/.git");
        std::fs::create_dir_all(karo_text::names::lane_dir(&common)).unwrap();
        let output = t.path().join("s/tasks/bhung.output");
        std::fs::create_dir_all(output.parent().unwrap()).unwrap();
        std::fs::write(&output, "").unwrap();
        let w = Self {
            proc: t.path().join("proc"),
            common,
            output,
            t,
        };
        std::fs::create_dir_all(w.proc.join("self")).unwrap();
        let m = w.t.path().join("m");
        let out = w.output.clone();
        let line = "source /h/.claude/shell-snapshots/s.sh && { x; } && eval 'find -- '\"'\"'-a'\"'\"'\n | head -c 1500' < /dev/null && pwd -P >| /tmp/c";
        w.put(&P(10, "claude", 1, 900, &["claude"], &m, &out));
        w.put(&P(20, "bash", 10, 2, &["/bin/bash", "-c", line], &m, &out));
        w.put(&P(21, "bash", 20, 0, &["/bin/bash", "-c", line], &m, &out));
        w.put(&P(22, "head", 20, 0, &["head", "-c", "1500"], &m, &out));
        w.put(&P(23, "find", 21, 5, &["find"], &m, &out));
        w.put(&P(30, "python3", 10, 1, &["python3", "wait"], &m, &out));
        std::fs::write(
            w.proc.join("20/environ"),
            format!("A=1\0CLAUDE_CODE_SESSION_ID={SID}\0"),
        )
        .unwrap();
        w
    }

    fn put(&self, p: &P) {
        let P(pid, comm, parent, cpu, argv, cwd, out) = p;
        let dir = self.proc.join(pid.to_string());
        std::fs::create_dir_all(dir.join("fd")).unwrap();
        let stat =
            format!("{pid} ({comm}) S {parent} 0 0 0 0 0 0 0 0 0 {cpu} 0 0 0 20 0 1 0 77{pid} 0\n");
        std::fs::write(dir.join("stat"), stat).unwrap();
        std::fs::write(dir.join("cmdline"), argv.join("\0") + "\0").unwrap();
        link(cwd, &dir.join("cwd"));
        link(out, &dir.join("fd/1"));
        link(out, &dir.join("fd/2"));
    }

    fn m(&self) -> PathBuf {
        self.t.path().join("m")
    }

    fn at(&self, now: f64, log: &[Value]) -> Vec<super::Finding> {
        let transcript = |sid: &str| (sid == SID).then(|| self.t.path().join("s.jsonl"));
        still(&self.common, &self.proc, (now, STILL_S), log, &transcript)
    }
}

// The hung `find ... | head` is named past the bound with its owner and the kill of its whole tree, once and then hourly. Each
// check here is a call of its own, so it also shows that the marks outlive the watchdog that took them.
// Asserts COORDINATOR_KEPT_AWAKE.still_command_said.
#[test]
fn a_command_still_past_the_bound_is_said_with_its_owner_and_its_kill() {
    let w = World::new("lane-watchdog-still");
    let subagents = w.t.path().join("s/subagents");
    std::fs::create_dir_all(&subagents).unwrap();
    std::fs::write(subagents.join("agent-a0.jsonl"), "{}\n").unwrap();
    std::fs::write(
        subagents.join("agent-a1.jsonl"),
        "to: /x/tasks/bhung.output.\n",
    )
    .unwrap();
    std::fs::write(
        subagents.join("agent-a1.meta.json"),
        r#"{"description": "task breakdown"}"#,
    )
    .unwrap();
    assert!(w.at(1_000.0, &[]).is_empty());
    assert!(w.at(1_000.0 + STILL_S - 1.0, &[]).is_empty());
    let late = 1_000.0 + STILL_S + 60.0;
    let found = w.at(late, &[]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        found[0].line,
        format!(
            "watchdog: a command has stood still 21 minutes, no CPU spent and no output - pid 20 (find, head) of agent-a1 (\"task \
             breakdown\") of session {SID}: `find -- '-a' | head -c 1500` - end it with `kill 23 22 21 20`, or leave it where it is \
             meant to wait"
        )
    );
    let log =
        [json!({"event": "wake", "found": [{"kind": "still", "evidence": found[0].evidence}]})];
    assert!(w.at(late + 60.0, &log).is_empty());
    assert_eq!(w.at(late + super::AGAIN_S, &log).len(), 1);
}

// CPU spent, a byte written or a process started each starts the clock again.
// Asserts COORDINATOR_KEPT_AWAKE.still_command_said.
#[test]
fn a_command_that_moves_is_not_still() {
    let w = World::new("lane-watchdog-still-moves");
    let m = w.m();
    let step = STILL_S - 1.0;
    let mut now = 0.0;
    let mut check = || {
        now += step;
        w.at(now, &[]).len()
    };
    assert_eq!(check(), 0);
    w.put(&P(23, "find", 21, 6, &["find"], &m, &w.output));
    assert_eq!(check(), 0);
    std::fs::write(&w.output, "x").unwrap();
    assert_eq!(check(), 0);
    w.put(&P(24, "sort", 21, 0, &["sort"], &m, &w.output));
    assert_eq!(check(), 0);
    assert_eq!(check(), 0);
    assert_eq!(check(), 1);
}

// A waiter's tree, a command standing outside the checkout and a zombie's are none; a command whose own cwd left the checkout is
// still its session's.
// Asserts COORDINATOR_KEPT_AWAKE.still_command_said.
#[test]
fn a_waiter_another_project_and_a_dead_shell_are_passed_over() {
    let w = World::new("lane-watchdog-still-none");
    let (m, away) = (w.m(), w.t.path().to_path_buf());
    let read = || commands(&w.proc, &m);
    assert_eq!(read().len(), 1);
    link(&away, &w.proc.join("20/cwd"));
    assert_eq!(read()[0].task.as_deref(), Some("bhung"));
    link(&away, &w.proc.join("10/cwd"));
    assert!(read().is_empty());
    link(&m, &w.proc.join("20/cwd"));
    w.put(&P(24, "make", 21, 0, &["make", "watchdog"], &m, &w.output));
    assert!(read().is_empty());
    // `make owe` waits on nothing, so one that hangs is said like any other command
    for target in ["land", "owe"] {
        w.put(&P(24, "make", 21, 0, &["make", target], &m, &w.output));
        assert_eq!(read().len(), 1, "{target}");
    }
    std::fs::write(w.proc.join("20/stat"), "20 (bash) Z 10 0\n").unwrap();
    // its subshell, its own parent gone, is read as the command
    assert_eq!(read().iter().map(|c| c.pid).collect::<Vec<_>>(), [21]);
    assert!(commands(&away.join("none"), &m).is_empty());
}

// A hung command whose session has ended: the shell's `claude` is gone and its directory has changed to another, but its output
// file still names the project, the checkout's or one of its worktrees', and no other's.
// Asserts COORDINATOR_KEPT_AWAKE.still_command_said.
#[test]
fn an_orphan_outside_the_checkout_is_known_by_its_output_file() {
    let w = World::new("lane-watchdog-still-orphan");
    let (m, away) = (w.m(), w.t.path().to_path_buf());
    let own = m.to_string_lossy().replace(['/', '.'], "-");
    let found = |file: &str| {
        let out = away.join(file);
        let argv = ["bash", "-c", "source /h/.claude/shell-snapshots/s.sh"];
        for (pid, parent) in [(20, 1), (21, 20), (22, 20), (23, 21)] {
            w.put(&P(pid, "bash", parent, 0, &argv, &away, &out));
        }
        commands(&w.proc, &m).len()
    };
    assert_eq!(found(&format!("{own}/s1/tasks/b1.output")), 1);
    assert_eq!(found(&format!("{own}--worktrees-b1/s1/tasks/b1.output")), 1);
    assert_eq!(found(&format!("{own}-other/s1/tasks/b1.output")), 0);
    assert_eq!(found(&format!("{own}/s1/logs/b1.output")), 0);
}

// Asserts COORDINATOR_KEPT_AWAKE.still_command_said.
#[test]
fn the_owner_is_the_agent_named_else_the_session() {
    let w = World::new("lane-watchdog-still-owner");
    let mut c = commands(&w.proc, &w.m()).remove(0);
    let transcript = w.t.path().join("s.jsonl");
    assert_eq!(owner(&c, None), "session 5e55");
    assert_eq!(owner(&c, Some(&transcript)), "session 5e55");
    let subagents = w.t.path().join("s/subagents");
    std::fs::create_dir_all(&subagents).unwrap();
    std::fs::write(subagents.join("agent-a1.jsonl"), "/tasks/bhung.output").unwrap();
    assert_eq!(owner(&c, Some(&transcript)), "agent-a1 of session 5e55");
    c.task = None;
    c.session = String::new();
    assert_eq!(owner(&c, Some(&transcript)), "a session it does not name");
}

// Asserts COORDINATOR_KEPT_AWAKE.still_command_said.
#[test]
fn the_command_is_read_out_of_its_wrapper_and_cut() {
    assert_eq!(given("x && eval ls < /dev/null && pwd"), "ls");
    assert_eq!(given("make land"), "make land");
    let led = "x && eval 'export PATH=\"/l:$PATH\" KARO_LAST_RUN=toolu_1; make land; ls' < /dev/null && pwd";
    assert_eq!(given(led), "make land; ls");
    let long = given(&"a ".repeat(200));
    assert!(long.ends_with("...") && long.chars().count() == 163);
    // a command with no process but its shells names none
    let w = World::new("lane-watchdog-still-bare");
    for pid in ["22", "23"] {
        std::fs::remove_dir_all(w.proc.join(pid)).unwrap();
    }
    assert!(w.at(0.0, &[]).is_empty());
    let found = w.at(STILL_S, &[]);
    assert!(found[0].line.contains("pid 20 of "), "{}", found[0].line);
    // a kept file that is no JSON starts the clock again
    let (at, _) = since(&commands(&w.proc, &w.m()), &Value::Null, 5.0);
    assert_eq!(at, [5.0]);
}

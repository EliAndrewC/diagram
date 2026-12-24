// A kill of a live lane runner refused, on a `/proc` of four processes: the lane's runner (pid 100), the correctness tier's (200),
// a `make land` gate (300) and a `lane wait` (400), which is no runner.

use std::path::Path;

use super::{pids, refusal, KILL};

fn proc(tag: &str) -> l7r_base::tempdir::TempDir {
    let dir = l7r_base::tempdir::TempDir::new(&format!("lane-kill-{tag}"));
    for (pid, argv, comm) in [
        (
            "100",
            "/c-land/target/tool/l7r-gate\0lane\0--work\0/c/.git\0",
            "l7r-gate",
        ),
        (
            "200",
            "/c-land/target/tool/l7r-gate\0lane\0--work\0--tier\0check\0/c/.git\0",
            "l7r-gate",
        ),
        ("300", "make\0land\0F=464\0T=T89\0", "make"),
        ("400", "/x/l7r-gate\0lane\0wait\0", "l7r-gate"),
    ] {
        std::fs::create_dir_all(dir.join(pid)).unwrap();
        std::fs::write(dir.join(pid).join("cmdline"), argv).unwrap();
        std::fs::write(dir.join(pid).join("comm"), format!("{comm}\n")).unwrap();
    }
    std::fs::create_dir_all(dir.join("self")).unwrap();
    dir
}

fn ask(cmd: &str, proc: &Path) -> Option<String> {
    refusal(cmd, proc)
}

// Asserts LANE_STOPPED_BY_COMMAND.kill_refused.
#[test]
fn a_kill_of_either_runner_is_refused() {
    let p = proc("refused");
    for cmd in [
        "kill 100",
        "kill -9 100",
        "kill -TERM 200",
        "kill -s KILL 100",
        "kill -KILL -- -100",
        "sleep 1; kill 300 100",
        "cd /tmp && /bin/kill 200",
        "pkill -f 'lane --work'",
        "pkill -9 -f l7r-gate.lane",
        "pkill --full 'tier check'",
        "pkill l7r-gate",
        "killall l7r-gate",
        "pkill -f 'lane --wor[k]'",
        // a line no shell parse reads is read by its words
        "kill 100 'unclosed",
    ] {
        assert_eq!(ask(cmd, &p).as_deref(), Some(KILL), "{cmd}");
    }
}

// The lane's runner by its area's own program, `l7r-gate-lane` (501 T45), read as no runner before; `pkill lane` reaches that one's name.
// Asserts LANE_STOPPED_BY_COMMAND.kill_refused.
#[test]
fn a_kill_of_a_runner_by_the_lane_s_own_program_is_refused() {
    let p = proc("area");
    std::fs::create_dir_all(p.join("500")).unwrap();
    let argv = "/x/l7r-gate-lane\0lane\0--work\0/c/.git\0";
    std::fs::write(p.join("500/cmdline"), argv).unwrap();
    std::fs::write(p.join("500/comm"), "l7r-gate-lane\n").unwrap();
    for cmd in ["kill 500", "killall l7r-gate-lane", "pkill lane"] {
        assert_eq!(ask(cmd, &p).as_deref(), Some(KILL), "{cmd}");
    }
}

// Asserts LANE_STOPPED_BY_COMMAND.kill_refused.
#[test]
fn a_kill_of_anything_else_or_a_mention_passes() {
    let p = proc("passed");
    for cmd in [
        "kill 300",
        "kill -9 400",
        "kill -0 100 2>/dev/null || echo gone",
        "kill -l",
        "kill $pid",
        "pkill -f 'make land'",
        "pkill lane",
        "killall make",
        "echo kill 100",
        "grep -n 'kill 100' notes.txt",
        "make lane-stop NOW=1",
        "git commit -m 'kill 100'",
        // a pattern no regex reads is matched as text; a piece that is all assignments names no command
        "pkill -f '*lane'",
        "X=1; kill 300",
    ] {
        assert_eq!(ask(cmd, &p), None, "{cmd}");
    }
    // no /proc to read: nothing is a runner
    assert_eq!(ask("kill 100", &p.join("none")), None);
}

// A process `pid` of `parent` added to `dir`, its command line and name.
fn add(dir: &Path, pid: &str, parent: &str, argv: &str, comm: &str) {
    let at = dir.join(pid);
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("cmdline"), argv).unwrap();
    std::fs::write(at.join("comm"), format!("{comm}\n")).unwrap();
    std::fs::write(at.join("stat"), format!("{pid} ({comm}) S {parent} 1 1 0")).unwrap();
}

// A gate and its recipe's shell under the runner (500, 501), beside a headless agent the runner started (600) and the agent's own
// job (601), and another session's job (700).
// Asserts LANE_STOPPED_BY_COMMAND.gate_pattern.
#[test]
fn a_pattern_reaching_the_lane_s_gate_is_refused_and_one_held_or_missing_it_passes() {
    let p = proc("gate");
    add(&p, "500", "100", "make\0hooks-test\0", "make");
    let recipe = "/bin/sh\0-c\0root=x; : feed the task time breakdown, and so on past the sixty\0";
    add(&p, "501", "500", recipe, "sh");
    add(&p, "600", "100", "claude\0-p\0", "claude");
    add(&p, "601", "600", "sleep\0fee-of-the-agent\0", "sleep");
    add(&p, "700", "1", "python3\0wages-paid.py\0", "python3");
    let said = ask("pkill -f 'wages\\?|paid|pay|fee|earn' 2>/dev/null; ls", &p).unwrap();
    let names = "the lane's running gate (pid 501: /bin/sh -c root=x; : feed the task time breakdown, and so on), which";
    assert!(said.contains(names), "{said}");
    for cmd in [
        "pkill -f fee",
        "pkill -f '[f]ee'",
        "pkill make",
        "killall make",
    ] {
        let said = ask(cmd, &p).unwrap_or_default();
        assert!(said.contains("running gate"), "{cmd}");
    }
    for cmd in [
        "kill 501",
        "pkill -f wages-paid",
        "pkill -f fee-of-the-agent",
        "pkill -P 700 -f fee",
        "pkill -0 -f fee",
        "pgrep -f fee",
        "pkill -f",
    ] {
        assert_eq!(ask(cmd, &p), None, "{cmd}");
    }
}

// Asserts LANE_STOPPED_BY_COMMAND.kill_refused.
#[test]
fn a_kill_s_operands_are_its_pids() {
    let w = |s: &[&str]| s.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    assert_eq!(pids(&w(&["-9", "12", "-s", "TERM", "34"])), ["12", "34"]);
    assert_eq!(pids(&w(&["-n", "9", "--", "-56", "x"])), ["56"]);
    assert!(pids(&w(&["-l"])).is_empty());
}

// The guard's whole answer (`builder_pool_hooks::decide`): a kill of a runner refused and logged, its escape taken with a reason
// and refused without one, and a kill that reaches no runner passed on to the tree rules.
// Asserts LANE_STOPPED_BY_COMMAND.kill_refused.
#[test]
fn the_guard_refuses_a_runner_s_kill_and_takes_its_escape() {
    use serde_json::json;

    use l7r_base::session::Session;
    use l7r_hooks::protocol::{Answer, Event};
    l7r_base::log::quiet();
    let p = proc("decide");
    l7r_base::env::set("BUILDER_POOL_PROC", &*p);
    let run = |cmd: &str| {
        let input = json!({"cwd": "/", "tool_input": {"command": cmd}});
        let s = Session::from_input(&input);
        super::super::decide(
            &Event {
                name: "PreToolUse".to_owned(),
                input,
            },
            &s,
        )
    };
    assert!(
        matches!(&run("kill 100")[..], [Answer::Refuse(t)] if t.contains("make lane-stop NOW=1"))
    );
    assert!(
        matches!(&run("kill 100  # LANE_KILL_OK")[..], [Answer::Refuse(t)] if t.contains("with no reason"))
    );
    assert!(run("kill 100  # LANE_KILL_OK: a fixture for a guard test").is_empty());
    assert!(run("kill 300").is_empty() && run("ls").is_empty());
}

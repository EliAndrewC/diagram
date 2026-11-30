//! A kill of a live lane runner refused, on a `/proc` of three processes: the lane's runner (pid 100), the correctness tier's (200)
//! and a `make land` gate (300).

use std::path::Path;

use super::{pids, refusal, KILL};

fn proc(tag: &str) -> crate::shared::tempdir::TempDir {
    let dir = crate::shared::tempdir::TempDir::new(&format!("lane-kill-{tag}"));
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

fn ask(cmd: &str, proc: &Path) -> Option<&'static str> {
    refusal(cmd, proc)
}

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
        assert_eq!(ask(cmd, &p), Some(KILL), "{cmd}");
    }
}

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

#[test]
fn a_kill_s_operands_are_its_pids() {
    let w = |s: &[&str]| s.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    assert_eq!(pids(&w(&["-9", "12", "-s", "TERM", "34"])), ["12", "34"]);
    assert_eq!(pids(&w(&["-n", "9", "--", "-56", "x"])), ["56"]);
    assert!(pids(&w(&["-l"])).is_empty());
}

/// The guard's whole answer (`builder_pool_hooks::decide`): a kill of a runner refused and logged, its escape taken with a reason and
/// refused without one, a kill of nothing a runner passed on to the tree rules.
#[test]
fn the_guard_refuses_a_runner_s_kill_and_takes_its_escape() {
    use serde_json::json;

    use crate::protocol::{Answer, Event};
    use crate::shared::session::Session;
    crate::shared::log::quiet();
    let p = proc("decide");
    crate::shared::env::set("BUILDER_POOL_PROC", &*p);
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

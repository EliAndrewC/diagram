// A kill of a live lane runner refused, on a `/proc` of four processes: the lane's runner (pid 100), the correctness tier's (200),
// a `make land` gate (300) and a `lane wait` (400), which is no runner.

use std::path::Path;

use super::{refusal, KILL};

fn proc(tag: &str) -> karo_os::tempdir::TempDir {
    let dir = karo_os::tempdir::TempDir::new(&format!("lane-kill-{tag}"));
    for (pid, argv, comm) in [
        (
            "100",
            "/c-land/target/tool/karo-gate\0lane\0--work\0/c/.git\0",
            "karo-gate",
        ),
        (
            "200",
            "/c-land/target/tool/karo-gate\0lane\0--work\0--tier\0check\0/c/.git\0",
            "karo-gate",
        ),
        ("300", "make\0land\0F=464\0T=T89\0", "make"),
        ("400", "/x/karo-gate\0lane\0wait\0", "karo-gate"),
    ] {
        std::fs::create_dir_all(dir.join(pid)).unwrap();
        std::fs::write(dir.join(pid).join("cmdline"), argv).unwrap();
        std::fs::write(dir.join(pid).join("comm"), format!("{comm}\n")).unwrap();
    }
    std::fs::create_dir_all(dir.join("self")).unwrap();
    dir
}

fn ask(cmd: &str, proc: &Path) -> Option<String> {
    refusal(cmd, proc).map(|(_, text)| text)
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
        "kill -9 -100",
        "kill -s KILL -100",
        "kill -n 9 300 -100",
        "sleep 1; kill 300 100",
        "cd /tmp && /bin/kill 200",
        "pkill -f 'lane --work'",
        "pkill -9 -f karo-gate.lane",
        "pkill --full 'tier check'",
        "pkill karo-gate",
        "killall karo-gate",
        "pkill -f 'lane --wor[k]'",
        // a pattern that is not the last word, or is one of several names
        "pkill -f 'lane --work' -u root",
        "pkill karo-gate 2> /dev/null",
        "killall karo-gate foo",
        // the options that change how a pattern matches
        "killall -r 'karo-gate.*'",
        "killall -I KARO-GATE",
        "pkill -fi 'LANE --WORK'",
        "pkill -v python",
        // held to the runner's own group
        "pkill -g 100",
        // a line no shell parse reads is read by its words
        "kill 100 'unclosed",
    ] {
        assert_eq!(ask(cmd, &p).as_deref(), Some(KILL), "{cmd}");
    }
}

// The lane's runner by its area's own program, `karo-gate-lane` (501 T45), read as no runner before; `pkill lane` reaches that one's name.
// Asserts LANE_STOPPED_BY_COMMAND.kill_refused.
#[test]
fn a_kill_of_a_runner_by_the_lane_s_own_program_is_refused() {
    let p = proc("area");
    std::fs::create_dir_all(p.join("500")).unwrap();
    let argv = "/x/karo-gate-lane\0lane\0--work\0/c/.git\0";
    std::fs::write(p.join("500/cmdline"), argv).unwrap();
    std::fs::write(p.join("500/comm"), "karo-gate-lane\n").unwrap();
    for cmd in ["kill 500", "killall karo-gate-lane", "pkill lane"] {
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
        "kill -s 0 100",
        "kill -9 -300",
        "kill -l",
        "kill $pid",
        "pkill -f 'make land'",
        "pkill lane",
        "killall make",
        // a probe, and a `pkill` held to what is no runner
        "pkill -0 karo-gate",
        "killall -s 0 karo-gate",
        "pkill -P $$",
        "pkill -P 300 karo-gate",
        "pkill -g 300 -f lane",
        "pkill -s 300 -f lane",
        "pkill -x karo",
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

// A process `pid` of `parent` added to `dir`, its command line and name, in the runner's group (100) and session (90).
fn add(dir: &Path, pid: &str, parent: &str, argv: &str, comm: &str) {
    let at = dir.join(pid);
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("cmdline"), argv).unwrap();
    std::fs::write(at.join("comm"), format!("{comm}\n")).unwrap();
    std::fs::write(
        at.join("stat"),
        format!("{pid} ({comm}) S {parent} 100 90 0"),
    )
    .unwrap();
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

// A gate (500, 501) in the group and session of its runner, and another session's `make` (700) in its own.
// Asserts LANE_STOPPED_BY_COMMAND.gate_pattern.
#[test]
fn a_pattern_s_options_are_read_as_the_program_reads_them() {
    let p = proc("held");
    add(&p, "500", "100", "make\0hooks-test\0", "make");
    add(&p, "501", "500", "/bin/sh\0-c\0feed\0", "sh");
    add(&p, "700", "1", "make\0mine\0", "make");
    std::fs::write(p.join("700/stat"), "700 (make) S 1 700 700 0").unwrap();
    for cmd in [
        "pkill -P 100",
        "pkill -P 500 -f fee",
        "pkill -g 100 make",
        "pkill -s 90 make",
        "pkill -f fee -u root",
        "pkill -fi FEE",
        "killall -s KILL make",
        "killall -r 'mak.*'",
        "killall --signal=KILL -I MAKE",
    ] {
        let said = ask(cmd, &p).unwrap_or_default();
        assert!(said.contains("running gate"), "{cmd}: {said}");
    }
    for cmd in [
        "pkill -P 1 make",
        "pkill -g 700 make",
        "pkill -s 700 make",
        "pkill -f mine",
        "killall -s KILL python",
    ] {
        assert_eq!(ask(cmd, &p), None, "{cmd}");
    }
}

// A headless agent (600) in the runner's group: `killall -g claude` ends that whole group, the runner with it.
// Asserts LANE_STOPPED_BY_COMMAND.kill_refused.
#[test]
fn a_killall_of_a_group_reaches_the_runner_through_any_process_in_it() {
    let p = proc("group");
    add(&p, "600", "100", "claude\0-p\0", "claude");
    for cmd in ["killall -g claude", "killall --process-group claude"] {
        assert_eq!(ask(cmd, &p).as_deref(), Some(KILL), "{cmd}");
    }
    for cmd in [
        "killall claude",
        "killall -g python",
        "killall -g -0 claude",
    ] {
        assert_eq!(ask(cmd, &p), None, "{cmd}");
    }
}

// A runner (500) on the terminal pts/3, its number 34819, and files of pids: the terminal and the file are read, and a file that is
// not there is not guessed at.
// Asserts LANE_STOPPED_BY_COMMAND.kill_refused.
#[test]
fn a_pkill_by_terminal_or_pid_file_reaches_the_runner_it_names() {
    let p = proc("terminal");
    let argv = "/x/karo-gate\0lane\0--work\0";
    add(&p, "500", "1", argv, "karo-gate");
    let on = |tty: &str| {
        let stat = format!("500 (karo-gate) S 1 500 500 {tty} 0");
        std::fs::write(p.join("500/stat"), stat).unwrap();
    };
    let refused = |cmd: &str| ask(cmd, &p).as_deref() == Some(KILL);
    on("34819");
    assert!(refused("pkill -t pts/3") && refused("pkill -t pts/1,pts/3 -f 'lane --work'"));
    assert!(!refused("pkill -t pts/4") && !refused("pkill -t pts/3 python"));
    on("1025");
    assert!(refused("pkill -t tty1") && !refused("pkill -t pts/3"));
    // a kind of terminal no name is known for can be the one named
    on("1088");
    assert!(refused("pkill -t ttyS0"));
    on("0");
    assert!(!refused("pkill -t pts/3"));
    let file = |name: &str, pids: &str| {
        std::fs::write(p.join(name), pids).unwrap();
        p.join(name).display().to_string()
    };
    let (ours, other) = (file("ours", "500\n"), file("other", "300\n"));
    assert!(refused(&format!("pkill -F {ours}")) && refused(&format!("pkill --pidfile={ours}")));
    assert!(!refused(&format!("pkill -F {other}")) && !refused(&format!("pkill -F {ours} python")));
    assert!(!refused("pkill -F /nowhere/x.pid") && !refused("pkill -F \"$file\" -f lane"));
}

// The guard's whole answer (`builder_pool_hooks::decide`): a kill of a runner refused and logged, its escape taken with a reason
// and refused without one, and a kill that reaches no runner passed on to the tree rules.
// Asserts LANE_STOPPED_BY_COMMAND.kill_refused.
#[test]
fn the_guard_refuses_a_runner_s_kill_and_takes_its_escape() {
    use serde_json::json;

    use karo_hooks::protocol::{Answer, Event};
    use karo_os::session::Session;
    karo_os::log::quiet();
    let p = proc("decide");
    karo_text::env::set("BUILDER_POOL_PROC", &*p);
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

// Each refusal of a kill is logged under a rule of its own: logged alike, they could not be counted apart in the guard log. The
// container's keep-alive is pid 7, the child of pid 1.
// Asserts GUARD_FIRINGS_LOGGED.rule_named.
// Asserts LANE_STOPPED_BY_COMMAND.kill_refused.
// Asserts LANE_STOPPED_BY_COMMAND.gate_pattern.
#[test]
fn the_guard_log_tells_each_refusal_of_a_kill_from_the_others() {
    let p = proc("logged");
    add(&p, "500", "100", "make\0hooks-test\0", "make");
    add(&p, "1", "0", "tini\0--\0sleep\0infinity\0", "tini");
    add(&p, "7", "1", "sleep\0infinity\0", "sleep");
    karo_text::env::set("BUILDER_POOL_PROC", &*p);
    let cases = [
        ("kill 100", "lane-runner-killed"),
        ("pkill -f 'lane --work'", "lane-runner-killed"),
        ("pkill -f hooks-test", "lane-gate-pattern"),
        ("kill -9 -1", "container-killed"),
        ("kill 7", "keep-alive-killed"),
    ];
    for (cmd, rule) in cases {
        let dir = karo_os::tempdir::TempDir::new("lane-kill-log");
        karo_text::env::set("GUARD_LOG_DIR", &*dir);
        let input = serde_json::json!({"cwd": "/", "tool_input": {"command": cmd}});
        let session = karo_os::session::Session::from_input(&input);
        let event = karo_hooks::protocol::Event {
            name: "PreToolUse".to_owned(),
            input,
        };
        let said = super::super::decide(&event, &session);
        karo_text::env::unset("GUARD_LOG_DIR");
        assert_eq!(said.len(), 1, "{cmd}");
        let rows: String = std::fs::read_dir(&*dir)
            .unwrap()
            .flatten()
            .map(|e| std::fs::read_to_string(e.path()).unwrap())
            .collect();
        for (_, name) in cases {
            assert_eq!(rows.contains(name), name == rule, "{cmd}: {rows}");
        }
    }
}

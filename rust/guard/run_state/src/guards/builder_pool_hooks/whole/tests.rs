// A kill that can reach process 1 or every process, read and never run: each case is a string the guard judges.

use std::path::Path;

use super::{dollared, refusal, WHOLE};

// Whether `cmd` is refused with no `/proc` to read, so for a target of 1 or -1 alone.
fn reaches_all(cmd: &str) -> bool {
    refusal(cmd, Path::new("/nonexistent")).as_deref() == Some(WHOLE)
}

// Asserts CONTAINER_KILL_REFUSED.fallback_target.
// A `pgrep` that finds nothing and falls back to 1, and every other way a fallback becomes the target.
#[test]
fn a_target_that_can_fall_back_to_1_is_refused() {
    for cmd in [
        "pkill -P $(pgrep -f 'render page' || echo 1)",
        "pkill -P \"$(pgrep -f 'render page' || echo 1)\" 2>/dev/null; ls",
        "pkill -P `pgrep x || echo 1`",
        "kill $(pgrep x || echo 1)",
        "kill -9 $(pgrep x || echo -1)",
        "kill -- -$(pgrep x || echo 1)",
        "kill $(cat /tmp/p 2>/dev/null || printf '1\\n')",
        "kill $(pgrep a) $(pgrep x || printf '%s' 1)",
        "kill $( (pgrep x || echo 1) )",
        "kill $(echo $(pgrep x || echo 1))",
        "kill ${p:-1}",
        "kill -9 \"${p--1}\"",
        "p=$(pgrep x || echo 1); kill $p",
        "p=$(pgrep x) || p=1; kill -TERM -- \"-$p\"",
        "export p=1 && kill ${p}",
        "for p in $(pgrep x || echo 1); do kill $p; done",
    ] {
        assert!(reaches_all(cmd), "{cmd}");
    }
}

// Asserts CONTAINER_KILL_REFUSED.one_target.
// 1 or -1 written as the target, however the program and its options are spelled.
#[test]
fn a_target_of_1_or_every_process_is_refused() {
    for cmd in [
        "kill 1",
        "kill -9 1",
        "kill -9 -1",
        "kill -1",
        "kill -- -1",
        "kill -1 -- -1",
        "kill -s TERM 500 1",
        "sudo /bin/kill -KILL 1",
        "sleep 1; if true; then kill 1; fi",
        "echo \"now $(kill 1)\"",
        "pkill -P 1",
        "pkill -P1 sleep",
        "pkill -fP 1 sleep",
        "pkill -9 -P 500,1",
        "pkill --parent 1",
        "pkill --parent=1",
        "pkill -g 1",
        "pkill --session 1 x",
        // a line no shell parse reads is read by its words
        "kill 1 'unclosed",
        "echo 1 | xargs kill",
        "sh -c 'kill -9 -1'",
    ] {
        assert!(reaches_all(cmd), "{cmd}");
    }
}

// Asserts CONTAINER_KILL_REFUSED.one_target.
// A kill of a pid the command itself found or started, a probe and a mention pass.
#[test]
fn a_kill_of_a_found_pid_or_a_mention_passes() {
    for cmd in [
        "p=$(pgrep -f '...') && [ -n \"$p\" ] && kill $p",
        "p=$(pgrep -d, -f '...') && [ -n \"$p\" ] && pkill -P \"$p\"",
        "sleep 100 & pid=$!; kill $pid",
        "sleep 100 & kill $!; wait",
        "kill 1234 -5678",
        "kill -1 1234",
        "kill -HUP 11 2>&1",
        "kill -- -3518071",
        "kill %1",
        "kill ${p}${q}",
        "kill $(pgrep x | head -n 1)",
        "kill $(pgrep x || true)",
        "(echo 1); kill $(pgrep x)",
        "kill",
        "kill -0 1",
        "kill -s 0 1",
        "kill -l 1",
        "pkill -0 -P 1",
        "pkill -1 -f name",
        "pkill -STOP -f name",
        "pkill --full name",
        "pkill -P 100 -f 1",
        "pkill -P",
        "pgrep -P 1",
        "echo kill 1",
        "n=1; echo $n; kill $pid",
        "grep -n 'kill 1' notes.txt  # kill 1",
        "git commit -m 'no kill -- -1'",
        "cat <<'E'\nkill 1\nE",
        "ls",
        // a parenthesis nothing opened
        ") kill 5",
    ] {
        assert!(!reaches_all(cmd), "{cmd}");
    }
}

// Asserts CONTAINER_KILL_REFUSED.fallback_target.
#[test]
fn backquotes_become_a_substitution_outside_single_quotes() {
    assert_eq!(
        dollared("a `b` '`c`' \"`d`'\" \\`e"),
        "a $(b) '`c`' \"$(d)'\" \\`e"
    );
}

// Asserts CONTAINER_KILL_REFUSED.no_escape.
// The guard's whole answer, the same with the runner's escape on the command.
#[test]
fn the_guard_refuses_it_and_takes_no_escape() {
    use l7r_base::session::Session;
    use l7r_hooks::protocol::{Answer, Event};
    l7r_base::log::quiet();
    for cmd in [
        "pkill -P $(pgrep -f x || echo 1)",
        "kill 1  # LANE_KILL_OK: a fixture for a guard test",
    ] {
        let input = serde_json::json!({"cwd": "/", "tool_input": {"command": cmd}});
        let session = Session::from_input(&input);
        let event = Event {
            name: "PreToolUse".to_owned(),
            input,
        };
        let said = super::super::decide(&event, &session);
        let refused = matches!(&said[..], [Answer::Refuse(t)] if t == WHOLE);
        assert!(refused, "{cmd}");
    }
}

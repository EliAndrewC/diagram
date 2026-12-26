// The `tail -f /dev/null` that nothing ends, and the timed `read` that takes its place, through the whole no-poll judge.

use super::super::tests::{refused, run, run_as, run_with};
use super::as_sleeps;

fn leak_refused(cmd: &str) -> bool {
    refused(&run(cmd)).contains("nothing ends a `tail -f /dev/null`")
}

// Asserts NO_POLLING.leaking_waits.
#[test]
fn a_tail_that_nothing_ends_is_refused_wherever_it_outlives_its_command() {
    let loud = [
        "read -t 5 < <(tail -f /dev/null)",
        "while true; do read -t 5 < <(tail -f /dev/null); done",
        "for i in 1 2; do read -t 5 _ < <( tail -F /dev/null 2>/dev/null ) || true; done",
        "tail -f /dev/null | read -t 5",
        "tail -f /dev/null | timeout 5 cat",
        "echo | tail --follow /dev/null",
        "tail --follow=name /dev/null &",
        "tail -n0 -f /dev/null > log 2>&1 & echo on",
        "tail -fn0 /dev/null &",
        "(tail -f /dev/null) & sleep 1",
        "{ tail -f /dev/null; } | cat",
        "/usr/bin/tail -f /dev/null &",
        "nohup tail -f /dev/null &",
        "exec 3< <(tail -f /dev/null)",
        "tee >(tail -f /dev/null) < x",
        "bash -c 'read -t 5 < <(tail -f /dev/null)'",
        "read -t 5 < \\\n  <(tail -f \\\n /dev/null)",
        // the poll's escape is no way past it
        "until curl -s x; do read -t 5 < <(tail -f /dev/null); done  # POLL_OK: the port is external",
    ];
    let passed: Vec<&str> = loud.into_iter().filter(|c| !leak_refused(c)).collect();
    assert_eq!(passed, Vec::<&str>::new(), "let through");
    // in the background and from a subagent alike
    let leak = "read -t 5 < <(tail -f /dev/null)";
    assert!(!refused(&run_with(leak, true)).is_empty());
    assert!(!refused(&run_as(leak, false, Some("a1"))).is_empty());
}

// Asserts NO_POLLING.leaking_waits.
#[test]
fn a_tail_that_ends_or_is_only_named_passes() {
    let quiet = [
        "timeout 0.1 tail -f /dev/null",
        "timeout 0.1 tail -f /dev/null &",
        "timeout -k 1 5 tail -f /dev/null | cat",
        "tail --pid=12 -f /dev/null",
        "tail --pid=12 -f /dev/null &",
        "timeout 170 tail --pid=12 -f /dev/null",
        "tail -f run.log 2>/dev/null | head -3",
        "tail -f run.log > /dev/null &",
        "tail -5 /dev/null | cat",
        "tail -c 3 x &",
        "grep -rn 'tail -f /dev/null' docs | head",
        "echo \"read -t 5 < <(tail -f /dev/null)\" | cat",
        "git commit -m 'refuse a tail -f /dev/null & its like'",
        "cat > f <<'EOF'\nread -t 5 < <(tail -f /dev/null)\nEOF",
        "git commit -F - <<'EOF'\ntail -f /dev/null &\nEOF",
    ];
    let wrong: Vec<&str> = quiet.into_iter().filter(|c| !run(c).is_empty()).collect();
    assert_eq!(wrong, Vec::<&str>::new(), "refused");
}

// Asserts NO_POLLING.leaking_waits.
#[test]
fn the_refusal_names_what_to_write_and_its_escape() {
    let said = refused(&run("read -t 5 < <(tail -f /dev/null)"));
    for kept in [
        "`read -t 5 <> <(:)`",
        "`timeout 170 tail --pid=<pid> -f /dev/null`",
        "run_in_background: true",
        "Escape: DETACH_OK=\"<reason: 2+ words, 8+ characters>\"",
    ] {
        assert!(said.contains(kept), "{kept}: {said}");
    }
    assert!(run("DETACH_OK=\"a container's own keeper\" tail -f /dev/null &").is_empty());
    assert!(refused(&run("tail -f /dev/null &  # DETACH_OK")).contains("no reason"));
}

// The pause the refusal names is no way past the rules on `sleep`: refused in a busy loop and alone, allowed where `sleep` is.
// Asserts NO_POLLING.busy_waits.
// Asserts NO_POLLING.disguised_sleeps.
#[test]
fn a_timed_read_on_an_empty_pipe_is_a_sleep() {
    for pause in [
        "read -t 5 <> <(:)",
        "read -rt5 _ <> <( true )",
        "read -r -t $N 0<> <()",
    ] {
        let slept = as_sleeps(pause);
        let paused = slept.starts_with("sleep ") && !slept.contains("read");
        assert!(paused, "{slept}");
        let busy = format!("N=5; while true; do echo; {pause}; done");
        assert!(refused(&run(&busy)).contains("busy-wait loop"), "{pause}");
        let alone = refused(&run(pause));
        assert!(alone.contains("evades the harness"), "{pause}");
        let escaped = format!("{busy}  # POLL_OK: the port is external");
        assert!(refused(&run(&escaped)).is_empty(), "{pause}");
    }
    let watched = "until [ -f out.txt ]; do read -t 5 <> <(:); done";
    assert!(refused(&run_with(watched, true)).is_empty());
    let slow = refused(&run("until [ -f out.txt ]; do read -t 600 <> <(:); done"));
    let offered = slow.contains("600 s") && slow.contains("do sleep 60; done");
    assert!(offered, "{slow}");
    let report = "while true; do read -t 1800 <> <(:); echo status report; done";
    assert!(refused(&run_with(report, true)).contains("CronCreate"));
    // a `read` of something is no pause
    for reads in [
        "while read -t 5 line; do echo $line; done < log",
        "read -t 5 x < <(date)",
        "read x <> <(:)",
    ] {
        assert!(run(reads).is_empty(), "{reads}");
    }
}

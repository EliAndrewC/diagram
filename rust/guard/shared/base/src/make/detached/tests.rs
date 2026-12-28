// The walk's readings: which runs a command leaves going, and the targets of those it does.

use super::{detached, detached_targets, holds, leaves_running, RUNNER, STARTER};

// The walk over shapes a command rarely takes: a stray `)`, a trailing `\`, a line continuation, a `for` head with a pipe in it,
// a head or a `case` cut short, a `;&` arm, a quoted job number - each read without a hang or a panic, and read right.
// Asserts NO_POLLING.every_session.
#[test]
fn the_walk_reads_the_rare_shapes() {
    assert_eq!(detached("make static & ) echo"), Some("detached-amp"));
    assert_eq!(detached("make static & wait \\"), Some("detached-amp"));
    assert_eq!(detached("make static \\\n  > log & wait"), None);
    assert_eq!(detached("for x in a | b; do make $x & done; wait"), None);
    assert_eq!(detached("make static & for x in a b"), Some("detached-amp"));
    assert_eq!(detached("make static & case x in"), Some("detached-amp"));
    assert_eq!(
        detached("case x in a) make static & ;& b) : ;; esac; wait"),
        None
    );
    assert_eq!(detached("make static & wait '%1'"), None);
    assert_eq!(detached("ls && echo nohup"), None);
    assert_eq!(detached("git status"), None);
    assert_eq!(detached("until make -q x; do make x & wait; done"), None);
}

// A heredoc with words after its delimiter is still payload, a string after `-c` that no shell runs is still a string, and a `wait $!`
// or `wait %N` covers a job only in the job's own list: after a loop it waits for the last alone.
// Asserts NO_POLLING.untracked_runs.
#[test]
fn a_payload_is_never_walked_and_a_named_wait_covers_only_its_own_list() {
    assert_eq!(
        detached("cat <<'EOF' > /tmp/n.md\nmake static &\nEOF"),
        None
    );
    assert_eq!(
        detached("python3 - <<'PY' | tee /tmp/o\nmake static & disown\nPY"),
        None
    );
    assert_eq!(
        detached("cat <<EOF > /tmp/n.md\nrun `make static & echo wait`\nEOF"),
        None
    );
    assert_eq!(detached("grep -c \"nohup make static\" /tmp/log"), None);
    assert_eq!(detached("grep -c \"make static &\" t.jsonl"), None);
    assert_eq!(detached("grep -c \"make static & \\\" x\" t.jsonl"), None);
    assert_eq!(detached("bash -lc \"make static &\""), Some("detached-amp"));
    assert_eq!(
        detached("for t in a b; do make $t & done; wait $!"),
        Some("detached-amp")
    );
    assert_eq!(
        detached("for t in a b; do make $t & done; wait %1"),
        Some("detached-amp")
    );
    assert_eq!(detached("make static & wait 2> /dev/null"), None);
    assert_eq!(detached("make static & wait $! 2> /dev/null"), None);
    // inside a string a shell runs, a quoted string it only passes is passed over, its `\"` kept inside it
    assert_eq!(detached("bash -c 'echo \"a\\\" & make x\"; true'"), None);
    assert_eq!(detached("case x in a) make static & esac; wait"), None);
    // a compound that is a pipeline's part runs in a subshell, so a later `wait` covers none of its jobs: bash returns at once from
    // `for t in 1 2; do sleep 1.5 & done >/dev/null | cat; wait`
    let piped = [
        "for t in a b; do make $t & done | cat; wait",
        "for t in a b; do make $t & done >/dev/null | cat; wait",
        "{ make x & } | cat; wait",
        "cat list | while read t; do make $t & done; wait",
        "if true; then make x & fi | cat; wait",
        "( make x & ) | cat; wait",
    ];
    assert_eq!(piped.map(detached), [Some("detached-amp"); 6]);
    // ...while a wait inside that same part covers its own jobs
    assert_eq!(detached("{ make x & wait; } | cat"), None);
    assert_eq!(
        detached("for t in a b; do make $t & wait $!; done | cat"),
        None
    );
}

// A command that names no make or cargo, and no nohup or setsid, builds neither pattern that reads for them; one that does is read.
#[test]
fn the_runner_and_starter_patterns_are_built_only_for_a_text_that_names_them() {
    // Asserts NO_POLLING.untracked_runs.
    assert!(RUNNER.on("git status").is_none() && STARTER.on("make a &").is_none());
    for run in ["make $t", "$(MAKE) $t", "\\cargo test"] {
        assert!(holds(run), "{run}");
    }
    assert!(!holds("git status") && !holds("ls make"));
    // a path bound to a name runs nothing
    assert!(!holds("CARGO=/x/cargo ls a") && holds("CARGO=/x/cargo /x/cargo test"));
    // the starter by its path or behind a `\` is one too
    for (span, started) in [
        ("nohup make a", true),
        ("/usr/bin/nohup make a", true),
        ("timeout 5 \\setsid -w make a", true),
        ("ls nohup make a", false),
        ("x/mynohup make a", false),
        ("N=/usr/bin/nohup make a", false),
    ] {
        assert_eq!(STARTER.is_match(span), started, "{span}");
    }
}

// Would catch a make the call waits for named as detached, one it detaches missed, and a target named twice.
// Asserts NO_POLLING.untracked_runs.
#[test]
fn the_targets_left_running_are_the_detached_ones_alone() {
    let cases: [(&str, &[&str]); 13] = [
        (
            "make quick; make static > a.log 2>&1 & sleep 4",
            &["static"],
        ),
        ("make quick & make static & wait %1", &["static"]),
        (
            "cd /x; A=1 setsid nohup make -s maps T=1 > $J/a 2>&1 < /dev/null & sleep 4",
            &["maps"],
        ),
        (
            "(D=\"x y\" setsid nohup make -s maps > a 2>&1 &) ; make quick",
            &["maps"],
        ),
        ("nohup make static quick", &["static", "quick"]),
        ("make static & disown", &["static"]),
        ("make static & wait $!; disown", &["static"]),
        (
            "make static & p=$!; tail --pid=$p -f /dev/null",
            &["static"],
        ),
        ("bash -c 'make static &'", &["static"]),
        ("make static & wait", &[]),
        ("make static 2>&1", &[]),
        ("cargo test & ls", &[]),
        ("ls & echo done", &[]),
    ];
    for (cmd, targets) in cases {
        assert_eq!(detached_targets(cmd), targets, "{cmd}");
    }
}

// Would catch a run in a job, a pipeline or a process substitution read as over with its command.
// Asserts NO_POLLING.leaking_waits.
#[test]
fn what_runs_apart_from_the_command_is_left_running() {
    let tail = |t: &str| t.contains("tail");
    for cmd in ["tail f & wait", "tail f | cat", "read x < <(tail f)"] {
        assert!(leaves_running(cmd, tail), "{cmd}");
    }
    for cmd in ["tail f", "ls | cat; tail f", "x=$(tail f)"] {
        assert!(!leaves_running(cmd, tail), "{cmd}");
    }
}

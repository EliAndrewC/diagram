use super::{combine, invoked, targets};

fn set(items: &[&str]) -> std::collections::BTreeSet<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_target_is_invoked_at_a_command_position_never_mentioned() {
    assert_eq!(targets("make done"), set(&["done"]));
    assert_eq!(
        targets("cd x && make -s FULL=1 test-file FILE=a"),
        set(&["test-file"])
    );
    assert_eq!(
        targets("timeout 60 make quick; $(MAKE) done"),
        set(&["done", "quick"])
    );
    assert_eq!(targets("echo 'make done'"), set(&[]));
    assert_eq!(targets("cat <<EOF\nmake done\nEOF"), set(&[]));
    assert_eq!(targets("grep make done"), set(&[]));
}

/// Feature 451 T15 (T30 folded in): `setsid` is a word that runs the command after it, a `bash -lc` string is run, a goal-less make
/// runs the default goal - and a `grep -c` pattern or a heredoc with words after its delimiter is a mention.
#[test]
fn setsid_bash_lc_and_a_goal_less_make_are_invocations() {
    assert_eq!(invoked("setsid make static"), ["static"]);
    assert_eq!(invoked("setsid --fork make -s done"), ["done"]);
    assert_eq!(invoked("bash -lc \"make x\""), ["x"]);
    assert_eq!(invoked("make"), [".DEFAULT_GOAL"]);
    assert_eq!(invoked("make -j4 > log 2>&1 &"), [".DEFAULT_GOAL"]);
    assert_eq!(
        invoked("cd x && make; make done"),
        [".DEFAULT_GOAL", "done"]
    );
    assert!(invoked("grep -c \"make static\" log").is_empty());
    assert!(invoked("cat <<'EOF' > n.md\nmake static\nEOF").is_empty());
    assert!(invoked("echo make").is_empty());
}

#[test]
fn quick_and_done_together_become_done_alone() {
    assert_eq!(
        combine("make quick && make done").as_deref(),
        Some("make done")
    );
    assert_eq!(combine("make quick done").as_deref(), Some("make done"));
    assert_eq!(
        combine("make quick done; echo ok").as_deref(),
        Some("make done; echo ok")
    );
    assert_eq!(combine("make done"), None);
    assert_eq!(combine("make quick"), None);
    assert_eq!(combine(""), None);
    assert_eq!(
        combine("make quick && make done  # GATE_OK: both on purpose"),
        None
    );
    assert_eq!(combine("make quick && cat <<EOF\nx\nEOF\nmake done"), None);
    assert_eq!(
        combine("make -C done quick && make done"),
        Some("make done".to_owned())
    );
    assert_eq!(combine("make -C quick done"), None);
    assert_eq!(combine("(make quick && make done"), None);
    assert_eq!(combine("make quick-run quick done"), None);
    assert_eq!(combine("timeout 5 make quick && make done"), None);
    // feature 451 T02: a backgrounded quick is left alone, a redirect's `&` is not a background
    assert_eq!(combine("make quick & make done"), None);
    assert_eq!(
        combine("make quick 2>&1 && make done").as_deref(),
        Some("make done")
    );
}

/// Feature 451 T02's cases (plan, T02 Approach; research R1): the command, and the targets it runs in command order.
const T02_CASES: [(&str, &[&str]); 26] = [
    ("timeout 2400 make static", &["static"]),
    ("timeout -k 5 1800 make rust-test", &["rust-test"]),
    ("flock /tmp/x make rust-test", &["rust-test"]),
    ("flock -w 10 /tmp/x make rust-test", &["rust-test"]),
    ("(make hooks-test > log) &", &["hooks-test"]),
    ("{ make static; } &", &["static"]),
    ("VAR=x make static &", &["static"]),
    ("env X=1 make static &", &["static"]),
    ("nice -n 5 make static", &["static"]),
    ("time make static", &["static"]),
    ("if true; then make static; fi", &["static"]),
    ("sleep 1 & make static", &["static"]),
    ("cd x && make quick; make done", &["quick", "done"]),
    ("make -j 4 done", &["done"]),
    (
        "scripts/gates/l7r-gate.sh rust test --crate rust/guard",
        &["rust-test"],
    ),
    ("make quick done", &["quick", "done"]),
    ("make -j done", &["done"]),
    ("make -C dir -I inc FULL=1 ./x land T=T02 2>&1", &["land"]),
    ("make static; make static", &["static", "static"]),
    ("bash -c \"cd x && make static\"", &["static"]),
    (
        "\"$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh\" rust test",
        &["rust-test"],
    ),
    ("$(MAKE) done", &["done"]),
    ("make 9lives", &[]),
    ("echo make static", &[]),
    ("cat <<EOF\nmake static\nEOF", &[]),
    ("grep -n 'make static' Makefile", &[]),
];

/// Each case through the one detector (`invoked`), its set (`targets`) and the event log's first (`make_target`).
#[test]
fn t02_every_form_yields_its_targets_through_every_reader() {
    use crate::guards::event_log_hooks::make_target;
    for (cmd, want) in T02_CASES {
        assert_eq!(invoked(cmd), want, "{cmd}");
        assert_eq!(targets(cmd), set(want), "{cmd}");
        let first = want.first().copied().unwrap_or("");
        assert_eq!(make_target(cmd), first, "{cmd}");
    }
}

/// A fake `/proc`: each process's `stat` (its parent the fourth field), `comm` and NUL-joined `cmdline`.
fn proc(dir: &std::path::Path, pid: u32, parent: u32, comm: &str, cmdline: &[&str]) {
    let at = dir.join(pid.to_string());
    std::fs::create_dir_all(&at).unwrap();
    let stat = format!("{pid} ({comm}) S {parent} 1 1 0\n");
    std::fs::write(at.join("stat"), stat).unwrap();
    std::fs::write(at.join("comm"), format!("{comm}\n")).unwrap();
    std::fs::write(at.join("cmdline"), cmdline.join("\0") + "\0").unwrap();
}

/// Feature 451 T153: the run a Phase line names is the outermost make's first goal, read here for every writer.
#[test]
fn the_run_is_the_outermost_make_s_first_goal() {
    let d = crate::tempdir::TempDir::new("make-proc");
    let p = d.path();
    proc(p, 40, 1, "bash", &["bash"]);
    let outer_make = ["make", "land-batch", "F=451", "NOTE=two words", "T=T1"];
    proc(p, 30, 40, "make", &outer_make);
    proc(p, 20, 30, "make", &["make", "-C", "x", "inner"]);
    proc(p, 10, 20, "l7r-gate", &["l7r-gate", "land"]);
    let outer = super::outermost_goal(p, 10);
    assert_eq!(outer.as_deref(), Some("land-batch"));
    // a goal-less make, no make at all, no such process
    proc(p, 31, 40, "make", &["make", "F=451"]);
    proc(p, 11, 31, "l7r-gate", &["l7r-gate", "land"]);
    proc(p, 12, 40, "l7r-gate", &["l7r-gate", "land"]);
    let none = [11, 12, 99].map(|pid| super::outermost_goal(p, pid));
    assert_eq!(none, [None, None, None]);
}

/// 451 T295: make spelled by its path, behind a `\` or a wrapper is make; a program whose name only ends in make is not.
#[test]
fn make_is_read_however_it_is_spelled() {
    for cmd in [
        "/usr/bin/make static",
        "\\make static",
        "command make static",
        "command -p /usr/bin/make static",
        "env make static",
        "exec make static",
        "nice make static",
        "builtin make static",
        "time make static",
        "sudo make static",
        "sudo -E \\make static",
        "ls && exec ./make static",
        "/usr/bin/env make static",
        "\\sudo /usr/bin/nice -n 5 /usr/bin/make static",
        "/usr/bin/timeout 60 make static",
    ] {
        assert_eq!(invoked(cmd), ["static"], "{cmd}");
    }
    for cmd in [
        "/tmp/mymake static",
        "mymake static",
        "ls /usr/bin/make static",
        "/tmp/make.sh static",
        "/tmp/make/run static",
        "/tmp/myenv make static",
        "command -v make",
        "command -V make static",
        "X=/opt/make static",
        "ls /usr/bin/env make static",
    ] {
        assert_eq!(invoked(cmd), Vec::<String>::new(), "{cmd}");
    }
}

/// 467 T03: GNU time's own options are read past as `timeout`'s are - `/usr/bin/time -f "WALL %e s" make done`, 12 commands of the
/// sessions' transcripts to 2026-12-01, ran a gate no reader of `invoked` saw (the measure guard's old substring read it).
#[test]
fn time_with_its_options_runs_the_make_after_it() {
    for (cmd, want) in [
        (
            "/usr/bin/time -f \"WALL %e s\" make done > log 2>&1",
            "done",
        ),
        (
            "COVERAGE_CORE=sysmon /usr/bin/time -f '%e' make done",
            "done",
        ),
        ("time -o t.log -a make static", "static"),
        ("/usr/bin/time -v make static", "static"),
        ("/usr/bin/time --format=%e make static", "static"),
        ("/usr/bin/time --output t.log make static", "static"),
        ("time -p make static", "static"),
    ] {
        assert_eq!(invoked(cmd), [want], "{cmd}");
    }
    // the format a `-f` takes is its value, never a make
    assert!(invoked("/usr/bin/time -f make ls").is_empty());
}

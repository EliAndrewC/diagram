// The leaked-process naming on a fake `/proc`: what is named, what is passed over, and each named once.

use serde_json::json;

use super::{leak_lines, leaks};
use crate::guards::stall_watchdog_hooks::pass::{now, whole, Paths};

const HOUR: u64 = 3600;

struct Proc {
    _dir: karo_os::tempdir::TempDir,
    p: Paths,
    at: u64,
}

fn fake(tag: &str) -> Proc {
    let dir = karo_os::tempdir::TempDir::new(&format!("guard-leaked-{tag}"));
    let proc = dir.join("proc");
    std::fs::create_dir_all(proc.join("self")).unwrap();
    let at = whole(now());
    std::fs::write(
        proc.join("stat"),
        format!("cpu 1\nbtime {}\n", at - 1_000_000),
    )
    .unwrap();
    let mut p = Paths::from_env(&|_| None);
    p.proc = proc;
    p.state = dir.join("state");
    std::fs::create_dir_all(&p.state).unwrap();
    Proc { _dir: dir, p, at }
}

impl Proc {
    // One process: its name, parent, command line (NUL-joined words), working directory and age in seconds.
    fn add(&self, pid: u64, comm: &str, parent: u64, argv: &[&str], cwd: &str, age: u64) {
        let dir = self.p.proc.join(pid.to_string());
        std::fs::create_dir_all(&dir).unwrap();
        let ticks = (1_000_000 - age) * 100;
        std::fs::write(
            dir.join("stat"),
            format!("{pid} ({comm}) S {parent} 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 {ticks}\n"),
        )
        .unwrap();
        let words = argv
            .iter()
            .map(|a| format!("{a}\0"))
            .collect::<Vec<_>>()
            .concat();
        std::fs::write(dir.join("cmdline"), words).unwrap();
        std::os::unix::fs::symlink(cwd, dir.join("cwd")).unwrap();
    }
}

fn named(p: &Paths, regs: &[serde_json::Value], at: u64) -> Vec<(String, String)> {
    #[expect(clippy::cast_precision_loss, reason = "a wall clock's seconds")]
    let now = at as f64;
    leaks(p, regs, now)
        .into_iter()
        .map(|l| (l.pid, l.place))
        .collect()
}

// Asserts STALLED_SESSION_MARKED.leak_named.
#[test]
fn an_old_process_under_a_session_s_shell_or_the_scratch_directory_is_named() {
    let f = fake("named");
    let regs = vec![
        json!({"pid": 10, "name": "coord", "sessionId": "s1"}),
        json!({"pid": "40", "name": "other", "sessionId": "s2"}),
        json!({"name": "no pid"}),
    ];
    // the session's shell and its pipeline, 20 h
    f.add(10, "claude", 1, &["claude"], "/work", 30 * HOUR);
    f.add(
        20,
        "bash",
        10,
        &["/bin/bash", "-c", "awk"],
        "/work",
        20 * HOUR,
    );
    f.add(21, "awk", 20, &["awk", "{s+=$3}"], "/work", 20 * HOUR);
    // the session's own long-lived child, no shell: its MCP server
    f.add(22, "node", 10, &["node", "mcp.js"], "/work", 30 * HOUR);
    // a test's stand-in runner, 90 h, and one only working in the scratch directory, its parent gone
    f.add(
        23,
        "sh",
        1,
        &["/tmp/karo-tmp/karo-x/clone/karo-gate-heeds.sh", "lane"],
        "/",
        90 * HOUR,
    );
    f.add(
        24,
        "sleep",
        99,
        &["sleep", "30"],
        "/tmp/karo-tmp/karo-y",
        7 * HOUR,
    );
    // young, under the shell: not yet
    f.add(25, "sleep", 20, &["sleep", "9"], "/work", HOUR);
    // long by design: the coordinator's make watchdog, its shell and what runs under it, under another session (its pid a string)
    f.add(
        26,
        "bash",
        40,
        &["/bin/bash", "-c", "make watchdog"],
        "/work",
        8 * HOUR,
    );
    f.add(
        27,
        "make",
        26,
        &["make", "-s", "watchdog"],
        "/work",
        8 * HOUR,
    );
    f.add(28, "sleep", 27, &["sleep", "60"], "/work", 8 * HOUR);
    // and the hook entries that run it and its guard, under the hook's shell
    for (pid, entry) in [(40_001, "--watchdog-start"), (40_002, "--watchdog-guard")] {
        let argv = ["karo-guard", entry];
        f.add(pid, "sh", 40, &["sh", "-c", "karo-hook"], "/work", 8 * HOUR);
        f.add(pid + 10, "karo-guard", pid, &argv, "/work", 8 * HOUR);
    }
    // a wait is no exemption: a make lane-wait past the bound is named, its shell with it
    f.add(
        33,
        "bash",
        40,
        &["bash", "-c", "make lane-wait"],
        "/work",
        8 * HOUR,
    );
    f.add(34, "make", 33, &["make", "lane-wait"], "/work", 8 * HOUR);
    // old and nowhere: a daemon
    f.add(29, "cron", 1, &["cron"], "/", 90 * HOUR);
    // a cycle in the scratch directory: the walk ends at its bound
    f.add(30, "sh", 31, &["sh"], "/tmp/karo-tmp/karo-z", 9 * HOUR);
    f.add(31, "sh", 30, &["sh"], "/tmp/karo-tmp/karo-z", 9 * HOUR);
    // a process with no stat
    std::fs::create_dir_all(f.p.proc.join("32")).unwrap();
    let got = named(&f.p, &regs, f.at);
    let scratch = "under /karo-tmp".to_owned();
    let session = "under session coord (s1)".to_owned();
    let other = "under session other (s2)".to_owned();
    assert_eq!(
        got,
        [
            ("23".to_owned(), scratch.clone()),
            ("20".to_owned(), session.clone()),
            ("21".to_owned(), session),
            ("30".to_owned(), scratch.clone()),
            ("31".to_owned(), scratch.clone()),
            ("33".to_owned(), other.clone()),
            ("34".to_owned(), other),
            ("24".to_owned(), scratch),
        ]
    );
    // the bound is a knob; a /proc with no boot time names nothing
    let mut tight = Paths::from_env(&|k| (k == "STALL_LEAK_AGE").then(|| "100".to_owned()));
    tight.proc.clone_from(&f.p.proc);
    assert!(named(&tight, &regs, f.at)
        .iter()
        .any(|(pid, _)| pid == "25"));
    std::fs::write(f.p.proc.join("stat"), "cpu 1\n").unwrap();
    assert!(named(&f.p, &regs, f.at).is_empty());
}

// Asserts STALLED_SESSION_MARKED.leak_named.
#[test]
fn each_leak_is_named_once_and_a_dry_run_names_each_writing_nothing() {
    let mut f = fake("once");
    f.add(
        23,
        "sh",
        1,
        &["/tmp/karo-tmp/karo-x/run.sh", "lane"],
        "/",
        90 * HOUR,
    );
    #[expect(clippy::cast_precision_loss, reason = "a wall clock's seconds")]
    let t = f.at as f64;
    let first = leak_lines(&f.p, &[], t);
    assert_eq!(first.len(), 1);
    let want = "Z leaked process 23 alive 90h00m under /karo-tmp: /tmp/karo-tmp/karo-x/run.sh lane";
    assert!(first[0].ends_with(want), "{}", first[0]);
    assert!(leak_lines(&f.p, &[], t).is_empty());
    let kept = std::fs::read_to_string(f.p.state.join("leaked")).unwrap();
    f.p.dry = true;
    let dry = leak_lines(&f.p, &[], t);
    let said = &dry[0];
    let named = said.contains("Z would name leaked process 23 alive");
    assert!(named, "{said}");
    assert_eq!(
        std::fs::read_to_string(f.p.state.join("leaked")).unwrap(),
        kept
    );
    // gone: its key dropped, so a new process on the pid is named afresh
    f.p.dry = false;
    std::fs::remove_dir_all(f.p.proc.join("23")).unwrap();
    assert!(leak_lines(&f.p, &[], t).is_empty());
    assert_eq!(
        std::fs::read_to_string(f.p.state.join("leaked")).unwrap(),
        ""
    );
}

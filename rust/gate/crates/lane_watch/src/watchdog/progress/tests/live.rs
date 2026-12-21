// The progress checks' live readers (501 T34): the token takers under a `/proc`, a run's attempt log, the branches' reflogs.

use std::path::Path;

use l7r_base::tempdir::TempDir;

use super::super::live::{attempt, branches, read, takers, takes_tokens};
use super::super::{clears, spent, Taker, DEVELOP, MAIN};

// A process directory `pid` under `proc` named `comm` with `environ`.
fn process(proc: &Path, pid: &str, comm: &str, environ: &[u8]) {
    let d = proc.join(pid);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("comm"), format!("{comm}\n")).unwrap();
    std::fs::write(d.join("environ"), environ).unwrap();
}

// The takers: `make`, `cargo`, `rustc` and `l7r-gate*` read with their count, a `claude` or a process with no `environ` passed
// over, a directory not a pid passed over; in pid order. A log of waits and no test finished is cleared by the tokens.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_takers_are_read_with_their_counts() {
    let t = TempDir::new("progress-proc");
    let proc = t.path();
    process(proc, "30", "l7r-gate-land", b"A=1\0L7R_BUILD_TOKENS=12\0");
    process(proc, "20", "make", b"HOME=/h\0");
    process(proc, "10", "claude", b"L7R_BUILD_TOKENS=12\0");
    std::fs::create_dir_all(proc.join("40")).unwrap();
    std::fs::write(proc.join("40/comm"), "cargo\n").unwrap();
    std::fs::create_dir_all(proc.join("self")).unwrap();
    let got = takers(proc);
    assert_eq!(
        got,
        [
            Taker {
                pid: 20,
                comm: "make".to_owned(),
                tokens: None
            },
            Taker {
                pid: 30,
                comm: "l7r-gate-land".to_owned(),
                tokens: Some("12".to_owned())
            },
        ]
    );
    assert!(takes_tokens("rustc") && takes_tokens("cargo") && !takes_tokens("bash"));
    assert!(takers(&proc.join("none")).is_empty());
    let waits = spent("x: waiting on a compiler token, 60 s so far\ntest result: ok\n");
    assert!(clears(&waits, 100.0, "/l").contains("make slot-tell"));
    assert!(clears(&waits, 1000.0, "/l").starts_with("make lane shows its state; tail /l"));
}

// A run's log: `<id>.log` first, else the newest `<id>-*.log`; none where neither stands.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_run_s_attempt_log_is_found_by_its_id() {
    let t = TempDir::new("progress-attempts");
    let dir = t.path();
    std::fs::write(dir.join("check-1.log"), "one").unwrap();
    std::fs::write(dir.join("lane-7-1.log"), "first").unwrap();
    std::fs::write(dir.join("lane-7.txt"), "no").unwrap();
    let (p, text) = attempt(dir, "check-1").unwrap();
    assert!(p.ends_with("check-1.log") && text == "one");
    assert_eq!(attempt(dir, "lane-7").unwrap().1, "first");
    assert_eq!(attempt(dir, "lane-8"), None);
    assert_eq!(attempt(&dir.join("none"), "lane-7"), None);
}

// The branches by their reflogs: develop's last move and staging's commits over it; origin/main's and develop's over it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_branches_are_read_from_their_reflogs() {
    let t = TempDir::new("progress-branches");
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "core.logAllRefUpdates=always",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    git(&["init", "-q", "-b", "develop"]);
    git(&["commit", "-q", "--allow-empty", "-m", "a"]);
    git(&[
        "update-ref",
        "-m",
        "push",
        "refs/remotes/origin/main",
        "HEAD",
    ]);
    git(&["commit", "-q", "--allow-empty", "-m", "b"]);
    git(&["branch", "staging"]);
    git(&["checkout", "-q", "staging"]);
    git(&["commit", "-q", "--allow-empty", "-m", "c"]);
    git(&["commit", "-q", "--allow-empty", "-m", "d"]);
    let common = repo.join(".git");
    let (develop, main) = branches(&common);
    let (develop, main) = (develop.unwrap(), main.unwrap());
    assert_eq!((develop.kind, develop.behind), (DEVELOP, 2));
    assert_eq!((main.kind, main.behind), (MAIN, 1));
    assert!(develop.moved.is_some_and(|t| t > 1.7e9) && main.moved.is_some());
    let seen = read(&common, &t.path().join("proc"));
    assert!(seen.lines.is_empty() && seen.takers.is_empty());
    assert_eq!(seen.develop.unwrap().behind, 2);
}

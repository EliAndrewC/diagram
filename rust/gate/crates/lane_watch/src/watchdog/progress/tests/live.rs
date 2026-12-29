// The progress checks' live readers: the token takers under a `/proc`, a run's attempt log, the branches' reflogs, the build
// slots' log.

use std::path::Path;

use karo_gate_task_tree::told;
use serde_json::json;

use super::super::live::{attempt, branches, built, pool, read, takers, takes_tokens};
use super::super::{clears, spent, Taker, CHECK, DEVELOP, MAIN};

// A process directory `pid` under `proc` named `comm` with `environ`.
fn process(proc: &Path, pid: &str, comm: &str, environ: &[u8]) {
    let d = proc.join(pid);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("comm"), format!("{comm}\n")).unwrap();
    std::fs::write(d.join("environ"), environ).unwrap();
}

// The takers: `make`, `cargo`, `rustc` and `karo-gate*` read with their count, a `claude` or a process with no `environ` passed
// over, a directory not a pid and the memory sampler passed over, a count that is no number as none; in pid order. A log of waits and no test finished is cleared by the tokens.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_takers_are_read_with_their_counts() {
    let t = told::dir("progress-proc");
    let proc = t.path();
    process(proc, "30", "karo-gate-land", b"A=1\0KARO_BUILD_TOKENS=12\0");
    process(proc, "20", "make", b"HOME=/h\0");
    process(proc, "10", "claude", b"KARO_BUILD_TOKENS=12\0");
    std::fs::create_dir_all(proc.join("40")).unwrap();
    std::fs::write(proc.join("40/comm"), "cargo\n").unwrap();
    std::fs::create_dir_all(proc.join("self")).unwrap();
    process(proc, "50", "karo-gate", b"KARO_BUILD_TOKENS=8\0");
    let words = b"/t/karo-gate\0measure\0sampler\0run\0--common\0/c\0";
    std::fs::write(proc.join("50/cmdline"), words).unwrap();
    process(proc, "60", "cargo", b"KARO_BUILD_TOKENS=many\0");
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
                comm: "karo-gate-land".to_owned(),
                tokens: Some(12)
            },
            Taker {
                pid: 60,
                comm: "cargo".to_owned(),
                tokens: None
            },
        ]
    );
    assert!(takes_tokens("rustc", &[]) && !takes_tokens("bash", &[]));
    // the sampler's other verbs, and another gate process, are not its detached worker
    assert!(
        takes_tokens("karo-gate", &["g", "lane", "watchdog"]) && takes_tokens("karo-gate", &["g"])
    );
    assert!(takers(&proc.join("none")).is_empty());
    let waits = spent("x: waiting on a compiler token, 60 s so far\ntest result: ok\n");
    assert!(clears(&waits, 100.0, "/l").contains("make slot-tell"));
    assert!(clears(&waits, 1000.0, "/l").starts_with("make lane shows its state; tail /l"));
}

// A run's log: `<id>.log` first, else the newest `<id>-*.log`; none where neither stands.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_run_s_attempt_log_is_found_by_its_id() {
    let t = told::dir("progress-attempts");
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
    let t = told::dir("progress-branches");
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let git = |args: &[&str]| {
        let mut git = std::process::Command::new("git");
        git.arg("-C")
            .arg(&repo)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "core.logAllRefUpdates=always",
            ])
            .args(args);
        let out = karo_gate_core::spawn::output(&mut git).unwrap();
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
    let (develop, main) = branches(&common, &[]);
    let (develop, main) = (develop.unwrap(), main.unwrap());
    assert_eq!((develop.kind, develop.behind), (DEVELOP, 2));
    assert_eq!((main.kind, main.behind), (MAIN, 1));
    assert!(develop.moved.is_some_and(|t| t > 1.7e9) && main.moved.is_some());
    let seen = read(&common, &t.path().join("proc"), 8);
    assert!(seen.lines.is_empty() && seen.takers.is_empty() && seen.pool == 8);
    assert_eq!(seen.develop.unwrap().behind, 2);
}

// Would catch `develop` counted as moved by a filing, which goes onto it while promotion stands still, and work that only now came to
// `staging` said to have waited since a promotion long past.
// Asserts COORDINATOR_KEPT_AWAKE.progress_judged.
#[test]
fn develop_counts_from_its_last_promotion_or_from_the_work_waiting_where_that_is_later() {
    let t = told::dir("progress-promoted");
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let git = |at: &str, args: &[&str]| {
        let mut git = std::process::Command::new("git");
        git.arg("-C").arg(&repo).args(args);
        for k in [
            "AUTHOR_NAME",
            "COMMITTER_NAME",
            "AUTHOR_EMAIL",
            "COMMITTER_EMAIL",
        ] {
            git.env(format!("GIT_{k}"), "t");
        }
        git.env("GIT_COMMITTER_DATE", format!("2026-01-01T{at}:00Z"));
        assert!(karo_gate_core::spawn::output(&mut git)
            .unwrap()
            .status
            .success());
    };
    let commit = |at: &str, words: &str| git(at, &["commit", "-q", "--allow-empty", "-m", words]);
    git("00:00", &["init", "-q", "-b", "develop"]);
    commit("00:00", "promoted");
    git("00:00", &["checkout", "-q", "-b", "staging"]);
    commit("01:00", "work");
    commit("02:00", "more work");
    git("03:00", &["checkout", "-q", "develop"]);
    commit("03:00", "a filing");
    let common = repo.join(".git");
    let time = |at: &str| format!("2026-01-01T{at}:00Z");
    let moved = |promoted: &str| {
        let line = |tier: &str, at: &str| json!({"event": "moved", "tier": tier, "utc": time(at)});
        let lines = [line("check", promoted), line("lane", "04:00")];
        branches(&common, &lines).0.unwrap().moved
    };
    // a promotion before the work came, and one after its first commit that left it waiting
    assert_eq!(moved("00:30"), karo_os::iso::parse(&time("01:00")));
    assert_eq!(moved("01:30"), karo_os::iso::parse(&time("01:30")));
    // a lane hold that ended after both
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    std::fs::write(lane.join("repairs-rested"), "1767240000").unwrap();
    assert_eq!(moved("01:30"), Some(1_767_240_000.0));
}

// The crates built for a run are read from the `Hold` rows of the tier's own tree since the run began, in the slots' log and in
// the older one moved aside, each crate once. Rows of another tree, of a token, of an earlier run and torn ones do not count.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_crates_built_for_a_run_are_counted_from_the_build_slots_log() {
    let t = told::dir("progress-holds");
    let common = t.path().join("clone/.git");
    std::fs::create_dir_all(&common).unwrap();
    let tree = karo_text::layout::Layout::from_common(&common).role_tree("check");
    let slots = t.path().join(".cache/karo-build-slots");
    std::fs::create_dir_all(&slots).unwrap();
    let env = |k: &str| (k == "HOME").then(|| t.path().display().to_string());
    let since = karo_os::iso::parse("2026-12-22T17:00:00Z").unwrap();
    assert_eq!(built(&common, &env, &CHECK, since), None);
    assert_eq!(built(&common, &|_| None, &CHECK, since), None);
    let row = |ev: &str, t0: &str, tree: &std::path::Path, crates: &[&str]| {
        format!(
            "{}\n",
            serde_json::json!({"ev": ev, "t0": t0, "clone": tree, "crates": crates})
        )
    };
    let old = row("Hold", "2026-12-22T16:59:59.900Z", &tree, &["rust/old"])
        + &row("Hold", "2026-12-22T17:00:00.100Z", &tree, &["rust/a"]);
    std::fs::write(slots.join("holds.1.jsonl"), old).unwrap();
    let new = row(
        "Hold",
        "2026-12-22T17:05:00.000Z",
        &tree,
        &["rust/a", "rust/b"],
    ) + &row("Token", "2026-12-22T17:05:00.000Z", &tree, &["rust/t"])
        + &row("Hold", "2026-12-22T17:06:00.000Z", t.path(), &["rust/c"])
        + &format!("torn {}\n", tree.display());
    std::fs::write(slots.join("holds.jsonl"), new).unwrap();
    assert_eq!(built(&common, &env, &CHECK, since), Some(2));
    // the slots' directory named: its own log read, none there
    let named = |k: &str| (k == "KARO_BUILD_SLOT_DIR").then(|| "/nowhere".to_owned());
    assert_eq!(built(&common, &named, &CHECK, since), None);
}

// The pool's default is the count set for the account's tokens, or fewer where the sampler's file says the memory limit is lowered.
// Asserts COORDINATOR_KEPT_AWAKE.progress_judged.
#[test]
fn the_pools_default_is_the_count_an_unset_build_uses() {
    let t = told::dir("progress-pool");
    let home = t.path().to_str().unwrap().to_owned();
    let env = |k: &str| (k == "HOME").then(|| home.clone());
    let slots = karo_lane::compiler_places::dir(t.path());
    std::fs::create_dir_all(&slots).unwrap();
    std::fs::write(slots.join(karo_lane::compiler_places::PLACES.knob), "3\n").unwrap();
    assert!((1..=3).contains(&pool(&env)));
    karo_gate_memory::mem_limit::write(&slots, karo_gate_memory::mem_limit::FILE, 1);
    assert_eq!(pool(&env), 1);
}

// `measure fixup-reruns` over a fixture lane log and its attempt logs, each figure worked by hand below.

use super::{cli, is_ancestor, report};
use karo_check_rounds::checks::arbiter::epoch_iso;
use std::path::Path;
use std::process::Command;

// The lane's log:
// - lane-0: a fix-up before the window, not counted.
// - lane-5: a fix-up in the window before any runner start, with no build, no repair, no units, no batch line of its own and its re-run
//   never made.
// - lane-1: whole. Its reds are the fixup line's unit, a second fixup line's and its owed lines' appended (one twice, another batch's not);
//   its red attempt (15.3 min, and an older one before it); a red `fixed` line then its green one, then a runner build started, then its
//   re-run on the fixed head (9.8 min).
// - lane-2: next after lane-1, its first gate red in a suite and a crate lane-1 kept, with no fix-up re-run.
// - lane-3: a fix-up re-run and no red attempt on the log.
// - lane-4: the last batch, its re-run's log missing and its red attempt with no minutes.
const LANE: &str = r#"{"utc":"2026-12-05T20:00:00Z","event":"fixup","batch":"lane-0","repair":"r1","units":["old lint"]}
{"utc":"2026-12-05T22:00:00Z","event":"fixup","batch":"lane-5"}
{"utc":"2026-12-05T22:01:00Z","event":"start","pid":1,"built":"aaaaaaaaaaaa1"}
{"utc":"2026-12-05T22:02:00Z","event":"batch","batch":"lane-1"}
{"utc":"2026-12-05T22:03:00Z","event":"beside","batch":"lane-1","n":1,"head":"h0","minutes":14.0,"attempt":"/x/attempts/lane-1.old.log"}
{"utc":"2026-12-05T22:04:00Z","event":"fixup","batch":"lane-1","n":1,"repair":"r9","units":["rust/gate/crates/lane lint"]}
{"utc":"2026-12-05T22:05:00Z","event":"owed","batch":"lane-1","appended":["rust/guard lint","rust/gate/crates/lane lint"]}
{"utc":"2026-12-05T22:05:30Z","event":"owed","batch":"lane-9","appended":["elsewhere"]}
not json
{"utc":"2026-12-05T22:06:00Z","event":"owed","batch":"lane-1","appended":["review f1 scope"]}
{"utc":"2026-12-05T22:06:30Z","event":"fixup","batch":"lane-1","n":2,"repair":"r9","units":["rust/gate/crates/task lint"]}
{"utc":"2026-12-05T22:07:00Z","event":"beside","batch":"lane-1","n":1,"head":"h0","minutes":15.3,"attempt":"/x/attempts/lane-1.beside-1.log"}
{"utc":"2026-12-05T22:08:00Z","event":"fixed","batch":"lane-1","commit":"ffffffffffffbad","code":1}
{"utc":"2026-12-05T22:09:00Z","event":"fixed","batch":"lane-1","commit":"ffffffffffff1","code":0}
{"utc":"2026-12-05T22:09:30Z","event":"start","pid":2,"why":"no build"}
{"utc":"2026-12-05T22:10:00Z","event":"start","pid":3,"built":"bbbbbbbbbbbb2"}
{"utc":"2026-12-05T22:20:00Z","event":"beside","batch":"lane-1","n":1,"head":"ffffffffffff1","minutes":9.8,"attempt":"/x/attempts/lane-1.beside-1.fixup-ffffffffff.log"}
{"utc":"2026-12-05T22:21:00Z","event":"batch","batch":"lane-1"}
{"utc":"2026-12-05T22:22:00Z","event":"batch","batch":"lane-2"}
{"utc":"2026-12-05T22:23:00Z","event":"fixup","batch":"lane-2","repair":"r10","units":["x cover-run"]}
{"utc":"2026-12-05T22:30:00Z","event":"beside","batch":"lane-2","n":1,"head":"h2","minutes":12.0,"attempt":"/x/attempts/lane-2.beside-1.log"}
{"utc":"2026-12-05T22:31:00Z","event":"batch","batch":"lane-3"}
{"utc":"2026-12-05T22:32:00Z","event":"fixup","batch":"lane-3","repair":"r11","units":["y lint"]}
{"utc":"2026-12-05T22:33:00Z","event":"fixed","batch":"lane-3","commit":"cccc","code":0}
{"utc":"2026-12-05T22:34:00Z","event":"beside","batch":"lane-3","n":1,"head":"cccc","minutes":3.0,"attempt":"/x/attempts/lane-3.fixup.log"}
{"utc":"2026-12-05T22:40:00Z","event":"batch","batch":"lane-4"}
{"utc":"2026-12-05T22:41:00Z","event":"beside","batch":"lane-4","n":1,"head":"h4","attempt":"/x/attempts/lane-4.beside-1.log"}
{"utc":"2026-12-05T22:42:00Z","event":"fixup","batch":"lane-4","repair":"r12","units":["z lint"]}
{"utc":"2026-12-05T22:43:00Z","event":"fixed","batch":"lane-4","commit":"dddd","code":0}
{"utc":"2026-12-05T22:44:00Z","event":"beside","batch":"lane-4","n":1,"head":"dddd","minutes":2.0,"attempt":"/x/attempts/lane-4.missing.log"}
"#;

// lane-1's red attempt: the kept suites' shards there - a.sh's two (100 + 20) and b.sh's one (30): 3 shards, 150 suite-s, longest
// 100 - beside c.sh's, which lane-1's re-run ran.
const RED: &str = "hooks-test: ran a.sh.2 100.0s, c.sh 40.0s, b.sh 30.0s, a.sh.3 20.0s\n";

// lane-1's re-run: a.sh and b.sh kept, 3 green and 1 unchanged, c.sh's two shards run (64.4 + 1.0); cover kept on rust/gate and run
// on 34 of 36 (one unchanged), its builds 139.3 + 143.5, its tests 65.1, the step 418.6; lint run on 2.
const RERUN: &str = "\u{1b}[1m== hooks-test ==\u{1b}[0m
hooks-test: a.sh kept across fix-up ffffffffff - green at attempt lane-1-1 (key 1), not run again
hooks-test: b.sh kept across fix-up ffffffffff - green at attempt lane-1-1 (key 2), not run again
hooks-test: 3 guard suites green, 1 unchanged since they last went green (hooks area stamped, 2 kept across a fix-up)
hooks-test: ran c.sh 64.4s, c.sh.2 1.0s
rust-checks: lint clean on 2 crate(s)
rust-checks: cover unchanged on rust/phases - its last green result stands
rust-checks: cover kept across fix-up ffffffffff on rust/gate - green at attempt lane-1-1, not run again
rust-checks: cover build of 2 crate(s) 139.3 s
rust-checks: cover build of 32 crate(s) 143.5 s
rust-checks: cover tests and reports of 34 crate(s), 5 at a time 65.1 s
rust-checks: cover clean on 36 crate(s)
\u{1b}[1m== static: rust cover ==\u{1b}[0m green 418.6 s
";

// lane-2's first gate: red in a.sh (kept by lane-1) and d.sh (not), and in cover on rust/gate (kept) and lint on rust/x (not).
const NEXT_RED: &str = "\u{1b}[1mhooks-test FAILED: a.sh d.sh\u{1b}[0m
rust-checks: cover FAILED on rust/gate
rust-checks: lint FAILED on rust/x
";

// The fixture written under `dir`: the log and the attempts (lane-3's re-run log and lane-4's first gate green, its log empty).
fn lane(dir: &Path) {
    let at = dir.join("attempts");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(dir.join("lane.jsonl"), LANE).unwrap();
    for (name, text) in [
        ("lane-1.beside-1.log", RED),
        ("lane-1.beside-1.fixup-ffffffffff.log", RERUN),
        ("lane-2.beside-1.log", NEXT_RED),
        (
            "lane-3.fixup.log",
            "hooks-test: a.sh kept across fix-up cccc - green\n",
        ),
        ("lane-4.beside-1.log", ""),
    ] {
        std::fs::write(at.join(name), text).unwrap();
    }
}

// The runner build bbbbbbbbbbbb2 holds the first commit of `ASKED` and not the second; of any other build git cannot say.
fn holds(commit: &str, built: &str) -> Option<bool> {
    (built == "bbbbbbbbbbbb2").then_some(commit == "40713d3ab9")
}

#[test]
fn the_report_reads_each_batch() {
    let dir = crate::checks::scratch("fixup-reruns");
    lane(&dir);
    let window = (
        epoch_iso("2026-12-05T21:00:00Z"),
        epoch_iso("2026-12-06T00:00:00Z"),
    );
    let got = report(&dir, window, &holds);
    let want = "fix-up re-runs 2026-12-05T21:00:00Z..2026-12-06T00:00:00Z (a batch's first fixup line of lane.jsonl in the window; 468 T223's method): 5
lane-5  repair -  fixed -
  reds answered: -
  runner build: -
  minutes: red attempt -, fix-up re-run -
  no fix-up re-run on the log yet
lane-1  repair r9  fixed ffffffffff
  reds answered: rust/gate/crates/lane lint; rust/guard lint; review f1 scope; rust/gate/crates/task lint
  runner build: bbbbbbbbbb (T203 yes, T222 no)
  minutes: red attempt 15.3, fix-up re-run 9.8
  hooks-test: 2 kept, 3 run, 1 unchanged; ran 2 shards, 65.4 suite-s, longest 64.4 s
  kept suites at the red attempt: 3 shards, 150.0 suite-s, longest 100.0 s
  rust-checks run/unchanged/kept: lint 2/0/0, cover 34/1/1
  rust cover s: build 282.8, tests and reports 65.1, whole 418.6
  next batch's first gate: lane-2: RED in kept a.sh, rust/gate
lane-2  repair r10  fixed -
  reds answered: x cover-run
  runner build: bbbbbbbbbb (T203 yes, T222 no)
  minutes: red attempt 12, fix-up re-run -
  no fix-up re-run on the log yet
lane-3  repair r11  fixed cccc
  reds answered: y lint
  runner build: bbbbbbbbbb (T203 yes, T222 no)
  minutes: red attempt -, fix-up re-run 3
  hooks-test: 1 kept, - run, - unchanged; ran 0 shards, 0.0 suite-s, longest 0.0 s
  kept suites at the red attempt: 0 shards, 0.0 suite-s, longest 0.0 s
  rust-checks run/unchanged/kept: -
  rust cover s: build -, tests and reports -, whole -
  next batch's first gate: lane-4: no red in a kept crate or suite
lane-4  repair r12  fixed dddd
  reds answered: z lint
  runner build: bbbbbbbbbb (T203 yes, T222 no)
  minutes: red attempt -, fix-up re-run 2
  hooks-test: 0 kept, - run, - unchanged; ran 0 shards, 0.0 suite-s, longest 0.0 s
  kept suites at the red attempt: 0 shards, 0.0 suite-s, longest 0.0 s
  rust-checks run/unchanged/kept: -
  rust cover s: build -, tests and reports -, whole -
  next batch's first gate: no later batch yet
";
    assert_eq!(got, want);
    // a build git cannot answer for
    let got = report(&dir, window, &|_, _| None);
    let said = "runner build: bbbbbbbbbb (T203 ?, T222 ?)";
    assert!(got.contains(said), "{got}");
}

// `git -C dir <args>` with a fixed author, its stdout.
fn git(dir: &Path, args: &[&str]) -> String {
    let out = karo_os::spawn::output(
        Command::new("git")
            .arg("-C")
            .arg(dir)
            .args([
                "-c",
                "user.name=a",
                "-c",
                "user.email=a@b",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args),
    )
    .unwrap();
    assert!(out.status.success(), "{args:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

#[test]
fn ancestry_is_asked_of_git() {
    let dir = crate::checks::scratch("fixup-reruns-git");
    karo_gate_core::ci::fixtures::held(&dir, &[]);
    git(&dir, &["commit", "-q", "--allow-empty", "-m", "one"]);
    let one = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["commit", "-q", "--allow-empty", "-m", "two"]);
    let two = git(&dir, &["rev-parse", "HEAD"]);
    assert_eq!(is_ancestor(&dir, &one, &two), Some(true));
    assert_eq!(is_ancestor(&dir, &two, &one), Some(false));
    assert_eq!(is_ancestor(&dir, "0000000000", &one), None);
    assert_eq!(is_ancestor(&dir.join("no-such-dir"), &one, &two), None);
}

#[test]
fn the_door() {
    let dir = karo_gate_core::ci::fixtures::no_repo("fixup-reruns-door");
    let ask = |words: &[&str], now: f64| {
        cli(
            &words.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
            &dir,
            now,
        )
    };
    let now = epoch_iso("2026-12-06T00:00:00Z");
    let there = dir.display().to_string();
    assert_eq!(ask(&["--nope"], now).code, 2);
    assert_eq!(
        ask(&["--lane", &there, "--since", "2026-12-06T01:00:00Z"], now).code,
        2
    );
    let none = ask(&["--lane", &there], now);
    let err = none.stderr;
    assert_eq!(none.code, 2, "{err}");
    assert!(err.contains("no lane.jsonl there"), "{err}");
    lane(&dir);
    // the default window, from its fixed start to now; the repository is the root handed in, here the fixture's directory, where git can
    // say nothing of the builds
    let r = ask(&["--lane", &there], now);
    let (out, err) = (r.stdout, r.stderr);
    assert_eq!(r.code, 0, "{err}");
    let window = "2026-12-05T21:00:00Z..2026-12-06T00:00:00Z";
    assert!(out.contains(window), "{out}");
    assert!(out.contains("(T203 ?, T222 ?)"), "{out}");
    // a window that holds only lane-5's fix-up, and a repository named
    let words = [
        "--lane",
        &there,
        "--repo",
        &there,
        "--since",
        "2026-12-05T21:59:00Z",
        "--until",
        "2026-12-05T22:01:00Z",
    ];
    let out = ask(&words, now).stdout;
    let tail = "): 1\nlane-5  repair -  fixed -\n  reds answered: -\n  runner build: -\n  minutes: red attempt -, fix-up re-run -\n  no fix-up re-run on the log yet\n";
    assert!(out.ends_with(tail), "{out}");
}

// A next batch with no gate on the log yet is said so, its log never read; one with a gate is read through `attempt`.
#[test]
fn the_next_gate_without_a_log_is_said_so() {
    let mut b = super::Batch {
        name: "lane-1".to_owned(),
        repair: "r1".to_owned(),
        reds: Vec::new(),
        fixed: None,
        red: None,
        rerun: None,
        built: None,
        next: Some(("lane-2".to_owned(), None)),
    };
    let none = std::collections::BTreeSet::new();
    let read = |log: &str| format!("hooks-test FAILED: {log}\n");
    let said = super::next_gate(&b, &read, &none, &std::collections::BTreeSet::new());
    assert_eq!(said, "lane-2: no gate of it on the log yet");
    b.next = Some(("lane-2".to_owned(), Some("lane-2.log".to_owned())));
    let said = super::next_gate(&b, &read, &none, &std::collections::BTreeSet::new());
    assert_eq!(said, "lane-2: no red in a kept crate or suite");
}

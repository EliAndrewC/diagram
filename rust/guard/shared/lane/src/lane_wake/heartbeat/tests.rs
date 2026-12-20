// The coordinator's heartbeat (464 T160; against `develop` since 477 T744): the lane's work kept from `develop` past the ceiling
// stands as a stall naming what it waits on, said once a ceiling; work that has not waited it, no `develop`, or a lane with no work,
// is quiet.

use std::path::Path;
use std::process::Command;

use serde_json::json;

use super::{stall, Quiet, WHY};
use l7r_base::tempdir::TempDir;

// The time every commit and ref move of these cases is made at (epoch seconds), so a clock reads the same on every run.
const AT: f64 = 1_800_000_000.0;

fn git(repo: &Path, args: &[&str]) -> String {
    let date = format!("@{AT:.0} +0000");
    let out = l7r_base::spawn::output(
        Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .env("GIT_COMMITTER_DATE", &date)
            .env("GIT_AUTHOR_DATE", &date),
    )
    .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

// A repository whose `develop` and `origin/main` are its first commit, made and moved at [`AT`]; `ahead` commits on `staging` past
// it. Returns develop's tip and when it moved.
fn repo(t: &TempDir, ahead: usize) -> (String, f64) {
    git(t.path(), &["init", "-q"]);
    git(
        t.path(),
        &["commit", "-q", "--allow-empty", "-m", "develop"],
    );
    let develop = git(t.path(), &["rev-parse", "HEAD"]);
    git(
        t.path(),
        &["update-ref", "refs/remotes/origin/main", &develop],
    );
    git(t.path(), &["update-ref", "refs/heads/develop", &develop]);
    for n in 0..ahead {
        git(
            t.path(),
            &["commit", "-q", "--allow-empty", "-m", &format!("f{n}")],
        );
    }
    let tip = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/heads/staging", &tip]);
    (develop, AT)
}

fn lane(common: &Path, lines: &[serde_json::Value]) {
    std::fs::create_dir_all(l7r_base::names::lane_dir(common)).unwrap();
    let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    std::fs::write(
        l7r_base::names::lane_dir(common).join(l7r_base::names::LANE_LOG),
        text,
    )
    .unwrap();
}

// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn staging_untaken_past_the_ceiling_stands_naming_what_it_waits_on() {
    let t = TempDir::new("heartbeat-ahead");
    let (develop, at) = repo(&t, 2);
    // within the ceiling: quiet
    assert_eq!(stall(t.path(), at + 3599.0, 3600.0), None);
    // past it: the first ceiling, then the third
    let q = stall(t.path(), at + 3600.0 + 5.0, 3600.0).unwrap().quiet;
    assert_eq!((q.develop.as_str(), q.period), (develop.as_str(), 1));
    assert_eq!(
        stall(t.path(), at + 3.0 * 3600.0 + 1.0, 3600.0)
            .unwrap()
            .quiet
            .period,
        3
    );
    let s = stall(t.path(), at + 7300.0, 3600.0).unwrap();
    assert_eq!(
        s.waits_on,
        vec![
            "staging 2 commit(s) ahead of develop".to_owned(),
            "the runner is not running".to_owned()
        ]
    );
    let line = s.line();
    let head = format!(
        "lane: work has waited 122 minutes to reach develop ({})",
        &develop[..10]
    );
    assert_eq!(line.get(..head.len()), Some(head.as_str()));
    let waits = line
        .split_once("it waits on: ")
        .and_then(|(_, r)| r.split(" - ").next());
    assert_eq!(
        waits,
        Some("staging 2 commit(s) ahead of develop; the runner is not running")
    );
    // its owed line's key, said once a ceiling
    let f = s.fields();
    assert_eq!(
        (f["why"].as_str(), f["period"].as_u64()),
        (Some(WHY), Some(2))
    );
    let owed = json!({"event": "owed", "why": WHY, "develop": develop, "period": 2, "since": f["since"], "line": line});
    // 468 T145: a line of another clock start, or one written before the start was keyed, is not this ceiling's
    let other = json!({"event": "owed", "why": WHY, "develop": develop, "period": 2, "line": line});
    assert!(!s.quiet.said(&[other]));
    assert!(s.quiet.said(&[owed.clone()]));
    // 477 T744: develop's tip is no part of the key - a filing moves it under one stall
    let filed = json!({"event": "owed", "why": WHY, "develop": "f1", "period": 2, "since": f["since"], "line": line});
    assert!(s.quiet.said(&[filed]));
    let next = Quiet {
        period: 3,
        ..s.quiet.clone()
    };
    assert!(!next.said(&[owed]));
}

// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn an_open_batch_awaiting_its_fix_up_stands_with_staging_level_and_an_idle_lane_does_not() {
    let t = TempDir::new("heartbeat-batch");
    let (_develop, at) = repo(&t, 0);
    // nothing ahead, no batch, no hand-in: an idle lane's develop may stand for days
    assert_eq!(stall(t.path(), at + 86_400.0, 3600.0), None);
    // its lines' times unread: counted from develop's move
    let batch = json!({"event": "batch", "batch": "lane-43", "changes": ["abcdef1"]});
    let fixup = json!({"event": "fixup", "batch": "lane-43", "repair": "r80"});
    lane(t.path(), &[batch, fixup]);
    assert_eq!(stall(t.path(), at + 3000.0, 3600.0), None);
    let s = stall(t.path(), at + 7200.0, 3600.0).unwrap();
    assert_eq!(
        s.waits_on[0],
        "batch lane-43 awaiting its fix-up, repair r80"
    );
}

// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn no_develop_says_nothing() {
    let t = TempDir::new("heartbeat-none");
    assert_eq!(stall(t.path(), 1e12, 3600.0), None);
    git(t.path(), &["init", "-q"]);
    assert_eq!(stall(t.path(), 1e12, 3600.0), None);
    assert_eq!(super::main_report(t.path(), 1e12), None);
}

// A waiting hand-in `develop` does not contain stands as work, one it contains does not; a standing hold is named beside it.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn a_waiting_hand_in_develop_lacks_stands_and_a_hold_is_named_beside_it() {
    let t = TempDir::new("heartbeat-hand-in");
    let (main, at) = repo(&t, 1);
    let tip = git(t.path(), &["rev-parse", "refs/heads/staging"]);
    let done = |commit: &str, detail: &str| {
        json!({"event": "done", "handed_in": true, "detail": detail, "commit": commit, "utc": "2026-11-28T01:00:00Z"})
            .to_string()
            + "\n"
    };
    git(t.path(), &["update-ref", "refs/l7r/done/464-T1", &main]);
    git(t.path(), &["update-ref", "refs/l7r/done/464-T2", &tip]);
    let log = done(&main, "464 T1") + &done(&tip, "464 T2");
    std::fs::write(t.path().join(l7r_base::names::POOL_LOG), log).unwrap();
    lane(t.path(), &[json!({"event": "start"})]);
    let hold = crate::lane_hold::Hold {
        utc: "2026-11-28T01:00:00Z".to_owned(),
        reason: "a test".to_owned(),
        who: "t".to_owned(),
        wind_down: false,
    };
    crate::lane_hold::write(t.path(), &hold).unwrap();
    let now = at + 7200.0;
    let s = stall(t.path(), now, 3600.0).unwrap();
    assert_eq!(
        s.waits_on[0],
        format!("1 hand-in(s) waiting (464 T2 ({}))", &tip[..10])
    );
    assert_eq!(s.waits_on[1], "staging 1 commit(s) ahead of develop");
    let named = s.waits_on.last().unwrap();
    assert!(named.starts_with("the lane is HELD (") && named.ends_with(", by t: a test)"));
}

// The ceiling's knob: a positive number of seconds, else the default.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn the_ceiling_is_its_knob_where_that_is_a_positive_number() {
    for (value, want) in [
        ("120", 120.0),
        ("-5", super::HEARTBEAT_S),
        ("x", super::HEARTBEAT_S),
    ] {
        l7r_base::env::set(super::KNOB, value);
        assert!((super::bound() - want).abs() < f64::EPSILON);
    }
    l7r_base::env::unset(super::KNOB);
    assert!((super::bound() - super::HEARTBEAT_S).abs() < f64::EPSILON);
}

// 486 T23: a supervisor holding its lock (`l7r-lane/supervise-lane.lock`) with the runner's lock free is a restart within its
// grace, said as one - never "the runner is not running".
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn a_runner_its_supervisor_restarts_is_said_restarting() {
    let t = TempDir::new("heartbeat-restarting");
    let (_, at) = repo(&t, 2);
    let lanes = l7r_base::names::lane_dir(t.path());
    std::fs::create_dir_all(&lanes).unwrap();
    let lock = std::fs::File::create(lanes.join("supervise-lane.lock")).unwrap();
    assert!(l7r_base::tool::flock(&lock, "-x"));
    let s = stall(t.path(), at + 7300.0, 3600.0).unwrap();
    assert!(l7r_base::tool::flock(&lock, "-u"));
    assert_eq!(
        s.waits_on,
        vec![
            "staging 2 commit(s) ahead of develop".to_owned(),
            "the runner is restarting under its supervisor".to_owned()
        ]
    );
}

// 464 T168: the Stop rule's block records the line it showed as this ceiling's `owed` line marked shown, stamped by `now`; once
// written, the ceiling is said and a second call writes nothing.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn a_shown_stall_is_recorded_once_a_ceiling() {
    let t = TempDir::new("heartbeat-shown");
    let s = super::Stall {
        quiet: Quiet {
            develop: "abcdef0123456789".to_owned(),
            quiet_s: 7200.0,
            period: 2,
            since: 0.0,
            bound: 3600.0,
        },
        waits_on: vec!["the runner is not running".to_owned()],
    };
    let log = || {
        crate::lane_log::lines_of(
            &l7r_base::names::lane_dir(t.path()).join(l7r_base::names::LANE_LOG),
        )
    };
    s.record_shown(t.path(), 0.0).unwrap();
    let lines = log();
    assert_eq!(lines.len(), 1);
    let l = &lines[0];
    assert_eq!(
        (
            l["event"].as_str(),
            l["utc"].as_str(),
            l[super::SHOWN].as_bool()
        ),
        (Some("owed"), Some("1970-01-01T00:00:00Z"), Some(true))
    );
    assert!(s.quiet.said(&lines));
    s.record_shown(t.path(), 1e9).unwrap();
    assert_eq!(log().len(), 1);
}

// `s` epoch seconds as a log line's `utc`.
fn utc(s: f64) -> String {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a test's clock, positive"
    )]
    let (y, mo, d, h, mi, s) = l7r_base::log::civil(s as u64);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

// RED FIRST (468 T145): develop idle overnight because nothing was handed in, then a hand-in minutes ago - the stall counts from the
// oldest waiting work's arrival, not develop's last move, so it is quiet until that work has waited the ceiling; then it stands,
// its minutes and its ceiling counted from the arrival, and its key carries that arrival.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn a_hand_in_that_arrived_minutes_ago_does_not_stand_as_develop_s_long_idle() {
    let t = TempDir::new("heartbeat-arrival");
    let (develop, at) = repo(&t, 0);
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "T143"]);
    let tip = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/l7r/done/468-T143", &tip]);
    // develop moved at `at`; T143 handed in 737 minutes later, five minutes before `now`
    let arrived = at + 737.0 * 60.0;
    let done = json!({"event": "done", "handed_in": true, "detail": "468 T143", "commit": tip, "utc": utc(arrived)});
    std::fs::write(
        t.path().join(l7r_base::names::POOL_LOG),
        done.to_string() + "\n",
    )
    .unwrap();
    lane(t.path(), &[json!({"event": "start"})]);
    assert_eq!(stall(t.path(), at + 742.0 * 60.0, 3600.0), None);
    // the hand-in has waited 65 minutes: it stands, counted from its arrival
    let s = stall(t.path(), arrived + 65.0 * 60.0, 3600.0).unwrap();
    assert_eq!(
        (s.quiet.develop.as_str(), s.quiet.period),
        (develop.as_str(), 1)
    );
    let line = s.line();
    assert!(line.contains("has waited 65 minutes"), "{line}");
    assert_eq!(s.fields()["since"].as_f64(), Some(arrived));
}

// 468 T145: a batch forming - open and carrying, opened within the ceiling - wakes no one, though the work it gathers is older; a
// batch carrying past the ceiling is stuck, and stands.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn a_batch_forming_wakes_no_one() {
    let t = TempDir::new("heartbeat-forming");
    let (_develop, at) = repo(&t, 1);
    let opened = at + 3.0 * 3600.0;
    let batch =
        json!({"event": "batch", "batch": "lane-150", "changes": ["abcdef1"], "utc": utc(opened)});
    lane(t.path(), &[batch]);
    assert_eq!(stall(t.path(), opened + 600.0, 3600.0), None);
    let s = stall(t.path(), opened + 3700.0, 3600.0).unwrap();
    assert_eq!(s.waits_on[0], "batch lane-150 carrying");
}

// RED FIRST (477 T249): the Stop's ancestry questions - which waiting hand-ins `origin/main` and `develop` (477 T744) already hold -
// cost the same git spawns for 20 hand-ins as for 3, where they cost one `merge-base --is-ancestor` each, twice a Stop (576 spawns,
// 20.9 s of a 44 s pool-idle Stop on 2026-12-09); every hand-in but the tip is on both, and the tip alone is named waiting by both
// readers.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn the_ancestry_of_many_waiting_hand_ins_costs_what_a_few_cost() {
    let spawns = |k: usize| {
        let t = TempDir::new("heartbeat-ancestry");
        git(t.path(), &["init", "-q"]);
        let mut log = String::new();
        let mut shas = Vec::new();
        for n in 0..k {
            git(
                t.path(),
                &["commit", "-q", "--allow-empty", "-m", &format!("c{n}")],
            );
            let sha = git(t.path(), &["rev-parse", "HEAD"]);
            git(
                t.path(),
                &["update-ref", &format!("refs/l7r/done/477-T{n}"), &sha],
            );
            log += &(json!({"event": "done", "handed_in": true, "detail": format!("477 T{n}"), "commit": sha, "utc": "2026-11-28T01:00:00Z"})
                .to_string()
                + "\n");
            shas.push(sha);
        }
        git(
            t.path(),
            &["update-ref", "refs/remotes/origin/main", &shas[k - 2]],
        );
        git(
            t.path(),
            &["update-ref", "refs/heads/develop", &shas[k - 2]],
        );
        std::fs::write(t.path().join(l7r_base::names::POOL_LOG), log).unwrap();
        let tip = &shas[k - 1];
        let before = l7r_base::spawn::SPAWNED.with(std::cell::Cell::get);
        let held = crate::lane_wake::holds_at(t.path(), true);
        let r = crate::lane_wake::Reading::new(t.path().to_path_buf());
        let s = super::stall_in(&r, 1e12, 3600.0).unwrap();
        let after = l7r_base::spawn::SPAWNED.with(std::cell::Cell::get);
        assert_eq!(
            held,
            Some(format!("hand-in 477 T{} ({}) waiting", k - 1, &tip[..10]))
        );
        assert_eq!(
            s.waits_on[0],
            format!("1 hand-in(s) waiting (477 T{} ({}))", k - 1, &tip[..10])
        );
        after - before
    };
    assert_eq!(spawns(20), spawns(3));
}

// GUARD_EDIT_OK: feature 477 T515 - the stall line naming a silent builder, its case
// RED FIRST (477 T515): on 2026-12-14 lane-469 owed its fix-up 320 minutes, its builder hung since ~04:10Z on a DNS outage, and
// the stall line named the batch alone. A stall whose open batch's fix-up builder lives with its transcript unwritten past the
// bound names that builder, its tree, pid and silent minutes.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn a_stall_names_the_runner_s_builder_whose_transcript_stands_silent() {
    use std::os::unix::process::CommandExt as _;
    let t = TempDir::new("heartbeat-silent");
    let (_develop, at) = repo(&t, 0);
    let mut child = Command::new("sh")
        .args(["-c", "sleep 300 & wait"])
        .env(super::super::agent::ENV, "lane-469")
        .stdin(std::process::Stdio::null())
        .process_group(0)
        .spawn()
        .unwrap();
    let pid = child.id();
    let proc = Path::new("/proc");
    // up to 5 s, a look every 5 ms (`poll::until`, 477 T679: every line covered whether the child stood alive at once or not)
    let ms = std::time::Duration::from_millis;
    let _ = l7r_base::poll::until(ms(5_000), ms(5), || {
        super::super::agent::lives(proc, u64::from(pid), "lane-469")
    });
    let home = t.path().join("home");
    l7r_base::env::set("HOME", &home);
    let started = utc(at);
    let batch = json!({"event": "batch", "batch": "lane-469", "changes": ["abcdef1"]});
    let fixup = json!({"event": "fixup", "batch": "lane-469", "repair": "r515"});
    let owed = json!({"utc": started, "event": "owed", "batch": "lane-469", "repair": "r515", "line": "x", "moved": true, "pid": pid, "agent_log": "/a/2.log", "builder": "/diagram/.worktrees/b4"});
    lane(t.path(), &[batch, fixup, owed]);
    let s = stall(t.path(), at + 19_200.0, 3600.0).unwrap();
    l7r_base::env::unset("HOME");
    // the test's own child's group, its pid above 1
    l7r_base::signal::send(
        l7r_base::signal::Target::Group(pid),
        l7r_base::signal::SIGKILL,
    );
    let _ = child.wait();
    let named = "the runner's builder for the fix-up of lane-469 (repair r515) in /diagram/.worktrees/b4 (pid";
    let line = s.line();
    assert!(line.contains(named), "{line}");
    let minutes = "has written no transcript for 320 minutes";
    assert!(line.contains(minutes), "{line}");
}

// GUARD_EDIT_OK: feature 477 T744 - the heartbeat measures develop and promotion, its cases
mod develop;

// RED FIRST (489 T08): validation switched off, a batch left open is parked - no stall however long it stands - while the
// promotion's own work (staging ahead of develop) still stands, the switch named beside it.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn validation_off_parks_an_open_batch_and_names_the_switch_beside_the_promotion_s_work() {
    let t = TempDir::new("heartbeat-validation");
    let (_develop, at) = repo(&t, 0);
    // the switch's home is the common directory's parent here: the repository itself
    let common = t.path().join(".git");
    let batch = json!({"event": "batch", "batch": "lane-569", "changes": ["abcdef1"]});
    lane(&common, &[batch]);
    assert!(stall(&common, at + 7200.0, 3600.0).is_some());
    std::fs::create_dir_all(t.path().join("docs/settings")).unwrap();
    let record = json!({"validation": {"state": "off", "why": "the GM: main can wait", "who": "E", "utc": utc(at)}});
    std::fs::write(t.path().join(crate::switches::FILE), record.to_string()).unwrap();
    assert_eq!(stall(&common, at + 7200.0, 3600.0), None);
    // staging ahead of develop is the promotion's, which goes on: it stands, the switch said beside it
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "f"]);
    let tip = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/heads/staging", &tip]);
    let s = stall(&common, at + 7200.0, 3600.0).unwrap();
    assert_eq!(s.waits_on[0], "staging 1 commit(s) ahead of develop");
    assert_eq!(
        s.waits_on.last().unwrap(),
        "validation is OFF by the switch (120 min, by E: the GM: main can wait)"
    );
}

// 497 T01, the times of 2026-12-19: validation's batch lane-611 opened at 14:10:45Z over a snapshot promotion had already taken -
// its every change on `develop` - and the correctness tier last moved `develop` at 16:05:09Z; 494 T83 was handed in at 16:16Z. At
// 16:16Z and 16:22Z the heartbeat said 121 and 127 minutes, naming the batch. The batch is no work, and the clock starts at the
// later of the hand-in and develop's last move: quiet at 16:22Z, standing an hour after the hand-in, naming the hand-in alone.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn a_batch_develop_holds_is_no_work_and_the_clock_starts_no_earlier_than_develop_s_last_move() {
    let t = TempDir::new("heartbeat-611");
    let (develop, _) = repo(&t, 0);
    let day = l7r_base::iso::epoch("2026-12-19T00:00:00Z");
    let at = |h: f64, m: f64, s: f64| day + h * 3600.0 + m * 60.0 + s;
    let opened = at(14.0, 10.0, 45.0);
    let batch = json!({"event": "batch", "batch": "lane-611", "mode": "snapshot", "changes": [develop], "utc": utc(opened)});
    let fixup = json!({"event": "fixup", "batch": "lane-611", "repair": "r644"});
    let moved = at(16.0, 5.0, 9.0);
    let promoted =
        json!({"event": "moved", "tier": "check", "id": "check-3285", "utc": utc(moved)});
    // a lane tier's `moved` line is no move of develop
    let other = json!({"event": "moved", "tier": "land", "utc": utc(at(16.0, 15.0, 0.0))});
    lane(t.path(), &[batch, fixup, promoted, other]);
    // the batch alone, its work on develop: no stall however long it stands
    assert_eq!(stall(t.path(), at(16.0, 22.0, 0.0), 3600.0), None);
    assert_eq!(stall(t.path(), at(20.0, 0.0, 0.0), 3600.0), None);
    // 494 T83 handed in at 16:16Z, on staging, not on develop
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "T83"]);
    let tip = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/heads/staging", &tip]);
    git(t.path(), &["update-ref", "refs/l7r/done/494-T83", &tip]);
    let handed = at(16.0, 16.0, 0.0);
    let done = json!({"event": "done", "handed_in": true, "detail": "494 T83", "commit": tip, "utc": utc(handed)});
    std::fs::write(
        t.path().join(l7r_base::names::POOL_LOG),
        done.to_string() + "\n",
    )
    .unwrap();
    assert_eq!(stall(t.path(), at(16.0, 22.0, 0.0), 3600.0), None);
    // an hour on: counted from the hand-in, the later of it and develop's last move
    let s = stall(t.path(), handed + 3600.0 + 60.0, 3600.0).unwrap();
    assert!((s.quiet.since - handed.max(moved)).abs() < f64::EPSILON);
    let line = s.line();
    assert!(line.contains("has waited 61 minutes"), "{line}");
    assert!(!line.contains("lane-611"), "{line}");
    assert!(line.contains("494 T83"), "{line}");
}

// 497 T01: a batch listing a change `develop` lacks still stands, its clock no earlier than develop's last move.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn a_batch_with_work_develop_lacks_counts_from_develop_s_last_move() {
    let t = TempDir::new("heartbeat-move");
    let (develop, at) = repo(&t, 0);
    let batch = json!({"event": "batch", "batch": "lane-7", "changes": [develop, "abcdef1"], "utc": utc(at)});
    let moved = json!({"event": "moved", "tier": "check", "utc": utc(at + 3000.0)});
    lane(t.path(), &[batch, moved]);
    assert_eq!(stall(t.path(), at + 3700.0, 3600.0), None);
    let s = stall(t.path(), at + 6700.0, 3600.0).unwrap();
    assert!((s.quiet.since - (at + 3000.0)).abs() < f64::EPSILON);
    assert_eq!(s.waits_on[0], "batch lane-7 carrying");
}

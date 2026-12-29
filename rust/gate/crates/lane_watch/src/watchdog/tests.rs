// The coordinator's watchdog wakes the session only where a condition holds and the session has been inactive for its bound:
// never on every check, and never over work it has begun. The lane's owed lines are the exception and wake it at once. Each wake
// and stop is recorded, the session's stop with a reason ends it, and a clone has one.

use std::cell::Cell;
use std::path::Path;

use crate::real::described;
use karo_gate_task_tree::told;
use serde_json::{json, Value};

use super::{lines, report_cli, state, stop, take, watch, Finding, Watch, RESTART};
use karo_lane::lane_log::promotion::UNNAMED;

// `make watchdog` over a clone whose status line shows nothing.
fn cli(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> karo_gate_core::Reply {
    let shown = |_: &Path| super::line::Shown::default();
    super::cli(common, env, &|what| {
        super::apart::answer(common, env, &shown, what)
    })
}

fn finding(kind: &'static str) -> Finding {
    Finding {
        kind,
        line: format!("watchdog: {kind} holds"),
        evidence: json!({}),
    }
}

fn lane(common: &Path) {
    std::fs::create_dir_all(karo_text::names::lane_dir(common)).unwrap();
}

// Checks 1 and 2 find nothing, check 3 finds a pick with the session at work (written 10 s ago), check 4 finds it with the session
// quiet 90 s: only check 4 wakes, its line recorded with the idle seconds.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn it_wakes_only_where_a_condition_holds_and_the_session_is_inactive() {
    let t = told::dir("lane-watchdog-wake");
    let common = t.path();
    lane(common);
    let clock = Cell::new(1_000.0);
    let checks = Cell::new(0);
    let now = || clock.get();
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        checks.set(checks.get() + 1);
    };
    let find = || match checks.get() {
        1 | 2 => Vec::new(),
        _ => vec![finding("pick")],
    };
    let active = || {
        Some(if checks.get() == 3 {
            clock.get() - 10.0
        } else {
            clock.get() - 90.0
        })
    };
    let w = Watch {
        common,
        poll_s: 60.0,
        every_s: 60.0,
        idle_s: 60.0,
        now: &now,
        sleep: &sleep,
        find: &find,
        active: &active,
        lane: &|| Ok(None),
        heal: &Vec::new,
        desk: &|_, f| Ok(f),
        outrun: &|| false,
        unattended: false,
    };
    let said = watch(&w).unwrap();
    assert_eq!(checks.get(), 4);
    assert_eq!(said, ["watchdog: pick holds", RESTART]);
    let log = lines(common);
    assert_eq!(log.len(), 2, "{log:?}");
    assert_eq!(log[0]["event"], "start");
    assert_eq!(log[1]["event"], "wake");
    assert_eq!(log[1]["idle_s"], 90.0);
    assert_eq!(log[1]["found"][0]["kind"], "pick");
    // a session whose activity cannot be read is woken at the first finding, its idle seconds unknown
    let unknown = || None;
    let first = Watch {
        active: &unknown,
        ..w
    };
    assert_eq!(watch(&first).unwrap().len(), 2);
    assert_eq!(lines(common)[3]["idle_s"], Value::Null);
    // a standstill of develop is said to a session at work, and of what is found with it nothing else
    // Asserts COORDINATOR_KEPT_AWAKE.standstill_owned.
    let both = || vec![finding("pick"), finding(super::progress::DEVELOP)];
    let busy = Watch {
        find: &both,
        active: &|| Some(clock.get()),
        ..first
    };
    assert_eq!(
        watch(&busy).unwrap(),
        ["watchdog: develop-unmoved holds", RESTART]
    );
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_stop_recorded_since_its_start_ends_it_and_a_stop_needs_a_reason() {
    let t = told::dir("lane-watchdog-stop");
    let common = t.path();
    lane(common);
    // an earlier stop does not end a later watch
    assert_eq!(
        stop(common, Some("the GM's stop"), (None, None), 10.0).code,
        0
    );
    let clock = Cell::new(100.0);
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        // the session's stop, said during the first wait
        let _ = stop(common, Some("waiting on the GM"), (None, None), clock.get());
    };
    let w = Watch {
        common,
        poll_s: 60.0,
        every_s: 60.0,
        idle_s: 60.0,
        now: &|| clock.get(),
        sleep: &sleep,
        // the stop said in the first wait ends the watch before it asks either
        find: &Vec::new,
        active: &Option::default,
        lane: &|| Ok(None),
        heal: &Vec::new,
        desk: &|_, f| Ok(f),
        outrun: &|| false,
        unattended: false,
    };
    assert_eq!(
        watch(&w).unwrap(),
        ["watchdog: stopped (waiting on the GM)"]
    );
    // the watch ended before it stepped the wait, which says nothing here
    assert!((w.lane)().unwrap().is_none());
    let bare = stop(common, Some("idle"), (None, None), 1.0);
    assert_eq!(bare.code, 2);
    assert!(bare.stderr.contains("REASON="), "{}", bare.stderr);
    assert_eq!(stop(common, None, (None, None), 1.0).code, 2);
    let said = stop(common, Some("nothing owed now"), (None, None), 1.0);
    assert!(
        said.stdout.contains("stop recorded (nothing owed now)"),
        "{}",
        said.stdout
    );
    // the last line says that it stays off, till when the guard is quiet (10 minutes where none are named), and the restart
    let last = said.stdout.lines().last().unwrap_or_default();
    let quiet =
        "Its guard is quiet till 1970-01-01T00:10:01Z (10 min), then wakes you every 10 min";
    assert!(last.contains("IT STAYS OFF until you run `make watchdog`"));
    assert!(last.contains(quiet), "{last}");
    assert!(last.contains("make watchdog-restart"), "{last}");
    // minutes named, blank, none, or past the most
    let named = |m: &str| stop(common, Some("nothing owed now"), (Some(m), None), 1.0);
    assert_eq!((named(" 120 ").code, named("").code), (0, 0));
    let until: Vec<_> = lines(common)
        .iter()
        .rev()
        .take(2)
        .map(|l| l["until"].clone())
        .collect();
    assert_eq!(until, [json!(601.0), json!(7201.0)]);
    for m in ["0", "-5", "121", "soon", "NaN"] {
        let refused = named(m);
        assert_eq!(refused.code, 2, "{m}");
        assert!(refused.stderr.contains("from 1 to 120"));
    }
    // a log that cannot be written is the error, exit 1
    let gone = t.path().join("none");
    assert_eq!(
        stop(&gone, Some("nothing owed now"), (None, None), 1.0).code,
        1
    );
    // a log that opens but takes no write (a full disk) is the error too
    let full = t.path().join("full");
    lane(&full);
    std::os::unix::fs::symlink("/dev/full", state::log_path(&full)).unwrap();
    let said = stop(&full, Some("nothing owed now"), (None, None), 1.0);
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains("watchdog: "), "{}", said.stderr);
    let w = Watch { common: &gone, ..w };
    assert!(watch(&w).is_err());
}

// Would catch the GM's words lost on the way to the guard, and a stop on them made while the scheduler runs.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn a_stop_keeps_the_gm_s_words_only_while_the_scheduler_is_off() {
    let t = told::dir("lane-watchdog-stop-gm");
    let common = &t.path().join("common");
    lane(common);
    // the GM's words are kept and said, blank ones are none, and with the scheduler on they are refused
    let gm = |w: &str| stop(common, Some("the scheduler is off"), (None, Some(w)), 1.0);
    assert!(gm(" off till Monday ")
        .stdout
        .contains("(10 min) and, on the GM's word, for as long after as the scheduler is off"));
    assert_eq!(lines(common).last().unwrap()["gm"], "off till Monday");
    assert!(!gm(" ").stdout.contains("on the GM's word"));
    let clone = karo_lane_facts::knobs::clone_of(common);
    let by = karo_lane::tiers::By {
        why: "the GM said so",
        who: "E",
        utc: "2026-12-28T20:00:00Z",
    };
    karo_lane::tiers::set(&clone, karo_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    let on = gm("off till Monday");
    assert_eq!(on.code, 2);
    assert!(on.stderr.contains("it is on"), "{}", on.stderr);
}

// Would catch a filing that wakes the session, one held back while the session works, one not left at all, a finding with something to answer
// swallowed beside it, and a filing marked as left that could not be written.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_finding_to_file_goes_to_the_runner_and_wakes_nobody() {
    let t = told::dir("lane-watchdog-filing");
    let common = t.path();
    lane(common);
    let one = |key: &str| karo_lane_facts::watch_filing::Filing {
        key: key.to_owned(),
        ..Default::default()
    };
    let to_file = Finding {
        evidence: super::filing::with(json!({"to": 5}), &[one("a"), one("b")]),
        ..finding("needless-tool-build")
    };
    // the lane's directory holds a file where the filings go: nothing is left and nothing marked, and it is found again
    let folder = karo_text::names::lane_dir(common).join("to-file");
    std::fs::write(&folder, "").unwrap();
    let clock = Cell::new(0.0);
    let checks = Cell::new(0);
    let found = || {
        checks.set(checks.get() + 1);
        match checks.get() {
            1 => vec![to_file.clone()],
            2 => {
                assert_eq!(lines(common).len(), 1);
                std::fs::remove_file(&folder).unwrap();
                vec![to_file.clone()]
            }
            3 => Vec::new(),
            _ => vec![to_file.clone(), finding("pick")],
        }
    };
    let w = Watch {
        common,
        poll_s: 60.0,
        every_s: 60.0,
        idle_s: 60.0,
        now: &|| clock.get(),
        sleep: &|s| clock.set(clock.get() + s),
        find: &found,
        // at work at the first three checks
        active: &|| Some(if checks.get() < 4 { clock.get() } else { 0.0 }),
        lane: &|| Ok(None),
        heal: &Vec::new,
        desk: &|_, f| Ok(f),
        outrun: &|| false,
        unattended: false,
    };
    assert_eq!(watch(&w).unwrap(), ["watchdog: pick holds", RESTART]);
    let log = lines(common);
    let events: Vec<_> = log.iter().map(|l| l["event"].as_str().unwrap()).collect();
    assert_eq!(events, ["start", "filing", "filing", "wake"]);
    assert_eq!(log[1]["found"][0]["evidence"], json!({"to": 5, "file": 2}));
    assert_eq!(log[3]["found"].as_array().unwrap().len(), 1);
    let left = karo_lane_facts::watch_filing::waiting(common);
    assert_eq!(left, [one("a"), one("b")]);
}

// The command: a knob that is no number refused, a second watchdog refused while one holds the lock, a lock that cannot be made the
// error; and a whole run over an owed item due wakes at once with no transcript read (`LANE_WATCHDOG_S=0`).
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_command_refuses_a_second_and_wakes_over_a_due_owed_item() {
    let t = told::dir("lane-watchdog-cli");
    t.real_locks();
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(&common).unwrap();
    let bad = |n: &str| (n == "LANE_WATCHDOG_S").then(|| "soon".to_owned());
    assert_eq!(cli(&common, &bad).code, 2);
    assert_eq!(report_cli(&common, &bad, 0.0).code, 2);
    let bad_orphan = |n: &str| (n == super::orphan::ORPHAN_KNOB).then(|| "late".to_owned());
    assert_eq!(cli(&common, &bad_orphan).code, 2);
    let bad_slow = |n: &str| (n == super::progress::SLOW_KNOB).then(|| "thrice".to_owned());
    assert_eq!(cli(&common, &bad_slow).code, 2);
    let bad_line = |n: &str| (n == super::line::LINE_KNOB).then(|| "long".to_owned());
    assert_eq!(cli(&common, &bad_line).code, 2);
    let bad_priority = |n: &str| (n == super::line::PRIORITY_KNOB).then(|| "long".to_owned());
    assert_eq!(cli(&common, &bad_priority).code, 2);
    let bad_behind = |n: &str| (n == super::stray::BEHIND_KNOB).then(|| "far".to_owned());
    assert_eq!(cli(&common, &bad_behind).code, 2);
    let bad_hook = |n: &str| (n == super::hooks::SLOW_KNOB).then(|| "long".to_owned());
    assert_eq!(cli(&common, &bad_hook).code, 2);
    let row = json!({"utc": "2026-12-01T00:00:00Z", "note": "brief T5", "when": "2026-12-01", "state": "open"});
    std::fs::write(common.join(karo_lane::owed_due::FILE), format!("{row}\n")).unwrap();
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" => Some("0".to_owned()),
        "HOME" => Some(t.path().display().to_string()),
        _ => None,
    };
    let lock = karo_text::names::lane_dir(&common).join(karo_lane::lane_wake::WATCHDOG_LOCK);
    let held = karo_os::tool::flock_within(&lock, 5.0).unwrap().unwrap();
    let second = cli(&common, &env);
    assert_eq!(second.code, 2);
    assert!(second.stderr.contains("already runs"), "{}", second.stderr);
    // let go by `flock -u` and not by the drop alone: a child that another test's thread forked before its exec keeps a copy of
    // the descriptor, and the zero-wait take below would read the lock as held
    assert!(karo_os::tool::flock(&held, "-u"));
    drop(held);
    let _host = described::host(|_| {});
    let woke = cli(&common, &env);
    assert_eq!(woke.code, 0, "{}", woke.stderr);
    assert!(
        woke.stdout.contains("owed item due - #1 brief T5"),
        "{}",
        woke.stdout
    );
    assert!(
        woke.stdout.contains("owed item(s) #1 stand open"),
        "{}",
        woke.stdout
    );
    let report = report_cli(&common, &|_| None, 1e12);
    assert!(
        report.stdout.contains("1 wake(s) judged, 0 correct"),
        "{}",
        report.stdout
    );
    // the lane's directory a file: no lock can be made
    let t2 = told::dir("lane-watchdog-cli-nolock");
    std::fs::write(t2.path().join(karo_text::names::LANE_DIR), "").unwrap();
    assert_eq!(cli(t2.path(), &|_| None).code, 1);
}

// A commit on `develop` at `at` (epoch seconds) writing `text` to `file` of a feature in the repository at `repo`.
fn tasks_commit(repo: &Path, at: f64, file: &str, text: &str) {
    let file = repo.join("specs/open/features/477-x").join(file);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, text).unwrap();
    let date = format!("@{at:.0} +0000");
    for args in [
        &["add", "-A", "specs"][..],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "-m",
            "tasks",
        ],
        &["update-ref", "refs/heads/develop", "HEAD"],
    ] {
        let mut git = std::process::Command::new("git");
        git.arg("-C").arg(repo).args(args);
        git.env("GIT_COMMITTER_DATE", &date)
            .env("GIT_AUTHOR_DATE", &date);
        let done = karo_gate_core::spawn::output(&mut git).unwrap();
        assert!(done.status.success(), "git {args:?}");
    }
}

// The report: a wake is correct where an owed item closed, a builder was briefed, a task was filed (a commit on `develop` or
// `staging` adding an open box to a `tasks.md`) or its owed dispatch was made inside the window; a wake with none of these - a tick
// alone is none - is not, and one whose window has not passed is pending.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_report_judges_each_wake_by_what_the_session_did_in_its_window() {
    let t = told::dir("lane-watchdog-judge");
    let repo = t.path();
    karo_gate_core::ci::fixtures::git(repo, &["init", "-q"]);
    let common = &repo.join(".git");
    lane(common);
    let events = t.path().join("events");
    std::fs::create_dir_all(&events).unwrap();
    // 2026-12-12T00:00:00Z and the hours after it
    let base = 1_797_033_600.0;
    let wake = |h: f64, kind: &str, evidence: Value| json!({"event": "wake", "t": base + h * 3600.0, "found": [{"kind": kind, "evidence": evidence}]});
    let log = [
        wake(0.0, "owed-due", json!({"owed": [1]})),
        wake(1.0, "pick", json!({"picks": ["477 T5"]})),
        wake(
            2.0,
            "dispatch",
            json!({"bundle": "/c/.git/karo-lane/reviews/9.md"}),
        ),
        wake(3.0, "pick", json!({})),
        wake(4.0, "stall", json!({})),
        wake(5.0, "stall", json!({})),
        wake(1000.0, "stall", json!({})),
        json!({"event": "stop", "reason": "nothing owed"}),
    ];
    let text: String = log.iter().map(|l| l.to_string() + "\n").collect();
    std::fs::write(karo_text::names::lane_dir(common).join(state::LOG), text).unwrap();
    let owed = json!({"note": "x", "state": "done", "done": "2026-12-12T00:05:00Z"});
    std::fs::write(common.join(karo_lane::owed_due::FILE), format!("{owed}\n")).unwrap();
    let brief = json!({"utc": "2026-12-12T01:03:00Z", "event": "brief", "detail": "477 T5"});
    std::fs::write(
        common.join(karo_text::names::POOL_LOG),
        format!("{brief}\n"),
    )
    .unwrap();
    let launch = json!({"t": "2026-12-12T02:01:00.000Z", "ev": "PostToolUse", "tool": "Agent", "bundle": "/c/.git/karo-lane/reviews/9.md"});
    std::fs::write(events.join("477.jsonl"), format!("{launch}\n")).unwrap();
    // a filing 2 min after the 4th hour's wake, as a standalone task's file; a tick 2 min after the 5th's
    let own = "---\nid: S9\ntitle: a find\ntype: Lane\n---\n";
    let at = |hour: f64| base + hour * 3600.0 + 120.0;
    tasks_commit(repo, at(4.0), "../../standalone-tasks/S9.md", own);
    tasks_commit(repo, at(5.0), "tasks.md", "- [X] T9 a find\n");
    let said = super::judge::report(common, &events, 600.0, (0.0, base + 10.0 * 3600.0));
    assert_eq!(
        said[0],
        "watchdog: 6 wake(s) judged, 4 correct (67%); 1 pending (inside the 600 s window); 1 stop(s) recorded; 0 tree(s) freed by the watch itself"
    );
    let (pick, dispatch, stall) = (
        "  pick: 1 of 2 correct".to_owned(),
        "  dispatch: 1 of 1 correct".to_owned(),
        "  stall: 1 of 2 correct".to_owned(),
    );
    let all = [pick, dispatch, stall].iter().all(|k| said.contains(k));
    assert!(all, "{said:?}");
    let rate = "watchdog: UNACTED 0.40 ± 0.20 wake(s) an hour acted on by nobody, 4 in 10.0 hours";
    assert!(said.iter().any(|l| l == rate), "{said:?}");
    // (a brief or a filing is not the session's own act: the runner makes them at all hours)
    // from a time on: the wakes of the 4th and the 5th hour alone
    let later = (base + 4.0 * 3600.0, base + 6.0 * 3600.0);
    let said = super::judge::report(common, &events, 600.0, later);
    let two = said[0].starts_with("watchdog: 2 wake(s) judged, 1 correct");
    assert!(two, "{said:?}");
    let rate = "watchdog: UNACTED 1.00 ± 0.71 wake(s) an hour acted on by nobody, 2 in 2.0 hours";
    assert!(said.iter().any(|l| l == rate), "{said:?}");
    let since =
        |s: &'static str| report_cli(common, &move |k| (k == "SINCE").then(|| s.to_owned()), base);
    assert_eq!(since("yesterday").code, 2);
    assert_eq!(since("2026-12-12T00:00:00Z").code, 0);
    // no wakes: none judged
    let empty = told::dir("lane-watchdog-judge-none");
    let none = super::judge::report(empty.path(), &events, 600.0, (0.0, base));
    let flags = "watchdog: slow runs: 0 flag(s), 0 with no answer; 0 marked right, 0 false alarm(s), 0 not marked; 0 miss(es)";
    assert!(none.iter().any(|l| l == flags), "{none:?}");
    let zero = none[0].starts_with("watchdog: 0 wake(s) judged, 0 correct (0%)");
    assert!(zero, "{none:?}");
}

// The report names each runner restart and give-up that the lane's log holds since the watch's last start, a supervisor's or the
// tier's revive, with the runner, the pid that died and why. One before the start is not named, and with none since it the report
// says so. With no start recorded there is no line.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_report_names_the_runner_restarts_since_the_watch_s_start() {
    let t = told::dir("lane-watchdog-restarts");
    let common = t.path();
    lane(common);
    let at = |s: &str| {
        let t = karo_os::iso::parse(s).unwrap();
        json!({"utc": s, "t": t, "event": "start"})
    };
    let write = |file: &str, lines: &[Value]| {
        let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
        std::fs::write(karo_text::names::lane_dir(common).join(file), text).unwrap();
    };
    let restart = |utc: &str, sup: &str, died: u32, why: &str| json!({"utc": utc, "event": "restart", "supervisor": sup, "died": died, "why": why, "n": 1, "outcome": "restarted"});
    let log = [
        restart("2026-12-17T09:00:00Z", "lane", 11, "before the watch"),
        restart(
            "2026-12-17T10:05:00Z",
            "lane",
            42,
            "it was killed (no stop line), with work waiting (batch lane-9 open)",
        ),
        json!({"utc": "2026-12-17T10:06:00Z", "event": "restart", "tier": "check", "killed": 77, "outcome": "restarted"}),
        json!({"utc": "2026-12-17T10:06:30Z", "event": "restart", "tier": "check", "killed": 77, "outcome": "held"}),
        json!({"utc": "2026-12-17T10:07:00Z", "event": "gave-up", "tier": "check", "supervisor": "check", "died": 78, "why": "it stopped on error: x, with work waiting (2 change(s))"}),
    ];
    write(karo_text::names::LANE_LOG, &log);
    let said = |now| super::judge::report(common, common, 600.0, (0.0, now));
    // no start recorded: no line
    let now = karo_os::iso::parse("2026-12-17T11:00:00Z").unwrap();
    let none = said(now);
    assert!(!none.iter().any(|l| l.contains("restart")), "{none:?}");
    write(
        state::LOG,
        &[at("2026-12-17T08:00:00Z"), at("2026-12-17T10:00:00Z")],
    );
    let lines = said(now);
    let restarts: Vec<&String> = lines.iter().filter(|l| l.contains("restart")).collect();
    assert_eq!(
        restarts,
        [
            "watchdog: 4 runner restart line(s) since the watch's start at 2026-12-17T10:00:00Z - make lane shows the lane",
            "  2026-12-17T10:05:00Z the lane's runner restarted (pid 42 died): it was killed (no stop line), with work waiting (batch lane-9 open)",
            "  2026-12-17T10:06:00Z the correctness tier's runner restarted (pid 77 died)",
            "  2026-12-17T10:06:30Z the correctness tier's runner restart held (pid 77 died)",
            "  2026-12-17T10:07:00Z the correctness tier's runner not restarted again, its supervisor gave up (pid 78 died): it stopped on error: x, with work waiting (2 change(s))",
        ]
    );
    // a later start: none since it
    write(state::LOG, &[at("2026-12-17T10:30:00Z")]);
    let later = said(now);
    let head = "watchdog: 0 runner restart line(s) since the watch's start at 2026-12-17T10:30:00Z";
    assert_eq!(later.last().map(String::as_str), Some(head));
}

// The lane's owed lines are a finding whose wake prints the lines that the take returns, and the mark moves as the wait moves it.
// Where another reader took them first, the take is empty and wakes nothing, and the watch goes on.
//
// The wait's step runs every `poll_s`, between the checks every `every_s`. Its lines wake the watch at once, whether the session
// is at work or not, recorded as a wake of kind `lane-owed`, and a step that errs is the watch's error.
//
// The lines open with `lane:`, so a session that reads only the wake's `watchdog: ` lines would miss them; the wake therefore
// heads them with a `watchdog: ` line that names them.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_wait_s_step_wakes_it_at_once_between_its_checks() {
    let t = told::dir("lane-watchdog-lane");
    let common = t.path();
    lane(common);
    let clock = Cell::new(1_000.0);
    let steps = Cell::new(0);
    let finds = Cell::new(0);
    let sleep = |s: f64| clock.set(clock.get() + s);
    let find = || {
        finds.set(finds.get() + 1);
        vec![finding("pick")]
    };
    let step = || {
        steps.set(steps.get() + 1);
        Ok((steps.get() == 3)
            .then(|| vec!["lane: r4 filed".to_owned(), "lane: r5 filed".to_owned()]))
    };
    // the session at work: the pick is never said, the step's lines are
    let w = Watch {
        common,
        poll_s: 5.0,
        every_s: 10.0,
        idle_s: 60.0,
        now: &|| clock.get(),
        sleep: &sleep,
        find: &find,
        active: &|| Some(clock.get()),
        lane: &step,
        heal: &Vec::new,
        desk: &|_, f| Ok(f),
        outrun: &|| false,
        unattended: false,
    };
    let said = watch(&w).unwrap();
    assert_eq!(
        said,
        [
            "watchdog: woke on the lane's owed line(s) - the 2 below, each opening \"lane:\" or \"owed:\"",
            "lane: r4 filed",
            "lane: r5 filed",
            RESTART
        ]
    );
    // a read of its `watchdog: ` lines alone names the finding, never the restart alone
    let heads: Vec<&String> = said
        .iter()
        .filter(|l| l.starts_with("watchdog: "))
        .collect();
    assert!(heads.len() == 2 && heads[0] != RESTART, "{heads:?}");
    // steps at 5, 10 and 15 s; the check at 10 s alone
    assert_eq!((steps.get(), finds.get()), (3, 1));
    let wake = lines(common).pop().unwrap();
    assert_eq!(wake["found"][0]["kind"], super::find::LANE);
    assert_eq!(wake["found"][0]["evidence"]["lines"], 2);
    assert_eq!(wake["idle_s"], 0.0);
    let erring = || Err("lane: the log cannot be written".to_owned());
    let w = Watch { lane: &erring, ..w };
    assert_eq!(watch(&w).unwrap_err(), "lane: the log cannot be written");
}

// The command's live lane reader and take: a stall the lane owes past the mark, the wait quiet (`run-dispatch=runner`, a run list
// standing) and nothing alive working it - `wake::quiet::alive` asked and false - so it wakes, its line taken and printed.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_command_wakes_over_a_stall_the_lane_owes_with_nothing_alive() {
    let t = karo_gate_task_tree::told::repo("lane-watchdog-stall");
    let common = t.path().join(".git");
    let by = karo_lane::tiers::By {
        why: "the watchdog's stall case",
        who: "test",
        utc: "2026-12-12T12:00:00Z",
    };
    karo_lane::tiers::set(t.path(), karo_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    let names = [("477 T1".to_owned(), None)];
    karo_lane::pool_hold::run::set(&common, &names, ("the GM's run", "u"), (false, 2, 10)).unwrap();
    let owed =
        json!({"why": karo_lane::lane_wake::heartbeat::WHY, "line": "lane: the heartbeat stalled"});
    crate::log::append(&common, "2026-11-28T03:00:00Z", "owed", &owed).unwrap();
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" => Some("0".to_owned()),
        "HOME" => Some(t.path().display().to_string()),
        _ => None,
    };
    let _host = described::host(|_| {});
    let woke = cli(&common, &env);
    assert_eq!(woke.code, 0, "{}", woke.stderr);
    assert!(
        woke.stdout.contains("lane: the heartbeat stalled"),
        "{}",
        woke.stdout
    );
}

// Each check frees the trees that mend themselves, a `release` line each, whether the session is idle or not, and the watch goes
// on, waking only at a finding.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_tree_freed_by_the_watch_is_recorded_and_the_watch_goes_on() {
    let t = told::dir("lane-watchdog-heal");
    let common = t.path();
    lane(common);
    let clock = Cell::new(1_000.0);
    let checks = Cell::new(0);
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        checks.set(checks.get() + 1);
    };
    let find = || match checks.get() {
        1 | 2 => Vec::new(),
        _ => vec![finding("pick")],
    };
    let heal = || match checks.get() {
        1 => vec![json!({"tree": "/w/b1", "holder": "477 T531", "code": 0})],
        2 => vec![json!("not an object")],
        _ => Vec::new(),
    };
    let w = Watch {
        common,
        poll_s: 60.0,
        every_s: 60.0,
        idle_s: 60.0,
        now: &|| clock.get(),
        sleep: &sleep,
        find: &find,
        active: &Option::default,
        lane: &|| Ok(None),
        heal: &heal,
        desk: &|_, f| Ok(f),
        outrun: &|| false,
        unattended: false,
    };
    assert_eq!(watch(&w).unwrap(), ["watchdog: pick holds", RESTART]);
    assert_eq!(checks.get(), 3);
    let log = lines(common);
    let events: Vec<&str> = log.iter().map(|l| l["event"].as_str().unwrap()).collect();
    assert_eq!(events, ["start", "release", "release", "wake"]);
    assert_eq!(log[1]["tree"], "/w/b1");
    assert_eq!(log[1]["holder"], "477 T531");
    assert_eq!(log[1]["t"], 1_060.0);
    let report = report_cli(common, &|_| None, 1e12);
    assert!(
        report
            .stdout
            .contains("2 tree(s) freed by the watch itself"),
        "{}",
        report.stdout
    );
}

// The release is `make builder-tree-release`'s own call, from the coordinator's tree; with no pool there, its refusal.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_release_is_builder_tree_release_s_own_call() {
    let t = told::dir("lane-watchdog-release");
    let held = karo_text::builder_pool::Tree {
        tree: t.path().join("b1"),
        feature: "477".to_owned(),
        tasks: vec!["T531".to_owned()],
        since: "2026-12-14T18:37:06Z".to_owned(),
    };
    let said = super::release(&t.path().join("repo/.git"), &held);
    assert_ne!(said.code, 0, "{said:?}");
    assert!(said.stderr.contains("builder-tree"), "{said:?}");
}

// A session has one wake-up: the watchdog runs `make lane-wait`'s own step, so what the wait writes and wakes on (here a dead
// runner over an open batch, its line written after the grace) wakes the watchdog, with no lane-wait running beside it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_command_says_what_the_wait_would_a_dead_runner_over_an_open_batch() {
    let t = told::dir("lane-watchdog-dead");
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(&common).unwrap();
    let at = "2026-11-28T03:00:00Z";
    crate::log::append(
        &common,
        at,
        "start",
        &json!({"pid": 7, "why": "make lane-start"}),
    )
    .unwrap();
    let batch = json!({"batch": "461-1", "changes": ["a1b2c3d4e5", "f6a7b8c9d0"]});
    crate::log::append(&common, at, "batch", &batch).unwrap();
    // an owed item due is a finding of its own, so a watch that never takes the wait's step still ends
    let row = json!({"utc": "2026-12-01T00:00:00Z", "note": "brief T5", "when": "2026-12-01", "state": "open"});
    std::fs::write(common.join(karo_lane::owed_due::FILE), format!("{row}\n")).unwrap();
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" | "LANE_WAIT_POLL_S" | "LANE_DEAD_GRACE_S" => Some("0".to_owned()),
        "HOME" => Some(t.path().display().to_string()),
        _ => None,
    };
    let _host = described::host(|_| {});
    let woke = cli(&common, &env);
    assert_eq!(woke.code, 0, "{}", woke.stderr);
    assert!(
        woke.stdout
            .contains("lane: the runner is not running and batch 461-1 is open"),
        "{}",
        woke.stdout
    );
    let logged = lines(&common).pop().unwrap();
    // no helper starts here, so the desk hands the line back; its own row before that one names the line's kind
    assert_eq!(logged["found"][0]["kind"], super::desk::EVENT, "{logged}");
    let laid = &lines(&common)[1];
    assert_eq!(laid["found"][0]["kind"], super::find::LANE, "{laid}");
}

// The command: a knob of the wait it steps (`LANE_DEAD_GRACE_S`) that is no number refused, exit 2, as its own knobs are.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_command_refuses_a_wait_knob_that_is_no_number() {
    let t = told::dir("lane-watchdog-wait-knob");
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(&common).unwrap();
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" => Some("0".to_owned()),
        "LANE_DEAD_GRACE_S" => Some("soon".to_owned()),
        _ => None,
    };
    let refused = cli(&common, &env);
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert!(
        refused.stderr.contains("LANE_DEAD_GRACE_S"),
        "{}",
        refused.stderr
    );
}

// A runner that stops on its own `owed` line (`"stopped": true`) writes a `stop` line whose `why` is that line, and the wait's
// step says it again as `lane: the runner stopped (error: <line>) - ...`. Where a watchdog's wake already said that line, the
// restatement wakes no one, and the watch goes on to the next line that does.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_runner_stop_restating_a_line_a_wake_said_wakes_no_one() {
    let t = told::dir("lane-watchdog-restated");
    let common = t.path();
    lane(common);
    let owed = "lane: batch lane-508 (develop's snapshot 787220af12): make land's first pass refused at attempt 1 - the runner stopped";
    super::record(
        common,
        &json!({"event": "wake", "found": [{"kind": super::find::LANE, "line": format!("lane: r4 filed\n{owed}")}]}),
    )
    .unwrap();
    let clock = Cell::new(1_000.0);
    let steps = Cell::new(0);
    let sleep = |s: f64| clock.set(clock.get() + s);
    let step = || {
        steps.set(steps.get() + 1);
        Ok(match steps.get() {
            1 => Some(vec![crate::wake::step::stop_line(&format!(
                "error: {owed}"
            ))]),
            // the second step's stop ends the watch (`steps` is 2 below), so no third step is asked
            _ => Some(vec![crate::wake::step::stop_line("error: no tree")]),
        })
    };
    let w = Watch {
        common,
        poll_s: 5.0,
        every_s: 60.0,
        idle_s: 60.0,
        now: &|| clock.get(),
        sleep: &sleep,
        find: &Vec::new,
        active: &|| Some(clock.get()),
        lane: &step,
        heal: &Vec::new,
        desk: &|_, f| Ok(f),
        outrun: &|| false,
        unattended: false,
    };
    let said = watch(&w).unwrap();
    let want = crate::wake::step::stop_line("error: no tree");
    assert_eq!(said[1], want, "{said:?}");
    assert_eq!(steps.get(), 2);
    // a line the session has not been said is no restatement
    assert_eq!(crate::wake::step::restated("lane: r4 filed"), None);
}

// A step whose one line [`super::unsaid`] drops, as a restatement of what a wake already said, has nothing left to say and wakes no one.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_step_left_with_nothing_to_say_wakes_no_one() {
    let t = told::dir("lane-watchdog-info");
    let common = t.path();
    lane(common);
    let owed = "lane: batch lane-9 red, the runner stopped";
    super::record(
        common,
        &json!({"event": "wake", "found": [{"kind": super::find::LANE, "line": owed}]}),
    )
    .unwrap();
    let clock = Cell::new(1_000.0);
    let steps = Cell::new(0);
    let sleep = |s: f64| clock.set(clock.get() + s);
    let step = || {
        steps.set(steps.get() + 1);
        Ok(match steps.get() {
            1 => None,
            // a stop restating the line the wake above said
            2 => Some(vec![crate::wake::step::stop_line(&format!(
                "error: {owed}"
            ))]),
            _ => Some(vec!["lane: r5 filed".to_owned()]),
        })
    };
    let w = Watch {
        common,
        poll_s: 5.0,
        every_s: 60.0,
        idle_s: 60.0,
        now: &|| clock.get(),
        sleep: &sleep,
        find: &Vec::new,
        active: &|| Some(clock.get()),
        lane: &step,
        heal: &Vec::new,
        desk: &|_, f| Ok(f),
        outrun: &|| false,
        unattended: false,
    };
    let said = watch(&w).unwrap();
    assert_eq!(steps.get(), 3, "{said:?}");
    assert_eq!(
        said,
        [
            "watchdog: woke on the lane's owed line(s) - the 1 below, each opening \"lane:\" or \"owed:\"",
            "lane: r5 filed",
            RESTART
        ]
    );
}

// The command's live reader of `/proc`: a command of the harness's shell standing still in the clone, past a bound of 0, wakes
// it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_command_wakes_over_a_command_that_stands_still_in_the_clone() {
    use std::os::unix::process::CommandExt as _;
    let t = karo_gate_task_tree::told::repo("lane-watchdog-still-live");
    let common = t.path().join(".git");
    lane(&common);
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" | "LANE_WATCHDOG_STILL_S" => Some("0".to_owned()),
        "HOME" => Some(t.path().display().to_string()),
        _ => None,
    };
    // `sleep` under the name the harness's shell has on its command line; it ends by itself were the test to fail before the kill
    let mut hung = std::process::Command::new("sleep")
        .arg0("/h/.claude/shell-snapshots/s.sh")
        .arg("60")
        .current_dir(t.path())
        .spawn()
        .unwrap();
    let woke = cli(&common, &env);
    hung.kill().unwrap();
    hung.wait().unwrap();
    assert_eq!(woke.code, 0, "{}", woke.stderr);
    let said = format!("no CPU spent and no output - pid {}", hung.id());
    assert!(woke.stdout.contains(&said), "{}", woke.stdout);
}

// The command names an orphaned hold with its report's STATE line, and a slow run of the tier with what its attempt log says.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_command_names_an_orphan_s_state_and_a_slow_run_s_log() {
    let t = karo_gate_task_tree::told::repo("lane-watchdog-live-readers");
    let common = t.path().join(".git");
    let held = karo_text::builder_pool::Tree {
        tree: t.path().join("b1"),
        feature: "477-x".to_owned(),
        tasks: vec!["T5".to_owned()],
        since: "2026-12-12T00:00:00Z".to_owned(),
    };
    karo_text::builder_pool::write(&common, &[held]).unwrap();
    let put = |rel: &str, text: &str| {
        let file = common.join(rel);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    };
    put("karo-reports/477-T5.md", "STATE: built, not handed in\n");
    // the session's transcript, no agent running in it
    let sid = "00000000-0000-4000-8000-000000000001";
    let session = t.path().join(format!(".claude/projects/p/{sid}.jsonl"));
    std::fs::create_dir_all(session.parent().unwrap()).unwrap();
    std::fs::write(&session, "{}\n").unwrap();
    // the recorded tier lines, check-3485 the last one begun and never ended
    let tier: Vec<Value> = include_str!("progress/fixtures/tier-2026-12-21.jsonl")
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .take_while(|l| !(l["event"] == "snapshot" && l["id"] == "check-3486"))
        .collect();
    for l in &tier {
        crate::log::append(
            &common,
            l["utc"].as_str().unwrap(),
            l["event"].as_str().unwrap(),
            l,
        )
        .unwrap();
    }
    let attempts = karo_text::names::lane_dir(&common).join(crate::ask::ATTEMPTS);
    std::fs::create_dir_all(&attempts).unwrap();
    std::fs::write(attempts.join("check-3485.log"), "a line\n").unwrap();
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" | "LANE_WATCHDOG_IDLE_S" => Some("0".to_owned()),
        "HOME" => Some(t.path().display().to_string()),
        "CLAUDE_CODE_SESSION_ID" => Some(sid.to_owned()),
        _ => None,
    };
    let _host = described::host(|_| {});
    let woke = cli(&common, &env);
    assert_eq!(woke.code, 0, "{}", woke.stderr);
    for want in [
        "STATE: built, not handed in",
        "check-3485 has run",
        "check-3485.log",
    ] {
        assert!(woke.stdout.contains(want), "{want}: {}", woke.stdout);
    }
}

// The stall watchdog's stand-in wakes no one: what it finds becomes an `owed` line of the lane's log and it watches on. It ends
// once a session's own watchdog asks for its lock.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_stand_in_writes_what_it_finds_and_ends_when_a_session_s_own_asks() {
    let t = told::dir("lane-watchdog-stand-in");
    let common = t.path();
    lane(common);
    let clock = Cell::new(1_000.0);
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        if clock.get() >= 1_180.0 {
            let ask = json!({"t": clock.get(), "event": state::ATTEND});
            state::record(common, &ask).unwrap();
        }
    };
    let asked = Cell::new(0);
    let find = || {
        asked.set(asked.get() + 1);
        vec![finding("slow-run")]
    };
    let w = Watch {
        common,
        poll_s: 60.0,
        every_s: 60.0,
        idle_s: 60.0,
        now: &|| clock.get(),
        sleep: &sleep,
        find: &find,
        active: &Option::default,
        lane: &|| Ok(None),
        heal: &Vec::new,
        desk: &|_, f| Ok(f),
        outrun: &|| false,
        unattended: true,
    };
    let said = watch(&w).unwrap();
    assert_eq!(
        said,
        ["watchdog: stopped (a session's own watchdog takes over)"]
    );
    assert_eq!(asked.get(), 2);
    let owed = karo_lane::lane_wake::take_unread(common);
    assert_eq!(owed, ["lane: watchdog: slow-run holds"; 2]);
    let log = lines(common);
    assert!(log[0][state::UNATTENDED] == true && log[1][state::UNATTENDED] == true);
    assert_eq!(log[1]["found"][0]["kind"], "slow-run");
    // its wakes, which woke no session, are not judged
    let report = report_cli(common, &|_| None, 1e12);
    assert!(
        report.stdout.contains("0 wake(s) judged"),
        "{}",
        report.stdout
    );
    // a lane's log that takes no line is the error
    std::fs::remove_file(karo_text::names::lane_dir(common).join("lane.jsonl")).unwrap();
    std::fs::create_dir(karo_text::names::lane_dir(common).join("lane.jsonl")).unwrap();
    clock.set(2_000.0);
    let quiet = |s: f64| clock.set(clock.get() + s);
    let w = Watch { sleep: &quiet, ..w };
    assert!(watch(&w).is_err());
}

// The lock handed over: a session's own that finds a stand-in holding it asks and has it once let go; one not let go, one held by
// another session's own, and a second stand-in are refused.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_session_s_own_takes_a_stand_in_s_lock_over() {
    let t = told::dir("lane-watchdog-take");
    t.real_locks();
    let common = t.path();
    lane(common);
    let start = json!({"t": 1.0, "event": "start", (state::UNATTENDED): true});
    state::record(common, &start).unwrap();
    let held = take(common, true, 0.0).unwrap();
    assert_eq!(take(common, true, 5.0).unwrap_err().code, 2);
    assert!(lines(common).iter().all(|l| l["event"] != state::ATTEND));
    assert_eq!(take(common, false, 0.01).unwrap_err().code, 2);
    assert_eq!(lines(common)[1]["event"], state::ATTEND);
    let own = std::thread::scope(|s| {
        let own = s.spawn(|| take(common, false, 10.0));
        // let go once it has asked
        while lines(common).len() < 3 {
            std::thread::yield_now();
        }
        assert!(karo_os::tool::flock(&held, "-u"));
        own.join().unwrap()
    });
    let _own = own.unwrap();
    state::record(common, &json!({"t": 2.0, "event": "start"})).unwrap();
    assert_eq!(take(common, false, 5.0).unwrap_err().code, 2);
}

// The stand-in's command run whole, by its variable: a due owed item, which its prompts say, is not its to say; a stop ends it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_command_runs_a_stand_in_by_its_variable() {
    let t = told::dir("lane-watchdog-cli-stand-in");
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(&common).unwrap();
    let row = json!({"utc": "2026-12-01T00:00:00Z", "note": "brief T5", "when": "2026-12-01", "state": "open"});
    std::fs::write(common.join(karo_lane::owed_due::FILE), format!("{row}\n")).unwrap();
    // (a disk sweep on record, so its absence is no finding here)
    let swept = karo_text::names::lane_dir(&common).join(karo_text::names::DISK_SWEEP);
    std::fs::create_dir_all(swept.parent().unwrap()).unwrap();
    std::fs::write(swept, "{\"utc\": \"2126-01-01T00:00:00Z\"}\n").unwrap();
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" => Some("0.05".to_owned()),
        "HOME" => Some(t.path().display().to_string()),
        state::UNATTENDED_VAR => Some("1".to_owned()),
        _ => None,
    };
    let at = common.clone();
    let _host = described::host(move |n| {
        assert!(state::unattended(&at));
        if n == 5 {
            assert_eq!(
                stop(&at, Some("the test is over"), (None, None), 1e12).code,
                0
            );
        }
    });
    let done = cli(&common, &env);
    assert_eq!(
        (done.code, done.stdout.as_str()),
        (0, "watchdog: stopped (the test is over)\n")
    );
    assert!(lines(&common).iter().all(|l| l["event"] != "wake"));
}

// Catches the count and the flags written and never asked for: the watch says a check that compiled twice and a flag with no answer, a slow
// run is told with what it compiled, and `make slow-run` reads the same logs.
// Asserts COORDINATOR_KEPT_AWAKE.compiled_twice_said.
// Asserts COORDINATOR_KEPT_AWAKE.slow_run_answered.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_watch_counts_second_compiles_and_says_an_open_flag() {
    use super::progress::{self, CHECK, LAND};
    let t = told::dir("lane-watchdog-twice");
    let (common, _) = super::flag::figures::tests::clone(t.path());
    let at = |s: &str| karo_os::iso::parse(s).unwrap();
    let starts = progress::live::lines(&common);
    let raised = json!({"event": "wake", "t": 1.0, "found": [{"kind": "slow-run", "evidence": {"flag": "check-1"}}]});
    let bounds = progress::Bounds::of(&|_| None, 3600.0).unwrap();
    let now = at("2026-12-25T20:26:00Z");
    let found = super::compiled_twice(&common, &starts, &[raised], now, &bounds);
    let said = |kind: &str, words: &str| {
        let of = |f: &&Finding| f.kind == kind && f.line.contains(words);
        found.iter().filter(of).count()
    };
    assert_eq!(said(super::twice::KIND, "check-4027 has compiled "), 1,);
    assert_eq!(said(super::flag::OPEN, "the flag of check-1"), 1);
    let whole = |tier, since: &str| super::whole(&common, &starts, tier, "check-4027", at(since));
    let own = whole(&CHECK, "2026-12-25T20:09:26Z").unwrap();
    assert!(own.count.again > 0 && own.should.is_some_and(|m| m > 0.0));
    assert_eq!(own.change, None);
    assert_eq!(whole(&LAND, "2026-12-25T20:09:26Z"), None);
    assert_eq!(whole(&CHECK, "2026-12-25T23:00:00Z"), None);
    let env = |n: &str| (n == "SLOW_RUN").then(|| "check-4027".to_owned());
    let shown = super::slow_run_cli(&common, &env, at("2026-12-25T21:00:00Z"));
    assert!(shown.stdout.contains("2. Was anything compiled twice? 1"),);
}

// Asserts COORDINATOR_KEPT_AWAKE.standstill_owned.
// Fails where a red starts a second helper beside the one that has the standstill, or is kept while nobody has it (check-4456, 2026-12-28).
#[test]
fn a_red_is_the_standstill_s_own_once_a_helper_has_it_and_until_develop_moves() {
    let t = told::dir("lane-watchdog-owned");
    let common = t.path();
    lane(common);
    let log = karo_text::names::lane_dir(common).join(karo_text::names::LANE_LOG);
    let red = format!("lane: check-2 is red in x {}", UNNAMED);
    let got = || super::unowned(common, 9.0, vec![red.clone(), "lane: r4 filed".to_owned()]);
    // nobody has it yet: the red is said
    assert_eq!(got().unwrap().len(), 2);
    let since = "2026-12-28T08:46:19Z";
    let gave = json!({"event": "wake", "desk": true, "found": [{"kind": super::progress::DEVELOP, "line": "l", "evidence": {"since": since}}]});
    super::record(common, &gave).unwrap();
    // the move the standstill is counted from, and validation's, end nothing
    let moved = |utc: &str, tier: &str| json!({"utc": utc, "event": "moved", "tier": tier});
    let before = format!(
        "{}\n{}\n",
        moved(since, "check"),
        moved("2026-12-28T09:00:00Z", "lane")
    );
    std::fs::write(&log, &before).unwrap();
    assert_eq!(got().unwrap(), ["lane: r4 filed"]);
    let kept = lines(common).pop().unwrap();
    assert_eq!(
        (&kept["event"], &kept["found"][0]["line"]),
        (&json!("kept"), &json!(red))
    );
    let after = format!("{before}{}\n", moved("2026-12-28T12:05:30Z", "check"));
    std::fs::write(&log, after).unwrap();
    assert_eq!(got().unwrap().len(), 2);
}

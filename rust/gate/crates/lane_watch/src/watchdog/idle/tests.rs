// Promotion idle: the clock starts at the later of the last batch's end and the oldest change's arrival, a batch in test is never
// idle, the line names what the runner does, and what is held on purpose is no freeze.

use karo_gate_task_tree::told;
use serde_json::{json, Value};

use super::live::{found, repair, staged};
use super::{ended, idle, Bounds, Repair, Seen, Staged, AGAIN_S, IDLE, IDLE_S};

const B: Bounds = Bounds {
    idle_s: IDLE_S,
    again_s: AGAIN_S,
};

// A line of the tier at `utc` (a time of 2026-12-24).
fn line(utc: &str, event: &str, more: &Value) -> Value {
    let mut l =
        json!({"utc": format!("2026-12-24T{utc}Z"), "event": event, "tier": "check", "pid": 7});
    for (k, v) in more.as_object().unwrap() {
        l[k] = v.clone();
    }
    l
}

fn t(utc: &str) -> f64 {
    karo_os::iso::parse(&format!("2026-12-24T{utc}Z")).unwrap()
}

fn change(since: f64) -> Staged {
    Staged {
        tip: "tip".to_owned(),
        count: 38,
        oldest: "e029ccf0f5 524 T58".to_owned(),
        since,
    }
}

// What a live runner with nothing held shows over `lines`.
fn seen<'a>(lines: &'a [Value], staged: &'a Staged) -> Seen<'a> {
    Seen {
        lines,
        staged,
        runner: true,
        supervisor: true,
        hold: None,
        short: &|| None,
        repair: &|_| Repair::Closed,
        held: None,
        holding: &|| (),
    }
}

// check-3880's end on 2026-12-24 and the wait for the shared tools' lock that followed it.
fn locked() -> Vec<Value> {
    let id = json!({"id": "check-3880"});
    vec![
        line("17:59:52", "snapshot", &id),
        line(
            "18:18:28",
            "run",
            &json!({"id": "check-3880", "code": 0, "red": []}),
        ),
        line("18:18:58", "moved", &id),
        line("18:19:00", "promoted", &id),
        json!({"utc": "2026-12-24T18:19:01Z", "event": "move"}),
        line("18:19:07", "rebuild", &json!({})),
        line(
            "18:21:14",
            "lock-wait",
            &json!({"lock": "/tools/lock", "holder": 36, "who": "flock -n /tools/lock"}),
        ),
    ]
}

// The freeze of 2026-12-24 is said 3 minutes after check-3880's end, with the lock and its holder, then once each 10 minutes; the 19
// minutes that check was in test are not counted.
// Asserts COORDINATOR_KEPT_AWAKE.promotion_idle.
#[test]
fn a_tier_with_work_and_nothing_in_test_is_said_past_the_bound_and_each_period() {
    let (lines, c) = (locked(), change(t("17:59:42")));
    let s = seen(&lines, &c);
    assert_eq!(idle(&s, &[], t("18:21:27"), &B), None);
    let f = idle(&s, &[], t("18:21:28"), &B).unwrap();
    assert_eq!(f.kind, IDLE);
    let want = "watchdog: PROMOTION STANDS IDLE: 38 change(s) wait on staging, the oldest e029ccf0f5 524 T58, and no batch has been in \
                test for 3 minutes (since 2026-12-24T18:18:28Z) - its runner: it waits for the lock /tools/lock, said at \
                2026-12-24T18:21:14Z, held by pid 36: flock -n /tools/lock; its last line: lock-wait at 2026-12-24T18:21:14Z - make \
                lane shows its state; said again each 10 minutes it lasts";
    assert_eq!(f.line, want);
    let log = [json!({"event": "wake", "found": [{"kind": f.kind, "evidence": f.evidence}]})];
    assert_eq!(idle(&s, &log, t("18:31:27"), &B), None);
    let again = idle(&s, &log, t("18:31:28"), &B).unwrap();
    assert!(
        again.line.contains("in test for 13 minutes"),
        "{}",
        again.line
    );
}

// The oldest change came after the last batch's end: the clock is its arrival. A batch in test is never idle, however long.
// Asserts COORDINATOR_KEPT_AWAKE.promotion_idle.
#[test]
fn the_clock_is_the_later_of_the_last_end_and_the_oldest_arrival() {
    let (lines, c) = (locked(), change(t("18:25:00")));
    let s = seen(&lines, &c);
    assert_eq!(idle(&s, &[], t("18:27:59"), &B), None);
    let f = idle(&s, &[], t("18:28:00"), &B).unwrap();
    assert_eq!(f.evidence["since"], "2026-12-24T18:25:00Z");
    let c = change(0.0);
    assert_eq!(idle(&seen(&lines[..1], &c), &[], t("23:00:00"), &B), None);
}

// A red batch is in work while its cause is searched for, and over at the line that files its repair or finds it mended, or at the
// runner's next round. Another batch's late line ends nothing. With no runner a batch is over at its last line, and a tier that never
// wrote a line has been idle from the start.
// Asserts COORDINATOR_KEPT_AWAKE.promotion_idle.
#[test]
fn a_red_batch_is_over_only_once_its_search_is() {
    let red = |utc: &str, more: Value| {
        let mut m = json!({"id": "c2", "code": 2, "red": ["rust-changed"]});
        for (k, v) in more.as_object().unwrap() {
            m[k] = v.clone();
        }
        line(utc, "run", &m)
    };
    let owed = |utc: &str, more: Value| {
        let mut m = json!({"id": "c2", "why": "check-red"});
        for (k, v) in more.as_object().unwrap() {
            m[k] = v.clone();
        }
        line(utc, "owed", &m)
    };
    let search = vec![
        line("10:00:00", "snapshot", &json!({"id": "c2"})),
        line(
            "10:00:30",
            "owed",
            &json!({"id": "c1", "why": "check-red", "repair": "r1"}),
        ),
        red("10:10:00", json!({})),
        line("10:10:10", "attribute", &json!({"id": "c2"})),
        owed("10:10:20", json!({})),
        line(
            "10:16:00",
            "run",
            &json!({"id": "c2", "prefix": "a", "code": 0, "red": []}),
        ),
        line("10:16:01", "moved", &json!({"id": "c2", "prefix": 1})),
        line("10:16:02", "promoted", &json!({"id": "c2"})),
    ];
    assert_eq!(ended(&search, true), None);
    assert_eq!(ended(&search, false), Some(t("10:16:02")));
    let over = |l: Value| {
        let mut all = search.clone();
        all.push(l);
        ended(&all, true)
    };
    let end = Some(t("10:20:00"));
    assert_eq!(over(owed("10:20:00", json!({"repair": "r2"}))), end);
    assert_eq!(over(owed("10:20:00", json!({"fixed": "f"}))), end);
    assert_eq!(over(owed("10:20:00", json!({"why": "taken-ids"}))), end);
    assert_eq!(over(line("10:20:00", "rebuild", &json!({}))), end);
    let moved = [
        search[0].clone(),
        line("10:20:00", "moved", &json!({"id": "c2"})),
    ];
    assert_eq!(ended(&moved, true), end);
    assert_eq!(ended(&[], true), Some(0.0));
}

// What the runner does, by its last lines: tools asked for, a lock let go, started again, dead with a supervisor and without one.
// Asserts COORDINATOR_KEPT_AWAKE.promotion_idle.
#[test]
fn the_line_names_what_the_runner_does() {
    let c = change(0.0);
    let now = t("18:40:00");
    let said = |s: &Seen| idle(s, &[], now, &B).unwrap().line;
    let mut lines = locked();
    let l = said(&seen(&lines[..6], &c));
    let want = "its runner: it waits for its tools to be built, rebuild at 2026-12-24T18:19:07Z;";
    assert!(l.contains(want), "{l}");
    lines[6]["holder"] = Value::Null;
    let l = said(&seen(&lines, &c));
    assert!(l.contains("its holder not found"), "{l}");
    lines.push(line(
        "18:30:00",
        "lock-waited",
        &json!({"lock": "/tools/lock"}),
    ));
    assert!(!said(&seen(&lines, &c)).contains("waits for the lock"));
    lines.truncate(7);
    lines.push(line(
        "18:30:24",
        "start",
        &json!({"why": "make lane-start"}),
    ));
    let l = said(&seen(&lines, &c));
    let want = "its runner: it was started again 1 time(s); its last line: start at 2026-12-24T18:30:24Z (make lane-start) - ";
    assert!(l.contains(want), "{l}");
    let mut s = seen(&lines, &c);
    s.runner = false;
    let l = said(&s);
    assert!(l.contains("its supervisor is about to start one"), "{l}");
    s.supervisor = false;
    let l = said(&s);
    assert!(
        l.contains("no runner is alive, the last line start at"),
        "{l}"
    );
    let bare = seen(&[], &c);
    assert!(said(&bare).contains("its last line: none"));
}

// A lane hold with no runner, and a change waiting on a repair in work, are named as held on purpose, once. A repair nobody works,
// one closed and a ruling awaited are a freeze that names them. A red batch of staging's very tip waits on the repair it filed.
// Asserts COORDINATOR_KEPT_AWAKE.promotion_idle.
#[test]
fn what_is_held_on_purpose_is_named_as_that_once_and_is_no_freeze() {
    let (mut lines, c) = (locked(), change(0.0));
    let (now, later) = (t("18:40:00"), t("20:40:00"));
    let purpose = |s: &Seen| {
        let f = idle(s, &[], now, &B).unwrap();
        assert_eq!(f.evidence["on_purpose"], true, "{}", f.line);
        let log = [json!({"event": "wake", "found": [{"kind": f.kind, "evidence": f.evidence}]})];
        assert_eq!(idle(s, &log, later, &B), None);
        f.line
    };
    let mut s = seen(&lines, &c);
    s.hold = Some("9 min, by the GM: a talk".to_owned());
    let l = purpose(&s);
    let want = "watchdog: promotion is held on purpose, no freeze: a lane hold stands (9 min, by the GM: a talk); make lane-release";
    assert!(l.starts_with(want), "{l}");
    let short = || Some("r7".to_owned());
    let mut s = seen(&lines, &c);
    s.short = &short;
    s.repair = &|_| Repair::Worked;
    let l = purpose(&s);
    assert!(l.contains("it waits on repair r7, which is in work"), "{l}");
    s.repair = &|_| Repair::Unworked("ready".to_owned());
    let l = idle(&s, &[], now, &B).unwrap().line;
    assert!(
        l.contains("it waits on repair r7, which nobody works (ready)"),
        "{l}"
    );
    s.repair = &|_| Repair::Closed;
    let l = idle(&s, &[], now, &B).unwrap().line;
    assert!(l.contains("it waited on repair r7, which is closed"), "{l}");
    let ruling = || Some(String::new());
    s.short = &ruling;
    let l = idle(&s, &[], now, &B).unwrap().line;
    assert!(l.contains("it waits for the round arbiter's ruling"), "{l}");
    lines.truncate(1);
    lines.push(line(
        "18:18:28",
        "run",
        &json!({"id": "check-3880", "snapshot": "tip", "code": 2, "red": ["x"]}),
    ));
    lines.push(line(
        "18:18:30",
        "owed",
        &json!({"id": "check-3880", "why": "check-red", "repair": "r8"}),
    ));
    let mut s = seen(&lines, &c);
    s.repair = &|id| {
        assert_eq!(id, "r8");
        Repair::Worked
    };
    let l = purpose(&s);
    assert!(l.contains("repair r8, which is in work"), "{l}");
}

// A red that an open task is filed for holds the snapshots with no repair: the batch is over at the line that says so, whichever batch showed
// the red, and the task is named, in work or not. Once its tests pass it is waited on no more.
// Asserts COORDINATOR_KEPT_AWAKE.promotion_idle.
#[test]
fn a_hold_under_a_task_ends_the_batch_and_names_the_task() {
    let c = change(0.0);
    let held = json!({"id": "c0", "why": "check-red", "task": "S9", "holds": "S9"});
    let mut lines = vec![
        line("10:00:00", "snapshot", &json!({"id": "c1"})),
        line(
            "10:05:00",
            "owed",
            &json!({"id": "c1", "why": "check-red", "task": "S9"}),
        ),
    ];
    assert_eq!(ended(&lines, true), None, "its search may go on");
    lines.push(line("10:06:00", "owed", &held));
    assert_eq!(ended(&lines, true), Some(t("10:06:00")));
    lines.push(line(
        "10:07:00",
        "recheck",
        &json!({"id": "c0", "task": "S9", "code": 2}),
    ));
    let now = t("10:20:00");
    let said = |lines: &[Value], state: &Repair| {
        let mut s = seen(lines, &c);
        let of = |id: &str| {
            assert_eq!(id, "task S9");
            state.clone()
        };
        s.repair = &of;
        idle(&s, &[], now, &B).unwrap()
    };
    let f = said(&lines, &Repair::Worked);
    assert_eq!(f.evidence["on_purpose"], true);
    assert!(
        f.line.contains("it waits on task S9, which is in work"),
        "{}",
        f.line
    );
    let l = said(&lines, &Repair::Unworked("no tree".to_owned())).line;
    let freeze = l.contains("STANDS IDLE");
    let want = "it waits on task S9, which nobody works (no tree)";
    assert!(freeze && l.contains(want), "{l}");
    lines.push(line(
        "10:08:00",
        "recheck",
        &json!({"id": "c0", "task": "S9", "code": 0}),
    ));
    let l = idle(&seen(&lines, &c), &[], now, &B).unwrap().line;
    assert!(l.contains("STANDS IDLE") && !l.contains("waits on"), "{l}");
}

// A red whose change is put out is searched for its other crates: the clock starts at that search's last run, not at the first ejection.
// Asserts COORDINATOR_KEPT_AWAKE.promotion_idle.
#[test]
fn a_search_that_goes_on_after_an_ejection_is_no_idle_time() {
    let run = json!({"id": "c1", "prefix": "a", "code": 2, "red": ["x"]});
    let lines = [
        line("10:00:00", "snapshot", &json!({"id": "c1"})),
        line(
            "10:05:00",
            "owed",
            &json!({"id": "c1", "why": "check-red", "repair": "r1"}),
        ),
        line("10:09:00", "run", &run),
        line("10:09:30", "eject", &json!({"id": "c1"})),
    ];
    assert_eq!(ended(&lines, true), Some(t("10:09:00")));
}

// The time promotion was held on purpose is no idle time: on 2026-12-25 the repair r715 closed a minute before 12:39, and the idle time was
// counted from the batch's end at 12:24. Would catch the clock started before the hold's end, and a hold that is not recorded.
// Asserts COORDINATOR_KEPT_AWAKE.promotion_idle.
#[test]
fn the_clock_starts_again_where_what_held_promotion_ends() {
    let (lines, c) = (locked(), change(0.0));
    let kept = std::cell::Cell::new(0);
    let (short, holding) = (|| Some("r715".to_owned()), || kept.set(kept.get() + 1));
    let mut s = seen(&lines, &c);
    s.short = &short;
    s.holding = &holding;
    s.repair = &|_| Repair::Worked;
    // held within the bound too, though nothing is said yet
    assert_eq!(idle(&s, &[], t("18:19:00"), &B), None);
    assert_eq!(kept.get(), 1);
    s.repair = &|_| Repair::Closed;
    s.held = Some(t("18:33:00"));
    assert_eq!(idle(&s, &[], t("18:35:59"), &B), None);
    let f = idle(&s, &[], t("18:36:00"), &B).unwrap();
    assert_eq!(f.evidence["since"], "2026-12-24T18:33:00Z");
    assert_eq!(kept.get(), 1);
}

// The live readers over a scratch clone: the oldest change's arrival is the move of `staging` that brought it, later than its commit;
// the finding is made of the lane's own log and says a repair it waits on, open and unworked, then closed.
// Asserts COORDINATOR_KEPT_AWAKE.promotion_idle.
#[test]
fn the_live_readers_take_the_arrival_from_staging_s_reflog() {
    let dir = told::dir("watchdog-idle");
    let git = |at: &str, args: &[&str]| {
        let mut git = std::process::Command::new("git");
        git.arg("-C")
            .arg(dir.path())
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .env("GIT_COMMITTER_DATE", format!("@{at} +0000"));
        let out = karo_gate_core::spawn::output(&mut git).unwrap();
        assert!(out.status.success(), "{args:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    git("1000", &["init", "-q", "-b", "work"]);
    let common = dir.path().join(".git");
    assert_eq!(staged(&common), None);
    assert_eq!(found(&common, 1e4, &B), None);
    let commit = |m: &str| {
        git("1000", &["commit", "-q", "--allow-empty", "-m", m]);
        git("1000", &["rev-parse", "HEAD"])
    };
    let to = |at: &str, branch: &str, sha: &str| {
        let rf = format!("refs/heads/{branch}");
        git(at, &["update-ref", "--create-reflog", &rf, sha])
    };
    let base = commit("base");
    to("1000", "develop", &base);
    to("1000", "staging", &base);
    assert_eq!(staged(&common), None);
    let (one, two) = (commit("524 T58: one"), commit("two"));
    to("2000", "staging", &one);
    to("3000", "staging", &two);
    let got = staged(&common).unwrap();
    let want = Staged {
        tip: two.clone(),
        count: 2,
        oldest: format!("{} 524 T58: one", &one[..10]),
        since: 2000.0,
    };
    assert_eq!(got, want);
    let f = found(&common, 2000.0 + IDLE_S, &B).unwrap();
    assert!(f.line.contains("no runner is alive, the last line none"));
    // a dead runner and the promotion it leaves standing are said under designated work as without it
    let d = karo_lane::pool_hold::designated::Designated {
        names: vec!["530".to_owned()],
        ..Default::default()
    };
    karo_lane::pool_hold::designated::change(&common, |was| *was = Some(d)).unwrap();
    assert_eq!(found(&common, 2000.0 + IDLE_S, &B), Some(f));
    // held short of `one` for a repair
    let waits = json!({"tier": "check", "change": one, "on": base, "repair": "r9", "cut": base});
    crate::log::append(&common, "1970-01-01T00:20:00Z", "waits", &waits).unwrap();
    let hold = karo_lane::lane_hold::Hold {
        utc: "1970-01-01T00:00:00Z".to_owned(),
        reason: "a talk".to_owned(),
        who: "the GM".to_owned(),
        wind_down: false,
    };
    karo_lane::lane_hold::write(&common, &hold).unwrap();
    let f = found(&common, 2000.0 + IDLE_S, &B).unwrap();
    assert!(f.line.contains("by the GM: a talk"), "{}", f.line);
    // the tier ran under the hold, which therefore held validation alone: its dead runner is a freeze
    // its clock starts where the hold was last seen
    let ran = json!({"tier": "check", "id": "c1"});
    crate::log::append(&common, "1970-01-01T00:10:00Z", "snapshot", &ran).unwrap();
    let f = found(&common, 2000.0 + 2.0 * IDLE_S, &B).unwrap();
    let freeze = f.line.contains("STANDS IDLE") && f.line.contains("no runner is alive");
    assert!(freeze, "{}", f.line);
    assert_eq!(repair(&common, "r9"), Repair::Closed);
    let entry = json!({"utc": "2026-12-07T14:05:26Z", "repair": "r9", "feature": "", "tasks": [], "kind": "integrate", "ejected": [], "batch": "main-abc", "why": "main", "units": []});
    let file = common.join(crate::log::DIR).join(crate::repairs::FILE);
    std::fs::write(file, format!("{entry}\n")).unwrap();
    assert!(matches!(repair(&common, "r9"), Repair::Unworked(_)));
    // a builder at work in the tree that holds it
    let tree = dir.path().join("b9");
    let pool = json!({"trees": [{"tree": tree, "feature": "main", "tasks": ["r9"], "since": "2026-12-07T14:06:00Z"}]});
    std::fs::write(common.join(karo_text::builder_pool::FILE), pool.to_string()).unwrap();
    assert_eq!(repair(&common, "r9"), Repair::Worked);
    // briefed there on something else: the repair waits for that builder
    let log = |of: &str| {
        // just briefed, so its builder may still be starting
        let brief = json!({"utc": karo_gate_core::record::repo::utc_now(), "event": "brief", "tree": tree, "detail": "main r9", "repair": of});
        std::fs::write(
            common.join(karo_text::names::POOL_LOG),
            format!("{brief}\n"),
        )
        .unwrap();
    };
    log("");
    let why = format!(
        "it waits for the builder of main r9 in {}, whose brief does not name it",
        tree.display()
    );
    assert_eq!(repair(&common, "r9"), Repair::Unworked(why));
    log("r9");
    assert_eq!(repair(&common, "r9"), Repair::Worked);
    // a task that holds the snapshots, a standalone one and a feature's
    let pool = json!({"trees": [{"tree": tree, "feature": "527", "tasks": ["T14"], "since": "2026-12-07T14:06:00Z"}]});
    std::fs::write(common.join(karo_text::builder_pool::FILE), pool.to_string()).unwrap();
    assert_eq!(repair(&common, "task 527 T14"), Repair::Worked);
    assert!(matches!(repair(&common, "task S9"), Repair::Unworked(_)));
}

// Asserts COORDINATOR_KEPT_AWAKE.promotion_idle.
#[test]
fn a_bound_is_its_knob_s_or_its_default() {
    assert_eq!(Bounds::of(&|_| None), Ok(B));
    let set = |k: &'static str| move |x: &str| (x == k).then(|| "x".to_owned());
    assert!(Bounds::of(&set(super::IDLE_KNOB)).is_err());
    assert!(Bounds::of(&set(super::AGAIN_KNOB)).is_err());
}

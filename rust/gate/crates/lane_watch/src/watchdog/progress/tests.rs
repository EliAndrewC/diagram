// The watchdog's progress findings, on lines and logs recorded from the lane: two checks of promotion said slow with what their
// logs spent the time on, `develop` and `origin/main` unmoved with work queued, and the compiler-token pool read at 12 by the
// builders' processes and unset (8) by the runners'.

use serde_json::{json, Value};

use super::super::twice::Count;
use super::{climb, with_load, Finding};
use super::{
    found, green, median, running, slow, spent, split, token_split, unmoved, Bounds, Branch, Reads,
    Seen, Taker, Whole, CHECK, DEVELOP, LAND, MAIN, SLOW, SPLIT,
};

const TIER: &str = include_str!("fixtures/tier-2026-12-21.jsonl");
const CHECK_3485: &str = include_str!("fixtures/check-3485.log");

fn at(s: &str) -> f64 {
    karo_os::iso::parse(s).unwrap()
}

// The recorded tier lines up to (not including) the first `event` line of `id`.
fn tier_until(event: &str, id: &str) -> Vec<Value> {
    TIER.lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .take_while(|l| !(l["event"] == event && l["id"] == id))
        .collect()
}

// The recorded tier lines up to the snapshot `next`.
fn tier_before(next: &str) -> Vec<Value> {
    tier_until("snapshot", next)
}

fn bounds() -> Bounds {
    Bounds {
        slow_x: 3.0,
        slow_s: 0.0,
        unmoved_s: 3600.0,
        develop_s: 3600.0,
        stuck_s: 1e9,
        again_s: 3600.0,
        twice_s: 300.0,
    }
}

// A wake line of the watchdog's log saying `f`.
fn woke(f: &super::Finding) -> Vec<Value> {
    vec![json!({"event": "wake", "found": [{"kind": f.kind, "evidence": f.evidence}]})]
}

// A run read by `attempt` alone, no build slots' log beside it.
fn reads<'a>(attempt: &'a dyn Fn(&str) -> Option<(String, String)>) -> Reads<'a> {
    Reads {
        attempt,
        built: &|_, _| None,
        whole: &|_, _, _| None,
    }
}

// A slow check that picked every crate: its line says so, with the crates that the build slots' log shows built since its start.
// Asserts COORDINATOR_KEPT_AWAKE.progress_judged.
#[test]
fn a_slow_run_s_line_names_the_crates_it_picked_of_how_many() {
    let text = "== make check-tier rust-changed ==\n\
        rust-checks: map-work off: the Rust checks of rust/building_maps, rust/phases skipped\n\
        rust-checks: test RUST_OWN=develop: 76 of 76 crate(s) whose own files changed since its merge base - rust/browser\n";
    assert_eq!(spent(text).picked, Some((76, 76)));
    assert_eq!(
        spent("x of y crate(s) whose own files changed\n").picked,
        None
    );
    let lines = tier_before("check-3486");
    let now = at("2026-12-21T18:12:00Z");
    let log = |_: &str| Some(("/a/c.log".to_owned(), text.to_owned()));
    let built = |t: &super::Tier, since: f64| {
        (t.tree == "check" && since == at("2026-12-21T16:57:06Z")).then_some(31)
    };
    let both = Reads {
        attempt: &log,
        built: &built,
        whole: &|_, _, _| None,
    };
    let f = slow((&lines, &[]), &CHECK, now, &bounds(), &both).unwrap();
    let want = "its check picked 76 of 76 crate(s), 31 built so far by the build slots' log - its log /a/c.log";
    assert!(f.line.contains(want), "{}", f.line);
    let f = slow((&lines, &[]), &CHECK, now, &bounds(), &reads(&|_| None)).unwrap();
    assert!(
        f.line.contains("no crate picked or built yet"),
        "{}",
        f.line
    );
}

// check-3485 (its snapshot at 16:57:06Z) at 18:12Z, 75 minutes in and past three times the median of the green first runs, is
// said with its log's token waits, no test finished and the command that frees tokens. It is said once a period, and not at
// 17:05Z. Once check-3486 stands, that is the run read.
// Asserts COORDINATOR_KEPT_AWAKE.progress_judged.
#[test]
fn check_3485_is_said_slow_with_its_token_waits_once_a_period() {
    let lines = tier_before("check-3486");
    assert_eq!(
        running(&lines, &CHECK),
        Some(("check-3485".to_owned(), at("2026-12-21T16:57:06Z")))
    );
    let (med, n) = median(&lines, &CHECK).unwrap();
    assert!(med < 10.0 && n == 8, "{med} {n}");
    let log = |id: &str| {
        (id == "check-3485").then(|| ("/a/check-3485.log".to_owned(), CHECK_3485.to_owned()))
    };
    let f = slow(
        (&lines, &[]),
        &CHECK,
        at("2026-12-21T18:12:00Z"),
        &bounds(),
        &reads(&log),
    )
    .unwrap();
    assert_eq!(f.kind, SLOW);
    for want in [
        "promotion's check check-3485 has run 74 minutes",
        "/a/check-3485.log: 11 compiler-token wait(s), 1200 s at least; 0 test run(s) finished; no red",
        "make slot-tell",
    ] {
        assert!(f.line.contains(want), "{want}: {}", f.line);
    }
    assert_eq!(f.evidence["run"], "check-3485");
    let again = slow(
        (&lines, &woke(&f)),
        &CHECK,
        at("2026-12-21T18:12:00Z"),
        &bounds(),
        &reads(&log),
    );
    assert!(again.is_none());
    assert!(slow(
        (&lines, &[]),
        &CHECK,
        at("2026-12-21T17:05:00Z"),
        &bounds(),
        &reads(&log)
    )
    .is_none());
    let all = tier_before("none");
    assert_eq!(running(&all, &CHECK).unwrap().0, "check-3486");
}

// A run past three times a short median is said only once it has also run the least time that is worth a line.
// Asserts COORDINATOR_KEPT_AWAKE.progress_judged.
#[test]
fn a_run_past_a_short_median_is_not_said_before_the_floor() {
    let lines = tier_before("check-3486");
    let b = Bounds {
        slow_s: 70.0 * 60.0,
        ..bounds()
    };
    let said = |now: &str| slow((&lines, &[]), &CHECK, at(now), &b, &reads(&|_| None)).is_some();
    assert!(!said("2026-12-21T18:07:05Z"));
    assert!(said("2026-12-21T18:07:06Z"));
}

// check-3483, which ran 88.4 minutes and ended red, is said 40 minutes in. Its line says that its log is missing and gives the
// plain command.
// Asserts COORDINATOR_KEPT_AWAKE.progress_judged.
#[test]
fn check_3483_is_said_at_forty_minutes_with_no_log() {
    let lines = tier_until("run", "check-3483");
    let f = slow(
        (&lines, &[]),
        &CHECK,
        at("2026-12-21T14:40:30Z"),
        &bounds(),
        &reads(&|_| None),
    )
    .unwrap();
    let (line, want) = (&f.line, "check-3483 has run 40 minutes");
    assert!(line.contains(want), "{line}");
    let (line, want) = (&f.line, "(no attempt log): 0 compiler-token wait(s)");
    assert!(line.contains(want), "{line}");
    let (line, want) = (&f.line, "make lane shows its state; tail (no attempt log)");
    assert!(line.contains(want), "{line}");
}

// A log's waits counted (a wait's seconds falling back is a new wait), its test runs, its first red and its last line; a red log
// that waited little is cleared by its red.
// Asserts COORDINATOR_KEPT_AWAKE.progress_judged.
#[test]
fn a_log_s_time_is_read_as_waits_tests_and_a_red() {
    let text = "a\nrust-checks: waiting on a compiler token, 60 s so far: x\nrust-checks: waiting on a compiler token, 120 s so far: x\n\
                rust-checks: waiting on a compiler token, 60 s so far: x\ntest result: ok. 3 passed\n\
                thread 'm' panicked at x.rs\nerror: second\n  the end  \n\n";
    let s = spent(text);
    assert_eq!((s.waits, s.waited_s, s.tests), (2, 180, 1));
    assert_eq!(s.red.as_deref(), Some("thread 'm' panicked at x.rs"));
    assert_eq!(s.last, "the end");
    assert_eq!(
        super::clears(&s, 3600.0, "/l"),
        "it holds a red (thread 'm' panicked at x.rs): make lane shows its state"
    );
    assert_eq!(spent(""), super::Spent::default());
}

// Validation's batch: running from its `batch` line until `landed`, not while it awaits its fix-up (a `fixup` line since its last
// `run`), again once a `run` follows; its median from green ends (a `landed` list not empty), none under three.
// Asserts COORDINATOR_KEPT_AWAKE.progress_judged.
#[test]
fn a_batch_runs_until_landed_and_not_while_it_awaits_its_fix_up() {
    let l = |v: Value| v;
    let mut lines = vec![
        l(json!({"utc": "2026-12-21T10:00:00Z", "event": "batch", "batch": "lane-1"})),
        l(
            json!({"utc": "2026-12-21T10:10:00Z", "event": "landed", "batch": "lane-1", "landed": ["a"], "minutes": 10.0}),
        ),
        l(json!({"utc": "2026-12-21T11:00:00Z", "event": "batch", "batch": "lane-2"})),
        l(json!({"event": "landed", "batch": "lane-2", "landed": [], "minutes": 90.0})),
        l(json!({"utc": "2026-12-21T12:00:00Z", "event": "batch", "batch": "lane-3"})),
        l(json!({"event": "landed", "batch": "lane-3", "landed": ["b"], "minutes": 12.0})),
        l(
            json!({"event": "snapshot", "tier": "check", "id": "check-1", "utc": "2026-12-21T12:00:00Z"}),
        ),
        l(json!({"utc": "2026-12-21T13:00:00Z", "event": "batch", "batch": "lane-4"})),
    ];
    assert_eq!(median(&lines, &LAND), None);
    lines.insert(
        6,
        json!({"event": "landed", "batch": "lane-0", "landed": ["c"], "minutes": 8.0}),
    );
    assert_eq!(median(&lines, &LAND), Some((10.0, 3)));
    assert_eq!(running(&lines, &LAND).unwrap().0, "lane-4");
    lines.push(json!({"event": "run", "batch": "lane-4"}));
    lines.push(json!({"event": "fixup", "batch": "lane-4"}));
    assert_eq!(running(&lines, &LAND), None);
    lines.push(json!({"event": "run", "batch": "lane-4"}));
    assert!(running(&lines, &LAND).is_some());
    lines.push(json!({"event": "batch", "batch": "lane-5"}));
    // a start with no time is no run
    assert_eq!(running(&lines, &LAND), None);
    assert!(green(&json!({"code": 0, "red": []})));
    assert!(!green(&json!({"code": 2})));
    assert!(!green(&json!({"code": 0, "red": ["x"]})));
}

// `develop`, unmoved since 14:00:18Z with `staging` 231 commits ahead, is said past the hour, once a period. It is not said with
// nothing ahead of it, nor before the hour.
// Asserts COORDINATOR_KEPT_AWAKE.progress_judged.
#[test]
fn a_branch_unmoved_with_work_ahead_is_said_once_a_period() {
    let main = Branch {
        kind: MAIN,
        name: "origin/main",
        over: "develop",
        moved: Some(at("2026-12-21T14:00:18Z")),
        behind: 231,
    };
    let now = at("2026-12-21T18:13:00Z");
    let f = unmoved(&main, &[], now, &bounds()).unwrap();
    let (line, want) = (&f.line, "origin/main has taken no waiting work for 252 minutes (since 2026-12-21T14:00:18Z) while develop stands 231 commit(s)");
    assert!(line.contains(want), "{line}");
    assert!(unmoved(&main, &woke(&f), now, &bounds()).is_none());
    let none = Branch {
        behind: 0,
        ..main.clone()
    };
    assert!(unmoved(&none, &[], now, &bounds()).is_none());
    assert!(unmoved(&main, &[], at("2026-12-21T14:30:00Z"), &bounds()).is_none());
}

fn taker(pid: u32, comm: &str, tokens: Option<usize>) -> Taker {
    Taker {
        pid,
        comm: comm.to_owned(),
        tokens,
    }
}

// The pool split: the builders' processes at KARO_BUILD_TOKENS=12 and the runners' unset (the pool's default of 8). It is said
// once an hour, with each side's count and pids; with one count there is no finding. One that sets the default's own number (the
// false alarm of 2026-12-24 and 25: one process at 8, the rest unset) agrees with the unset, and splits from them once the default moves.
// Asserts COORDINATOR_KEPT_AWAKE.progress_judged.
#[test]
fn the_token_pool_read_at_two_counts_is_said() {
    let takers = [
        taker(10, "make", Some(12)),
        taker(11, "cargo", Some(12)),
        taker(12, "karo-gate", None),
    ];
    let by = split(&takers, 8).unwrap();
    assert_eq!(by.len(), 2);
    let now = at("2026-12-21T18:44:00Z");
    let f = token_split((&takers, 8), &[], now, &bounds()).unwrap();
    assert_eq!(f.kind, SPLIT);
    let (line, want) = (&f.line, "read at 2 counts - 8 (the pool's default): 1 process(es) (karo-gate 12); KARO_BUILD_TOKENS=12: 2 process(es) (make 10, cargo 11)");
    assert!(line.contains(want), "{line}");
    // a runner's start drops the variable, so the mend is to unset it and never to set the runner's to match
    assert!(line.contains("start the side that sets KARO_BUILD_TOKENS again with it unset"));
    assert!(token_split((&takers, 8), &woke(&f), now, &bounds()).is_none());
    assert!(split(&takers[..2], 8).is_none());
    let same = [taker(1, "make", Some(8)), taker(2, "cargo", None)];
    assert!(token_split((&same, 8), &[], now, &bounds()).is_none());
    assert_eq!(
        split(&same, 6).unwrap().into_keys().collect::<Vec<_>>(),
        [6, 8]
    );
    assert!(token_split((&[], 8), &[], now, &bounds()).is_none());
}

// Every finding of what was seen, in order: the slow check, develop and main unmoved, the split.
// Asserts COORDINATOR_KEPT_AWAKE.progress_judged.
#[test]
fn found_says_each_in_order_and_the_knobs_read() {
    let moved = Some(at("2026-12-21T06:37:04Z"));
    let seen = Seen {
        lines: tier_before("check-3486"),
        develop: Some(Branch {
            kind: DEVELOP,
            name: "develop",
            over: "staging",
            moved,
            behind: 1,
        }),
        main: Some(Branch {
            kind: MAIN,
            name: "origin/main",
            over: "develop",
            moved,
            behind: 255,
        }),
        mends: Vec::new(),
        takers: vec![taker(1, "make", Some(12)), taker(2, "make", None)],
        pool: 8,
    };
    let none = |_: &str| None;
    let got = found(
        &seen,
        &[],
        at("2026-12-21T18:12:00Z"),
        &bounds(),
        &reads(&none),
    );
    let kinds: Vec<&str> = got.iter().map(|f| f.kind).collect();
    assert_eq!(kinds, [SLOW, DEVELOP, MAIN, SPLIT]);
    assert!(found(&Seen::default(), &[], 0.0, &bounds(), &reads(&none)).is_empty());
    let env = |k: &str| (k == super::SLOW_KNOB).then(|| "4".to_owned());
    assert_eq!(
        Bounds::of(&env, 60.0),
        Ok(Bounds {
            slow_x: 4.0,
            slow_s: super::SLOW_S,
            unmoved_s: super::UNMOVED_S,
            develop_s: super::stuck::DEVELOP_S,
            stuck_s: super::stuck::STUCK_S,
            again_s: 60.0,
            twice_s: 300.0,
        })
    );
    assert!(Bounds::of(&|_| Some("x".to_owned()), 60.0).is_err());
}

mod live;

// A slow run whose log holds a red so far says it, where one with none says `no red`.
// Asserts COORDINATOR_KEPT_AWAKE.progress_judged.
#[test]
fn a_slow_run_says_whether_its_log_is_red() {
    let seen = Seen {
        lines: tier_before("check-3486"),
        ..Seen::default()
    };
    let now = at("2026-12-21T18:12:00Z");
    let clean = |_: &str| Some(("/a.log".to_owned(), "a line\n".to_owned()));
    let got = found(&seen, &[], now, &bounds(), &reads(&clean));
    assert!(got[0].line.contains("; no red;"), "{}", got[0].line);
    let red = |_: &str| Some(("/a.log".to_owned(), "error: no such file\n".to_owned()));
    let got = found(&seen, &[], now, &bounds(), &reads(&red));
    let said = "; red: error: no such file;";
    assert!(got[0].line.contains(said), "{}", got[0].line);
}

// Catches a slow run its change explains said each hour, and one that turned out to waste its time left unsaid: the first is said once as a
// one-off; once a crate of it is compiled twice it is said anew, an hour on.
// Asserts COORDINATOR_KEPT_AWAKE.compiled_twice_said.
#[test]
fn a_run_its_change_explains_is_said_once_as_a_one_off() {
    let lines = tier_before("check-3486");
    let once = Whole {
        count: Count {
            crates: 60,
            first_s: 3000.0,
            ..Count::default()
        },
        should: Some(40.0),
        change: Some("2 crate(s) changed".to_owned()),
    };
    let mut again = once.clone();
    (again.count.again, again.count.again_s) = (12, 420.0);
    again.count.builds = vec![("rust/a".to_owned(), 12, 420.0)];
    let ask = |log: &[Value], whole: &Whole, now: &str| {
        let tell = |t: &super::Tier, id: &str, since: f64| {
            assert_eq!(
                (t.tree, id, since),
                ("check", "check-3485", at("2026-12-21T16:57:06Z"))
            );
            Some(whole.clone())
        };
        let none = |_: &str| None;
        let r = Reads {
            whole: &tell,
            ..reads(&none)
        };
        slow((&lines, log), &CHECK, at(now), &bounds(), &r)
    };
    let f = ask(&[], &once, "2026-12-21T18:12:00Z").unwrap();
    let want = "no crate compiled twice; 60 crate(s) compiled once in 50.0 minutes, where one compile of each should take 40.0; 2 crate(s) \
                changed - a one-off, by its change - ";
    assert!(f.line.contains(want), "{}", f.line);
    assert_eq!(
        (&f.evidence["flag"], &f.evidence["one_off"]),
        (&json!("check-3485"), &json!(true))
    );
    let mut log = woke(&f);
    log[0]["t"] = json!(at("2026-12-21T18:12:00Z"));
    let mut later = once.clone();
    (later.count.first_s, later.should) = (5000.0, Some(50.0));
    assert!(ask(&log, &later, "2026-12-21T19:30:00Z").is_none());
    assert!(ask(&log, &again, "2026-12-21T18:40:00Z").is_none());
    let f = ask(&log, &again, "2026-12-21T19:30:00Z").unwrap();
    let want =
        " - 12 crate(s) compiled twice, 7.0 minutes: rust/a (12 crate(s), 7.0 min); 60 crate(s)";
    assert!(
        f.line.contains(want) && !f.line.contains("one-off"),
        "{}",
        f.line
    );
}

// A one-off is a run that compiled each crate once, in about the time that takes, and did little else: each other cause alone denies it.
// Asserts COORDINATOR_KEPT_AWAKE.compiled_twice_said.
#[test]
fn any_other_cause_denies_a_one_off() {
    let whole = |again, first_s, should| Whole {
        count: Count {
            again,
            first_s,
            ..Count::default()
        },
        should,
        change: None,
    };
    let spent = |waited_s, red: Option<&str>| super::Spent {
        waited_s,
        red: red.map(str::to_owned),
        ..super::Spent::default()
    };
    let quiet = spent(1799, None);
    let ok = |w: &Whole, s: &super::Spent| w.one_off(s, 3600.0);
    assert!(ok(&whole(0, 1800.0, Some(15.0)), &quiet));
    for (w, s) in [
        (whole(1, 1800.0, Some(15.0)), &quiet),
        (whole(0, 1799.0, Some(15.0)), &quiet),
        (whole(0, 1801.0, Some(15.0)), &quiet),
        (whole(0, 1800.0, None), &quiet),
        (whole(0, 1800.0, Some(15.0)), &spent(1800, None)),
        (whole(0, 1800.0, Some(15.0)), &spent(0, Some("error"))),
    ] {
        assert!(!ok(&w, s), "{w:?} {s:?}");
    }
}

// Asserts COORDINATOR_KEPT_AWAKE.progress_judged.
// Would catch a slow run told without the load it ran under, the load of other hours told, and a finding that judges no time given one.
#[test]
fn a_finding_that_judges_a_time_says_the_load_of_both_its_spans() {
    let common = karo_os::testkit::dir("progress-load");
    let dir = common.join("karo-events/samples");
    std::fs::create_dir_all(&dir).unwrap();
    let line = |utc: &str, cpu: u32| {
        format!("{{\"utc\":\"{utc}\",\"own\":{{\"cpu_some\":[0,{cpu},0]}}}}\n")
    };
    let text = line("2026-12-14T12:00:00Z", 10)
        + &line("2026-12-20T12:00:00Z", 20)
        + &line("2026-12-21T06:30:00Z", 40);
    std::fs::write(dir.join("mem-samples.jsonl"), text).unwrap();
    let of = |kind, evidence| Finding {
        kind,
        line: "x".to_owned(),
        evidence,
    };
    let found = vec![
        of(SLOW, json!({"since": "2026-12-21T06:00:00Z"})),
        of(climb::CLIMB, json!({})),
        of(SPLIT, json!({})),
    ];
    let said = with_load(&common, found, at("2026-12-21T07:00:00Z"));
    let waits = |n: u32| format!("work waited for a processor {n}.0% of the time");
    let run = &said[0].line;
    assert!(run.starts_with(&format!("x - The machine before: {}", waits(20))));
    assert!(run.contains(&format!("now: {}", waits(40))));
    // the last day holds both of its samples
    let climbed = &said[1].line;
    assert!(climbed.contains(&waits(10)) && climbed.contains(&waits(30)));
    assert_eq!(said[2].line, "x");
}

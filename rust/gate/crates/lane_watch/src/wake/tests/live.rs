// The wake-up's stalls and holds (461 T107, T120, T152): a live runner's batch silent past the stall bound, a batch awaiting its
// fix-up, and a hold over waiting work - moved out of `tests.rs` at the 1,000-line bar (468 T275).

use super::*;

// A wait with a live runner on a clock that starts at `start` (epoch seconds) and each sleep moves on, `at_sleep` run at each sleep.
pub(super) fn run_live_at(
    common: &Path,
    start: f64,
    at_sleep: &dyn Fn(usize),
) -> Result<Vec<String>, String> {
    let clock = Cell::new(start);
    let sleeps = Cell::new(0);
    let now = || clock.get();
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        sleeps.set(sleeps.get() + 1);
        tick(sleeps.get());
        at_sleep(sleeps.get());
    };
    let alive = || true;
    let w = Wait {
        common,
        poll_s: 5.0,
        grace_s: 30.0,
        stall_s: STALL_S,
        fixup_stall_s: FIXUP_STALL_S,
        hold_s: HOLD_S,
        heartbeat_s: HEARTBEAT_S,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting: None,
        offer: None,
        drained: None,
        promotion: None,
        quiet: None,
    };
    wait(&w)
}

// 461 T107: batch 461-4's gate hung 4 h 51 min with the runner alive and no line written, and `make lane-wait` woke no one. A live
// runner's open batch with no line past the stall bound (`STALL_S`, 45 minutes) is said once - the batch, its state and its attempt
// file - and a re-armed wait is quiet over it until the batch writes again; a batch inside the bound is quiet.
#[test]
fn a_batch_gating_past_the_stall_bound_with_no_line_is_said_once() {
    let t = TempDir::new("lane-wake-stall");
    let c = t.path();
    line(c, "start", &json!({"pid": 7, "why": "make lane-start"}));
    line(
        c,
        "batch",
        &json!({"batch": "461-4", "changes": ["bf68e5b8d8"]}),
    );
    line(
        c,
        "carry",
        &json!({"batch": "461-4", "code": 0, "conflict": []}),
    );
    let attempts = c.join(log::DIR).join("attempts");
    std::fs::create_dir_all(&attempts).unwrap();
    std::fs::write(attempts.join("461-4-1.log"), "gate\n").unwrap();
    let at = l7r_base::iso::parse("2026-11-28T03:00:00Z").unwrap();
    let sentinel = |n: usize| {
        if n == 3 {
            owed(c, "lane: sentinel");
        }
    };
    // inside the bound (40 minutes of silence): quiet
    assert_eq!(
        run_live_at(c, at + 2400.0, &sentinel).unwrap(),
        ["lane: sentinel"]
    );
    // past it (50 minutes): said, naming the batch, its state and its attempt file
    let got = run_live_at(c, at + 3000.0, &sentinel).unwrap();
    let file = attempts.join("461-4-1.log").display().to_string();
    let said = format!(
        "lane: batch 461-4 has written no line for 50 minutes (gating 1) with the runner alive - its attempt file: {file}"
    );
    assert_eq!(got.len(), 1);
    assert!(got[0].starts_with(&said), "{}", got[0]);
    // once: the re-armed wait is quiet over the same silence
    assert_eq!(
        run_live_at(c, at + 3600.0, &sentinel).unwrap(),
        ["lane: sentinel"]
    );
}

// 461 T107 (its repair): a batch a stopped runner left open (461 T109: a refusal before the push after a green gate) lies silent
// past the bound, and the next runner resumes it, writing no line of the batch until its carries end. The resume is no stall: the
// silence counts from the runner's `start` line, a stall said before that start does not count as this one's, and a resume silent
// past the bound is said.
#[test]
fn a_resumed_batch_counts_its_silence_from_the_runners_start() {
    let said = |utc: &str| json!({"utc": utc, "event": "owed", "batch": "461-6", "why": "stalled"});
    let mut lane = vec![
        json!({"utc": "2026-11-28T00:00:00Z", "event": "batch", "batch": "461-6", "changes": ["7072da6aee"]}),
        json!({"utc": "2026-11-28T03:00:00Z", "event": "start", "pid": 9, "why": "resume 461-6"}),
    ];
    let at = l7r_base::iso::parse("2026-11-28T03:00:00Z").unwrap();
    // the batch's own line is three hours old, the runner started a minute ago: no stall
    assert_eq!(super::super::stalled(&lane, at + 60.0, STALL_S), None);
    // the resume silent past the bound is one, the stall said before its start not this one's
    lane.insert(1, said("2026-11-28T01:00:00Z"));
    let (b, quiet) = super::super::stalled(&lane, at + 3000.0, STALL_S).unwrap();
    assert_eq!((b.id.as_str(), quiet), ("461-6", 3000.0));
    // said since the start: quiet again
    lane.push(said("2026-11-28T03:50:00Z"));
    assert_eq!(super::super::stalled(&lane, at + 3600.0, STALL_S), None);
}

// 461 T120: a batch awaiting its fix-up builder's commit is WAITING. Its runner ended idle on purpose, so no death line; it writes
// no line while the builder works, so the stall bound never fires on it; past its own longer bound (`FIXUP_STALL_S`) it is said
// once, the runner alive or not; and a batch whose fix-up was taken is an ordinary batch again.
#[test]
fn a_batch_awaiting_its_fix_up_is_neither_dead_nor_stalled_and_is_said_once_past_its_own_bound() {
    let ev = |utc: &str, event: &str, more: Value| {
        let mut l = json!({"utc": utc, "event": event, "batch": "lane-3"});
        for (k, v) in more.as_object().unwrap() {
            l[k] = v.clone();
        }
        l
    };
    let asked = "2026-11-28T03:00:00Z";
    let mut lane = vec![
        ev(
            "2026-11-28T02:00:00Z",
            "batch",
            json!({"changes": ["7072da6aee"]}),
        ),
        ev("2026-11-28T02:50:00Z", "run", json!({"n": 1, "code": 2})),
    ];
    let at = l7r_base::iso::parse(asked).unwrap();
    // no fix-up asked: nothing awaited
    assert_eq!(super::super::awaiting(&lane, at + 1e6, FIXUP_STALL_S), None);
    lane.push(ev(asked, "fixup", json!({"n": 1, "repair": "r3"})));
    lane.push(ev(
        asked,
        "owed",
        json!({"line": "lane: one fix-up builder is owed"}),
    ));
    assert_eq!(dead(&lane), None);
    // nor a line for a hand-in waiting behind it: the batch is open
    let behind = hand_in("T14", "f6e5d4c3b2a1", "2026-11-28T03:30:00Z");
    assert!(unserved(&lane, &[behind]).is_empty());
    assert_eq!(super::super::stalled(&lane, at + 1e6, STALL_S), None);
    assert_eq!(
        super::super::awaiting(&lane, at + 60.0, FIXUP_STALL_S),
        None
    );
    let (b, waited, repair) = super::super::awaiting(&lane, at + 12000.0, FIXUP_STALL_S).unwrap();
    assert_eq!(
        (b.id.as_str(), waited, repair.as_str()),
        ("lane-3", 12000.0, "r3")
    );
    assert_eq!(
        super::super::awaiting_line(Path::new("/nonexistent"), &b, waited, &repair),
        "lane: batch lane-3 has awaited its fix-up builder's commit for 200 minutes (repair r3, kind fixup): none on refs/l7r/batch/lane-3 yet - is its builder briefed and alive? Nothing joins the batch, and no later hand-in lands, until that commit arrives"
    );
    // said once
    let mut told = lane.clone();
    told.push(ev(
        "2026-11-28T06:20:00Z",
        "owed",
        json!({"why": "stalled"}),
    ));
    assert_eq!(
        super::super::awaiting(&told, at + 20000.0, FIXUP_STALL_S),
        None
    );
    // a `fixup` line with no time is quiet
    let mut timeless = lane.clone();
    timeless[2]["utc"] = json!("when");
    assert_eq!(
        super::super::awaiting(&timeless, at + 20000.0, FIXUP_STALL_S),
        None
    );
    // the fix-up taken: its attempt's `carry` line makes the batch an ordinary one, stalled like any other
    lane.push(ev("2026-11-28T04:00:00Z", "carry", json!({"code": 0})));
    assert_eq!(
        super::super::awaiting(&lane, at + 20000.0, FIXUP_STALL_S),
        None
    );
    assert!(super::super::stalled(&lane, at + 20000.0, STALL_S).is_some());
    assert!(dead(&lane).is_some());
}

// 461 T120, the wait itself: over a batch awaiting its fix-up a dead runner is quiet, and past the fix-up's bound the wait writes
// its one line, a live runner or none.
#[test]
fn the_wait_is_quiet_over_a_batch_awaiting_its_fix_up_and_says_it_once_past_the_bound() {
    let t = TempDir::new("lane-wake-fixup");
    let c = t.path();
    line(
        c,
        "batch",
        &json!({"batch": "lane-3", "changes": ["7072da6aee"]}),
    );
    line(
        c,
        "fixup",
        &json!({"batch": "lane-3", "n": 1, "repair": "r3"}),
    );
    let sentinel = |n: usize| {
        if n == 8 {
            owed(c, "lane: sentinel");
        }
    };
    // no runner, past the dead runner's grace: nothing but the sentinel
    let (got, sleeps) = run(c, false, &sentinel);
    assert_eq!(
        (got.unwrap(), sleeps),
        (vec!["lane: sentinel".to_owned()], 8)
    );
    let at = l7r_base::iso::parse("2026-11-28T03:00:00Z").unwrap();
    let got = run_live_at(c, at + FIXUP_STALL_S, &sentinel).unwrap();
    assert_eq!(got.len(), 1);
    assert!(got[0].starts_with(
        "lane: batch lane-3 has awaited its fix-up builder's commit for 180 minutes (repair r3"
    ));
    assert_eq!(
        run_live_at(c, at + FIXUP_STALL_S + 60.0, &sentinel).unwrap(),
        ["lane: sentinel"]
    );
}

// 461 T152: a held lane is a stated state. With `make lane-hold` standing, no runner is the hold's doing: neither the hand-ins
// queued under it nor a batch left open are said as a death, however far past the grace; once it is released the grace runs from
// the release, and what is still unserved is said.
#[test]
fn under_a_hold_no_runner_is_no_fault_and_the_grace_runs_from_the_release() {
    let t = TempDir::new("lane-wake-held");
    let c = t.path();
    let one = hand_in("T12", "a1b2c3d4e5f6", "2026-11-28T04:00:00Z");
    let waiting = || vec![one.clone()];
    let hold = l7r_lane::lane_hold::Hold {
        utc: "2026-11-28T03:30:00Z".to_owned(),
        reason: "a landing by hand".to_owned(),
        who: "the coordinator".to_owned(),
        wind_down: false,
    };
    l7r_lane::lane_hold::write(c, &hold).unwrap();
    // hand-ins wait and no runner serves them, far past the grace: quiet, ended only by a line
    let (got, _) = run_on(c, false, Some(&waiting), &|n| {
        if n == 20 {
            owed(c, "lane: held on");
        }
    });
    assert_eq!(got.unwrap(), ["lane: held on"]);
    // a batch left open under the hold: quiet too
    line(
        c,
        "batch",
        &json!({"batch": "461-1", "changes": ["a1b2c3d4e5f6"]}),
    );
    let (got, _) = run_on(c, false, Some(&waiting), &|n| {
        if n == 20 {
            line(c, "owed", &json!({"line": "lane: still held"}));
        }
    });
    assert_eq!(got.unwrap(), ["lane: still held"]);
    assert!(!log::read(c).to_vec().iter().any(|l| l["why"] == DEAD));
    // released at the tenth sleep with no runner started: the death said one grace later, six polls on
    let (got, sleeps) = run_on(c, false, Some(&waiting), &|n| {
        if n == 10 {
            assert_eq!(l7r_lane::lane_hold::remove(c), Ok(true));
        }
    });
    assert!(got.unwrap()[0].starts_with("lane: the runner is not running and batch 461-1 is open"));
    assert_eq!(sleeps, 16);
    // the same with no batch formed: the hand-ins queued under the hold are said unserved one grace after its release
    let t = TempDir::new("lane-wake-held-queued");
    let c = t.path();
    l7r_lane::lane_hold::write(c, &hold).unwrap();
    let (got, sleeps) = run_on(c, false, Some(&waiting), &|n| {
        if n == 10 {
            assert_eq!(l7r_lane::lane_hold::remove(c), Ok(true));
        }
    });
    assert!(got.unwrap()[0]
        .starts_with("lane: the runner is not running and 1 hand-in(s) wait with no batch formed"));
    assert_eq!(sleeps, 16);
}

// 461 T152 (its plan review): a hold forgotten after a landing by hand is not left to the coordinator's next turn. Once it is
// `LANE_HOLD_STALE_S` old with a hand-in waiting or a batch open under it, the wait says it once a hold - its age, holder and
// reason, what waits, `make lane-release`; a young hold, and a stale one nothing waits under, wake no one.
#[test]
fn a_hold_gone_stale_over_waiting_work_wakes_the_wait_once() {
    let t = TempDir::new("lane-wake-stale-hold");
    let c = t.path();
    let one = hand_in("T12", "a1b2c3d4e5f6", "2026-11-28T04:00:00Z");
    let ins = RefCell::new(Vec::new());
    let waiting = || ins.borrow().clone();
    let old = l7r_lane::lane_hold::Hold {
        utc: "1970-01-01T00:00:00Z".to_owned(),
        reason: "a landing by hand".to_owned(),
        who: "the coordinator".to_owned(),
        wind_down: false,
    };
    l7r_lane::lane_hold::write(c, &old).unwrap();
    // stale from the tenth sleep, nothing waiting under it: quiet, ended only by a line
    let (got, _) = run_on(c, false, Some(&waiting), &|n| {
        if n == 20 {
            owed(c, "lane: idle under it");
        }
    });
    assert_eq!(got.unwrap(), ["lane: idle under it"]);
    // a hand-in waits: young for nine sleeps, said at the tenth, when the hold is 1050 s old
    ins.borrow_mut().push(one);
    let (got, sleeps) = run_on(c, false, Some(&waiting), &|n| assert!(n < 50));
    assert_eq!(
        got.unwrap(),
        ["lane: the lane is still HELD (17 min, by the coordinator: a landing by hand) and 1 hand-in(s) wait under it, which no runner serves until it is released - make lane-release lifts the hold and starts the runner"]
    );
    assert_eq!(sleeps, 10);
    let last = log::read(c).to_vec().pop().unwrap();
    assert_eq!(
        (last["why"].as_str(), last["held_since"].as_str()),
        (Some(super::super::HOLD), Some("1970-01-01T00:00:00Z"))
    );
    // said once a hold: a re-armed wait blocks until another line, a batch left open under it too
    line(
        c,
        "batch",
        &json!({"batch": "461-1", "changes": ["a1b2c3d4e5f6"]}),
    );
    let (got, _) = run_on(c, false, Some(&waiting), &|n| {
        if n == 20 {
            owed(c, "lane: next");
        }
    });
    assert_eq!(got.unwrap(), ["lane: next"]);
    // another hold is another saying: phase 1 (no hand-ins asked), its time unread and so stale at once, the open batch under it
    std::fs::write(l7r_lane::lane_hold::path(c), "{").unwrap();
    let (got, sleeps) = run(c, false, &nothing);
    assert_eq!(
        got.unwrap(),
        ["lane: the lane is still HELD (since an unread time, by an unread holder: its file does not parse) and batch 461-1 is open under it, which no runner serves until it is released - make lane-release lifts the hold and starts the runner"]
    );
    assert_eq!(sleeps, 0);
    // both at once, as the function says them; a hold a second short of the bound says nothing
    let lane = log::read(c).to_vec();
    let young = l7r_lane::lane_hold::Hold {
        utc: "1970-01-01T00:10:00Z".to_owned(),
        ..old
    };
    let both = super::super::held_stale(&lane, &young, 3000.0, 1800.0, &waiting()).unwrap();
    assert!(both.contains("(40 min, by the coordinator: a landing by hand) and batch 461-1 is open and 1 hand-in(s) wait under it"));
    assert_eq!(
        super::super::held_stale(&lane, &young, 2399.0, 1800.0, &waiting()),
        None
    );
}

// RED FIRST (489 T23): with the switch `validation` `off` the runner parks an open batch (489 T08), so it writes no line by design,
// and it restarts no fix-up builder: lane-571, parked, woke the session with "has written no line for 45 minutes (carrying) with the
// runner alive". The wait reads a parked batch as no stall, silent or awaiting its fix-up, and says each again once the switch is on.
#[test]
fn validation_off_reads_a_parked_batch_as_no_stall() {
    let t = TempDir::new("lane-wake-validation");
    let c = &t.path().join(".git");
    std::fs::create_dir_all(c).unwrap();
    let switch = |to: &str| {
        std::fs::create_dir_all(t.path().join("docs/settings")).unwrap();
        let record = json!({"validation": {"state": to, "why": "the GM: main can wait", "who": "t", "utc": "2026-11-28T03:00:00Z"}});
        std::fs::write(t.path().join(l7r_lane::switches::FILE), record.to_string()).unwrap();
    };
    let sentinel = |n: usize| {
        if n == 3 {
            owed(c, "lane: sentinel");
        }
    };
    let at = l7r_base::iso::parse("2026-11-28T03:00:00Z").unwrap();
    line(c, "start", &json!({"pid": 7, "why": "make lane-start"}));
    line(
        c,
        "batch",
        &json!({"batch": "lane-571", "changes": ["bf68e5b8d8"]}),
    );
    line(
        c,
        "carry",
        &json!({"batch": "lane-571", "code": 0, "conflict": []}),
    );
    switch("off");
    // silent 50 minutes, parked: quiet
    assert_eq!(
        run_live_at(c, at + 3000.0, &sentinel).unwrap(),
        ["lane: sentinel"]
    );
    // awaiting its fix-up past that bound, parked: quiet
    line(
        c,
        "fixup",
        &json!({"batch": "lane-571", "n": 1, "repair": "r9"}),
    );
    assert_eq!(
        run_live_at(c, at + FIXUP_STALL_S + 60.0, &sentinel).unwrap(),
        ["lane: sentinel"]
    );
    // the switch on again: the fix-up's wait is said, as ever
    switch("on");
    let got = run_live_at(c, at + FIXUP_STALL_S + 60.0, &sentinel).unwrap();
    assert!(
        got[0].starts_with("lane: batch lane-571 has awaited its fix-up"),
        "{got:?}"
    );
}

// A batch awaiting its tier review is no dead runner's and no silence however long is its stall (464 T09; moved from the batch
// step's end-to-end tests, 494 T35).
#[test]
fn a_batch_awaiting_its_tier_review_is_neither_dead_nor_stalled() {
    let utc = "2026-11-30T05:00:01Z";
    let lane = [
        json!({"utc": utc, "event": "batch", "batch": "lane-1", "changes": []}),
        json!({"utc": utc, "event": "owed", "batch": "lane-1", "review": "/b.md"}),
    ];
    assert!(dead(&lane).is_none());
    assert!(super::super::stalled(&lane, 1.0e12, 1.0).is_none());
    // the same batch with no review owed is both
    assert!(dead(&lane[..1]).is_some());
    assert!(super::super::stalled(&lane[..1], 1.0e12, 1.0).is_some());
}

// RED FIRST (499 T88): at `run-dispatch` `runner` a failed step parks the batch and the runner lives on (499 T39), its own `owed`
// line saying so; the wait read its silence as a stall 45 minutes on, as it read lane-571's under the switch `validation` (489 T23).
// It reads the live runner's park as that switch's: quiet while it stands, and its silence counted from the `unparked` move once
// taken up, as from a runner's `start`. Would catch: a parked batch said again as a stall, or a batch taken up said stalled at once.
#[test]
fn a_batch_the_live_runner_parked_is_no_stall_and_its_silence_counts_from_its_unpark() {
    let t = TempDir::new("lane-wake-runner-park");
    let c = &t.path().join(".git");
    std::fs::create_dir_all(c).unwrap();
    let sentinel = |n: usize| {
        if n == 3 {
            owed(c, "lane: sentinel");
        }
    };
    let at = l7r_base::iso::parse("2026-11-28T03:00:00Z").unwrap();
    line(c, "start", &json!({"pid": 7, "why": "make lane-start"}));
    line(
        c,
        "batch",
        &json!({"batch": "lane-628", "changes": ["bf68e5b8d8"]}),
    );
    line(
        c,
        "carry",
        &json!({"batch": "lane-628", "code": 0, "conflict": []}),
    );
    line(
        c,
        "move",
        &json!({"move": crate::lines::PARKED, "pid": 7, "why": "error: refused"}),
    );
    // silent 50 minutes, parked: quiet
    assert_eq!(
        run_live_at(c, at + 3000.0, &sentinel).unwrap(),
        ["lane: sentinel"]
    );
    // taken up at 03:50Z: silent 10 minutes since, quiet; 50 minutes since, said
    let up = "2026-11-28T03:50:00Z";
    log::append(
        c,
        up,
        "move",
        &json!({"move": crate::lines::UNPARKED, "pid": 7, "why": "make lane-start"}),
    )
    .unwrap();
    assert_eq!(
        run_live_at(c, at + 3600.0, &sentinel).unwrap(),
        ["lane: sentinel"]
    );
    let got = run_live_at(c, at + 6000.0, &sentinel).unwrap();
    assert!(
        got[0].starts_with("lane: batch lane-628 has written no line for 50 minutes"),
        "{got:?}"
    );
}

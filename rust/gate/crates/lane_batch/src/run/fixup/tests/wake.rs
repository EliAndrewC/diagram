// The early fix-up's `owed` line and the wakes after it (491 T07, plan D4): who is told, and which builder is started, on a scratch
// clone with no repository. The early ask's ref is the kept end-to-end test's (`run::tests::stream::e2e`).

use super::*;

const AT: &str = "/a/lane-9-1.log";

fn asked() -> step::Asked {
    step::Asked {
        repair: "r1".to_owned(),
        name: "refs/l7r/batch/lane-9".to_owned(),
        brief: "make builder-brief X".to_owned(),
    }
}

// The early line of repair r1 owed in `l`, its head start asked where `lint` names its reds: the `owed` line written.
fn owed_early(l: &Lane, lint: Option<&head::Lint>) -> Value {
    let line = early_line(ID, (1, &strings(&["lib lint"]), AT), 1, &asked());
    let tree = l.common.join("land");
    owe_early(l, (ID, &tree), "r1", &line, (AT, lint)).unwrap();
    of(l.common, "owed").pop().unwrap()
}

#[test]
fn the_early_line_says_the_gate_still_runs_and_wakes_the_session_at_the_knob_s_session() {
    let t = TempDir::new("lane-early-session");
    let owed = owed_early(&lane(t.path()), None);
    assert_eq!(
        owed["line"],
        format!("lane: batch lane-9 red at attempt 1 in what one pass fixes (lib lint), its gate still running - nothing ejected, the batch open with its 1 change(s) carried at refs/l7r/batch/lane-9: ONE fix-up builder is owed now (repair r1, kind fixup), its one commit on top of that ref the batch's next attempt, taken once this attempt ends: {AT} - brief it: make builder-brief X")
    );
    assert!(owed.get("moved").is_none() && owed.get("deferred").is_none());
}

// 468 T206, T227: the head start made nothing here (no tree), so the builder starts at the early red.
#[test]
fn at_lane_dispatch_runner_the_early_line_starts_the_builder_unless_its_head_start_is_the_gate_s_end_s(
) {
    let d = dispatching("lane-early-runner", "#!/bin/sh\necho started\n");
    let env = d.env();
    let l = d.lane(&env);
    entry(&d.common, &["lib lint"]);
    // no head start asked beside the gate: the runner's to brief at its end, no session woken
    let held = owed_early(&l, None);
    assert_eq!(
        (&held["moved"], &held["deferred"]),
        (&json!(true), &json!(true))
    );
    let owed = owed_early(&l, Some(&head::Lint::default()));
    assert_eq!(owed["moved"], true);
    assert!(owed.get("deferred").is_none());
    assert_eq!(owed["builder"], d.pool.to_string_lossy().as_ref());
    assert_eq!(of(&d.common, "move")[0]["move"], "dispatch");
    assert!(l7r_lane::lane_wake::take_unread(&d.common).is_empty());
}

// 468 T30: a red reply recorded while the fix-up owed beside its review is still waited for joins that one repair, with one wake.
#[test]
fn a_red_reply_joins_the_early_fix_up_still_waited_for_with_one_wake_and_no_other() {
    let t = TempDir::new("lane-reply-after");
    let l = lane(t.path());
    let r = entry(t.path(), &["lib lint", "lib/a.txt cover-run"]);
    let asked = |early: bool| Batch {
        id: ID.to_owned(),
        changes: Vec::new(),
        lines: vec![json!({"event": KIND, "batch": ID, "repair": r, "base": "b0", "early": early})],
        state: BatchState::Fixing,
    };
    let reply = strings(&["review f1 scope"]);
    // a fix-up the attempt's end asked, and a reply with no finding open: nothing
    assert_eq!(reply_after(&l, &asked(false), &reply), Ok(()));
    assert_eq!(reply_after(&l, &asked(true), &[]), Ok(()));
    assert!(of(t.path(), "owed").is_empty());
    // said once, though every poll asks
    assert_eq!(reply_after(&l, &asked(true), &reply), Ok(()));
    assert_eq!(reply_after(&l, &asked(true), &reply), Ok(()));
    let wakes = of(t.path(), "owed");
    assert_eq!(wakes.len(), 1);
    assert_eq!(wakes[0]["appended"], json!(reply));
    let said = wakes[0]["line"].as_str().unwrap();
    let how = "its tier review's reply recorded red";
    assert!(said.contains(how), "{said}");
    let units = units_of(&entry_of(&l, &r));
    assert_eq!(
        units,
        ["lib lint", "lib/a.txt cover-run", "review f1 scope"]
    );
}

// 468 T87: a wake for reds appended before the runner's builder starts is held for its one brief; once it started, said as before.
#[test]
fn at_lane_dispatch_runner_an_appended_red_s_wake_is_held_until_the_builder_starts() {
    let w = dispatching(
        "lane-stream-runner-appended",
        "#!/bin/sh\necho \"$2\"\nexec sleep 30\n",
    );
    let env = w.env();
    let l = w.lane(&env);
    let added = ["lib cover-run".to_owned()];
    wake(&l, "lane-1", "r1", (&added, "its gate still running"), None).unwrap();
    let last = log::read(&w.common).to_vec().pop().unwrap();
    assert_eq!(
        (last["moved"].clone(), last["deferred"].clone()),
        (json!(true), json!(true))
    );
    let fields = json!({"batch": "lane-1", "repair": "r1", "line": "x", "builder": "/pool/t1"});
    log::append(&w.common, "2026-12-03T12:00:00Z", "owed", &fields).unwrap();
    wake(&l, "lane-1", "r1", (&added, "its gate still running"), None).unwrap();
    assert!(log::read(&w.common)
        .to_vec()
        .pop()
        .unwrap()
        .get("moved")
        .is_none());
    // 468 T92: once the runner's builder started (its line moved, its pid, output and tree) and its hand-in is in - here no `fixup`
    // line names a ref still at its base - a later wake rides its line, no session woken (468 T100: else it restarts, below)
    let fields = json!({"batch": "lane-1", "repair": "r1", "line": "x", "builder": "/pool/t1", "moved": true, "pid": 4242, "agent_log": "/a/lane-1.log"});
    log::append(&w.common, "2026-12-03T12:01:00Z", "owed", &fields).unwrap();
    wake(&l, "lane-1", "r1", (&added, "its gate still running"), None).unwrap();
    let last = log::read(&w.common).to_vec().pop().unwrap();
    assert_eq!(
        (
            last["moved"].clone(),
            last["pid"].clone(),
            last["builder"].clone(),
            last.get("deferred").is_none()
        ),
        (json!(true), json!(4242), json!("/pool/t1"), true)
    );
    assert!(last["line"]
        .as_str()
        .unwrap()
        .contains("after the runner's builder handed in or began to"));
    assert_eq!(last["appended"], json!(added));
}

// 468 T228 (468 T100's restart retired): reds appended to the repair while the runner's builder is at work RIDE its line - no
// builder stopped, none started, no session woken - and its hand-in names them (the land crate's `hand_in/fixup/later.rs` refuses
// a hand-in that leaves them), so the one fix-up still mends them; on 2026-12-05 the restart threw away 10.5 builder minutes in 6
// stops (`docs/records/measurements/2026-12-05/468-t220-fixup-time/results.md`).
#[test]
fn at_lane_dispatch_runner_an_appended_red_rides_the_builder_at_work_for_its_hand_in_to_name() {
    let w = dispatching(
        "lane-stream-runner-restart",
        "#!/bin/sh\necho \"$2\"\nexec sleep 30\n",
    );
    let pool = w.pool.clone();
    // the first builder, as the gate's end started it: alive, in the pool tree, the batch's marker on it
    let old = crate::dispatch::start_in(
        &w.common,
        &pool,
        "lane-1",
        &["sleep".to_owned(), "30".to_owned()],
    )
    .unwrap();
    let asked = json!({"batch": "lane-1", "n": 1, "repair": "r1", "base": "b", "ref": "refs/l7r/batch/lane-1"});
    log::append(&w.common, "2026-12-03T12:00:00Z", "fixup", &asked).unwrap();
    let fields = json!({"batch": "lane-1", "repair": "r1", "line": "x", "builder": pool.to_string_lossy(), "moved": true, "pid": old.pid, "agent_log": old.log.to_string_lossy()});
    log::append(&w.common, "2026-12-03T12:01:00Z", "owed", &fields).unwrap();
    let env = w.env();
    let l = w.lane(&env);
    let added = ["lib cover-run".to_owned()];
    wake(
        &l,
        "lane-1",
        "r1",
        (&added, "its tier review's reply"),
        None,
    )
    .unwrap();
    let proc = std::path::Path::new("/proc");
    // given the time a stop would take to land, the builder at work still lives
    std::thread::sleep(std::time::Duration::from_millis(300));
    let alive = l7r_lane::lane_wake::agent::lives(proc, u64::from(old.pid), "lane-1");
    let lines = log::read(&w.common).to_vec();
    let owed = lines
        .iter()
        .rev()
        .find(|l| l["event"] == "owed")
        .unwrap()
        .clone();
    let new = owed["pid"].as_u64().unwrap_or(0);
    crate::dispatch::builder::stop(&[old.pid]);
    assert!(alive, "the builder at work is never stopped");
    assert_eq!(new, u64::from(old.pid));
    assert_eq!(
        (owed["moved"].clone(), owed["builder"].clone()),
        (json!(true), json!(pool.to_string_lossy()))
    );
    assert_eq!(owed["appended"], json!(added));
    assert!(owed["line"].as_str().unwrap().contains(
        "while the runner's builder works on it: its hand-in is refused until it mends them"
    ));
    assert_ne!(lines.last().unwrap()["move"], "dispatch");
    assert!(l7r_lane::lane_wake::take_unread(&w.common).is_empty());
    // the builder ended with nothing handed in: a later red starts it again in its tree on the entry as it now stands (468 T100)
    let ended = (0..250).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        !l7r_lane::lane_wake::agent::lives(proc, u64::from(old.pid), "lane-1")
    });
    let more = ["lib lint".to_owned()];
    wake(&l, "lane-1", "r1", (&more, "its gate's end"), None).unwrap();
    let lines = log::read(&w.common).to_vec();
    let again = lines
        .iter()
        .rev()
        .find(|l| l["event"] == "owed")
        .unwrap()
        .clone();
    let started = u32::try_from(again["pid"].as_u64().unwrap_or(0)).unwrap_or(0);
    if started > 1 && started != old.pid {
        crate::dispatch::builder::stop(&[started]);
    }
    assert!(ended, "the old builder is gone");
    assert_ne!(started, old.pid);
    assert!(again["line"].as_str().unwrap().contains(
        "after the runner's builder ended with nothing handed in: restarted in its tree"
    ));
    assert_eq!(lines.last().unwrap()["move"], "dispatch");
}

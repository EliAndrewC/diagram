// Two waits on a gate in flight - a carry behind a running gate and a build slot the gate holds - booked to the batch whose
// gate it was; and a task carried into the clone that no landing has named yet, booked from its carry under a key of its own on
// the second tier.

use std::collections::HashMap;

use serde_json::json;

use super::super::super::events::{ts, Event};
use super::super::super::where_time::columns::{self, Window};
use super::lane::LaneRun;
use super::tests::{at, line, post, pre};
use super::tier::{Attempt, Batch, TIER};
use super::{book, Ledger, World, CARRY};

// A batch of `tasks`, landed, its one attempt `t0` to `t1` with its gate in flight over `gate`.
fn batch(tasks: &[&str], (t0, t1): (&str, &str), gate: (&str, &str)) -> Batch {
    Batch {
        feature: "451-x".to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        attempts: vec![Attempt {
            t0: ts(&at(t0)).unwrap(),
            t1: ts(&at(t1)).unwrap(),
            landed: true,
            gate: ts(&at(gate.1)).unwrap() - ts(&at(gate.0)).unwrap(),
            open: false,
            gates: vec![(ts(&at(gate.0)).unwrap(), ts(&at(gate.1)).unwrap())],
            tree: "c".to_owned(),
        }],
        carried: Vec::new(),
    }
}

// The ledger of `stream` and `aside`, with `batches`, the carries `carried` and the lane's runs `lanes`, over 00:00 to 06:00.
fn booked(
    stream: &[Event],
    aside: &[Event],
    batches: &[Batch],
    carried: &HashMap<String, String>,
    lanes: &[LaneRun],
) -> Ledger {
    let end = ts(&at("06:00")).unwrap();
    let (times, ids) = (HashMap::new(), HashMap::new());
    let w = Window {
        end,
        enqueued: &times,
        stopped: &ids,
        queued: &times,
        goal: "help",
    };
    let runs = columns::runs(stream, aside, &[], &w).unwrap();
    let world = World {
        stream: stream.into(),
        runs: &runs,
        commands: &HashMap::new(),
        agents: &[],
        pages: &[],
        window: (ts(&at("00:00")).unwrap(), end),
        batches,
        carried,
        lanes,
    };
    book(&world).unwrap()
}

// The (minutes, blocking) of `cat` under `task` (a task id, or a batch's or a pending carry's whole task name).
fn cell(l: &Ledger, task: &str, cat: &str) -> (f64, f64) {
    l.cells
        .iter()
        .filter(|((k, c, _), _)| k.1 == task && c == cat)
        .fold((0.0, 0.0), |(m, b), (_, c)| (m + c.min, b + c.block))
}

// A session carries T5 from 01:00 to 01:30 while the T1 batch's gate runs in the clone `c` from 00:50 to 02:00. Nothing merges
// into a tree while its gate runs, so the carry is the batch's, minutes and blocking, and never T5's: both where the gate
// refused it (a refusal writes no carry line, so its tree is unknown) and where its own line names the gate's tree.
#[test]
fn a_carry_held_behind_a_running_gate_is_the_batch_s() {
    let carry = json!({"make": "carry", "task": "T5"});
    let stream = |end: &str| {
        let mut out = post("01:30", "Bash", "cy", "", &carry);
        out.insert("ev", &json!(end));
        vec![
            line(&json!({"t": at("00:00"), "sid": "s", "ev": "UserPromptSubmit", "task": "T5"})),
            pre("01:00", "Bash", "cy", "", &carry),
            out,
            line(&json!({"t": at("01:40"), "sid": "s", "ev": "Stop", "task": "T5"})),
        ]
    };
    let refused = stream("PostToolUseFailure");
    let carried = HashMap::from([("cy".to_owned(), "451 T5".to_owned())]);
    let batches = [batch(&["T1"], ("00:45", "02:10"), ("00:50", "02:00"))];
    let l = booked(&refused, &[], &batches, &carried, &[]);
    assert_eq!(cell(&l, &format!("{TIER}T1"), CARRY), (30.0, 30.0));
    assert_eq!(cell(&l, "T5", CARRY), (0.0, 0.0));
    // a carry that ran, its line naming the gate's own tree
    let ran = stream("PostToolUse");
    let l = booked(&ran, &[carried_into("/x/c")], &batches, &carried, &[]);
    assert_eq!(cell(&l, &format!("{TIER}T1"), CARRY), (30.0, 30.0));
    // a carry with no gate in flight stays the task's it carried
    let free = [batch(&["T1"], ("02:45", "04:10"), ("02:50", "04:00"))];
    let l = booked(&refused, &[], &free, &carried, &[]);
    assert_eq!(cell(&l, "T5", CARRY), (30.0, 30.0));
}

// The carry's own line, written at its end (01:29): it carried into the tree `clone`.
fn carried_into(clone: &str) -> Event {
    line(
        &json!({"t": at("01:29"), "ev": "Phase", "src": "overlap", "step": "carry", "t0": at("01:10"), "t1": at("01:29"),
        "make": "carry", "sid": "s", "clone": clone, "code": 0}),
    )
}

// Three carries that no gate held, each staying the task's it carried: one that ran beside a gate in another tree (a lane
// run's, which holds the lane's tree `c-land` and not the clone `c`); one with no line of its own, its tree unknown, that did
// not fail; and one that failed with its line naming another tree (a carry stopped on a conflict).
#[test]
fn a_carry_no_gate_held_stays_the_task_s() {
    let carry = json!({"make": "carry", "task": "T5"});
    let stream = |end: &str| {
        let mut out = post("01:30", "Bash", "cy", "", &carry);
        out.insert("ev", &json!(end));
        vec![
            line(&json!({"t": at("00:00"), "sid": "s", "ev": "UserPromptSubmit", "task": "T5"})),
            pre("01:00", "Bash", "cy", "", &carry),
            out,
            line(&json!({"t": at("01:40"), "sid": "s", "ev": "Stop", "task": "T5"})),
        ]
    };
    let carried = HashMap::from([("cy".to_owned(), "451 T5".to_owned())]);
    let lanes = [LaneRun {
        tree: "c-land".to_owned(),
        batch: "lane-1".to_owned(),
        n: 1,
        t0: ts(&at("00:50")).unwrap(),
        t1: ts(&at("02:00")).unwrap(),
    }];
    let t7 = batch(&["T7"], ("00:55", "02:00"), ("05:00", "05:01"));
    let lane_key = format!("{TIER}T7");
    for (end, aside) in [
        ("PostToolUse", vec![carried_into("/x/c")]),
        ("PostToolUse", Vec::new()),
        ("PostToolUseFailure", vec![carried_into("/x/c")]),
    ] {
        let l = booked(
            &stream(end),
            &aside,
            std::slice::from_ref(&t7),
            &carried,
            &lanes,
        );
        assert_eq!(cell(&l, "T5", CARRY), (30.0, 30.0), "{end} {aside:?}");
        assert_eq!(cell(&l, &lane_key, CARRY), (0.0, 0.0), "{end} {aside:?}");
    }
    // the lane's own tree named: held
    let l = booked(
        &stream("PostToolUse"),
        &[carried_into("/x/c-land")],
        &[t7],
        &carried,
        &lanes,
    );
    assert_eq!(cell(&l, &lane_key, CARRY), (30.0, 30.0));
}

// A test run of T1's from 01:00 to 02:00 waits for a build slot from 01:10 to 01:40 while the T7 batch's gate - here a lane run,
// 01:20 to 03:00 - holds one: the 20 s of the wait under the gate are the batch's, the 10 s before it T1's.
#[test]
fn a_slot_wait_while_a_gate_holds_a_build_slot_is_the_batch_s() {
    let test = json!({"make": "rust-test", "named": 1});
    let stream = vec![
        line(&json!({"t": at("00:00"), "sid": "s", "ev": "UserPromptSubmit"})),
        pre("01:00", "Bash", "b1", "", &test),
        post("02:00", "Bash", "b1", "", &test),
        line(&json!({"t": at("02:10"), "sid": "s", "ev": "Stop"})),
    ];
    let aside = vec![line(
        &json!({"t": at("01:40"), "ev": "Phase", "src": "rust", "step": "slot-wait",
        "t0": at("01:10"), "t1": at("01:40"), "make": "rust-test", "sid": "s"}),
    )];
    // the lane's run attempted the T7 batch: its landing's attempt starts inside the run
    let lanes = [LaneRun {
        tree: "c-land".to_owned(),
        batch: "lane-1".to_owned(),
        n: 1,
        t0: ts(&at("01:20")).unwrap(),
        t1: ts(&at("03:00")).unwrap(),
    }];
    let mut t7 = batch(&["T7"], ("01:25", "03:00"), ("05:00", "05:01"));
    t7.attempts[0].gates.clear();
    let l = booked(&stream, &aside, &[t7], &HashMap::new(), &lanes);
    assert_eq!(
        cell(&l, &format!("{TIER}T7"), columns::SLOT_WAIT),
        (20.0, 20.0)
    );
    assert_eq!(cell(&l, "T1", columns::SLOT_WAIT), (10.0, 10.0));
    // the run's other seconds stay T1's
    assert_eq!(cell(&l, "T1", "tests"), (30.0, 30.0));
    // a gate starting after the wait ends cuts the run's window there: the piece holding no wait books nothing
    let t7 = batch(&["T7"], ("01:25", "03:00"), ("01:50", "01:55"));
    let l = booked(&stream, &aside, &[t7], &HashMap::new(), &lanes);
    assert_eq!(
        cell(&l, &format!("{TIER}T7"), columns::SLOT_WAIT),
        (20.0, 20.0)
    );
}

// T5 carried at 01:10 and named by no landing yet (its landing after the window): its time from the carry on is a key of its own
// on the second tier, never its own table's; before the carry, its own.
#[test]
fn a_task_carried_that_no_landing_names_yet_is_the_second_tier_s_from_its_carry() {
    let carry = json!({"make": "carry", "task": "T5"});
    let t5 = json!({"task": "T5"});
    let stream = vec![
        line(&json!({"t": at("00:00"), "sid": "s", "ev": "UserPromptSubmit", "task": "T5"})),
        pre("00:30", "Read", "r0", "", &t5),
        post("00:31", "Read", "r0", "", &t5),
        pre("01:00", "Bash", "cy", "", &carry),
        post("01:10", "Bash", "cy", "", &carry),
        pre("01:20", "Read", "r1", "", &t5),
        post("01:30", "Read", "r1", "", &t5),
        line(&json!({"t": at("01:40"), "sid": "s", "ev": "Stop", "task": "T5"})),
    ];
    let carried = HashMap::from([("cy".to_owned(), "451 T5".to_owned())]);
    let l = booked(&stream, &[], &[], &carried, &[]);
    let pending = format!("{TIER}T5 (carried, no landing yet)");
    // the turn from the carry's end to the Read and the Read's own second
    assert_eq!(
        cell(&l, &pending, "main session: reading code"),
        (20.0, 20.0)
    );
    assert_eq!(cell(&l, "T5", "main session: reading code"), (31.0, 31.0));
    // the carry itself is the task's: its own table ends at it
    assert_eq!(cell(&l, "T5", CARRY), (10.0, 10.0));
}

// Red if a later carry of a task counted in place of its first: a landing sent back is carried again, and the time between the two is the
// second tier's. The carries are read in no order, so six later ones stand beside the first. A carry with no run of its own counts none.
#[test]
fn a_task_carried_again_is_the_second_tier_s_from_its_first_carry() {
    let (carry, t5) = (
        json!({"make": "carry", "task": "T5"}),
        json!({"task": "T5"}),
    );
    let mut stream = vec![
        line(&json!({"t": at("00:00"), "sid": "s", "ev": "UserPromptSubmit", "task": "T5"})),
        pre("01:00", "Bash", "c0", "", &carry),
        post("01:10", "Bash", "c0", "", &carry),
        pre("01:20", "Read", "r1", "", &t5),
        post("01:30", "Read", "r1", "", &t5),
    ];
    for i in 1..7 {
        let id = format!("c{i}");
        stream.push(pre(&format!("01:{}", 34 + 2 * i), "Bash", &id, "", &carry));
        stream.push(post(&format!("01:{}", 35 + 2 * i), "Bash", &id, "", &carry));
    }
    stream.push(line(
        &json!({"t": at("01:50"), "sid": "s", "ev": "Stop", "task": "T5"}),
    ));
    let ids = (0..7).map(|i| format!("c{i}")).chain(["gone".to_owned()]);
    let carried = ids.map(|id| (id, "451 T5".to_owned())).collect();
    let l = booked(&stream, &[], &[], &carried, &[]);
    let pending = format!("{TIER}T5 (carried, no landing yet)");
    assert_eq!(
        cell(&l, &pending, "main session: reading code"),
        (20.0, 20.0)
    );
    assert_eq!(cell(&l, "T5", "main session: reading code"), (0.0, 0.0));
}

// The landing's gate lines are each attempt's gates in flight; an attempt in flight with no gate line yet is its whole span.
#[test]
fn an_attempt_keeps_its_gate_spans() {
    let phase = |step: &str, t0: &str, t1: &str, more: &serde_json::Value| {
        let mut v = json!({"t": at(t1), "ev": "Phase", "src": "land", "step": step, "t0": at(t0), "t1": at(t1), "feature": "451-x"});
        for (k, x) in more.as_object().unwrap() {
            v[k] = x.clone();
        }
        v.as_object().unwrap().clone().into()
    };
    let aside = vec![
        phase("gate", "00:50", "01:20", &json!({"clone": "/x/c"})),
        phase(
            "end",
            "00:45",
            "01:30",
            &json!({"tasks": ["T1"], "landed": true, "clone": "/x/c"}),
        ),
    ];
    let runs = columns::Runs::default();
    let got = super::super::tiers::batches((&[], &aside), &runs, &HashMap::new(), &[]).unwrap();
    let span = |a: &str, b: &str| (ts(&at(a)).unwrap(), ts(&at(b)).unwrap());
    assert_eq!(got[0].attempts[0].gates, vec![span("00:50", "01:20")]);
    // the tree its gate held: its clone's directory name
    assert_eq!(got[0].attempts[0].tree, "c");
}

// A landing in flight has no end line, and its gate's tree is read from the line its first step wrote: a carry that names that tree
// is the batch's, and one into another tree the task's. A line of another session, or of an earlier landing, names no tree of it.
#[test]
fn a_landing_in_flight_holds_the_tree_its_first_line_names() {
    let (land, carry) = (
        json!({"make": "land", "task": "T1"}),
        json!({"make": "carry", "task": "T5"}),
    );
    let launched = json!({"make": "land", "task": "T1", "bg": "bgland"});
    let stream = [
        line(&json!({"t": at("00:00"), "sid": "s", "ev": "UserPromptSubmit", "task": "T5"})),
        pre("00:44", "Bash", "ld", "", &land),
        post("00:45", "Bash", "ld", "", &launched),
        pre("01:00", "Bash", "cy", "", &carry),
        post("01:30", "Bash", "cy", "", &carry),
        line(&json!({"t": at("01:40"), "sid": "s", "ev": "Stop", "task": "T5"})),
    ];
    let cheap = |sid: &str, t0: &str, clone: &str| {
        line(
            &json!({"t": at("00:50"), "ev": "Phase", "src": "land", "step": "cheap", "t0": at(t0), "t1": at("00:50"),
            "make": "land", "sid": sid, "clone": clone}),
        )
    };
    let carried = HashMap::from([("cy".to_owned(), "451 T5".to_owned())]);
    for (into, held) in [("/x/c", 30.0), ("/x/other", 0.0)] {
        let aside = [
            cheap("z", "00:46", "/x/other"),
            cheap("s", "00:30", "/x/other"),
            cheap("s", "00:46", "/x/c"),
            carried_into(into),
        ];
        let (times, ids) = (HashMap::new(), HashMap::new());
        let w = Window {
            end: ts(&at("06:00")).unwrap(),
            enqueued: &times,
            stopped: &ids,
            queued: &times,
            goal: "help",
        };
        let runs = columns::runs(&stream, &aside, &[], &w).unwrap();
        let batches =
            super::super::tiers::batches((&stream, &aside), &runs, &HashMap::new(), &[]).unwrap();
        assert_eq!(batches[0].attempts[0].tree, "c");
        let l = booked(&stream, &aside, &batches, &carried, &[]);
        let got = (
            cell(&l, &format!("{TIER}T1"), CARRY).0,
            cell(&l, "T5", CARRY).0,
        );
        assert_eq!(got, (held, 30.0 - held), "{into}");
    }
}

// The lane's computed states (feature 461 T11, moved here by T63): each state of data-model.md for a hand-in and a batch.

use std::collections::BTreeSet;

use serde_json::{json, Value};

use super::{
    batches, hand_ins, names, on_lane, own, state, state_of, waiting_unasked, Batch, BatchState,
    DoneLines, HandIn, HandInState, World, OPEN_FIELD, REVIEW_FIELD,
};

const A: &str = "aaaaaaaaaa1111111111111111111111111111111";
const B: &str = "bbbbbbbbbb2222222222222222222222222222222";
const C: &str = "cccccccccc3333333333333333333333333333333";

fn done(utc: &str, detail: &str, commit: &str) -> Value {
    json!({"utc": utc, "event": "done", "tree": "/t", "detail": detail, "commit": commit, "handed_in": true})
}

#[test]
fn hand_ins_are_the_handed_in_done_lines_one_a_commit_and_only_those_still_the_lane_s() {
    let pool = vec![
        json!({"utc": "u0", "event": "take", "detail": "461 T01"}),
        json!({"utc": "u1", "event": "done", "detail": "461 T01", "commit": C}),
        done("u2", "461 T01,T02", A),
        done("u3", "461 T01,T02", A),
        done("u4", "no-tasks", B),
        json!({"utc": "u5", "event": "done", "detail": "461 T03", "handed_in": true}),
        {
            let mut l = done("u6", "451 T09", B);
            l["repair_of"] = json!("r3");
            l
        },
    ];
    let all = hand_ins(&pool);
    assert_eq!(
        all,
        vec![
            HandIn {
                feature: "461".into(),
                tasks: vec!["T01".into(), "T02".into()],
                commit: A.into(),
                at: "u2".into(),
                repair_of: None,
                build_half: false
            },
            HandIn {
                feature: "451".into(),
                tasks: vec!["T09".into()],
                commit: B.into(),
                at: "u6".into(),
                repair_of: Some("r3".into()),
                build_half: false
            },
        ]
    );
    // A's ref stands; B's is gone and only a log line by its short sha keeps it the lane's; with neither it is off the lane
    let refs: BTreeSet<String> = [A.to_owned()].into();
    let log = vec![json!({"event": "run", "batch": "451-1", "set": [&B[..10]]})];
    assert_eq!(on_lane(all.clone(), &refs, &log).len(), 2);
    assert_eq!(on_lane(all, &refs, &[]).len(), 1);
}

fn states(lines: &[Value]) -> BatchState {
    state_of(lines)
}

// One line of batch `461-1`: its event and its further fields.
fn ev(e: &str, more: Value) -> Value {
    let mut l = json!({"event": e, "batch": "461-1"});
    for (k, v) in serde_json::from_value::<serde_json::Map<String, Value>>(more).unwrap() {
        l[k] = v;
    }
    l
}

#[test]
fn a_batch_s_state_is_read_from_its_lines_in_order() {
    let mut lines = vec![ev("batch", json!({"changes": [A, B]}))];
    assert_eq!(states(&lines), BatchState::Carrying);
    lines.push(ev("carry", json!({"code": 0})));
    assert_eq!(states(&lines), BatchState::Gating(1));
    lines.push(ev("run", json!({"code": 1})));
    assert_eq!(states(&lines), BatchState::Halving);
    lines.push(ev("attribute", json!({"how": "record"})));
    assert_eq!(states(&lines), BatchState::Halving);
    lines.push(ev(
        "eject",
        json!({"change": A, "repair": "r1", "why": "red"}),
    ));
    assert_eq!(states(&lines), BatchState::Gating(2));
    lines.push(ev("owed", json!({"line": "x"})));
    assert_eq!(states(&lines), BatchState::Gating(2));
    // held for the session, then taken by a step (464 T82): gating, never still awaiting
    lines.push(ev("owed", json!({"line": "x", "review": "r.md"})));
    assert_eq!(states(&lines), BatchState::Reviewing);
    lines.push(ev("taken", json!({"why": "review"})));
    assert_eq!(states(&lines), BatchState::Gating(2));
    lines.push(ev("run", json!({"code": 0})));
    assert_eq!(states(&lines), BatchState::Pushing);
    lines.push(ev("push", json!({"code": 0})));
    assert_eq!(states(&lines), BatchState::Pushing);
    lines.push(ev("landed", json!({"landed": [B], "ejected": [A]})));
    assert_eq!(states(&lines), BatchState::Landed);
    assert_eq!(
        states(&[
            ev("batch", json!({})),
            ev("stop", json!({"why": "arbiter"}))
        ]),
        BatchState::Stopped
    );
}

#[test]
fn a_snapshot_batch_s_arbiter_hold_stays_open() {
    // 477 T242: a snapshot batch's change ejected and held for the round arbiter writes a `stop` line, then its `revert` on the
    // candidate, and the rest runs again - open, gating its next attempt (lane-354's lines, 2026-12-09T03:51Z-03:53Z)
    let held = [
        ev("batch", json!({"mode": "snapshot", "changes": [A, B]})),
        ev("owed", json!({"line": "x", REVIEW_FIELD: "r.md"})),
        ev("taken", json!({"why": "review"})),
        ev("run", json!({"n": 1, "code": 2})),
        ev(
            "eject",
            json!({"change": B, "repair": null, "why": "refusal", "arbiter": "ask:t"}),
        ),
        ev(
            "stop",
            json!({"why": "arbiter", "trigger": "ask:t", "held": [B]}),
        ),
        ev("revert", json!({"reverted": B, "to": C})),
        ev("owed", json!({"line": "x"})),
    ];
    assert_eq!(states(&held), BatchState::Gating(2));
    // the hand-in path's arbiter stop, no revert after it, still ends the batch
    assert_eq!(states(&held[..6]), BatchState::Stopped);
    // 477 T244: the snapshot hold's own `stop` line is marked [`OPEN_FIELD`] - the batch goes on, its revert on the candidate made
    // or not (`held_out`, 468 T176, writes only an `owed` line after it): gating, never stopped
    let mut marked = held[..6].to_vec();
    marked[5][OPEN_FIELD] = json!(true);
    marked.push(ev("owed", json!({"line": "x"})));
    assert_eq!(states(&marked), BatchState::Gating(2));
}

#[test]
fn a_batch_s_later_attempts_are_read_from_their_lines() {
    // the first attempt's batch, carry and red run, as `a_batch_s_state_is_read_from_its_lines_in_order` opens
    let lines = [
        ev("batch", json!({"changes": [A, B]})),
        ev("carry", json!({"code": 0})),
        ev("run", json!({"code": 1})),
    ];
    // 461 T120: a `fixup` line awaits the fix-up's commit, its owed line changes nothing, and the next attempt's carry gates again
    let mut fixing = lines[..3].to_vec();
    fixing.push(ev("fixup", json!({"n": 1, "repair": "r1"})));
    fixing.push(ev("owed", json!({"line": "x"})));
    assert_eq!(states(&fixing), BatchState::Fixing);
    fixing.push(ev("carry", json!({"code": 0})));
    assert_eq!(states(&fixing), BatchState::Gating(2));
    assert_eq!(BatchState::Fixing.to_string(), "awaiting its fix-up");
    // 461 T127: a `flaky` line whose set runs again gates the next attempt; one that only narrowed the red changes nothing
    let mut flaky = lines[..3].to_vec();
    flaky.push(ev("flaky", json!({"n": 1, "again": false})));
    assert_eq!(states(&flaky), BatchState::Halving);
    flaky.push(ev("flaky", json!({"n": 1, "again": true})));
    assert_eq!(states(&flaky), BatchState::Gating(2));
    // 461 T117: an `again` line (the ledger row's refusal before the push) gates the next attempt
    let mut again = lines[..3].to_vec();
    again.push(ev("again", json!({"n": 1, "why": "ledger"})));
    assert_eq!(states(&again), BatchState::Gating(2));
    // 464 T19: an `owed` line carrying `review` (464 T09's hold) awaits the tier review; a plain owed line does not, and the
    // attempt's `run` line reads as any other
    let mut reviewing = lines[..1].to_vec();
    reviewing.push(ev(
        "owed",
        json!({"line": "x", REVIEW_FIELD: "l7r-lane/reviews/461-1.md"}),
    ));
    assert_eq!(states(&reviewing), BatchState::Reviewing);
    reviewing.push(ev("owed", json!({"line": "y"})));
    assert_eq!(states(&reviewing), BatchState::Reviewing);
    reviewing.push(ev("run", json!({"code": 0})));
    assert_eq!(states(&reviewing), BatchState::Pushing);
    assert_eq!(
        BatchState::Reviewing.to_string(),
        "awaiting its tier review"
    );
    let shown: Vec<String> = [
        BatchState::Carrying,
        BatchState::Gating(3),
        BatchState::Halving,
        BatchState::Pushing,
        BatchState::Landed,
        BatchState::Stopped,
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    assert_eq!(
        shown,
        ["carrying", "gating 3", "halving", "pushing", "landed", "stopped"]
    );
}

#[test]
fn batches_gather_their_own_lines_from_their_batch_line_on() {
    let log = vec![
        json!({"event": "start", "pid": 1}),
        json!({"event": "carry", "batch": "461-0", "code": 0}),
        json!({"event": "batch", "batch": "461-1", "changes": [A]}),
        json!({"event": "batch", "batch": "451-1", "changes": [B, C]}),
        json!({"event": "carry", "batch": "461-1", "code": 0}),
        json!({"event": "stop", "batch": "451-1", "why": "arbiter"}),
    ];
    let all = batches(&log);
    assert_eq!(all.len(), 2);
    assert_eq!((all[0].id.as_str(), all[0].lines.len()), ("461-1", 2));
    assert_eq!(all[0].changes, [A]);
    assert_eq!(all[0].state, BatchState::Gating(1));
    assert!(all[0].open());
    assert_eq!(all[1].changes, [B, C]);
    assert_eq!(all[1].state, BatchState::Stopped);
    assert!(!all[1].open());
}

fn hand_in(feature: &str, tasks: &[&str], commit: &str) -> HandIn {
    HandIn {
        feature: feature.into(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        commit: commit.into(),
        at: String::new(),
        repair_of: None,
        build_half: false,
    }
}

// Each of data-model.md's five states of a hand-in, and the order they are asked in.
#[test]
fn a_hand_in_s_state_is_the_first_of_the_data_model_s_order_that_holds() {
    let ask = |h: &HandIn, all: &[HandIn], main: &[&str], log: &[Value]| {
        let on_main: BTreeSet<String> = main.iter().map(|s| (*s).to_owned()).collect();
        let b: Vec<Batch> = batches(log);
        state(
            h,
            &World {
                hand_ins: all,
                all,
                on_main: &on_main,
                log,
                batches: &b,
            },
        )
    };
    let a = hand_in("461", &["T01"], A);
    let b = hand_in("461", &["T02"], B);
    let all = vec![a.clone(), b.clone()];
    assert_eq!(ask(&a, &all, &[], &[]), HandInState::Waiting);
    // on origin/main by the carried rule, or listed by a landed line though its object is gone
    assert_eq!(ask(&a, &all, &[A], &[]), HandInState::Landed);
    let landed = json!({"event": "landed", "batch": "461-1", "landed": [&A[..10]], "ejected": []});
    assert_eq!(ask(&a, &all, &[], &[landed.clone()]), HandInState::Landed);
    assert_eq!(ask(&b, &all, &[], &[landed]), HandInState::Waiting);
    // a later hand-in of the same feature sharing a task; another feature's, or an earlier one, supersedes nothing
    let later = hand_in("461", &["T09", "T01"], C);
    let other = hand_in("451", &["T01"], C);
    assert_eq!(
        ask(&a, &[a.clone(), later.clone()], &[], &[]),
        HandInState::Superseded
    );
    assert_eq!(
        ask(&later, &[a.clone(), later.clone()], &[], &[]),
        HandInState::Waiting
    );
    assert_eq!(ask(&a, &[a.clone(), other], &[], &[]), HandInState::Waiting);
    // in an open batch; ejected once the last line naming it is its ejection
    let formed = json!({"event": "batch", "batch": "461-1", "changes": [A, B]});
    let eject =
        json!({"event": "eject", "batch": "461-1", "change": A, "repair": "r1", "why": "red"});
    assert_eq!(
        ask(&a, &all, &[], &[formed.clone()]),
        HandInState::InBatch("461-1".into())
    );
    let log = [formed.clone(), eject.clone()];
    assert_eq!(ask(&a, &all, &[], &log), HandInState::Ejected("r1".into()));
    // still ejected once its batch's `landed` line lists it among the ejected (461 T15); a landed line not listing it changes nothing
    let ended = json!({"event": "landed", "batch": "461-1", "landed": [], "ejected": [A]});
    let ended_log = [formed.clone(), eject.clone(), ended];
    assert_eq!(
        ask(&a, &all, &[], &ended_log),
        HandInState::Ejected("r1".into())
    );
    let mention =
        json!({"event": "landed", "batch": "461-1", "landed": [], "ejected": [], "set": [A]});
    assert_eq!(
        ask(&a, &all, &[], &[formed.clone(), mention]),
        HandInState::Waiting
    );
    assert_eq!(
        ask(&b, &all, &[], &log),
        HandInState::InBatch("461-1".into())
    );
    // an ejection with no repair named says so empty; a stopped batch holds none of its changes
    let bare = json!({"event": "eject", "batch": "461-1", "change": A});
    assert_eq!(
        ask(&a, &all, &[], &[formed.clone(), bare]),
        HandInState::Ejected(String::new())
    );
    let stop = json!({"event": "stop", "batch": "461-1", "why": "arbiter"});
    assert_eq!(
        ask(&b, &all, &[], &[formed.clone(), stop.clone()]),
        HandInState::Waiting
    );
    // held by the tripwire (461 T18): its ejection names no repair but the round arbiter's trigger, and the stop holds it no less
    let held = json!({"event": "eject", "batch": "461-1", "change": A, "repair": null, "why": "red", "arbiter": "ask:lane-T01"});
    assert_eq!(
        ask(&a, &all, &[], &[formed, held, stop]),
        HandInState::Ejected("ask:lane-T01".into())
    );
    let shown: Vec<String> = [
        HandInState::Landed,
        HandInState::Superseded,
        HandInState::Ejected("ask:lane-T01".into()),
        HandInState::Ejected("r2".into()),
        HandInState::InBatch("461-3".into()),
        HandInState::OnClosingHalf,
        HandInState::Waiting,
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    assert_eq!(
        shown,
        [
            "landed",
            "superseded",
            "ejected -> the round arbiter ask:lane-T01",
            "ejected -> repair r2",
            "in batch 461-3",
            "waiting on its closing half",
            "waiting"
        ]
    );
}

// 461 T90: a hand-in is a build half's where its tree's last brief for its holder since the tree was held says `build-half` - a
// brief of another holder, of another tree, or before the tree was taken again says nothing - and a build half's state is
// `waiting on its closing half` until a later hand-in of its task supersedes it, an open batch or an ejection still read first.
#[test]
fn a_build_half_s_hand_in_waits_on_its_closing_half() {
    let line = |event: &str, tree: &str, detail: &str, kind: Option<&str>| {
        let mut l = json!({"utc": "u", "event": event, "tree": tree, "detail": detail});
        if let Some(k) = kind {
            l["kind"] = json!(k);
        }
        l
    };
    let d = |tree: &str, detail: &str, commit: &str| {
        let mut l = line("done", tree, detail, None);
        l["commit"] = json!(commit);
        l["handed_in"] = json!(true);
        l
    };
    let pool = vec![
        line("take", "/t1", "461 T01", None),
        line("brief", "/t1", "461 T01", Some("build-half")),
        line("brief", "/t2", "461 T02", Some("build-half")),
        line("brief", "/t1", "461 T09", None),
        d("/t1", "461 T01", A),
        line("take", "/t1", "461 T02", None),
        line("take", "/t2", "461 T02", None),
        line("brief", "/t2", "461 T02", Some("fix")),
        d("/t2", "461 T02", B),
        d("/t1", "461 T02", C),
    ];
    let all = hand_ins(&pool);
    let halves: Vec<bool> = all.iter().map(|h| h.build_half).collect();
    assert_eq!(halves, [true, false, false]);
    let ask = |h: &HandIn, all: &[HandIn], log: &[Value]| {
        let b = batches(log);
        let none = BTreeSet::new();
        let w = World {
            hand_ins: all,
            all,
            on_main: &none,
            log,
            batches: &b,
        };
        state(h, &w)
    };
    let half = &all[0];
    assert_eq!(ask(half, &all, &[]), HandInState::OnClosingHalf);
    // an open batch that formed before T90 still holds it; an ejection is still read as one
    let formed = json!({"event": "batch", "batch": "461-1", "changes": [A]});
    assert_eq!(
        ask(half, &all, &[formed.clone()]),
        HandInState::InBatch("461-1".into())
    );
    let eject = json!({"event": "eject", "batch": "461-1", "change": A, "repair": "r1"});
    assert_eq!(
        ask(half, &all, &[formed, eject]),
        HandInState::Ejected("r1".into())
    );
    // its closing half's hand-in supersedes it; the Stop rule's waiting reads neither the half nor what superseded it as waiting
    let close = d(
        "/t1",
        "461 T01",
        "ffffffffff6666666666666666666666666666666",
    );
    let mut both = pool.clone();
    both.extend([line("take", "/t1", "461 T01", None), close]);
    let all = hand_ins(&both);
    assert_eq!(ask(&all[0], &all, &[]), HandInState::Superseded);
    assert_eq!(ask(&all[3], &all, &[]), HandInState::Waiting);
    let refs: BTreeSet<String> = [A.to_owned()].into();
    assert!(waiting_unasked(&hand_ins(&pool), &refs, &[]).is_empty());
}

// 461 T53: an earlier hand-in an open batch names stays `in batch` though a later hand-in of its task exists - the batch's line
// carries the earlier sha and lands it (D14) - and the later one waits; once the batch ejects or stops it, the later one supersedes it.
#[test]
fn an_open_batch_s_change_is_in_batch_though_a_later_hand_in_of_its_task_exists() {
    let a = hand_in("461", &["T01"], A);
    let later = hand_in("461", &["T01"], C);
    let all = vec![a.clone(), later.clone()];
    let formed = json!({"event": "batch", "batch": "461-4", "changes": [A]});
    let ask = |h: &HandIn, log: &[Value]| {
        let b = batches(log);
        state(
            h,
            &World {
                hand_ins: &all,
                all: &all,
                on_main: &BTreeSet::new(),
                log,
                batches: &b,
            },
        )
    };
    assert_eq!(
        ask(&a, &[formed.clone()]),
        HandInState::InBatch("461-4".into())
    );
    assert_eq!(ask(&later, &[formed.clone()]), HandInState::Waiting);
    let eject = json!({"event": "eject", "batch": "461-4", "change": A, "repair": "r1"});
    assert_eq!(ask(&a, &[formed.clone(), eject]), HandInState::Superseded);
    let stop = json!({"event": "stop", "batch": "461-4"});
    assert_eq!(ask(&a, &[formed, stop]), HandInState::Superseded);
}

// A sha is named by its whole or a prefix of seven characters or more, never a shorter one.
#[test]
fn a_commit_is_named_by_a_prefix_of_seven_or_more() {
    assert!(names(A, &A[..7]));
    assert!(names(&A[..10], A));
    assert!(!names(A, &A[..6]));
    assert!(!names(A, B));
}

// 461 T63: a later hand-in of the task supersedes an earlier one though it has left the lane (its ref deleted by its carry), and
// the waiting ones with `origin/main` not asked are the lane's, read through the one assembly the Stop rule and the wake share.
#[test]
fn a_later_hand_in_off_the_lane_supersedes_and_the_waiting_are_read_with_origin_main_not_asked() {
    let pool = [
        done("u1", "461 T01", A),
        done("u2", "461 T01", B),
        done("u3", "451 T02", C),
    ];
    let all = hand_ins(&pool);
    let stopped = [
        json!({"event": "batch", "batch": "461-1", "changes": [A]}),
        json!({"event": "stop", "batch": "461-1"}),
    ];
    let b = batches(&stopped);
    let lane = on_lane(all.clone(), &BTreeSet::new(), &stopped);
    assert_eq!(lane.len(), 1);
    let w = World {
        hand_ins: &lane,
        all: &all,
        on_main: &BTreeSet::new(),
        log: &stopped,
        batches: &b,
    };
    assert_eq!(state(&all[0], &w), HandInState::Superseded);
    assert!(waiting_unasked(&all, &BTreeSet::new(), &stopped).is_empty());
    // the later one's ref and C's stand: those two wait, in the pool's order
    let refs: BTreeSet<String> = [B.to_owned(), C.to_owned()].into();
    let waits: Vec<String> = waiting_unasked(&all, &refs, &stopped)
        .into_iter()
        .map(|h| h.commit)
        .collect();
    assert_eq!(waits, [B, C]);
}

// 461 T136, plan D21: EJECTED IS ASKED BEFORE LANDED. A change reverted on `staging` stays in the ancestry, so the ref reads it held;
// the last line settling its fate is its `eject`, which a later batch or snapshot line listing the chain does not undo, and a
// `landed` line listing it as landed does.
#[test]
fn an_ejected_change_is_not_landed_though_the_ref_holds_it() {
    use super::{ejected, held_and_not_ejected, less_ejected};
    let revert =
        json!({"event": "revert", "branch": "refs/heads/staging", "reverted": A, "to": "r"});
    let eject =
        json!({"event": "eject", "batch": "check-1", "change": A, "repair": "r7", "why": "red"});
    let later = json!({"event": "batch", "batch": "461-2", "changes": [A, B]});
    assert!(!ejected(A, &[]));
    assert!(!ejected(A, &[revert.clone()]));
    assert!(ejected(A, &[revert.clone(), eject.clone()]));
    assert!(ejected(&A[..10], &[eject.clone()]));
    assert!(ejected(A, &[eject.clone(), later.clone()]));
    assert!(!ejected(B, &[eject.clone(), later.clone()]));
    let out = json!({"event": "landed", "batch": "461-1", "landed": [], "ejected": [&A[..10]]});
    assert!(ejected(A, &[out]));
    let took = json!({"event": "landed", "batch": "461-3", "landed": [A], "ejected": []});
    assert!(!ejected(A, &[eject.clone(), took.clone()]));
    assert!(held_and_not_ejected(A, true, &[eject.clone(), took]));
    assert!(!held_and_not_ejected(A, true, &[eject.clone()]));
    assert!(!held_and_not_ejected(B, false, &[]));
    let held: BTreeSet<String> = [A.to_owned(), B.to_owned()].into();
    assert_eq!(
        less_ejected(held, &[revert.clone(), eject.clone()]),
        [B.to_owned()].into()
    );
    // the state: held by the ref (on `on_main`) and ejected reads ejected, not landed
    let a = hand_in("461", &["T01"], A);
    let all = vec![a.clone()];
    let on_main: BTreeSet<String> = [A.to_owned()].into();
    let log = [revert, eject, later];
    let b = batches(&log);
    let w = World {
        hand_ins: &all,
        all: &all,
        on_main: &on_main,
        log: &log,
        batches: &b,
    };
    assert_eq!(state(&a, &w), HandInState::Ejected("r7".to_owned()));
}

// 470 T95: the reads through one [`super::Mentions`] and one pass for `superseded` - `states`, `Mentions::ejected`, `on_lane`,
// `less_ejected` - answer as the plain scans of the whole log do, over a log naming its commits whole, by a ten-character prefix,
// by a prefix shorter than seven (which names nothing) and under every key `mentions` reads, with a commit handed in twice.
#[test]
fn the_indexed_reads_answer_as_the_plain_scans_do() {
    use super::{ejected, less_ejected, states, superseded, Mentions};
    const D: &str = "aaaaaaaaaa4444444444444444444444444444444";
    const F: &str = "ffffffffff6666666666666666666666666666666";
    let log = [
        json!({"event": "batch", "batch": "461-1", "changes": [A, &B[..10]]}),
        json!({"event": "eject", "batch": "461-1", "change": A, "repair": "r1", "why": "red"}),
        json!({"event": "run", "batch": "461-1", "set": [&B[..7], "aaaaa"]}),
        json!({"event": "landed", "batch": "461-1", "landed": [&B[..10]], "ejected": [A]}),
        json!({"event": "batch", "batch": "461-2", "changes": [C]}),
        json!({"event": "eject", "batch": "461-2", "change": &D[..10], "arbiter": "ask:lane-T04"}),
        json!({"event": "landed", "batch": "461-3", "landed": [A], "ejected": []}),
        json!({"event": "stop", "batch": "461-2", "why": "arbiter"}),
        // an open batch: the indexed read's in-batch step (lane_log.rs's `state_by`, as `states` asks it) is reached
        json!({"event": "batch", "batch": "461-4", "changes": [&F[..10]]}),
    ];
    let all = vec![
        hand_in("461", &["T01"], A),
        hand_in("461", &["T02"], B),
        hand_in("461", &["T03"], C),
        hand_in("461", &["T04"], D),
        hand_in(
            "461",
            &["T03", "T05"],
            "eeeeeeeeee5555555555555555555555555555555",
        ),
        hand_in("461", &["T02"], B),
        hand_in("461", &["T06"], F),
    ];
    let on_main: BTreeSet<String> = [C.to_owned()].into();
    let b = batches(&log);
    for cut in 0..=log.len() {
        let log = &log[..cut];
        let w = World {
            hand_ins: &all,
            all: &all,
            on_main: &on_main,
            log,
            batches: &b,
        };
        let plain: Vec<HandInState> = all.iter().map(|h| state(h, &w)).collect();
        assert_eq!(states(&w), plain, "the log cut at {cut}");
        let index = Mentions::new(log);
        for h in &all {
            for c in [&h.commit[..], &h.commit[..10], &h.commit[..5]] {
                assert_eq!(index.ejected(c, log), ejected(c, log), "{c} at {cut}");
            }
            let later = all
                .iter()
                .skip_while(|o| o.commit != h.commit)
                .skip(1)
                .any(|o| o.shares(h));
            assert_eq!(superseded(h, &all), later);
        }
        let plain_lane: Vec<HandIn> = all
            .iter()
            .filter(|h| log.iter().any(|l| super::mentions(l, &h.commit)))
            .cloned()
            .collect();
        assert_eq!(on_lane(all.clone(), &BTreeSet::new(), log), plain_lane);
        let held: BTreeSet<String> = all.iter().map(|h| h.commit.clone()).collect();
        let plain_held: BTreeSet<String> =
            held.iter().filter(|c| !ejected(c, log)).cloned().collect();
        assert_eq!(less_ejected(held, log), plain_held);
    }
    // the states differ across the cases the log holds, so the comparison above is not of one state alone
    let w = World {
        hand_ins: &all,
        all: &all,
        on_main: &on_main,
        log: &log,
        batches: &b,
    };
    let seen: BTreeSet<String> = states(&w).iter().map(ToString::to_string).collect();
    assert!(seen.len() >= 3, "{seen:?}");
    assert!(seen.contains("in batch 461-4"), "{seen:?}");
}

// 461 T136, D21 step 3's rules (i)-(iii): a task's NEWEST hand-in, ejected, with its repair; a later hand-in of the task answers it.
#[test]
fn a_task_s_ejected_hand_in_is_its_newest_one_ejected() {
    use super::ejected_task;
    let pool = [done("u1", "461 T01", A), done("u2", "461 T02,T03", B)];
    let all = hand_ins(&pool);
    let eject =
        json!({"event": "eject", "batch": "check-1", "change": B, "repair": "r4", "why": "red"});
    let log = [eject];
    assert_eq!(ejected_task(&all, &log, "461", "T01"), None);
    let (h, repair) = ejected_task(&all, &log, "461", "T03").expect("T03's hand-in is ejected");
    assert_eq!((h.commit.as_str(), repair.as_str()), (B, "r4"));
    assert_eq!(ejected_task(&all, &log, "451", "T03"), None);
    assert_eq!(ejected_task(&all, &log, "461", "T09"), None);
    let again = hand_ins(&[pool[0].clone(), pool[1].clone(), done("u3", "461 T03", C)]);
    assert_eq!(ejected_task(&again, &log, "461", "T03"), None);
    assert!(ejected_task(&again, &log, "461", "T02").is_some());
}

// 464 T97: a repair answered moot is named by its `moot` line of the pool's log - the line's reason - and by nothing else: a done
// line's `repair_of` (a repair built) is no moot answer, and a moot line of another repair or with no reason answers none.
#[test]
fn a_moot_repair_is_named_by_its_moot_line() {
    use super::mooted;
    let pool = [
        done("u1", "461 T01", A),
        json!({"utc": "u2", "event": "done", "detail": "461 T01", "commit": B, "repair_of": "r4"}),
        json!({"utc": "u3", "event": "moot", "repair_of": "r5", "moot": "its code is on origin/main"}),
        json!({"utc": "u4", "event": "moot", "repair_of": "r6", "moot": ""}),
    ];
    assert_eq!(mooted(&pool, "r5"), Some("its code is on origin/main"));
    assert_eq!(mooted(&pool, "r4"), None);
    assert_eq!(mooted(&pool, "r6"), None);
    assert_eq!(mooted(&pool, "r7"), None);
    assert_eq!(mooted(&pool, ""), None);
}

// 465 T04: a repair is answered on main by a done line naming it in `repair_of` whose commit main holds - an integrate repair's,
// handed nothing in - and by no other line: a hand-in of no repair, a moot line, a done line of another repair or none.
#[test]
fn a_repair_is_answered_on_main_by_its_done_commit_on_main() {
    use super::answered_on_main;
    let pool = [
        done("u1", "461 T01", A),
        json!({"utc": "u2", "event": "done", "detail": "461 T01", "commit": B, "repair_of": "r4"}),
        json!({"utc": "u3", "event": "moot", "repair_of": "r5", "moot": "its code is on origin/main"}),
    ];
    let main = |c: &str| c == B;
    // one closure for "main holds every commit", asked once where it answers, so the line it stands on is reached
    let all = |_: &str| true;
    assert!(answered_on_main(&pool, "r4", main));
    assert!(answered_on_main(&pool, "r4", all));
    assert!(!answered_on_main(&pool, "r4", |c: &str| c == A));
    assert!(!answered_on_main(&pool, "r5", all));
    assert!(!answered_on_main(&pool, "r6", all));
    assert!(!answered_on_main(&pool, "", all));
}

// 464 T129: a hand-in's `<feature>:<task>` is that feature's task, a bare id the hand-in's own; a malformed one is left as written.
#[test]
fn a_qualified_task_of_a_hand_in_is_read_as_its_own_feature_s() {
    let h = hand_in("462", &["T621", "464:T82", "462:T05"], A);
    let owned: Vec<(String, String)> = h.owned();
    let pairs: Vec<(&str, &str)> = owned
        .iter()
        .map(|(f, t)| (f.as_str(), t.as_str()))
        .collect();
    assert_eq!(pairs, [("462", "T621"), ("464", "T82"), ("462", "T05")]);
    assert_eq!(own("462", ":T01"), ("462", ":T01"));
    // a later hand-in of 464's T82 shares it with the repair's; 462's T82 does not
    assert!(hand_in("464", &["T82"], B).shares(&h));
    assert!(!hand_in("462", &["T82"], B).shares(&h));
    assert!(!hand_in("464", &["T621"], B).shares(&h));
    assert!(super::superseded(
        &h,
        &[h.clone(), hand_in("464", &["T82"], B)]
    ));
    assert_eq!(own("462", "464:"), ("462", "464:"));
}

// 464 T129, finding f71 of lane-41's review: a repair spanning features (`462 T621,464:T82`, filed under 462 once 464's T82 was
// ejected, 464 T111) is the newest hand-in of 464's T82, so it answers that ejection - and the tick of 464 T82 it lands is not
// refused - while 462's own T82 is none of its tasks.
#[test]
fn a_repair_spanning_features_answers_the_other_feature_s_ejected_task() {
    use super::ejected_task;
    let pool = [done("u1", "464 T82", A), done("u2", "462 T82", C)];
    let eject =
        json!({"event": "eject", "batch": "check-1", "change": A, "repair": "r9", "why": "red"});
    let log = [eject];
    let before = hand_ins(&pool);
    let (h, repair) =
        ejected_task(&before, &log, "464", "T82").expect("464 T82's hand-in is ejected");
    assert_eq!((h.commit.as_str(), repair.as_str()), (A, "r9"));
    let after = hand_ins(&[
        pool[0].clone(),
        pool[1].clone(),
        done("u3", "462 T621,464:T82", B),
    ]);
    assert_eq!(ejected_task(&after, &log, "464", "T82"), None);
    assert_eq!(ejected_task(&after, &log, "462", "T82"), None);
    // the spanning hand-in, ejected in its turn, is 464 T82's newest and ejected
    let again =
        [json!({"event": "eject", "batch": "check-2", "change": B, "repair": "r10", "why": "red"})];
    let (h, repair) = ejected_task(&after, &again, "464", "T82").expect("the repair is ejected");
    assert_eq!((h.commit.as_str(), repair.as_str()), (B, "r10"));
    assert!(ejected_task(&after, &again, "462", "T621").is_some());
    assert_eq!(ejected_task(&after, &again, "462", "464:T82"), None);
}

// GUARD_EDIT_OK: feature 470 T142 - the split parse's tests
// A JSON-lines text past two parts: objects, a torn line, a line not an object, a blank, CRLF ends and a multi-byte character.
fn log_text(lines: usize) -> String {
    let mut text = String::new();
    for i in 0..lines {
        let line = match i % 7 {
            3 => "{\"event\": \"done\", \"detail\": \"torn".to_owned(),
            4 => "[1, 2]".to_owned(),
            5 => String::new(),
            6 => format!("{{\"i\": {i}, \"why\": \"stra\u{df}e\"}}\r"),
            _ => format!(
                "{{\"i\": {i}, \"event\": \"done\", \"detail\": \"461 T{i:02}\", \"pad\": \"{}\"}}",
                "x".repeat(i % 40)
            ),
        };
        text.push_str(&line);
        text.push('\n');
    }
    text
}

#[test]
fn the_split_parse_reads_the_lines_and_their_order_the_one_thread_reads() {
    let one = |t: &str| -> Vec<Value> {
        t.lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .filter(Value::is_object)
            .collect()
    };
    let text = log_text(20_000);
    assert!(text.len() > 4 * super::PART_BYTES, "{}", text.len());
    assert!(super::parts(&text, super::PART_BYTES, 8).len() > 2);
    let got = super::parse_lines(&text);
    assert_eq!(got.len(), 11_429);
    assert_eq!(got, one(&text));
    // below two parts' bytes, the caller's thread alone
    let small = log_text(50);
    assert_eq!(super::parts(&small, super::PART_BYTES, 8).len(), 1);
    assert_eq!(super::parse_lines(&small), one(&small));
    assert!(super::parse_lines("").is_empty());
    let file = std::env::temp_dir().join(format!("470-t142-lines-{}.jsonl", std::process::id()));
    std::fs::write(&file, &text).unwrap();
    assert_eq!(super::lines_of(&file), got);
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn every_part_ends_at_a_line_s_end_and_the_parts_are_the_text() {
    let text = "aaaa\nbb\ncccccc\nd\neeeeeeee\nf";
    for (least, most) in [(1, 8), (3, 3), (5, 2), (100, 8), (0, 0)] {
        let parts = super::parts(text, least, most);
        assert_eq!(parts.concat(), text, "{least} {most}");
        let ended = parts.iter().rev().skip(1).all(|p| p.ends_with('\n'));
        assert!(ended && parts.len() <= most.max(1), "{parts:?}");
    }
    assert_eq!(
        super::parts(text, 1, 8),
        ["aaaa\n", "bb\ncccccc\n", "d\neeeeeeee\n", "f"]
    );
    // a last line past the cut, no `\n` after it: one part
    assert_eq!(super::parts("ab\ncdefghij", 5, 2), ["ab\ncdefghij"]);
    // a text ending at a line's end: no empty part after it
    assert_eq!(super::parts("abc\nde\n", 1, 8), ["abc\n", "de\n"]);
    assert!(super::parts("", 1, 8).is_empty());
}

// GUARD_EDIT_OK: feature 468 T230 - fix-up r264 (lane-220): the threaded parse's fallbacks, which no test reached
// A thread no machine can start: a stack of 1 EiB (its `pthread_create` refused, `EAGAIN`).
fn unstartable() -> std::thread::Builder {
    std::thread::Builder::new().stack_size(1 << 60)
}

// A part's lines as numbers, each line's length.
fn lengths(part: &str) -> Vec<Value> {
    // GUARD_EDIT_OK: feature 468 T230 - fix-up r264: `on_threads` takes `Value`s alone
    part.lines().map(|l| Value::from(l.len())).collect()
}

#[test]
fn a_part_whose_thread_cannot_start_is_run_on_the_caller_s_thread_in_its_place() {
    let parts = ["a\nbb\n", "ccc\n", "dddd"];
    assert_eq!(
        super::on_threads(&parts, lengths, unstartable),
        [1, 2, 3, 4]
    );
    assert_eq!(
        super::on_threads(&parts, lengths, std::thread::Builder::new),
        [1, 2, 3, 4]
    );
}

// A part's parse that panics on the part `boom`.
fn panics_on_boom(part: &str) -> Vec<Value> {
    // GUARD_EDIT_OK: feature 468 T230 - fix-up r264: `on_threads` takes `Value`s alone
    assert_ne!(part, "boom", "the part's own panic");
    vec![Value::from(part.len())]
}

#[test]
fn a_part_s_panic_on_its_thread_is_raised_again_on_the_caller_s() {
    let raised = std::panic::catch_unwind(|| {
        super::on_threads(&["ok", "boom"], panics_on_boom, std::thread::Builder::new)
    })
    .unwrap_err();
    let said = raised.downcast_ref::<String>().cloned().unwrap_or_default();
    assert!(said.contains("the part's own panic"), "{said}");
}

// GUARD_EDIT_OK: feature 477 T356 - a slow guard: the lines a reader names kept whole, in order, the rest never parsed
// 477 T356: the lines holding a token are kept whole and in order - a token twice in a line, two tokens in one, the torn last line
// with no newline - and a text with none keeps nothing.
#[test]
fn the_lines_holding_a_token_are_kept_whole_in_order() {
    let text = "{\"batch\":\"b\",\"set\":[]}\n{\"event\":\"run\"}\n{\"set\":1,\"set\":2}\n{\"change\":\"x\"";
    assert_eq!(
        super::kept_lines(text, &["\"batch\"", "\"set\"", "\"change\""]),
        "{\"batch\":\"b\",\"set\":[]}\n{\"set\":1,\"set\":2}\n{\"change\":\"x\""
    );
    assert_eq!(super::kept_lines(text, &["\"knob\""]), "");
    assert_eq!(super::kept_lines("", &["\"set\""]), "");
    let dir = l7r_base::tempdir::TempDir::new("kept-lines");
    let file = dir.path().join("log.jsonl");
    std::fs::write(&file, text).unwrap();
    assert_eq!(
        super::lines_with(&file, &["\"run\""]),
        vec![json!({"event": "run"})]
    );
}

// 490 T69: a ref's name for a task is its own feature's, with no `:` in it, which git refuses.
// GUARD_EDIT_OK: feature 490 T69 - a test of the ref's name alone
#[test]
fn a_task_s_ref_is_named_by_its_own_feature() {
    assert_eq!(super::ref_name("490", "T69"), "490-T69");
    assert_eq!(super::ref_name("490", "489:T80"), "489-T80");
}

// 477 T161: a repair's done line that hands nothing in is read among the hand-ins, owning no task.
#[test]
fn a_fix_up_s_done_line_is_a_hand_in_of_no_task_where_fix_ups_are_asked() {
    let mut fix = done("u2", "461 T01,T02", B);
    fix["handed_in"] = json!(false);
    fix["repair_of"] = json!("r4");
    let pool = [done("u1", "461 T01", A), fix];
    assert_eq!(hand_ins(&pool).len(), 1);
    let all = super::hand_ins_and_fix_ups(&pool);
    assert_eq!(all.len(), 2);
    assert_eq!((all[1].commit.as_str(), all[1].tasks.len()), (B, 0));
    assert_eq!(all[1].repair_of.as_deref(), Some("r4"));
}

// 470 T135: the pool's moots and its repairs' commits, each gathered in one pass.
#[test]
fn the_moots_and_the_repairs_commits_are_gathered_in_one_pass() {
    let moot = |r: &str, why: &str| json!({"event": "moot", "repair_of": r, "moot": why});
    let built = |r: &str, c: &str| json!({"event": "done", "repair_of": r, "commit": c});
    let pool = [
        moot("r5", "on main"),
        moot("r6", " "),
        moot("", "on main"),
        built("r4", A),
        built("r4", B),
        done("u1", "461 T01", C),
    ];
    assert_eq!(super::moots(&pool), BTreeSet::from(["r5"]));
    let answers = super::answers(&pool);
    assert_eq!(answers.len(), 1);
    assert_eq!(answers["r4"], [A, B]);
}

// 477 T257: the repair a commit's last `eject` line names, read through the log's index.
#[test]
fn an_ejected_commit_s_repair_is_read_through_the_index() {
    let eject =
        |r: &str| json!({"event": "eject", "batch": "b", "change": A, "repair": r, "why": "red"});
    let log = [eject("r1"), eject("r2")];
    let index = super::Mentions::new(&log);
    assert_eq!(index.ejected_repair(A, &log).as_deref(), Some("r2"));
    assert_eq!(index.ejected_repair(B, &log), None);
}

// 499 T81: the repair a tree's last brief names is read till a brief naming none, or a new hold of the tree.
#[test]
fn a_tree_s_briefed_repair_is_its_last_brief_s_since_its_hold() {
    let line = |event: &str, tree: &str, repair: &str| json!({"event": event, "tree": tree, "detail": "499 T1", "kind": "fix", "repair": repair});
    let mut d = DoneLines::default();
    d.fold(&line("brief", "/t/b1", "r7"));
    d.fold(&line("brief", "/t/b2", "r8"));
    assert_eq!(d.repair_briefed("/t/b1"), Some("r7"));
    assert_eq!(d.repair_briefed("/t/b3"), None);
    assert_eq!(d.repairs_briefed(), ["r7", "r8"].into());
    d.fold(&line("brief", "/t/b1", ""));
    d.fold(&line("take", "/t/b2", ""));
    assert!(d.repairs_briefed().is_empty());
}

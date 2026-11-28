//! D5's batch (feature 461 T14, T101): every waiting hand-in in order, whatever its feature, each cut - a hand-in held behind an open
//! batch, the knob where one is set - and the lane's own id counting up.

use std::collections::BTreeSet;

use serde_json::json;

use super::{form, next_id, LANE_MAX};
use crate::log::{self, HandIn, World};

fn h(feature: &str, tasks: &[&str], commit: &str) -> HandIn {
    HandIn {
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        commit: commit.to_owned(),
        at: String::new(),
        repair_of: None,
        build_half: false,
    }
}

fn formed(hand_ins: &[HandIn], lane: &[serde_json::Value], max: usize) -> Vec<String> {
    let on_main = BTreeSet::new();
    let batches = log::batches(lane);
    let w = World {
        hand_ins,
        all: hand_ins,
        on_main: &on_main,
        log: lane,
        batches: &batches,
    };
    form(&w, max).iter().map(|h| h.commit.clone()).collect()
}

/// A BUILD HALF'S HAND-IN FORMS NO BATCH (461 T90): 461 T36's build half on the lane, as the pool's log wrote it (its `brief` line's
/// `kind`), waits on its closing half - the other feature's hand-in after it is the batch, not held behind it - and the closing
/// half's hand-in, superseding it, is the batch. 462 T321's build half formed batch 462-4 alone and stopped the lane on its tick.
#[test]
fn a_build_half_s_hand_in_waits_on_its_closing_half_and_forms_no_batch() {
    const BUILD: &str = "c736496d82221e0a6d0452b5998882dc04f42c7f";
    const OTHER: &str = "dddddddddd4444444444444444444444444444444";
    const CLOSE: &str = "eeeeeeeeee5555555555555555555555555555555";
    let pool_line = |event: &str, tree: &str, detail: &str| json!({"utc": "u", "event": event, "tree": tree, "detail": detail});
    let done = |tree: &str, detail: &str, commit: &str| {
        let mut l = pool_line("done", tree, detail);
        l["commit"] = json!(commit);
        l["handed_in"] = json!(true);
        l
    };
    let brief = |tree: &str, detail: &str, kind: &str| {
        let mut l = pool_line("brief", tree, detail);
        l["kind"] = json!(kind);
        l
    };
    let mut pool = vec![
        pool_line("take", "/t271", "461 T36"),
        brief("/t271", "461 T36", "build-half"),
        done("/t271", "461 T36", BUILD),
        pool_line("release", "/t271", "461 T36"),
        pool_line("take", "/t269", "462 T9"),
        brief("/t269", "462 T9", "fix"),
        done("/t269", "462 T9", OTHER),
    ];
    let all = log::hand_ins(&pool);
    assert_eq!(formed(&all, &[], LANE_MAX), [OTHER]);
    // the closing half, on the same tree taken again, hands in: it supersedes the build half and is the batch
    pool.extend([
        pool_line("take", "/t271", "461 T36"),
        brief("/t271", "461 T36", "closing-half"),
        done("/t271", "461 T36", CLOSE),
    ]);
    let all = log::hand_ins(&pool);
    let lane = [
        json!({"event": "batch", "batch": "462-1", "changes": [OTHER]}),
        json!({"event": "landed", "batch": "462-1", "landed": [OTHER]}),
    ];
    assert_eq!(formed(&all, &lane, LANE_MAX), [CLOSE]);
}

/// EVERYTHING WAITING, WHATEVER ITS FEATURE (461 T101, FR-004 as amended 2026-11-28): the queue 462-5 met at 06:17Z - 462, 461,
/// 462 x7, 461 - is one batch where the one-feature cut made five (1, 1, 6, 1, 1), and no count cuts it.
#[test]
fn a_batch_is_every_waiting_hand_in_in_order_whatever_its_feature() {
    let all = [
        h("461", &["T1"], "aaaaaaa1"),
        h("461", &["T2"], "aaaaaaa2"),
        h("451", &["T9"], "bbbbbbb1"),
        h("461", &["T3"], "aaaaaaa3"),
    ];
    let every = ["aaaaaaa1", "aaaaaaa2", "bbbbbbb1", "aaaaaaa3"];
    assert_eq!(formed(&all, &[], LANE_MAX), every);
    // the knob still cuts where one is set
    assert_eq!(formed(&all, &[], 3), every[..3]);
    // nothing waiting: no batch
    assert!(formed(&[], &[], LANE_MAX).is_empty());
    // a landed batch takes its changes off the waiting: the next is the rest
    let lane = [
        json!({"event": "batch", "batch": "lane-1", "changes": ["aaaaaaa1", "aaaaaaa2"]}),
        json!({"event": "landed", "batch": "lane-1", "landed": ["aaaaaaa1", "aaaaaaa2"]}),
    ];
    assert_eq!(formed(&all, &lane, LANE_MAX), every[2..]);
    // the interleaved queue of 2026-11-28T06:17Z, ten hand-ins of two features: one batch, past the old cap of six
    let features = [
        "462", "461", "462", "462", "462", "462", "462", "462", "462", "461",
    ];
    let queue: Vec<HandIn> = (0..10)
        .map(|i| h(features[i], &[&format!("T{i}")], &format!("ccccccc{i}")))
        .collect();
    assert_eq!(formed(&queue, &[], LANE_MAX).len(), 10);
}

/// THE CUT AT A HELD HAND-IN IS BY FEATURE AND TASK, IN A MIXED BATCH TOO (461 T101, D14): an open batch of two features holds the
/// later hand-in of each of its tasks, and another feature's task of the same id goes on.
#[test]
fn a_mixed_open_batch_holds_each_of_its_tasks_later_hand_ins_by_feature() {
    let all = [
        h("461", &["T1"], "aaaaaaa1"),
        h("462", &["T1"], "bbbbbbb1"),
        h("451", &["T1"], "ccccccc1"),
        h("462", &["T1"], "bbbbbbb2"),
        h("451", &["T2"], "ccccccc2"),
    ];
    let lane = [json!({"event": "batch", "batch": "lane-1", "changes": ["aaaaaaa1", "bbbbbbb1"]})];
    assert_eq!(formed(&all, &lane, LANE_MAX), ["ccccccc1"]);
}

#[test]
fn a_hand_in_of_a_task_an_open_batch_carries_waits_until_it_ends() {
    let all = [
        h("461", &["T1"], "aaaaaaa1"),
        h("461", &["T2"], "aaaaaaa2"),
        h("461", &["T3"], "aaaaaaa3"),
        h("461", &["T2"], "aaaaaaa4"),
    ];
    // T2's first hand-in is in an open batch: its second (which supersedes it) is held, and cuts the batch after T3
    let lane = [json!({"event": "batch", "batch": "461-1", "changes": ["aaaaaaa2"]})];
    assert_eq!(formed(&all, &lane, LANE_MAX), ["aaaaaaa1", "aaaaaaa3"]);
    // the oldest waiting held: no batch forms, since nothing lands ahead of it
    let lane = [json!({"event": "batch", "batch": "461-1", "changes": ["aaaaaaa1"]})];
    let later = [h("461", &["T1"], "aaaaaaa1"), h("461", &["T1"], "aaaaaaa5")];
    assert!(formed(&later, &lane, LANE_MAX).is_empty());
    // another feature's task of the same name is not held
    let other = [h("461", &["T1"], "aaaaaaa1"), h("451", &["T1"], "bbbbbbb1")];
    let lane = [json!({"event": "batch", "batch": "461-1", "changes": ["aaaaaaa1"]})];
    assert_eq!(formed(&other, &lane, LANE_MAX), ["bbbbbbb1"]);
}

/// A batch's id is no feature's (461 T101): `lane-<n>`, counted past every `lane-` batch line; the one-feature ids of before
/// (`461-2`) are no part of the count and never collide with it.
#[test]
fn a_batch_s_id_is_the_lane_s_and_counts_up() {
    assert_eq!(next_id(&[]), "lane-1");
    let lane = [
        json!({"event": "batch", "batch": "461-2"}),
        json!({"event": "batch", "batch": "lane-7"}),
        json!({"event": "batch", "batch": "lane-3"}),
        json!({"event": "run", "batch": "lane-9"}),
        json!({"event": "batch", "batch": "lane-x"}),
        json!({"event": "batch"}),
    ];
    assert_eq!(next_id(&lane), "lane-8");
}

/// D14's end of an open batch (461 T26): a later hand-in of a task the open batch carries waits; the batch landing the earlier, the
/// later is the next batch (carried on top of it); the batch ejecting the earlier, the later supersedes it, is the next batch, and the
/// ejected one's repair entry reads as closed - though the later was handed in while the batch was still open, before the eject.
#[test]
fn an_open_batch_s_end_lands_a_later_hand_in_of_its_task_on_top_or_has_it_supersede_the_ejected() {
    const ONE: &str = "aaaaaaaaaa1111111111111111111111111111111";
    const TWO: &str = "aaaaaaaaaa2222222222222222222222222222222";
    let all = [h("461", &["T1"], ONE), h("461", &["T1"], TWO)];
    let state = |lane: &[serde_json::Value], commit: &str| {
        let on_main = BTreeSet::new();
        let batches = log::batches(lane);
        let w = World {
            hand_ins: &all,
            all: &all,
            on_main: &on_main,
            log: lane,
            batches: &batches,
        };
        log::state(all.iter().find(|x| x.commit == commit).unwrap(), &w)
    };
    let formed_ = json!({"event": "batch", "batch": "461-1", "changes": [ONE]});
    // open: the later waits, and no batch forms ahead of it
    assert!(formed(&all, &[formed_.clone()], LANE_MAX).is_empty());
    // landed: the later is the next batch, on top of it
    let landed = [
        formed_.clone(),
        json!({"event": "landed", "batch": "461-1", "landed": [ONE], "ejected": []}),
    ];
    assert_eq!(state(&landed, ONE), log::HandInState::Landed);
    assert_eq!(formed(&all, &landed, LANE_MAX), [TWO]);
    // ejected: the later supersedes it and is the next batch
    let ejected = [
        formed_,
        json!({"event": "eject", "batch": "461-1", "change": ONE, "repair": "r1", "why": "red"}),
        json!({"event": "landed", "batch": "461-1", "landed": [], "ejected": [ONE]}),
    ];
    assert_eq!(state(&ejected, ONE), log::HandInState::Superseded);
    assert_eq!(formed(&all, &ejected, LANE_MAX), [TWO]);
    // ...and its repair entry is closed by the later hand-in, made at 03:02 while the batch ran, before the 03:05 eject
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-batch-supersede");
    let common = dir.path();
    let entry = crate::repairs::Entry {
        feature: "461-landing-lane".into(),
        tasks: vec!["T1".into()],
        kind: "fix".into(),
        ejected: vec![ONE.into()],
        batch: "461-1".into(),
        why: "red".into(),
        units: Vec::new(),
        attempt: "a.log".into(),
    };
    let id = crate::repairs::file(common, "2026-11-28T03:05:00Z", &entry).unwrap();
    let eject = json!({"batch": "461-1", "change": ONE, "repair": id, "why": "red"});
    log::append(common, "2026-11-28T03:05:00Z", "eject", &eject).unwrap();
    let done = |utc: &str, commit: &str| json!({"utc": utc, "event": "done", "tree": "/t", "detail": "461 T1", "commit": commit, "handed_in": true});
    let pool = common.join(l7r_shared::builder_queue::LOG);
    std::fs::write(&pool, format!("{}\n", done("2026-11-28T03:00:00Z", ONE))).unwrap();
    assert_eq!(log::repairs_open(common), [id.clone()]);
    let both = format!(
        "{}\n{}\n",
        done("2026-11-28T03:00:00Z", ONE),
        done("2026-11-28T03:02:00Z", TWO)
    );
    std::fs::write(&pool, both).unwrap();
    assert!(log::repairs_open(common).is_empty());
}

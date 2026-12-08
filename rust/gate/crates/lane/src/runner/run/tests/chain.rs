//! A HAND-IN CARRIED WITH THE CHANGES IT IS BUILT ON (477 T175, the round arbiter's `ask:t13-chain-split`): 484 T13's case on a
//! scratch world - a change ejected, its repair's hand-in a commit on top of it, the batch carrying both in order and landing them;
//! a resumed batch keeping the change carried ahead; a hand-in built on a change ejected and unanswered waiting, said once.

use super::*;

/// `x` ejected by batch lane-1 as `repair`, as the lane's log writes it.
fn eject(w: &World, x: &str, repair: &str) {
    for (event, fields) in [
        ("batch", json!({"batch": "lane-1", "changes": [x]})),
        (
            "eject",
            json!({"batch": "lane-1", "change": x, "repair": repair, "why": "refusal"}),
        ),
        (
            "landed",
            json!({"batch": "lane-1", "landed": [], "ejected": [x]}),
        ),
    ] {
        log::append(&w.common, "t", event, &fields).unwrap();
    }
}

/// A hand-in of `feature` `task` committed ON `x` (its tree's base held it), `file` written: its done ref and its `done` line with
/// `built_on` naming `x`, as `make builder-done` writes it under the staged setting.
fn built_on(
    w: &World,
    x: &str,
    (feature, task): (&str, &str),
    (file, text): (&str, &str),
) -> String {
    let tree = w.dir.path().join(format!("on-{task}"));
    git(
        &w.clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &tree.to_string_lossy(),
            x,
        ],
    );
    put(&tree, file, text);
    git(&tree, &["add", "-A"]);
    git(
        &tree,
        &["commit", "-qm", &format!("{feature} {task}: built on it")],
    );
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    git(
        &w.clone,
        &[
            "update-ref",
            &format!("refs/l7r/done/{feature}-{task}"),
            &sha,
        ],
    );
    let line = json!({"utc": "2026-11-28T00:00:02Z", "event": "done", "handed_in": true, "detail": format!("{feature} {task}"), "commit": sha, "built_on": [x]});
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    let mut all = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = writeln!(all, "{line}");
    std::fs::write(&log, all).unwrap();
    sha
}

/// THE REAL CASE (lane-323): the repair's hand-in alone stopped in conflict; carried after the change it is built on, both land.
#[test]
fn a_repair_built_on_its_ejected_change_lands_with_it_in_one_batch() {
    let w = world("lane-chain-repair");
    let x = w.hand_in("461", "T01", "a.txt", "a\n");
    eject(&w, &x, "r1");
    let h = built_on(&w, &x, ("461", "T01"), ("a.txt", "a\nb\n"));
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let lane = w.lane();
    let batch = lane.iter().rev().find(|e| e["event"] == "batch").unwrap();
    assert_eq!(batch["changes"], json!([x, h]));
    let landed = lane.iter().rev().find(|e| e["event"] == "landed").unwrap();
    assert_eq!(landed["landed"].as_array().unwrap().len(), 2, "{landed}");
    assert_eq!(w.origin_holds("a.txt"), "a\nb");
}

/// A resumed batch keeps a change carried ahead of its successor, which 461 T77's drop of a superseded change would lose.
#[test]
fn a_resumed_batch_keeps_the_change_carried_ahead_of_its_successor() {
    let w = world("lane-chain-resume");
    let x = w.hand_in("461", "T01", "a.txt", "a\n");
    eject(&w, &x, "r1");
    let h = built_on(&w, &x, ("461", "T01"), ("a.txt", "a\nb\n"));
    log::append(
        &w.common,
        "t",
        "batch",
        &json!({"batch": "lane-2", "changes": [x, h]}),
    )
    .unwrap();
    let b = open(&w);
    resume(&lane_of(&w), &b, &b.changes).unwrap();
    assert_eq!(w.origin_holds("a.txt"), "a\nb");
}

/// A hand-in of another task built on a change ejected with its repair not handed in forms no batch: one `waits` line names it, the
/// change and its repair, and the next step says it no more.
#[test]
fn a_hand_in_built_on_an_unanswered_ejection_waits_said_once() {
    let w = world("lane-chain-waits");
    let x = w.hand_in("461", "T01", "a.txt", "a\n");
    eject(&w, &x, "r1");
    let h = built_on(&w, &x, ("461", "T02"), ("b.txt", "b\n"));
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(false));
    assert_eq!(step(&l), Ok(false));
    let waits: Vec<Value> = w
        .lane()
        .into_iter()
        .filter(|e| e["event"] == "waits")
        .collect();
    assert_eq!(waits.len(), 1, "{waits:?}");
    assert_eq!(
        (&waits[0]["change"], &waits[0]["on"], &waits[0]["repair"]),
        (&json!(h), &json!(x), &json!("r1"))
    );
    assert!(waits[0]["state"].as_str().unwrap().contains("ejected"));
    assert!(!w.events().iter().skip(3).any(|e| e == "batch"));
}

/// A wait on a change no repair answers (it waits, not ejected) is written with an empty `repair`, its state as the log reads it.
#[test]
fn a_wait_on_a_change_not_ejected_names_no_repair() {
    let w = world("lane-chain-waiting");
    let l = lane_of(&w);
    let hand_in = |c: &str| log::HandIn {
        feature: "461".to_owned(),
        tasks: vec!["T02".to_owned()],
        commit: c.repeat(40),
        at: "u".to_owned(),
        repair_of: None,
        build_half: false,
    };
    let (change, on) = (hand_in("a"), hand_in("b"));
    let wait = crate::batch::Wait {
        change: &change,
        on: &on,
        state: log::HandInState::Waiting,
    };
    super::super::chain_waits(&l, &[], &wait).unwrap();
    let waits: Vec<Value> = w
        .lane()
        .into_iter()
        .filter(|e| e["event"] == "waits")
        .collect();
    assert_eq!(waits.len(), 1, "{waits:?}");
    assert_eq!(waits[0]["repair"], "");
    assert_eq!(waits[0]["state"], log::HandInState::Waiting.to_string());
}

/// A hand-in built on a change still waiting ahead of it in the lane is batched after it, that change carried once.
#[test]
fn a_hand_in_built_on_a_waiting_change_is_batched_after_it_once() {
    let w = world("lane-chain-waiting-ahead");
    let x = w.hand_in("461", "T01", "a.txt", "a\n");
    let h = built_on(&w, &x, ("461", "T02"), ("b.txt", "b\n"));
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let lane = w.lane();
    let batch = lane.iter().rev().find(|e| e["event"] == "batch").unwrap();
    assert_eq!(batch["changes"], json!([x, h]));
    assert_eq!(w.origin_holds("b.txt"), "b");
}

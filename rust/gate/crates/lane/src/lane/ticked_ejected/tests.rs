//! A ticked task whose newest hand-in is ejected is named while its eject's repair reads open; one whose later hand-in stands, an
//! open one, a landed one and one whose repair no longer reads open (answered, superseded or landed) are not; a repair a later eject
//! joined reads open while the joined line found its task ticked (477 T287).

use std::collections::BTreeSet;

use l7r_gate_core::ci::fixtures::{commit, git, put, repo};
use l7r_shared::lane_log::HandIn;
use l7r_shared::speckit::tasks::TextsAt;
use serde_json::{json, Value};

use super::line;

fn hand_in(feature: &str, tasks: &[&str], commit: &str) -> HandIn {
    HandIn {
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        commit: commit.to_owned(),
        at: String::new(),
        repair_of: None,
        build_half: false,
    }
}

fn eject(change: &str) -> Value {
    json!({"event": "eject", "batch": "lane-1", "change": change, "repair": format!("r-{}", &change[..4]), "why": "refusal"})
}

fn ids(of: &[&str]) -> BTreeSet<String> {
    of.iter().map(|r| (*r).to_owned()).collect()
}

/// 477 T241's shape: ticked at its promotion, its newest hand-in ejected after it; T5's ejected hand-in has a later one standing,
/// T6 is ejected but open, T7 ticked and landed, 464's T82 (a task of another feature's hand-in) ticked and ejected, and T8 a held
/// change's eject, naming no repair.
#[test]
fn a_ticked_task_whose_newest_hand_in_is_ejected_is_named() {
    let dir = repo("ticked-ejected");
    commit(
        &dir,
        "specs/477-x/tasks.md",
        "- [x] T241 a\n- [x] T5 b\n- [ ] T6 c\n- [x] T7 d\n- [x] T8 f\n",
    );
    commit(&dir, "specs/464-y/tasks.md", "- [x] T82 e\n");
    git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let all = [
        hand_in("477", &["T241"], "c64a5a9c1fa819195a100435e1e68ed003c68884"),
        hand_in("477", &["T241"], "df6d53703e881be5410c8b07368a1a8e3234c7d0"),
        hand_in("477", &["T5"], "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        hand_in("477", &["T5"], "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
        hand_in(
            "477",
            &["T6", "T7"],
            "cccccccccccccccccccccccccccccccccccccccc",
        ),
        hand_in("477", &["T7"], "dddddddddddddddddddddddddddddddddddddddd"),
        hand_in(
            "462",
            &["464:T82"],
            "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee",
        ),
        hand_in("477", &["T8"], "ffffffffffffffffffffffffffffffffffffffff"),
    ];
    let log = [
        eject("c64a5a9c1fa819195a100435e1e68ed003c68884"),
        eject("df6d53703e881be5410c8b07368a1a8e3234c7d0"),
        eject("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        eject("cccccccccccccccccccccccccccccccccccccccc"),
        eject("eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"),
        json!({"event": "eject", "batch": "lane-1", "change": "ffffffffffffffffffffffffffffffffffffffff", "why": "arbiter"}),
    ];
    let mut texts = TextsAt::new(&dir, "origin/main");
    // T241's repair r-df6d and T82's r-eeee read open; so do r-c64a (T241's earlier eject, not its newest) and r-cccc (T6's, open)
    let open = ids(&["r-c64a", "r-df6d", "r-eeee", "r-cccc"]);
    assert_eq!(
        line(&all, &log, &open, &mut texts),
        "lane: ticked, its newest hand-in ejected (477 T264) - 464:T82 (eeeeeeeeee), 477:T241 (df6d53703e), 477:T8 (ffffffffff): its work is reverted under a standing tick; its repair (make builder-next) or the arbiter's ruling builds it again, else restore the revert\n"
    );
    assert_eq!(line(&all[2..6], &log, &open, &mut texts), "");
    // 477 T274: 464's T82 cleared once its repair no longer reads open - built, mooted, or closed by the queue's rule 3 or 4 with no
    // done or moot line (461:T101's r25 and 462:T549's r1, ejected 2026-11-28); T8's eject, naming no repair, stays
    assert_eq!(
        line(&all, &log, &ids(&["r-df6d"]), &mut texts),
        "lane: ticked, its newest hand-in ejected (477 T264) - 477:T241 (df6d53703e), 477:T8 (ffffffffff): its work is reverted under a standing tick; its repair (make builder-next) or the arbiter's ruling builds it again, else restore the revert\n"
    );
    assert_eq!(line(&all[..7], &log, &BTreeSet::new(), &mut texts), "");
}

/// 477 T287 (the tier review of lane-368, f428): the listing reads the queue's own `open` (477 T274), so a repair a later eject
/// JOINED (468 T200, the correctness tier's `joinable`) is listed while its joined `eject` line found its task ticked: the join
/// writes that `ticked` to its line alone, never to the entry, and the queue's rule 4 (LANDED) once closed it on the standing tick
/// (lane-364's f425, 477 T279), dropping both tasks here while the work stayed reverted. A joined line whose `ticked` is empty
/// (its task not yet ticked at the eject) leaves the entry to rule 4, closed once both boxes tick.
#[test]
fn a_joined_repair_whose_eject_found_its_task_ticked_keeps_both_tasks_listed() {
    let dir = repo("ticked-joined");
    commit(&dir, "specs/477-x/tasks.md", "- [x] T1 a\n- [x] T2 b\n");
    git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let common = dir.join(".git");
    let (a, b) = (
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
    );
    let all = [hand_in("477", &["T1"], a), hand_in("477", &["T2"], b)];
    put(
        &common,
        "builder-pool.log",
        &[
            json!({"utc": "2026-12-09T01:00:00Z", "event": "done", "detail": "477 T1", "commit": a, "handed_in": true}),
            json!({"utc": "2026-12-09T01:00:01Z", "event": "done", "detail": "477 T2", "commit": b, "handed_in": true}),
        ]
        .map(|l| l.to_string() + "\n")
        .concat(),
    );
    // r1 filed by A's eject, which found T1 unticked: the entry carries no `ticked`
    put(
        &common,
        "l7r-lane/repairs.jsonl",
        &(json!({"utc": "2026-12-09T02:00:00Z", "repair": "r1", "feature": "477-x", "tasks": ["T1"], "kind": "fix", "ejected": [a], "batch": "check-1", "why": "red", "units": [], "attempt": "/a1.log"}).to_string() + "\n"),
    );
    let first = json!({"utc": "2026-12-09T02:00:01Z", "event": "eject", "batch": "check-1", "change": a, "repair": "r1", "why": "red", "ticked": ""});
    let listed = |ticked: &str| {
        let joined = json!({"utc": "2026-12-09T03:00:00Z", "event": "eject", "batch": "check-2", "change": b, "repair": "r1", "why": "red", "ticked": ticked});
        let log = [first.clone(), joined];
        put(
            &common,
            "l7r-lane/lane.jsonl",
            &log.iter().map(|l| l.to_string() + "\n").collect::<String>(),
        );
        let mut texts = TextsAt::new(&dir, "origin/main");
        let open: BTreeSet<String> =
            l7r_shared::builder_queue::repairs::open_with(&common, &mut texts)
                .into_iter()
                .map(|r| r.id)
                .collect();
        line(&all, &log, &open, &mut texts)
    };
    assert_eq!(
        listed("T2"),
        "lane: ticked, its newest hand-in ejected (477 T264) - 477:T1 (aaaaaaaaaa), 477:T2 (bbbbbbbbbb): its work is reverted under a standing tick; its repair (make builder-next) or the arbiter's ruling builds it again, else restore the revert\n"
    );
    assert_eq!(listed(""), "");
}

// A ticked task whose newest hand-in is ejected is named while its ejection's repair reads open. Not named are one with a later
// hand-in standing, an open one, a landed one, and one whose repair no longer reads open. A tick is
// read of the task files as `origin/main` holds them, in a repository held in memory.

use std::collections::BTreeSet;

use karo_gate_core::ci::fixtures::{commit, git, held_repo as repo, put};
use karo_lane::lane_log::HandIn;
use karo_records::features::tasks::TextsAt;
use serde_json::{json, Value};

use crate::lane::ticked_ejected::line;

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

// T241 was ticked at its promotion and its newest hand-in ejected after it. T5's ejected hand-in has a later one standing, T6 is
// ejected but open, T7 is ticked and landed, T82, of another feature, is ticked and ejected, and T8's ejection is a held
// change's, which names no repair.
#[test]
fn a_ticked_task_whose_newest_hand_in_is_ejected_is_named() {
    let dir = repo("ticked-ejected");
    karo_gate_core::ci::fixtures::tasks_done(&dir, "specs/open/features/464-y", &["T82 e"]);
    let spec = "specs/open/features/477-x";
    karo_gate_core::ci::fixtures::tasks(&dir, spec, &["T6 c"]);
    karo_gate_core::ci::fixtures::tasks_done(&dir, spec, &["T241 a", "T5 b", "T7 d", "T8 f"]);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "c"]);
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
    // T82 is cleared once its repair no longer reads open, by whatever way it closed; T8, whose ejection names no repair, stays
    assert_eq!(
        line(&all, &log, &ids(&["r-df6d"]), &mut texts),
        "lane: ticked, its newest hand-in ejected (477 T264) - 477:T241 (df6d53703e), 477:T8 (ffffffffff): its work is reverted under a standing tick; its repair (make builder-next) or the arbiter's ruling builds it again, else restore the revert\n"
    );
    assert_eq!(line(&all[..7], &log, &BTreeSet::new(), &mut texts), "");
}

// A repair that a later ejection joined stays open, and both its tasks listed, where that ejection found its task ticked. The
// join writes `ticked` to its own `eject` line and never to the repair's entry, so a reading of the entry alone would close the
// repair on the standing tick and drop both tasks while the work stayed reverted. A joined line whose `ticked` is empty (its task
// was not ticked yet at the ejection) leaves the repair to close once both boxes are ticked.
#[test]
fn a_joined_repair_whose_eject_found_its_task_ticked_keeps_both_tasks_listed() {
    let dir = repo("ticked-joined");
    karo_gate_core::ci::fixtures::tasks_done(&dir, "specs/open/features/477-x", &["T1 a", "T2 b"]);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "c"]);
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
        "karo-lane/repairs.jsonl",
        &(json!({"utc": "2026-12-09T02:00:00Z", "repair": "r1", "feature": "477-x", "tasks": ["T1"], "kind": "fix", "ejected": [a], "batch": "check-1", "why": "red", "units": [], "attempt": "/a1.log"}).to_string() + "\n"),
    );
    let first = json!({"utc": "2026-12-09T02:00:01Z", "event": "eject", "batch": "check-1", "change": a, "repair": "r1", "why": "red", "ticked": ""});
    let listed = |ticked: &str| {
        let joined = json!({"utc": "2026-12-09T03:00:00Z", "event": "eject", "batch": "check-2", "change": b, "repair": "r1", "why": "red", "ticked": ticked});
        let log = [first.clone(), joined];
        put(
            &common,
            "karo-lane/lane.jsonl",
            &log.iter().map(|l| l.to_string() + "\n").collect::<String>(),
        );
        let mut texts = TextsAt::new(&dir, "origin/main");
        let open: BTreeSet<String> =
            karo_queue::builder_queue::repairs::open_with(&common, &mut texts)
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

//! A ticked task whose newest hand-in is ejected is named while its eject's repair reads open; one whose later hand-in stands, an
//! open one, a landed one and one whose repair no longer reads open (answered, superseded or landed) are not.

use std::collections::BTreeSet;

use l7r_gate_core::ci::fixtures::{commit, git, repo};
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

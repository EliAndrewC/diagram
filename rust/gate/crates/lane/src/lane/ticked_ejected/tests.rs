//! A ticked task whose newest hand-in is ejected is named; one whose later hand-in stands, an open one and a landed one are not.

use l7r_gate_core::ci::fixtures::{commit, git, repo};
use l7r_shared::lane_log::HandIn;
use l7r_shared::speckit::tasks::TextsAt;
use serde_json::{json, Value};

use super::{answered, line};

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

/// 477 T241's shape: ticked at its promotion, its newest hand-in ejected after it; T5's ejected hand-in has a later one standing,
/// T6 is ejected but open, T7 ticked and landed, and 464's T82 (a task of another feature's hand-in) ticked and ejected.
#[test]
fn a_ticked_task_whose_newest_hand_in_is_ejected_is_named() {
    let dir = repo("ticked-ejected");
    commit(
        &dir,
        "specs/477-x/tasks.md",
        "- [x] T241 a\n- [x] T5 b\n- [ ] T6 c\n- [x] T7 d\n",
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
    ];
    let log = [
        eject("c64a5a9c1fa819195a100435e1e68ed003c68884"),
        eject("df6d53703e881be5410c8b07368a1a8e3234c7d0"),
        eject("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        eject("cccccccccccccccccccccccccccccccccccccccc"),
        eject("eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"),
    ];
    let mut texts = TextsAt::new(&dir, "origin/main");
    // T241's repair r-df6d answered by no line; a done line for another repair, a brief line and a done line naming none answer nothing of it
    let pool = [
        json!({"event": "done", "repair_of": "r-c64a"}),
        json!({"event": "brief", "repair_of": "r-df6d"}),
        json!({"event": "done"}),
    ];
    let none = answered(&pool);
    assert_eq!(none.len(), 1);
    assert_eq!(
        line(&all, &log, &none, &mut texts),
        "lane: ticked, its newest hand-in ejected (477 T264) - 464:T82 (eeeeeeeeee), 477:T241 (df6d53703e): its work is reverted under a standing tick; its repair (make builder-next) or the arbiter's ruling builds it again, else restore the revert\n"
    );
    assert_eq!(line(&all[2..6], &log, &none, &mut texts), "");
    // 464's T82 cleared once its repair is mooted; T241 once its repair is built
    let moot = answered(&[
        json!({"event": "moot", "repair_of": "r-eeee"}),
        json!({"event": "done", "repair_of": "r-df6d"}),
    ]);
    assert_eq!(line(&all, &log, &moot, &mut texts), "");
}

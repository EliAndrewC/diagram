// The step over a lane with no repository, and the batch it picks from lines held in memory (491 T08, plan D4): no git, no `make` - the
// hand-ins' refs are git's, so a hand-in is on the lane here by a line of its log.

use super::super::bare::{bare, hand_in, sha, Bare, ID};
use super::super::{kept, step as run_step, MOVED};
use super::*;
use crate::log::HandInState;

// The batch picked of `lane`, every hand-in of the pool on the lane, `on_main` landed: each commit's first letter, and the wait's.
fn picked(b: &Bare, on_main: &[&str]) -> (String, Option<(String, String)>) {
    let all = all_hand_ins(&b.common);
    let lane = b.lines();
    let batches = log::batches(&lane);
    let on_main: BTreeSet<String> = on_main.iter().map(|c| sha(c)).collect();
    let w = World {
        hand_ins: &all,
        all: &all,
        on_main: &on_main,
        log: &lane,
        batches: &batches,
    };
    let pool = log::lines_of(&b.common.join(l7r_base::names::POOL_LOG));
    let c = pick(&w, &pool);
    let first = |h: &HandIn| h.commit[..1].to_owned();
    (
        c.batch.iter().map(|h| first(h)).collect(),
        c.wait.map(|w| (first(w.change), first(w.on))),
    )
}

// Batch lane-1 of the change `c` alone, ejected as repair r1.
fn ejected(b: &Bare, c: &str) {
    b.append("batch", &json!({"batch": ID, "changes": [sha(c)]}));
    let out = json!({"batch": ID, "change": sha(c), "repair": "r1", "why": "refusal"});
    b.append("eject", &out);
    let end = json!({"batch": ID, "landed": [], "ejected": [sha(c)]});
    b.append("landed", &end);
}

#[test]
fn what_waits_is_one_batch_whatever_its_feature_less_what_main_holds() {
    let b = bare("lane-form-pick");
    assert_eq!(picked(&b, &[]), (String::new(), None));
    b.handed_in(&hand_in("461", &["T01"], "a"), &[]);
    b.handed_in(&hand_in("462", &["T01"], "b"), &[]);
    b.handed_in(&hand_in("461", &["T02"], "c"), &[]);
    assert_eq!(picked(&b, &[]), ("abc".to_owned(), None));
    assert_eq!(picked(&b, &["b"]), ("ac".to_owned(), None));
}

// 477 T175: a repair is carried with the ejected change it is built on, and a hand-in on an unanswered ejection waits.
#[test]
fn a_repair_is_batched_behind_the_change_it_is_built_on_and_a_hand_in_on_an_unanswered_one_waits() {
    let b = bare("lane-form-chain");
    b.handed_in(&hand_in("461", &["T01"], "a"), &[]);
    ejected(&b, "a");
    b.handed_in(&hand_in("461", &["T02"], "b"), &[&sha("a")]);
    let waits = Some(("b".to_owned(), "a".to_owned()));
    assert_eq!(picked(&b, &[]), (String::new(), waits));
    let b2 = bare("lane-form-chain-repair");
    b2.handed_in(&hand_in("461", &["T01"], "a"), &[]);
    ejected(&b2, "a");
    b2.handed_in(&hand_in("461", &["T01"], "c"), &[&sha("a")]);
    assert_eq!(picked(&b2, &[]), ("ac".to_owned(), None));
}

#[test]
fn a_hand_in_built_on_a_waiting_change_is_batched_after_it_once() {
    let b = bare("lane-form-chain-waiting");
    b.handed_in(&hand_in("461", &["T01"], "a"), &[]);
    b.handed_in(&hand_in("461", &["T02"], "b"), &[&sha("a")]);
    assert_eq!(picked(&b, &[]), ("ab".to_owned(), None));
}

#[test]
fn a_wait_is_said_once_with_the_repair_an_ejection_is_owed() {
    let b = bare("lane-form-waits");
    let (change, on) = (hand_in("461", &["T02"], "a"), hand_in("461", &["T01"], "b"));
    for (state, repair) in [
        (HandInState::Ejected("r1".to_owned()), "r1"),
        (HandInState::Waiting, ""),
    ] {
        let before = b.lines().len();
        let wait = batch::Wait {
            change: &change,
            on: &on,
            state: state.clone(),
        };
        // the first said; the same pair again, the last `waits` line naming it, not
        chain_waits(&b.lane(), &[], &wait).unwrap();
        chain_waits(&b.lane(), &b.lines(), &wait).unwrap();
        assert_eq!(b.lines().len(), before + 1);
        let line = b.lines().pop().unwrap();
        assert_eq!(
            (
                &line["change"],
                &line["on"],
                &line["repair"],
                &line["state"]
            ),
            (
                &json!(sha("a")),
                &json!(sha("b")),
                &json!(repair),
                &json!(state.to_string())
            )
        );
    }
}

// 461 T77, 477 T175: what a resume runs.
#[test]
fn a_resume_drops_a_superseded_change_unless_a_later_one_of_the_batch_is_built_on_it() {
    let (x, y) = (hand_in("461", &["T01"], "a"), hand_in("461", &["T02"], "b"));
    let newer = hand_in("461", &["T01"], "c");
    let all = [x.clone(), y, newer];
    let ran = |remaining: &[String], pool: &[Value]| {
        let got = kept(ID, remaining, &all, pool)?;
        Ok(got
            .iter()
            .map(|h| h.commit[..1].to_owned())
            .collect::<String>())
    };
    assert_eq!(ran(&[sha("a"), sha("b")], &[]), Ok("b".to_owned()));
    assert_eq!(ran(&[sha("a")], &[]), Ok(String::new()));
    let built =
        json!({"event": "done", "handed_in": true, "commit": sha("c"), "built_on": [sha("a")]});
    assert_eq!(ran(&[sha("a"), sha("c")], &[built]), Ok("ac".to_owned()));
    let unknown: Result<String, String> = ran(&["ffffffffff".to_owned()], &[]);
    assert_eq!(
        unknown,
        Err("lane: batch lane-1's change ffffffffff is no hand-in of the pool's log".to_owned())
    );
}

// A hand-in of batch lane-1, which ended with it neither landed nor ejected: waiting, and on the lane by its line.
fn left_waiting(b: &Bare) {
    b.handed_in(&hand_in("461", &["T01"], "a"), &[]);
    b.append("batch", &json!({"batch": ID, "changes": [sha("a")]}));
    b.append("landed", &json!({"batch": ID, "landed": [], "ejected": []}));
}

#[test]
fn a_batch_formed_is_named_frozen_on_its_line_and_no_step_forms_another_while_it_is_open() {
    let b = bare("lane-form-batch");
    left_waiting(&b);
    let l = b.lane();
    let gone = run_step(&l).unwrap_err();
    assert!(gone.contains("batch lane-2: builder-tree: "), "{gone}");
    let lines = b.lines();
    assert_eq!(b.events(), ["batch", "landed", "batch"]);
    assert_eq!(
        (&lines[2]["batch"], &lines[2]["changes"]),
        (&json!("lane-2"), &json!([sha("a")]))
    );
    // the batch open: no step forms another, though a hand-in arrives, and none writes a line
    b.handed_in(&hand_in("462", &["T01"], "b"), &[]);
    assert_eq!(run_step(&l), Ok(false));
    assert_eq!(b.lines().len(), 3);
}

#[test]
fn a_step_off_the_tree_s_lock_says_its_holder_once_a_holding_and_declines_where_a_hand_in_waits() {
    let b = bare("lane-form-held");
    let l = b.lane();
    let who = "a hand landing of 462 T563 (pid 1)";
    let held = tree_lock::take(&b.common, who).unwrap().unwrap();
    assert_eq!(run_step(&l), Ok(false));
    assert_eq!(run_step(&l), Ok(false));
    assert_eq!(b.events(), ["tree-held"]);
    assert_eq!(b.lines()[0]["holder"], who);
    left_waiting(&b);
    assert_eq!(run_step(&l), Ok(false));
    // a batch since: another holding, said anew
    assert_eq!(b.events()[3..], ["tree-held", "declines"]);
    assert_eq!(
        b.lines()[4]["why"],
        format!("the lane's tree is held by {who} (461 T116)")
    );
    drop(held);
    assert!(tree_lock::take(&b.common, "after").unwrap().is_some());
}

#[test]
fn a_lock_or_a_switch_record_that_cannot_be_read_stops_the_step_before_it_writes_a_line() {
    let b = bare("lane-form-lock");
    std::fs::create_dir_all(tree_lock::path(&b.common)).unwrap();
    let said = run_step(&b.lane()).unwrap_err();
    assert!(said.contains(tree_lock::LOCK), "{said}");
    b.append("batch", &json!({"batch": ID, "changes": [sha("a")]}));
    let open = log::batches(&b.lines()).pop().unwrap();
    let said = super::super::resume(&b.lane(), &open, &open.changes).unwrap_err();
    assert!(said.contains(tree_lock::LOCK), "{said}");

    let b = bare("lane-form-switch");
    std::fs::create_dir_all(b.clone.join("rust")).unwrap();
    std::fs::write(b.clone.join("rust/Cargo.toml"), "").unwrap();
    let said = run_step(&b.lane()).unwrap_err();
    let missing = "docs/settings/switches.json is missing";
    assert!(said.contains(missing), "{said}");
    assert!(b.lines().is_empty());
}

// 489 T08: validation off, a step reads and writes nothing, an open batch parked as it stands.
#[test]
fn validation_off_forms_no_batch_and_writes_no_line() {
    use l7r_lane::tiers;
    let b = bare("lane-form-validation");
    left_waiting(&b);
    let by = || tiers::By {
        why: "the GM: main can wait",
        who: "t",
        utc: "2026-12-17T19:00:00Z",
    };
    let clone = tiers::clone_of(&b.common);
    tiers::set(&clone, tiers::VALIDATION, "off", by()).unwrap();
    assert_eq!(run_step(&b.lane()), Ok(false));
    assert_eq!(b.lines().len(), 2);
    tiers::set(&clone, tiers::VALIDATION, "on", by()).unwrap();
    assert!(run_step(&b.lane()).is_err());
    assert_eq!(b.events()[2..], ["batch"]);
}

// 477 T314: the runner's build behind the tree's tool is the state said (`form/step.rs`), once, and owed once past its bound.
#[test]
fn a_decline_is_said_once_owed_once_past_its_bound_and_cleared() {
    use super::super::declines::{after, status_line, OWED, OWED_S};
    use super::super::fixup::tests::lane_at;
    let b = bare("lane-form-declines");
    let at = |t: f64, why: Option<&str>| after(&lane_at(&b.common, &|| t), why).unwrap();
    at(1000.0, Some(MOVED));
    assert!(status_line(&b.lines()).contains(MOVED));
    at(999.0 + OWED_S, Some(MOVED));
    assert_eq!(b.events(), ["declines"]);
    at(1000.0 + OWED_S, Some(MOVED));
    at(2000.0 + OWED_S, Some(MOVED));
    assert_eq!(b.events(), ["declines", "owed"]);
    let owed = b.lines().pop().unwrap();
    assert_eq!(owed["why"], OWED);
    let line = owed["line"].as_str().unwrap();
    let minutes = (OWED_S / 60.0).round();
    let head = format!("lane: no batch formed for {minutes} minutes with hand-ins waiting (since ");
    assert!(line.starts_with(&head), "{line}");
    let declines = format!("the runner declines: {MOVED}");
    assert!(line.ends_with(&declines), "{line}");
    assert!(owed.get("info").is_none());
    at(1000.0, None);
    at(1000.0, None);
    assert_eq!(b.events(), ["declines", "owed", "declines"]);
    assert_eq!(b.lines()[2]["cleared"], true);
    assert_eq!(status_line(&b.lines()), "");
}

// 477 T175: a hand-in on the lane by its ref alone, built on an unanswered ejection, is said to wait and the step declines for it.
#[test]
fn a_step_whose_one_hand_in_waits_on_an_ejection_says_so_and_forms_no_batch() {
    use l7r_gate_core::ci::fixtures::git;
    let b = bare("lane-form-waits-step");
    git(&b.clone, &["init", "-q"]);
    git(&b.clone, &["config", "user.email", "t@t"]);
    git(&b.clone, &["config", "user.name", "t"]);
    let made = |subject: &str| {
        git(&b.clone, &["commit", "-q", "--allow-empty", "-m", subject]);
        git(&b.clone, &["rev-parse", "HEAD"])
    };
    let out = HandIn {
        commit: made("one"),
        ..hand_in("461", &["T01"], "a")
    };
    let on_it = HandIn {
        commit: made("two"),
        ..hand_in("461", &["T02"], "b")
    };
    b.handed_in(&out, &[]);
    b.append("batch", &json!({"batch": ID, "changes": [out.commit]}));
    let gone = json!({"batch": ID, "change": out.commit, "repair": "r1", "why": "refusal"});
    b.append("eject", &gone);
    let end = json!({"batch": ID, "landed": [], "ejected": [out.commit]});
    b.append("landed", &end);
    b.handed_in(&on_it, &[&out.commit]);
    git(
        &b.clone,
        &["update-ref", "refs/l7r/done/461-T02", &on_it.commit],
    );
    let l = b.lane();
    assert_eq!(run_step(&l), Ok(false));
    assert_eq!(b.events()[3..], ["waits", "declines"]);
    let lines = b.lines();
    assert_eq!(
        (&lines[3]["change"], &lines[3]["on"]),
        (&json!(on_it.commit), &json!(out.commit))
    );
    let why = lines[4]["why"].as_str().unwrap();
    assert!(why.contains("the change it is built on"), "{why}");
    // the tree held by another: the same ref says a hand-in waits
    let held = tree_lock::take(&b.common, "a hand landing").unwrap();
    assert!(held.is_some());
    assert_eq!(run_step(&l), Ok(false));
    let last = b.lines().pop().unwrap();
    let why = "the lane's tree is held by a hand landing (461 T116)";
    assert_eq!(
        (&last["event"], &last["why"]),
        (&json!("declines"), &json!(why))
    );
}

// The step over a lane with no repository, and the batch it picks from lines held in memory: no git, no `make`. The hand-ins' refs
// are git's, so a hand-in is on the lane here by a line of its log.

use super::super::bare::{bare, hand_in, sha, Bare, ID};
use super::super::{kept, step as run_step};
use super::*;
use crate::log::HandInState;
use l7r_lane_facts::knobs;
use serde_json::Value;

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
    let pool = log::pool(&b.common);
    let c = pick(&b.common, &w, (&pool, &built::rows(&b.common))).unwrap();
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

#[test]
fn a_resume_drops_a_superseded_change_unless_a_later_one_of_the_batch_is_built_on_it() {
    let (x, y) = (hand_in("461", &["T01"], "a"), hand_in("461", &["T02"], "b"));
    let newer = hand_in("461", &["T01"], "c");
    let all = [x.clone(), y, newer];
    let ran = |remaining: &[String], pool: &[Value]| {
        let got = kept(
            ID,
            remaining,
            &all,
            (&pool.to_vec().into(), &Rows::default(), &Bases::default()),
        )?;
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

// A hand-in whose line names the commit its base stood at is batched, or waits, by what that commit's history holds.
#[test]
fn a_hand_in_that_names_its_base_waits_on_the_unanswered_change_the_base_holds() {
    let b = bare("lane-form-base-at");
    let git = |args: &[&str]| {
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        let mut cmd = std::process::Command::new("git");
        let cmd = cmd.arg("-C").arg(&b.common).args(who).args(args);
        let o = l7r_gate_core::spawn::output(cmd).unwrap();
        assert!(o.status.success(), "{args:?}");
        String::from_utf8(o.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "-q", "--bare", "."]);
    let empty = git(&["hash-object", "-t", "tree", "-w", "/dev/null"]);
    let before = git(&["commit-tree", &empty, "-m", "before"]);
    let on = ["commit-tree", &*empty, "-p", &*before, "-m", "a change"];
    let mut x = hand_in("461", &["T01"], "a");
    x.commit = git(&on);
    b.handed_in(&x, &[]);
    b.append("batch", &json!({"batch": ID, "changes": [x.commit]}));
    let out = json!({"batch": ID, "change": x.commit, "repair": "r1", "why": "refusal"});
    b.append("eject", &out);
    let end = json!({"batch": ID, "landed": [], "ejected": [x.commit]});
    b.append("landed", &end);
    let named = |commit: &str, task: &str, base: &str| {
        let line = json!({"utc": "u", "event": "done", "handed_in": true, "detail": format!("461 {task}"), "commit": commit, "base_at": base});
        let at = b.common.join(l7r_text::names::POOL_LOG);
        let text = std::fs::read_to_string(&at).unwrap();
        std::fs::write(at, format!("{text}{line}\n")).unwrap();
    };
    named(&sha("b"), "T02", &before);
    assert_eq!(picked(&b, &[]), ("b".to_owned(), None));
    named(&sha("c"), "T03", &x.commit);
    let waits = Some(("c".to_owned(), x.commit[..1].to_owned()));
    assert_eq!(picked(&b, &[]), ("b".to_owned(), waits));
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

    // Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
    let b = bare("lane-form-switch");
    std::fs::create_dir_all(b.clone.join("rust")).unwrap();
    std::fs::write(b.clone.join("rust/Cargo.toml"), "").unwrap();
    let said = run_step(&b.lane()).unwrap_err();
    let missing = "docs/settings/switches.json is missing";
    assert!(said.contains(missing), "{said}");
    assert!(b.lines().is_empty());
}

// Asserts VALIDATION_STOPS_APART.landing_tier_stopped.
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
    let clone = knobs::clone_of(&b.common);
    tiers::set(&clone, tiers::VALIDATION, "off", by()).unwrap();
    assert_eq!(run_step(&b.lane()), Ok(false));
    assert_eq!(b.lines().len(), 2);
    tiers::set(&clone, tiers::VALIDATION, "on", by()).unwrap();
    assert!(run_step(&b.lane()).is_err());
    assert_eq!(b.events()[2..], ["batch"]);
}

// The hand-in is on the lane by its ref alone, built on an ejected change whose repair is still open.
#[test]
fn a_step_whose_one_hand_in_waits_on_an_ejection_says_so_and_forms_no_batch() {
    let b = bare("lane-form-waits-step");
    let (out, on_it) = (hand_in("461", &["T01"], "a"), hand_in("461", &["T02"], "b"));
    b.handed_in(&out, &[]);
    ejected(&b, "a");
    b.handed_in(&on_it, &[&out.commit]);
    let l = b.lane();
    let refs = || vec![("refs/l7r/done/461-T02".to_owned(), on_it.commit.clone())];
    // the step as `run::step` asks it: formed by the refs read, its decline said after
    let step = || {
        let mut asked = Asked {
            current: true,
            declined: None,
        };
        let ran = form_by(&l, &mut asked, &refs);
        super::super::declines::after(&l, asked.declined.as_deref()).unwrap();
        ran
    };
    assert_eq!(step(), Ok(false));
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
    assert_eq!(step(), Ok(false));
    let last = b.lines().pop().unwrap();
    let why = "the lane's tree is held by a hand landing (461 T116)";
    assert_eq!(
        (&last["event"], &last["why"]),
        (&json!("declines"), &json!(why))
    );
}

// A wait on another change, or a tier's own `waits` line said last, does not stand for this pair's.
#[test]
fn a_wait_on_another_change_is_said_though_the_last_named_the_same_hand_in() {
    let b = bare("lane-form-waits-other");
    let [change, one, two] = ["a", "b", "c"].map(|c| hand_in("461", &["T01"], c));
    for on in [&one, &two] {
        let wait = batch::Wait {
            change: &change,
            on,
            state: HandInState::Waiting,
        };
        chain_waits(&b.lane(), &b.lines(), &wait).unwrap();
        b.append("waits", &json!({"tier": "correctness"}));
        chain_waits(&b.lane(), &b.lines(), &wait).unwrap();
    }
    assert_eq!(b.lines().len(), 4);
}

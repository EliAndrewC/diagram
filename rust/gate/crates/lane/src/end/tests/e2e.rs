// `make lane-end` over a real repository. No value stands in for it here: what the end does with the batch's fix-up is moves of refs, a
// commit carried onto `staging`, and a worktree's uncommitted work kept as a commit, each made and read by `git` itself.

use l7r_gate_core::ci::fixtures::{commit, git, put, repo};
use serde_json::{json, Value};

use super::{written, Shape, REASON, REF};
use crate::log::{self, BatchState, HandInState};

// The batch of [`super`]'s doc with its two hand-ins, its candidate's ref and its done refs real, and the coordinator's tree a worktree.
fn lane13_git(tag: &str, fixing: bool) -> Shape {
    let dir = repo(tag);
    let p = dir.path();
    commit(p, "rust/a.rs", "a\n");
    let a = git(p, &["rev-parse", "HEAD"]);
    commit(p, "rust/b.rs", "b\n");
    let b = git(p, &["rev-parse", "HEAD"]);
    git(p, &["update-ref", REF, &b]);
    git(p, &["update-ref", "refs/l7r/done/464-T01", &a]);
    git(p, &["update-ref", "refs/l7r/done/464-T02", &b]);
    let coordinator = l7r_gate_core::ci::layout_world::coordinator_tree(p);
    written((dir, coordinator), [a, b], fixing)
}

fn has_ref(s: &Shape, name: &str) -> bool {
    !git(s.dir.path(), &["for-each-ref", name]).is_empty()
}

// The words of the end's `owed` line.
fn owed(s: &Shape) -> String {
    let lane = s.lane();
    lane.last().unwrap()["line"].as_str().unwrap().to_owned()
}

#[test]
fn lane_13_ended_lands_nothing_ejects_nothing_and_every_reader_reads_it_ended_its_hand_ins_waiting()
{
    let s = lane13_git("lane-end-13", false);
    assert_eq!(
        s.states(),
        vec![
            HandInState::InBatch("lane-13".to_owned()),
            HandInState::InBatch("lane-13".to_owned())
        ]
    );
    let before = s.lane().len();
    // an end refused, for its reason or by a log it cannot write, leaves the candidate's ref standing
    assert_eq!(s.end(Some("lane-13"), Some("later")).code, 2);
    let file = log::path(&s.common);
    let mode = std::os::unix::fs::PermissionsExt::from_mode;
    std::fs::set_permissions(&file, mode(0o444)).unwrap();
    assert_eq!(s.end(Some("lane-13"), Some(REASON)).code, 1);
    std::fs::set_permissions(&file, mode(0o644)).unwrap();
    assert!(has_ref(&s, REF));
    let said = s.end(Some("lane-13"), Some(REASON));
    assert_eq!(said.code, 0, "{said:?}");
    let lane = s.lane();
    assert_eq!(lane.len(), before + 2);
    let landed = &lane[before];
    assert_eq!(landed["event"], "landed");
    assert_eq!(landed["batch"], "lane-13");
    assert_eq!(landed["landed"], json!([]));
    assert_eq!(landed["ejected"], json!([]));
    assert_eq!(landed["runs"], 3);
    assert_eq!(landed["minutes"], 27.9);
    assert_eq!(
        landed["ended"],
        json!({"by": "make lane-end", "reason": REASON, "ruling": "ask:lane-13-t25"})
    );
    let owed = &lane[before + 1];
    assert_eq!(owed["event"], "owed");
    assert_eq!(owed["batch"], "lane-13");
    let words = owed["line"].as_str().unwrap();
    assert_eq!(
        words,
        "lane: batch lane-13 ended by make lane-end on the round arbiter's ruling ask:lane-13-t25 - nothing landed, nothing ejected \
         (3 run(s), 27.9 minutes beside the builders): its 2 change(s) wait again, and develop's next snapshot forms a new batch"
    );
    assert_eq!(said.stdout, format!("{words}\n"));
    // every reader: the batch's state, whether a resume finds it open, each hand-in's state
    let b = log::batches(&lane).pop().unwrap();
    assert_eq!(b.state, BatchState::Landed);
    assert!(!b.open());
    // l7r_lane::lane_log::state_of
    assert_eq!(log::state_of(&b.lines), BatchState::Landed);
    assert_eq!(s.states(), vec![HandInState::Waiting, HandInState::Waiting]);
    assert!(!has_ref(&s, REF), "the candidate's ref is deleted");
    assert!(has_ref(&s, "refs/l7r/done/464-T01") && has_ref(&s, "refs/l7r/done/464-T02"));
    // a second end finds it ended and writes nothing
    let again = s.end(Some("lane-13"), Some(REASON));
    assert_eq!(again.code, 1);
    assert_eq!(
        again.stderr,
        "lane: batch lane-13 is not open (landed) - nothing to end\n"
    );
    assert_eq!(s.lane().len(), before + 2);
}

const KEPT: &str = "refs/l7r/fixup-ended/lane-13";

// The same batch with its fix-up r34 ARRIVED (one commit on the batch as carried, at the ref) and `staging` one hand-in past the batch's
// snapshot; `staged` sets `hand-in-base`; `clash` makes that hand-in add the fix-up's own file, so the carry stops.
fn arrived(tag: &str, staged: bool, clash: bool) -> (Shape, String, String) {
    let s = lane13_git(tag, false);
    let p = s.dir.path();
    // one path a commit
    let commit = |rel: &str, text: &str| {
        put(p, rel, text);
        git(p, &["add", rel]);
        git(p, &["commit", "-qm", "c"]);
    };
    git(p, &["checkout", "-q", "-b", "staging"]);
    let other = if clash { "rust/fix.rs" } else { "rust/d.rs" };
    commit(other, "another hand-in\n");
    let tip = git(p, &["rev-parse", "HEAD"]);
    git(p, &["checkout", "-q", "main"]);
    commit("rust/fix.rs", "the fix-up's lines\n");
    let fix = git(p, &["rev-parse", "HEAD"]);
    git(p, &["update-ref", REF, &fix]);
    if staged {
        put(
            &s.coordinator,
            l7r_lane_facts::switches::FILE,
            &json!({"hand-in-base": {"state": "staged"}}).to_string(),
        );
    }
    (s, tip, fix)
}

// An ended batch's ARRIVED fix-up is carried onto `staging` - its delta alone, one commit on the tip that stands - so that the next
// snapshot batch holds it and does not meet the same red again.
#[test]
fn an_ended_batch_s_arrived_fix_up_is_carried_onto_staging() {
    let (s, tip, fix) = arrived("lane-end-fixup", true, false);
    let p = s.dir.path();
    let said = s.end(Some("lane-13"), Some(REASON));
    assert_eq!(said.code, 0, "{said:?}");
    let now = git(p, &["rev-parse", "refs/heads/staging"]);
    assert_ne!(now, tip, "staging moved");
    assert_eq!(git(p, &["rev-parse", "refs/heads/staging^"]), tip);
    assert_eq!(
        git(p, &["show", "refs/heads/staging:rust/fix.rs"]),
        "the fix-up's lines"
    );
    assert_eq!(
        git(p, &["show", "refs/heads/staging:rust/d.rs"]),
        "another hand-in"
    );
    let subject = git(p, &["log", "-1", "--format=%s", "refs/heads/staging"]);
    let named = subject.contains("lane-13") && subject.contains("r34");
    assert!(named, "{subject}");
    let words = owed(&s);
    let carried = format!(
        "its fix-up r34 ({}) carried onto staging as {}",
        &fix[..10],
        &now[..10]
    );
    assert!(words.contains(&carried), "{words}");
    assert!(!has_ref(&s, REF) && !has_ref(&s, KEPT));
}

// Off `staged`, and where a run of the batch dropped the fix-up (its `fixed` line's code not 0), nothing is carried or filed: `staging`
// stands, and the commit is kept under its own ref and named.
#[test]
fn a_fix_up_that_is_not_to_be_carried_is_kept_and_named() {
    for (tag, staged, why) in [
        ("lane-end-fixup-origin", false, "hand-in-base is not staged"),
        (
            "lane-end-fixup-dropped",
            true,
            "not carried: a run of the batch dropped it",
        ),
    ] {
        let (s, tip, fix) = arrived(tag, staged, false);
        let p = s.dir.path();
        if staged {
            let log = log::path(&s.common);
            let fixed = json!({"utc": "2026-11-29T09:44:00Z", "event": "fixed", "batch": "lane-13", "commit": fix, "code": 2});
            let text = std::fs::read_to_string(&log).unwrap() + &fixed.to_string() + "\n";
            std::fs::write(&log, text).unwrap();
        }
        let said = s.end(Some("lane-13"), Some(REASON));
        assert_eq!(said.code, 0, "{said:?}");
        assert_eq!(git(p, &["rev-parse", "refs/heads/staging"]), tip);
        assert_eq!(git(p, &["rev-parse", KEPT]), fix);
        assert!(!has_ref(&s, REF));
        assert_eq!(crate::repairs::read(&s.common).len(), 1);
        let words = owed(&s);
        assert!(words.contains(why), "{words}");
        let kept = format!("its fix-up r34 ({}) is kept at {KEPT}", &fix[..10]);
        assert!(words.contains(&kept), "{words}");
    }
}

// A carry that stops ends the batch all the same (the ruling carried out), `staging` unmoved and the commit kept under its own ref. It is
// FILED as an integrate repair, `why` `ended`, its delta kept at its own ref for the handout to pick, so `make builder-next` offers it
// and the `owed` line names it instead of a carry by hand. That filing answers the fix-up's own entry moot and parks its handed-in
// commit's done ref: two entries for one commit would leave the old one to close by hand.
#[test]
fn a_fix_up_whose_carry_stops_is_kept_and_filed_for_a_builder_its_own_entry_answered_moot() {
    let (s, tip, fix) = arrived("lane-end-fixup-filed", true, true);
    let p = s.dir.path();
    let done_ref = "refs/l7r/done/464-T09";
    git(p, &["update-ref", done_ref, &fix]);
    let pool = s.common.join(l7r_base::names::POOL_LOG);
    let done = json!({"event": "done", "handed_in": true, "detail": "464 T09", "commit": fix, "repair_of": "r34", "base": "staged", "utc": "2026-11-29T09:40:00Z"});
    let text = std::fs::read_to_string(&pool).unwrap() + &done.to_string() + "\n";
    std::fs::write(&pool, text).unwrap();
    let said = s.end(Some("lane-13"), Some(REASON));
    assert_eq!(said.code, 0, "{said:?}");
    assert_eq!(git(p, &["rev-parse", "refs/heads/staging"]), tip);
    assert_eq!(git(p, &["rev-parse", KEPT]), fix);
    assert!(!has_ref(&s, REF) && !has_ref(&s, done_ref));
    let repairs = crate::repairs::read(&s.common);
    let e = repairs.last().unwrap();
    assert_eq!(e["repair"], "r35");
    assert_eq!(
        (&e["kind"], &e["why"], &e["batch"]),
        (
            &json!("integrate"),
            &json!("ended"),
            &json!("ended-lane-13")
        )
    );
    assert_eq!(
        (&e["feature"], &e["tasks"], &e["ejected"]),
        (&json!(""), &json!([]), &json!([fix]))
    );
    let carry = "refs/l7r/fixup-carry/lane-13";
    assert_eq!(e["attempt"], carry);
    assert_eq!(git(p, &["rev-parse", carry]), fix);
    let unit = e["units"][0].as_str().unwrap_or_default();
    assert!(unit.ends_with("stops in conflict on rust/fix.rs"), "{e}");
    let moot: Vec<Value> = log::lines_of(&pool)
        .into_iter()
        .filter(|l| l["event"] == l7r_lane::lane_log::MOOT)
        .collect();
    assert_eq!(moot.len(), 1, "{moot:?}");
    assert_eq!(
        (
            &moot[0]["repair_of"],
            &moot[0]["batch"],
            &moot[0]["changes"]
        ),
        (&json!("r34"), &json!("lane-13"), &json!([fix]))
    );
    let why = moot[0]["moot"].as_str().unwrap_or_default();
    assert!(why.contains("filed as integrate repair r35"), "{why}");
    let words = owed(&s);
    for said in [
        "stops in conflict on rust/fix.rs",
        "filed as integrate repair r35",
        "its fix-up r34 answered moot by that filing",
        &format!("its fix-up r34 ({}) is kept at {KEPT}", &fix[..10]),
    ] {
        assert!(words.contains(said), "{words}");
    }
    assert!(!words.contains("by hand"), "{words}");
}

// The pool tree held for the batch's fix-up (under every task of its repair entry) is freed by the end, its uncommitted work kept at
// `refs/l7r/fixup-ended/<id>` first; and the fix-up's entry, open while the batch awaited it, is closed.
#[test]
fn the_end_frees_its_fix_up_s_tree_its_uncommitted_work_kept() {
    let s = lane13_git("lane-end-fixup-tree", true);
    let open = || -> Vec<String> {
        let open = l7r_queue::builder_queue::repairs::open(&s.common);
        open.into_iter().map(|r| r.id).collect()
    };
    assert_eq!(open(), ["r34"]);
    let p = s.dir.path();
    let b1 = p.join(".worktrees/b1");
    git(
        p,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &b1.to_string_lossy(),
            "HEAD",
        ],
    );
    std::fs::write(b1.join("rust/fix.rs"), "half done\n").unwrap();
    let mut trees = l7r_base::builder_pool::read_all(&s.common);
    trees.push(l7r_base::builder_pool::Tree {
        tree: b1.clone(),
        feature: "464".to_owned(),
        tasks: vec!["T01".to_owned(), "T02".to_owned()],
        since: "2026-11-29T09:12:30Z".to_owned(),
    });
    l7r_base::builder_pool::write(&s.common, &trees).unwrap();
    let said = s.end(Some("lane-13"), Some(REASON));
    assert_eq!(said.code, 0, "{said:?}");
    assert!(open().is_empty());
    let landed = &s.lane()[3];
    assert_eq!(
        (landed["runs"].clone(), landed["minutes"].clone()),
        (json!(1), json!(13.1))
    );
    let now = l7r_base::builder_pool::read(&s.common);
    assert!(now.iter().find(|x| x.tree == b1).unwrap().tasks.is_empty());
    let kept = "refs/l7r/fixup-ended/lane-13";
    assert_eq!(
        git(p, &["show", &format!("{kept}:rust/fix.rs")]),
        "half done"
    );
    let words = owed(&s);
    let freed = format!(
        "; its fix-up r34's tree {} freed (its uncommitted work kept at {kept}, ",
        b1.display()
    );
    assert!(words.contains(&freed), "{words}");
}

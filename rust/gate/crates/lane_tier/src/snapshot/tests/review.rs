// 483 T55, RED FIRST: at `review-tier` `staged-to-develop` the correctness tier asks each snapshot's tier review (the snapshot
// batch's `lane_batch/src/run/snapshot/review.rs` asks it at `develop-to-main` alone) - its bundle and ONE `owed` line at the snapshot, its
// checks run beside it, `develop` held until the reply is recorded green; a red reply ejects the change a finding names, and a
// finding on a commit no ejection takes out files one repair.

use super::*;

// The clone's record at `review-tier` `staged-to-develop` (483 T55: the value taken again).
fn staged_to_develop(w: &World) {
    let home = l7r_shared::tiers::clone_of(&w.common);
    let file = home.join("docs/settings/switches.json");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, r#"{"review-tier": {"state": "staged-to-develop"}}"#).unwrap();
}

fn green() -> Make {
    Make {
        codes: Vec::new(),
        calls: RefCell::new(Vec::new()),
    }
}

#[test]
fn at_staged_to_develop_a_green_snapshot_holds_develop_until_its_review_is_recorded() {
    let w = World::new("check-review-held");
    staged_to_develop(&w);
    let m = green();
    let mut seen = None;
    let before = w.tip(DEVELOP);
    let s = w.hand_in("b.txt");
    one_step(&w, &m, 0.0, 100.0, &mut seen);
    // the old code moved develop with no review asked
    assert_eq!(w.tip(DEVELOP), before, "develop moved with its review owed");
    let owed = of(&w, "owed");
    let review: Vec<&Value> = owed.iter().filter(|l| l["review"].is_string()).collect();
    assert_eq!(review.len(), 1, "{owed:?}");
    assert_eq!(review[0]["batch"], "check-1");
    assert_eq!(review[0]["changes"], serde_json::json!([s]));
    assert!(std::path::Path::new(review[0]["review"].as_str().unwrap()).is_file());
}

// The reply `text` recorded for snapshot `id` as the `tier-cycle` agent records it: `make tier-review DO=record BATCH=<id>
// REPLY=<file>`, which reads the snapshot's changes from its `owed` line.
fn record(w: &World, id: &str, text: &str) -> String {
    let reply = w.common.join(format!("{id}.reply"));
    std::fs::write(&reply, text).unwrap();
    let tree = l7r_shared::tiers::clone_of(&w.common);
    let args = ["record", id, reply.to_str().unwrap()];
    let r = crate::review::cli(&args, &w.common, &tree, "2026-12-13T10:00:00Z");
    assert_eq!(r.code, 0, "{} {}", r.stdout, r.stderr);
    r.stdout
}

#[test]
fn a_held_snapshot_waits_while_owed_and_moves_develop_once_its_review_is_clear() {
    let w = World::new("check-review-clear");
    staged_to_develop(&w);
    let m = green();
    let mut seen = None;
    let s = w.hand_in("b.txt");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(events(&w), ["snapshot", "owed", "run", "review-held"]);
    // owed: a later hand-in is not snapshotted while the hold stands, nothing run
    w.hand_in("c.txt");
    assert!(!one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(m.calls.borrow().len(), 2);
    assert_eq!(of(&w, "snapshot").len(), 1);
    assert!(record(&w, "check-1", "VERDICT: CLEAR\n").contains("CLEAR - recorded"));
    // the reply green: develop moved to the held snapshot, its `moved` line naming the review, the refresh started
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(develop_at(&w), s);
    let moved = of(&w, "moved");
    assert_eq!(moved[0]["id"], "check-1");
    assert_eq!(moved[0]["review"], "check-1");
    assert_eq!(refreshes(&w), 1);
    // the hold ended: the next step takes the later hand-in as snapshot check-2, its own review owed
    one_step(&w, &m, 0.0, 100.0, &mut seen);
    let owed = of(&w, "owed");
    assert_eq!(owed.last().unwrap()["batch"], "check-2");
}

#[test]
fn a_red_review_ejects_the_change_its_finding_names_and_the_snapshot_runs_again() {
    let w = World::new("check-review-red");
    staged_to_develop(&w);
    let m = green();
    let mut seen = None;
    let before = w.tip(DEVELOP);
    let a = w.hand_in("a.txt");
    let b = w.hand_in("b.txt");
    one_step(&w, &m, 0.0, 100.0, &mut seen);
    let said = record(
        &w,
        "check-1",
        &format!(
            "FINDING {} | redo | dependent: no | occurred: yes | wrong\nVERDICT: FINDINGS\n",
            &b[..10]
        ),
    );
    assert!(said.contains("1 finding(s)"), "{said}");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    let eject = of(&w, "eject");
    assert_eq!(eject.len(), 1);
    assert_eq!(eject[0]["change"], b.as_str());
    assert_eq!(eject[0]["batch"], "check-1");
    assert!(crate::repairs::read(&w.common)[0]["units"][0]
        .as_str()
        .unwrap()
        .starts_with("review "));
    let released = of(&w, "review-released");
    assert_eq!(released[0]["ejected"], serde_json::json!([b]));
    assert_eq!(w.tip(DEVELOP), before);
    // run again: a's review asked afresh (b and its revert are no change to review), held, then moved once clear
    one_step(&w, &m, 0.0, 100.0, &mut seen);
    let owed: Vec<Value> = of(&w, "owed")
        .into_iter()
        .filter(|l| l["review"].is_string())
        .collect();
    assert_eq!(owed.last().unwrap()["changes"], serde_json::json!([a]));
    let id = owed.last().unwrap()["batch"].as_str().unwrap().to_owned();
    record(&w, &id, "VERDICT: CLEAR\n");
    one_step(&w, &m, 0.0, 100.0, &mut seen);
    assert!(holds(&w, &w.tip(DEVELOP), "a.txt"));
    assert!(!holds(&w, &w.tip(DEVELOP), "b.txt"));
}

#[test]
fn a_finding_no_ejection_takes_out_files_one_repair_and_the_snapshot_is_not_run_again() {
    let w = World::new("check-review-spent");
    staged_to_develop(&w);
    let m = green();
    let mut seen = None;
    let before = w.tip(DEVELOP);
    let s = w.hand_in("b.txt");
    one_step(&w, &m, 0.0, 100.0, &mut seen);
    // a finding on a commit the snapshot's chain does not review (the base): recorded with it named
    let reply = w.common.join("spent.reply");
    std::fs::write(
        &reply,
        format!(
            "FINDING {} | scope | dependent: no | occurred: yes | wrong\nVERDICT: FINDINGS\n",
            &before[..10]
        ),
    )
    .unwrap();
    let tree = l7r_shared::tiers::clone_of(&w.common);
    let args = [
        "record",
        "check-1",
        reply.to_str().unwrap(),
        before.as_str(),
    ];
    let r = crate::review::cli(&args, &w.common, &tree, "2026-12-13T10:00:00Z");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert!(of(&w, "eject").is_empty());
    let released = of(&w, "review-released");
    assert_eq!(released[0]["spent"], true);
    let repairs = crate::repairs::read(&w.common);
    assert_eq!(repairs.len(), 1);
    assert_eq!(repairs[0]["why"], "review");
    assert_eq!(repairs[0]["kind"], "integrate");
    let owed = of(&w, "owed");
    assert_eq!(owed.last().unwrap()["repair"], "r1");
    assert_eq!(repairs[0]["units"], serde_json::json!(["review f1 scope"]));
    // the spent snapshot is read as a red one: staging unmoved, nothing run again
    let calls = m.calls.borrow().len();
    assert!(!one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(m.calls.borrow().len(), calls);
    assert_eq!(w.tip(DEVELOP), before);
    assert_eq!(w.tip(STAGING), s);
}

#[test]
fn at_staged_to_develop_a_green_prefix_of_a_bisection_moves_no_develop() {
    let w = World::new("check-review-bisect");
    staged_to_develop(&w);
    let m = ByFile::new(&["bad.txt"]);
    let before = w.tip(DEVELOP);
    let a = w.hand_in("a.txt");
    let bad = w.hand_in("bad.txt");
    assert!(step_by(&w, &m, &mut None));
    // the bisection found bad by its prefixes, a's green prefix moving nothing
    assert_eq!(of(&w, "eject")[0]["change"], bad.as_str());
    assert!(of(&w, "moved").is_empty());
    assert_eq!(w.tip(DEVELOP), before);
    // the snapshot run again over a alone, its review owed and held
    let owed: Vec<Value> = of(&w, "owed")
        .into_iter()
        .filter(|l| l["review"].is_string())
        .collect();
    assert_eq!(owed.last().unwrap()["changes"], serde_json::json!([a]));
    assert_eq!(of(&w, "review-held").len(), 1);
}

#[test]
fn at_another_tier_the_correctness_tier_asks_no_review() {
    let w = World::new("check-review-none");
    let m = green();
    let mut seen = None;
    w.hand_in("a.txt");
    one_step(&w, &m, 0.0, 100.0, &mut seen);
    assert!(of(&w, "owed").is_empty());
    assert!(of(&w, "moved")[0]["review"].is_null());
}

// 483 T55 (its plan review, round 2): a snapshot frozen before the switch to `staged-to-develop` and green after it owes its review
// before it moves `develop` - the knob read again at the move.
#[test]
fn a_snapshot_frozen_before_the_switch_owes_its_review_before_it_moves_develop() {
    let w = World::new("check-review-switch");
    let before = w.tip(DEVELOP);
    let s = w.hand_in("b.txt");
    let checks = checks();
    let clock = || 100.0;
    let t = |c: &str| tree(&w.common, c);
    // the switch made while the snapshot's checks run
    let make = |_: &Path, _: &str, _: &Path| {
        staged_to_develop(&w);
        0
    };
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
    };
    step(&tier, &mut None).unwrap();
    assert_eq!(w.tip(DEVELOP), before);
    assert_eq!(events(&w), ["snapshot", "run", "owed", "review-held"]);
    assert_eq!(of(&w, "owed")[0]["changes"], serde_json::json!([s]));
}

// A blocking hand-in's prefix (468 T44) run green at `staged-to-develop` is held for its review: the step ends there, the whole tip
// not run and `develop` unmoved until the reply is read.
#[test]
fn a_blocking_prefix_held_for_its_review_runs_nothing_more() {
    use super::direct::{handed_in, stepped, world, BLOCKING};
    let (w, _origin) = world("check-review-first");
    staged_to_develop(&w);
    let before = w.tip(DEVELOP);
    handed_in(&w, "T02", "- [ ] T02 an ordinary task", "x.txt");
    let b = handed_in(&w, "T01", BLOCKING, "fix.txt");
    handed_in(&w, "T07", "- [ ] T07 another ordinary task", "z.txt");
    assert!(stepped(&w, &|_, _| 0, &no_push, &no_mirror));
    let snaps = of(&w, "snapshot");
    assert_eq!(snaps.len(), 1, "{snaps:?}");
    assert_eq!(snaps[0]["snapshot"], b.as_str());
    assert_eq!(of(&w, "review-held").len(), 1);
    assert_eq!(w.tip(DEVELOP), before);
}

// Two findings on one change eject it once, the repair holding both; a snapshot left with only that change and its revert asks no
// review and moves `develop`.
#[test]
fn two_findings_on_one_change_eject_it_once_and_a_chain_with_nothing_to_review_owes_none() {
    let w = World::new("check-review-twice");
    staged_to_develop(&w);
    let m = green();
    let mut seen = None;
    let b = w.hand_in("b.txt");
    one_step(&w, &m, 0.0, 100.0, &mut seen);
    let finding = |what: &str| {
        format!(
            "FINDING {} | {what} | dependent: no | occurred: yes | wrong\n",
            &b[..10]
        )
    };
    let said = record(
        &w,
        "check-1",
        &format!("{}{}VERDICT: FINDINGS\n", finding("redo"), finding("scope")),
    );
    assert!(said.contains("2 finding(s)"), "{said}");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    let eject = of(&w, "eject");
    assert_eq!(eject.len(), 1);
    assert_eq!(eject[0]["change"], b.as_str());
    assert_eq!(
        crate::repairs::read(&w.common)[0]["units"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    // run again over b and its revert alone: nothing to review, develop moved
    one_step(&w, &m, 0.0, 100.0, &mut seen);
    let reviews = of(&w, "owed")
        .into_iter()
        .filter(|l| l["review"].is_string())
        .count();
    assert_eq!(reviews, 1);
    assert_eq!(develop_at(&w), staging_at(&w));
    assert!(!holds(&w, &w.tip(DEVELOP), "b.txt"));
}

// 489 T99: a snapshot held for its review whose green then does not merge with a filing ends its hold as it is kept, so the tier
// is not stopped at it; the promotion tried again names the review.
#[test]
fn a_held_green_that_cannot_merge_with_a_filing_ends_its_hold_and_is_kept() {
    const NOTE: &str = "specs/451-x/note.md";
    let w = World::new("check-review-kept");
    staged_to_develop(&w);
    let m = green();
    let mut seen = None;
    let before = w.tip(DEVELOP);
    w.hand_in(NOTE);
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    record(&w, "check-1", "VERDICT: CLEAR\n");
    let side = w.root.with_file_name("filing");
    let at = side.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, &before],
    );
    let file = |text: &str| {
        commit(&side, NOTE, text);
        let sha = git(&side, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", DEVELOP, &sha]);
    };
    file("filed\n");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(of(&w, "review-released")[0]["kept"], true);
    // the hold ended: the next step waits on develop alone, and runs nothing
    assert!(!one_step(&w, &m, 0.0, 100.0, &mut seen));
    file("x\n");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(of(&w, "moved")[0]["review"], "check-1");
    assert_eq!(of(&w, "snapshot").len(), 1);
}

// A HAND-IN WAITS FOR ITS DEPENDENCY'S REPAIR (feature 470 T36, `waits.rs`): r133 - 468 T62 (987ad24ce3) was built on a tree whose
// base held 468 T58 (14923e0a7f); T58 was ejected from `staging` at check-631, T62 handed in onto the revert at 06:17Z, and
// check-633 ran T62 without T58 and ejected it, its line naming no T58 to wait on. Here the dependent's `done` line names the
// commits its base held (`built_on`), and the tier holds its snapshot short of the dependent until the dependency's repair is on
// `staging` - in both orders: the dependent handed in after the ejection, and one already on `staging` when it came - and a
// repair handed in red and ejected in its turn answers nothing (lane-97's tier review, finding f148).

use super::direct::handed_in;
use super::*;

// `files` handed in as feature 77's `task`: a commit on `staging`, its `done` line naming `built_on` where any is given.
fn hand(w: &World, task: &str, files: &[(&str, &str)], built_on: &[String]) -> String {
    keyed(w, &format!("77 {task}"), None, files, built_on)
}

// `files` handed in under `detail` (`77 T58`, or a tier repair's `main r603`): a commit on `staging`, its `done` line a
// hand-in's, or where `repair_of` names one a tier repair's as `make builder-done T=r<n> F=main` writes it (no `handed_in`).
fn keyed(
    w: &World,
    detail: &str,
    repair_of: Option<&str>,
    files: &[(&str, &str)],
    built_on: &[String],
) -> String {
    let side = w.root.with_file_name("hand");
    if !side.is_dir() {
        git(
            &w.root,
            &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
        );
    }
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    for (f, text) in files {
        std::fs::create_dir_all(side.join(f).parent().unwrap()).unwrap();
        std::fs::write(side.join(f), text).unwrap();
    }
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-qm", &format!("{detail}: a hand-in")]);
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    let mut line = serde_json::json!({"utc": l7r_gate_core::record::repo::utc_now(), "event": "done", "tree": "t",
        "detail": detail, "commit": sha, "base": "staged"});
    match repair_of {
        Some(r) => line["repair_of"] = serde_json::json!(r),
        None => line["handed_in"] = serde_json::json!(true),
    }
    if !built_on.is_empty() {
        line["built_on"] = serde_json::json!(built_on);
    }
    let log = w.common.join(l7r_base::names::POOL_LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    text.push_str(&line.to_string());
    text.push('\n');
    std::fs::write(&log, text).unwrap();
    sha
}

// Red where the tree holds T58's red `bad.txt` or another change's red `worse.txt`, or T62's `uses.txt` without T58's `mod.txt`
// (the module T62 was built on), or `uses2.txt` without T59's `mod2.txt`.
fn checks(tree: &Path, _: &str) -> i32 {
    let has = |f: &str| tree.join(f).exists();
    i32::from(
        has("bad.txt")
            || has("worse.txt")
            || (has("uses.txt") && !has("mod.txt"))
            || (has("uses2.txt") && !has("mod2.txt")),
    ) * 2
}

fn step_once(w: &World) -> bool {
    super::direct::stepped(w, &checks, &|_, _| Ok(()), &|_| Ok(()))
}

fn ejected(w: &World) -> Vec<String> {
    of(w, "eject")
        .iter()
        .filter_map(|l| l["change"].as_str().map(str::to_owned))
        .collect()
}

// The world with feature 77's tasks file on every branch, so a hand-in's box reads.
fn world(tag: &str) -> World {
    let (w, _origin) = super::direct::world(tag);
    handed_in(&w, "T01", "- [ ] T01 a task", "");
    for r in [DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, STAGING]);
    }
    w
}

#[test]
fn a_dependent_handed_in_after_its_dependency_was_ejected_waits_for_the_repair_and_is_never_ejected(
) {
    let w = world("waits-after");
    let x = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    assert!(step_once(&w));
    assert_eq!(ejected(&w), [x.clone()]);
    // develop took the revert: T58 is out of both
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    let revert = w.tip(STAGING);
    let snapshots = of(&w, "snapshot").len();
    // T62 was built on a base holding T58 and is handed in onto the revert
    let d = hand(&w, "T62", &[("uses.txt", "u\n")], &[x.clone()]);
    assert!(!step_once(&w));
    assert_eq!(of(&w, "snapshot").len(), snapshots, "no snapshot runs");
    assert_eq!(w.tip(DEVELOP), revert);
    assert_eq!(ejected(&w), [x.clone()]);
    let waits = of(&w, "waits");
    assert_eq!(waits.len(), 1, "{waits:?}");
    assert_eq!(waits[0]["tier"], TIER);
    assert_eq!(waits[0]["change"], d.as_str());
    assert_eq!(waits[0]["on"], x.as_str());
    assert_eq!(waits[0]["revert"], revert.as_str());
    assert_eq!(waits[0]["repair"], "r1");
    assert_eq!(waits[0]["cut"], revert.as_str());
    // a second poll says nothing new
    assert!(!step_once(&w));
    assert_eq!(of(&w, "waits").len(), 1);
    // T58's repair reaches staging: the whole chain runs, green, and T62 was never charged
    let r = hand(&w, "T58", &[("mod.txt", "m\n")], &[x.clone(), revert, d]);
    assert!(step_once(&w));
    assert_eq!(w.tip(DEVELOP), r);
    assert_eq!(ejected(&w), [x]);
}

#[test]
fn a_dependent_already_on_staging_when_its_dependency_is_ejected_waits_with_the_span() {
    let w = world("waits-before");
    let start = w.tip(DEVELOP);
    let x = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    let d = hand(&w, "T62", &[("uses.txt", "u\n")], &[x.clone()]);
    assert!(step_once(&w));
    // T58 ejected, T62 not: the snapshot past the revert is held short of T58, so develop stays where it was
    assert_eq!(ejected(&w), [x.clone()]);
    assert_eq!(w.tip(DEVELOP), start);
    let waits = of(&w, "waits");
    assert_eq!(waits.len(), 1, "{waits:?}");
    assert_eq!(waits[0]["change"], d.as_str());
    assert_eq!(waits[0]["cut"], start.as_str());
    let r = hand(&w, "T58", &[("mod.txt", "m\n")], &[x.clone(), d]);
    assert!(step_once(&w));
    assert_eq!(w.tip(DEVELOP), r);
    assert_eq!(ejected(&w), [x]);
}

#[test]
fn a_dependent_whose_base_held_the_revert_or_whose_repair_was_mooted_does_not_wait() {
    let w = world("waits-none");
    let x = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    assert!(step_once(&w));
    let revert = w.tip(STAGING);
    // built on a base holding the revert too: built without T58, nothing to wait on
    let e = hand(&w, "T63", &[("e.txt", "e\n")], &[x.clone(), revert]);
    assert!(step_once(&w));
    assert_eq!(w.tip(DEVELOP), e);
    // T58's repair answered moot (make repair-moot): T62 no longer waits, and runs - red here, so ejected as before
    let log = w.common.join(l7r_base::names::POOL_LOG);
    let mut text = std::fs::read_to_string(&log).unwrap();
    text.push_str("{\"event\":\"moot\",\"repair_of\":\"r1\",\"moot\":\"withdrawn by hand\"}\n");
    std::fs::write(&log, text).unwrap();
    let d = hand(&w, "T62", &[("uses.txt", "u\n")], &[x.clone()]);
    assert!(step_once(&w));
    assert!(of(&w, "waits").is_empty());
    assert_eq!(ejected(&w), [x, d]);
}

// 470 T64: a dependency the tripwire HELD (its `eject` line naming no repair, the round arbiter asked) left the dependent no lever
// but a later hand-in of its tasks - `make repair-moot R=` cannot name an empty repair. `make repair-moot C=<the change>` answers
// the wait by the change itself: the dependent runs (red here, so ejected as before).
#[test]
fn a_dependency_held_for_the_arbiter_is_answered_by_a_moot_of_its_change() {
    let w = world("waits-held");
    let x = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    assert!(step_once(&w));
    // the tripwire's hold: the eject line names no repair, the trigger it waits on instead
    let lane = w.common.join("l7r-lane/lane.jsonl");
    let text = std::fs::read_to_string(&lane).unwrap().replace(
        "\"repair\":\"r1\"",
        "\"repair\":null,\"arbiter\":\"ask:lane-77-T58\"",
    );
    std::fs::write(&lane, text).unwrap();
    let d = hand(&w, "T62", &[("uses.txt", "u\n")], &[x.clone()]);
    assert!(!step_once(&w));
    let waits = of(&w, "waits");
    assert_eq!(waits.len(), 1, "{waits:?}");
    assert_eq!(waits[0]["repair"], "");
    let r = crate::moot::moot_change(
        &w.common,
        Some(&x),
        Some("the arbiter accepted its ejection"),
        "2026-12-02T09:00:00Z",
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(step_once(&w));
    assert_eq!(ejected(&w), [x, d]);
}

#[test]
fn a_repair_handed_in_red_and_ejected_answers_nothing_and_the_dependent_waits_on() {
    let w = world("waits-red-repair");
    let x = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    assert!(step_once(&w));
    let repair = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    assert!(step_once(&w));
    assert_eq!(ejected(&w), [x.clone(), repair.clone()]);
    // T62, built on a base holding T58, is handed in after both ejections
    let d = hand(&w, "T62", &[("uses.txt", "u\n")], &[x.clone()]);
    let held = w.tip(DEVELOP);
    assert!(!step_once(&w));
    assert_eq!(w.tip(DEVELOP), held);
    assert_eq!(ejected(&w), [x.clone(), repair.clone()]);
    let waits = of(&w, "waits");
    assert_eq!(waits.len(), 1, "{waits:?}");
    assert_eq!(waits[0]["change"], d.as_str());
    assert_eq!(waits[0]["on"], x.as_str());
    // the repair's own repair reaches staging green: the hold lifts and T62 was never charged
    let green = hand(&w, "T58", &[("mod.txt", "m\n")], &[]);
    assert!(step_once(&w));
    assert_eq!(w.tip(DEVELOP), green);
    assert_eq!(ejected(&w), [x, repair]);
}

// 489 T09: a tier repair is handed in keyed `main r<n>` (`repair_of` r<n>, no `handed_in`, no task of its own), so it shares no
// task with the change it repairs, and where that change was itself such a repair no hand-in of it is read at all: r603's fix
// c8101e5a3f reached `staging` at 16:25Z 2026-12-17, yet 477 T740 (4190836ae6), built on r602's ejected f9f6f87844, waited on it
// 3.4 h. A `done` line answering the eject's repair answers the wait.
#[test]
fn a_tier_repair_handed_in_keyed_main_r_n_answers_the_wait_on_the_change_it_repairs() {
    let w = world("waits-main-repair");
    let x = keyed(
        &w,
        "main r0",
        Some("r0"),
        &[("mod.txt", "m\n"), ("bad.txt", "b\n")],
        &[],
    );
    assert!(step_once(&w));
    assert_eq!(ejected(&w), [x.clone()]);
    let d = hand(&w, "T62", &[("uses.txt", "u\n")], &[x.clone()]);
    assert!(!step_once(&w));
    let waits = of(&w, "waits");
    assert_eq!(waits.len(), 1, "{waits:?}");
    assert_eq!(waits[0]["repair"], "r1");
    // the repair, keyed as `make builder-done T=r1 F=main` keys it, reaches staging: the wait lifts and the chain runs green
    let r = keyed(&w, "main r1", Some("r1"), &[("mod.txt", "m\n")], &[]);
    let other = hand(&w, "T65", &[("worse.txt", "w\n")], &[]);
    step_once(&w);
    assert_eq!(
        ejected(&w),
        [x, other],
        "the dependent {d} is never charged"
    );
    let runs = of(&w, "run");
    let at_d = runs.iter().find(|l| l["prefix"] == d.as_str()).unwrap();
    assert_eq!(at_d["code"], 0, "{at_d}");
    assert_eq!(at_d["repaired"], serde_json::json!([r]), "{at_d}");
}

#[test]
fn two_dependents_wait_at_the_first_and_the_green_work_before_them_moves_develop() {
    let w = world("waits-two");
    let x = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    assert!(step_once(&w));
    let e = hand(&w, "T63", &[("e.txt", "e\n")], &[]);
    let d = hand(&w, "T62", &[("uses.txt", "u\n")], &[x.clone()]);
    hand(&w, "T64", &[("also.txt", "a\n")], &[x.clone()]);
    step_once(&w);
    assert_eq!(w.tip(DEVELOP), e);
    assert_eq!(ejected(&w), [x.clone()]);
    let waits = of(&w, "waits");
    assert_eq!(waits.len(), 1, "{waits:?}");
    assert_eq!(waits[0]["change"], d.as_str());
    assert_eq!(waits[0]["on"], x.as_str());
    assert_eq!(waits[0]["cut"], e.as_str());
}

#[test]
fn a_dependency_s_revert_and_hand_in_are_read_as_the_logs_have_them() {
    use crate::snapshot::waits::{first, revert_of};
    // a change reverted with another (the revert line's `with`) has that revert
    let lane = vec![
        serde_json::json!({"event": "revert", "branch": STAGING, "reverted": "aaaaaaa", "with": ["bbbbbbb"], "to": "rev1"}),
    ];
    assert_eq!(revert_of(&lane, "bbbbbbb").as_deref(), Some("rev1"));
    // ejected with no revert on staging: nothing to wait on
    let pool = vec![
        serde_json::json!({"event": "done", "handed_in": true, "commit": "ccccccc", "built_on": ["bbbbbbb"]}),
    ];
    let ejects = vec![serde_json::json!({"event": "eject", "change": "bbbbbbb", "repair": "r9"})];
    assert!(first(
        Path::new("/nonexistent"),
        "tip",
        &["ccccccc".to_owned()],
        &pool,
        &ejects
    )
    .is_none());
    // a dependency the pool's log holds no hand-in of is never answered by one: the dependent waits
    let w = world("waits-unknown");
    let x = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    assert!(step_once(&w));
    let revert = w.tip(STAGING);
    let pool = vec![
        serde_json::json!({"event": "done", "handed_in": true, "commit": "ccccccc", "built_on": [x]}),
    ];
    let lane = crate::log::read(&w.common).to_vec();
    assert!(first(&w.root, &revert, &["ccccccc".to_owned()], &pool, &lane).is_some());
}

// 470 T63: once the dependency's repair is on `staging` the wait lifts, but a snapshot red for ANOTHER change is bisected, and a
// prefix ending between the dependent and the repair lacks the repair: run as it stands it charged the dependent. Such a prefix
// runs with the repair applied uncommitted, as a span's revert is, and `develop` is never moved to it.
#[test]
fn a_bisection_prefix_between_a_dependent_and_its_dependency_s_repair_runs_with_the_repair() {
    let w = world("waits-bisect");
    let x = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    assert!(step_once(&w));
    let revert = w.tip(STAGING);
    let d = hand(&w, "T62", &[("uses.txt", "u\n")], &[x.clone()]);
    assert!(!step_once(&w));
    assert_eq!(w.tip(DEVELOP), revert);
    let r = hand(&w, "T58", &[("mod.txt", "m\n")], &[]);
    let other = hand(&w, "T65", &[("worse.txt", "w\n")], &[]);
    assert!(step_once(&w));
    assert_eq!(
        ejected(&w),
        [x, other],
        "the dependent {d} is never charged"
    );
    // the bisection moved develop to the repair, never to the dependent alone; the snapshot after the ejection took the rest
    let moved: Vec<Value> = of(&w, "moved")
        .into_iter()
        .filter(|l| l["prefix"].is_u64())
        .collect();
    assert_eq!(moved.len(), 1, "{moved:?}");
    assert_eq!(moved[0]["to"], r.as_str());
    // 468 T194: the prefix run green, which the filings batch reads
    assert_eq!(moved[0]["ran"], r.as_str());
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    let runs = of(&w, "run");
    let at_d = runs.iter().find(|l| l["prefix"] == d.as_str()).unwrap();
    assert_eq!(at_d["code"], 0, "{at_d}");
    assert_eq!(at_d["repaired"], serde_json::json!([r]));
}

// Lane-115's tier review, f167: the first red prefix ran with the dependency's repair, and the repair is itself red (it carries
// `bad.txt` again). Run alone on `develop`, just before the dependent, the repair is red: the repair is charged, never the
// dependent held under 470 T36.
#[test]
fn a_red_repair_the_first_red_prefix_ran_with_is_charged_and_never_its_dependent() {
    let w = world("waits-bisect-red-repair");
    let x = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    assert!(step_once(&w));
    let d = hand(&w, "T62", &[("uses.txt", "u\n")], &[x.clone()]);
    assert!(!step_once(&w));
    let r = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    step_once(&w);
    assert_eq!(ejected(&w), [x, r], "the dependent {d} is never charged");
    let alone: Vec<Value> = of(&w, "run")
        .into_iter()
        .filter(|l| l["alone"] == true)
        .collect();
    assert_eq!(alone.len(), 1, "{alone:?}");
    assert_eq!(alone[0]["k"], 0);
    assert_eq!(alone[0]["code"], 2);
}

// f167's second arm, and a prefix's second repair failing after its first applied: T62 is built on T58 and T59, both ejected; T58's
// repair applies at the first red prefix, T59's does not (it changes `q.txt`, which T66 made after T62), so that prefix ran without
// it and is red for the missing T59 - T59's repair is charged, never the dependent.
#[test]
fn a_repair_that_does_not_apply_at_the_first_red_prefix_is_charged_and_never_its_dependent() {
    let w = world("waits-bisect-unapplied");
    let x = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    assert!(step_once(&w));
    let y = hand(&w, "T59", &[("mod2.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    assert!(step_once(&w));
    assert_eq!(ejected(&w), [x.clone(), y.clone()]);
    let d = hand(
        &w,
        "T62",
        &[("uses.txt", "u\n"), ("uses2.txt", "u\n")],
        &[x.clone(), y.clone()],
    );
    assert!(!step_once(&w));
    hand(&w, "T65", &[("worse.txt", "w\n")], &[]);
    hand(&w, "T67", &[("e.txt", "e\n")], &[]);
    hand(&w, "T66", &[("q.txt", "q\n")], &[]);
    hand(&w, "T58", &[("mod.txt", "m\n")], &[]);
    let ry = hand(&w, "T59", &[("mod2.txt", "m\n"), ("q.txt", "q2\n")], &[]);
    step_once(&w);
    let out = ejected(&w);
    assert!(
        !out.contains(&d),
        "the dependent {d} is never charged: {out:?}"
    );
    assert_eq!(out[..3], [x, y, ry], "{:?}", of(&w, "run"));
}

// Two dependents of one ejected change wait on its one repair; a prefix holding both runs with the repair once.
#[test]
fn two_dependents_of_one_repair_run_with_it_once_and_neither_is_charged() {
    let w = world("waits-bisect-two");
    let x = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    assert!(step_once(&w));
    let d = hand(&w, "T62", &[("uses.txt", "u\n")], &[x.clone()]);
    let later = hand(&w, "T64", &[("uses.txt", "u2\n")], &[x.clone()]);
    assert!(!step_once(&w));
    let r = hand(&w, "T58", &[("mod.txt", "m\n")], &[]);
    let other = hand(&w, "T65", &[("worse.txt", "w\n")], &[]);
    step_once(&w);
    assert_eq!(
        ejected(&w),
        [x, other],
        "neither {d} nor {later} is charged"
    );
    let runs = of(&w, "run");
    let at_later = runs.iter().find(|l| l["prefix"] == later.as_str()).unwrap();
    assert_eq!(at_later["repaired"], serde_json::json!([r]), "{at_later}");
}

// A dependency ejected with no revert on `staging` names no repair, and a dependent built on two ejected changes that one later
// hand-in repairs (it shares both's tasks) names that repair once.
#[test]
fn a_dependency_with_no_revert_names_nothing_and_one_repair_of_two_is_named_once() {
    use crate::snapshot::waits::repaired;
    let done = |c: &str, built_on: &[&str]| serde_json::json!({"event": "done", "handed_in": true, "commit": c, "detail": "77 T58", "built_on": built_on});
    let pool = vec![
        done("aaaaaaa", &[]),
        done("bbbbbbb", &[]),
        done("ccccccc", &["aaaaaaa", "bbbbbbb"]),
        done("ddddddd", &[]),
    ];
    let chain = ["ccccccc".to_owned(), "ddddddd".to_owned()];
    let ejects = vec![
        serde_json::json!({"event": "eject", "change": "aaaaaaa", "repair": "r1"}),
        serde_json::json!({"event": "eject", "change": "bbbbbbb", "repair": "r2"}),
    ];
    assert!(repaired(Path::new("/nonexistent"), &chain, &pool, &ejects).is_empty());
    let mut lane = ejects;
    lane.push(serde_json::json!({"event": "revert", "branch": STAGING, "reverted": "aaaaaaa", "to": "rev1"}));
    lane.push(serde_json::json!({"event": "revert", "branch": STAGING, "reverted": "bbbbbbb", "to": "rev2"}));
    assert_eq!(
        repaired(Path::new("/nonexistent"), &chain, &pool, &lane),
        [(0, 1, "ddddddd".to_owned())]
    );
}

// 477 T103: a blocking hand-in (468 T44) between a waiting dependent and its dependency's repair. The whole tip holds the repair,
// so nothing waits there, but the prefix through the blocking hand-in lacks it: the tier took that prefix first, its wait cut it to
// `develop` itself, and the step ended there at every poll - the whole tip never ran (2026-12-07 from 13:51Z: 477 T92, c42d877f95,
// built on 479 T33's ejected f4e4bb2a5f; 454 T07's blocking 96687bc803 before T33's repair r327, 724468ebce; no snapshot for an
// hour). A blocking hand-in whose prefix a wait holds is not taken first: the whole tip runs, the dependent with its repair.
#[test]
fn a_blocking_hand_in_between_a_waiting_dependent_and_its_repair_is_not_taken_first() {
    let w = world("waits-blocking");
    let x = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    assert!(step_once(&w));
    let d = hand(&w, "T62", &[("uses.txt", "u\n")], &[x.clone()]);
    assert!(!step_once(&w));
    let snapshots = of(&w, "snapshot").len();
    handed_in(&w, "T70", "- [ ] T70 [blocking] the lane is broken", "");
    let r = hand(&w, "T58", &[("mod.txt", "m\n")], &[]);
    assert!(step_once(&w), "the whole tip runs");
    let snaps = of(&w, "snapshot");
    assert_eq!(snaps.len(), snapshots + 1, "{snaps:?}");
    assert!(snaps[snapshots]["first"].is_null(), "{snaps:?}");
    assert_eq!(develop_at(&w), r);
    assert_eq!(ejected(&w), [x], "the dependent {d} is never charged");
    assert_eq!(of(&w, "waits").len(), 1);
}

// 494 T52: 490 T84 (cd9d5727f4), 496 T04 and 496 T05 changed documents alone and were built on trees whose base held 489 T99,
// ejected at 01:56:35Z 2026-12-19: each waited for its repair r634, and develop with them, though no check compiles or runs a file
// of theirs, so none could be red for the missing change. Such a hand-in waits for nothing.
#[test]
fn a_documents_only_dependent_of_an_ejected_change_does_not_wait() {
    let w = world("waits-documents");
    let x = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    assert!(step_once(&w));
    let d = hand(
        &w,
        "T84",
        &[
            ("docs/process/BUILDER/why.md", "w\n"),
            ("docs/process/BUILDER/refs.json", "{}\n"),
            ("specs/77-x/plan.md", "p\n"),
        ],
        &[x.clone()],
    );
    assert!(step_once(&w), "the snapshot runs");
    assert_eq!(w.tip(DEVELOP), d);
    assert_eq!(ejected(&w), [x.clone()]);
    assert!(of(&w, "waits").is_empty(), "{:?}", of(&w, "waits"));
    // one with code behind it waits as before, and develop takes the documents before it
    let after = hand(&w, "T85", &[("docs/guide.md", "g\n")], &[x.clone()]);
    let code = hand(&w, "T62", &[("uses.txt", "u\n")], &[x.clone()]);
    step_once(&w);
    assert_eq!(w.tip(DEVELOP), after);
    let waits = of(&w, "waits");
    assert_eq!(waits.len(), 1, "{waits:?}");
    assert_eq!(waits[0]["change"], code.as_str());
}

// A file a check compiles, runs or declares it reads holds the hand-in to the wait, whatever lies beside it: a script, a setting the
// tools read, and a document a crate's manifest names under `reads`.
#[test]
fn a_dependent_with_one_file_a_check_reads_beside_its_documents_waits() {
    for (tag, file) in [
        ("script", "scripts/run.sh"),
        ("setting", "docs/settings/switches.json"),
        ("declared", "docs/process/approach-checklist.md"),
    ] {
        let w = world(&format!("waits-documents-{tag}"));
        let manifest = "[package]\nname = \"r\"\n\n[package.metadata.l7r]\nreads = [\".\", \"docs/process/approach-checklist.md\"]\n";
        hand(&w, "T57", &[("rust/r/Cargo.toml", manifest)], &[]);
        let x = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
        step_once(&w);
        assert_eq!(ejected(&w), [x.clone()], "{tag}");
        let held = w.tip(DEVELOP);
        let d = hand(&w, "T62", &[("docs/a.md", "a\n"), (file, "f\n")], &[x]);
        assert!(!step_once(&w), "{tag}");
        assert_eq!(w.tip(DEVELOP), held, "{tag}");
        assert_eq!(of(&w, "waits")[0]["change"], d.as_str(), "{tag}");
    }
}

// 494 T52: the newest wait stands until a snapshot since has taken its dependent; an older wait never stands in its place.
#[test]
fn the_newest_wait_stands_until_a_later_snapshot_takes_its_dependent() {
    use crate::snapshot::waits::{standing, EVENT};
    let wait = |c: &str| serde_json::json!({"event": EVENT, "change": c});
    let snapshot = |c: &[&str]| serde_json::json!({"event": "snapshot", "changes": c});
    let of = |newest: &[Value]| standing(newest.iter()).map(|l| l["change"].clone());
    let run = serde_json::json!({"event": "run"});
    assert_eq!(of(&[run.clone(), snapshot(&["a"])]), None);
    let older = snapshot(&["b"]);
    let still = [run, snapshot(&["a"]), wait("b"), older, wait("c")];
    assert_eq!(of(&still), Some(serde_json::json!("b")));
    assert_eq!(of(&[snapshot(&["a", "b"]), wait("b"), wait("c")]), None);
}

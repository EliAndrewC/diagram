// A hand-in waits for its dependency's repair (`waits.rs`): built on a tree whose base held a change since ejected from `staging`,
// it would run without that change, be red for it and be ejected. The dependent's `done` line names the commits its base held
// (`built_on`), and the tier holds its snapshot short of the dependent until the dependency's repair is on `staging` - in both
// orders: the dependent handed in after the ejection, and one already on `staging` when it came. A repair handed in red and ejected
// in its turn answers nothing.

use super::direct::handed_in;
use super::*;

// `files` handed in as feature 77's `task`: a commit on `staging`, its `done` line naming `built_on` where any is given.
pub(super) fn hand(w: &World, task: &str, files: &[(&str, &str)], built_on: &[String]) -> String {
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
    let log = w.common.join(l7r_text::names::POOL_LOG);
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

pub(super) fn step_once(w: &World) -> bool {
    super::direct::stepped(w, &checks, &|_, _| Ok(()), &|_| Ok(()))
}

pub(super) fn ejected(w: &World) -> Vec<String> {
    of(w, "eject")
        .iter()
        .filter_map(|l| l["change"].as_str().map(str::to_owned))
        .collect()
}

// The world with feature 77's tasks file on `staging` and `develop`, so a hand-in's box reads; `main` lacks it, as nothing has landed.
pub(super) fn world(tag: &str) -> World {
    based(World::new(tag))
}

pub(super) fn based(w: World) -> World {
    handed_in(&w, "T01", "- [ ] T01 a task", "");
    git(&w.root, &["update-ref", DEVELOP, STAGING]);
    w
}

// Asserts DEPENDENT_WAITS_FOR_REPAIR.held_where_it_stands.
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

// Asserts DEPENDENT_WAITS_FOR_REPAIR.held_where_it_stands.
// Asserts DEPENDENT_WAITS_FOR_REPAIR.nothing_passes_it.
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

// Asserts DEPENDENT_WAITS_FOR_REPAIR.held_where_it_stands.
// Asserts DEPENDENT_WAITS_FOR_REPAIR.lifted_by_repair.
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
    // T58's repair answered moot (make repair-moot): T62 no longer waits, and runs - red here, so ejected
    let log = w.common.join(l7r_text::names::POOL_LOG);
    let mut text = std::fs::read_to_string(&log).unwrap();
    text.push_str("{\"event\":\"moot\",\"repair_of\":\"r1\",\"moot\":\"withdrawn by hand\"}\n");
    std::fs::write(&log, text).unwrap();
    let d = hand(&w, "T62", &[("uses.txt", "u\n")], &[x.clone()]);
    assert!(step_once(&w));
    assert!(of(&w, "waits").is_empty());
    assert_eq!(ejected(&w), [x, d]);
}

// A dependency the tripwire held (its `eject` line naming no repair, the round arbiter asked) has no repair for `make repair-moot
// R=` to name. `make repair-moot C=<the change>` answers the wait by the change itself: the dependent runs (red here, so ejected).
// Asserts DEPENDENT_WAITS_FOR_REPAIR.lifted_by_repair.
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

// Asserts DEPENDENT_WAITS_FOR_REPAIR.lifted_by_repair.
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

// `lines` appended to the lane's log.
fn logged(w: &World, lines: &[Value]) {
    let log = w.common.join("l7r-lane/lane.jsonl");
    let mut text = std::fs::read_to_string(&log).unwrap();
    for l in lines {
        text.push_str(&format!("{l}\n"));
    }
    std::fs::write(&log, text).unwrap();
}

// A repair ejected after `develop` took it is never reverted, so its work stands and the dependent runs; before the fix it waited for
// ever (r711's 8ee807abfa, 2026-12-24). Until `develop` holds the repair the dependent waits, and it waits where a revert took it out.
// Asserts DEPENDENT_WAITS_FOR_REPAIR.lifted_by_repair.
#[test]
fn a_repair_ejected_but_never_reverted_answers_once_develop_holds_it() {
    for reverted in [false, true] {
        let w = world(&format!("waits-standing-repair-{reverted}"));
        let x = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
        assert!(step_once(&w));
        let repair = keyed(&w, "main r1", Some("r1"), &[("mod.txt", "m\n")], &[]);
        logged(
            &w,
            &[
                serde_json::json!({"event": "eject", "change": repair, "repair": "r2", "why": "red"}),
            ],
        );
        let d = hand(&w, "T62", &[("uses.txt", "u\n")], &[x.clone()]);
        // develop lacks the repair: the dependent waits, and the snapshot before it takes the repair to develop
        step_once(&w);
        assert_eq!(develop_at(&w), repair);
        let waits = of(&w, "waits");
        assert_eq!(waits.len(), 1, "{waits:?}");
        assert_eq!(waits[0]["change"], d.as_str());
        if reverted {
            logged(
                &w,
                &[
                    serde_json::json!({"event": "revert", "branch": STAGING, "reverted": repair, "to": "rev2"}),
                ],
            );
        }
        step_once(&w);
        let held = if reverted { &repair } else { &d };
        assert_eq!(&develop_at(&w), held, "reverted: {reverted}");
        assert_eq!(ejected(&w), [x, repair]);
    }
}

// A tier repair is handed in keyed `main r<n>` (`repair_of` r<n>, no `handed_in`, no task of its own), so it shares no task with
// the change it repairs, and where that change was itself such a repair no hand-in of it is read at all. A `done` line answering
// the eject's repair answers the wait; without that the dependent would wait on with the repair already on `staging`.
// Asserts DEPENDENT_WAITS_FOR_REPAIR.lifted_by_repair.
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

// The repair of the change's ejected repair: `main r1` handed in red and ejected, then `main r2`, which mends it. The two share no task,
// and `main r2` answers no repair of the first change's own, yet it puts that change's work back: the wait lifts, and a bisection's
// prefix at the dependent runs with it. The shape is the live log's (r602 mended by r603, 2026-12-17).
// Asserts DEPENDENT_WAITS_FOR_REPAIR.lifted_by_repair.
#[test]
fn the_repair_of_an_ejected_repair_answers_the_wait_on_the_change_the_first_repaired() {
    let w = world("waits-repair-of-repair");
    let x = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    assert!(step_once(&w));
    let red = [("mod.txt", "m\n"), ("bad.txt", "b2\n")];
    let first = keyed(&w, "main r1", Some("r1"), &red, &[]);
    assert!(step_once(&w));
    assert_eq!(ejected(&w), [x.clone(), first.clone()]);
    assert_eq!(of(&w, "eject")[1]["repair"], "r2");
    let d = hand(&w, "T62", &[("uses.txt", "u\n")], &[x.clone()]);
    assert!(!step_once(&w));
    assert_eq!(of(&w, "waits")[0]["change"], d.as_str());
    let second = keyed(&w, "main r2", Some("r2"), &[("mod.txt", "m\n")], &[]);
    let other = hand(&w, "T65", &[("worse.txt", "w\n")], &[]);
    assert!(step_once(&w));
    assert_eq!(
        ejected(&w),
        [x, first, other],
        "the dependent {d} is never charged"
    );
    let runs = of(&w, "run");
    let at_d = runs.iter().find(|l| l["prefix"] == d.as_str()).unwrap();
    assert_eq!(at_d["code"], 0, "{at_d}");
    assert_eq!(at_d["repaired"], serde_json::json!([second]), "{at_d}");
}

// An ejected repair whose own ejection was answered moot - by its repair, or by its change - answers the wait as a moot of the first
// repair does: no further repair is coming. Until then the dependent waits.
// Asserts DEPENDENT_WAITS_FOR_REPAIR.lifted_by_repair.
#[test]
fn an_ejected_repair_answered_moot_answers_the_wait() {
    for by_change in [false, true] {
        let w = world(&format!("waits-moot-repair-{by_change}"));
        let x = hand(&w, "T58", &[("bad.txt", "b\n")], &[]);
        assert!(step_once(&w));
        let first = keyed(&w, "main r1", Some("r1"), &[("bad.txt", "b2\n")], &[]);
        assert!(step_once(&w));
        let d = hand(&w, "T62", &[("free.txt", "f\n")], &[x]);
        assert!(!step_once(&w));
        let mut moot = serde_json::json!({"event": "moot", "moot": "mended on staging"});
        if by_change {
            moot["change_of"] = serde_json::json!(first);
        } else {
            moot["repair_of"] = serde_json::json!("r2");
        }
        let log = w.common.join(l7r_text::names::POOL_LOG);
        let text = std::fs::read_to_string(&log).unwrap();
        std::fs::write(&log, format!("{text}{moot}\n")).unwrap();
        assert!(step_once(&w), "by change: {by_change}");
        assert_eq!(develop_at(&w), d, "by change: {by_change}");
    }
}

// Asserts DEPENDENT_WAITS_FOR_REPAIR.nothing_passes_it.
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

// Asserts DEPENDENT_WAITS_FOR_REPAIR.held_where_it_stands.
// Asserts DEPENDENT_WAITS_FOR_REPAIR.read_from_its_base.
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
        Path::new("/nonexistent"),
        "tip",
        &["ccccccc".to_owned()],
        &pool.into(),
        &ejects
    )
    .unwrap()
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
    assert!(first(
        &w.common,
        &w.root,
        &revert,
        &["ccccccc".to_owned()],
        &pool.into(),
        &lane
    )
    .unwrap()
    .is_some());
}

// Once the dependency's repair is on `staging` the wait lifts, but a snapshot red for another change is bisected, and a prefix
// ending between the dependent and the repair lacks the repair: run as it stands it would charge the dependent. Such a prefix runs
// with the repair applied uncommitted, as a span's revert is, and `develop` is never moved to it.
#[test]
fn a_bisection_prefix_between_a_dependent_and_its_dependency_s_repair_runs_with_the_repair() {
    bisected_past_a_repair(&world("waits-bisect"));
}

pub(super) fn bisected_past_a_repair(w: &World) {
    let x = hand(w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
    assert!(step_once(w));
    let revert = w.tip(STAGING);
    let d = hand(w, "T62", &[("uses.txt", "u\n")], &[x.clone()]);
    assert!(!step_once(w));
    assert_eq!(w.tip(DEVELOP), revert);
    let r = hand(w, "T58", &[("mod.txt", "m\n")], &[]);
    let other = hand(w, "T65", &[("worse.txt", "w\n")], &[]);
    assert!(step_once(w));
    assert_eq!(ejected(w), [x, other], "the dependent {d} is never charged");
    // the bisection moved develop to the repair, never to the dependent alone; the snapshot after the ejection took the rest
    let moved: Vec<Value> = of(w, "moved")
        .into_iter()
        .filter(|l| l["prefix"].is_u64())
        .collect();
    assert_eq!(moved.len(), 1, "{moved:?}");
    assert_eq!(moved[0]["to"], r.as_str());
    // the prefix run green, which the filings batch reads
    assert_eq!(moved[0]["ran"], r.as_str());
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    let runs = of(w, "run");
    let at_d = runs.iter().find(|l| l["prefix"] == d.as_str()).unwrap();
    assert_eq!(at_d["code"], 0, "{at_d}");
    assert_eq!(at_d["repaired"], serde_json::json!([r]));
}

// The first red prefix ran with the dependency's repair, and the repair is itself red (it carries `bad.txt` again). Run alone on
// `develop`, just before the dependent, the repair is red: the repair is charged, never the dependent that waited on it.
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

// A prefix's second repair fails to apply after its first did: T62 is built on T58 and T59, both ejected; T58's repair applies at
// the first red prefix, T59's does not (it changes `q.txt`, which T66 made after T62), so that prefix ran without it and is red for
// the missing T59 - T59's repair is charged, never the dependent.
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
    let none = Path::new("/nonexistent");
    let pool = pool.into();
    assert!(repaired(none, none, &chain, &pool, &ejects)
        .unwrap()
        .is_empty());
    let mut lane = ejects;
    lane.push(serde_json::json!({"event": "revert", "branch": STAGING, "reverted": "aaaaaaa", "to": "rev1"}));
    lane.push(serde_json::json!({"event": "revert", "branch": STAGING, "reverted": "bbbbbbb", "to": "rev2"}));
    let named = repaired(none, none, &chain, &pool, &lane).unwrap();
    let said: Vec<_> = named
        .iter()
        .map(|r| (r.from, r.to, r.commit.as_str(), r.own))
        .collect();
    assert_eq!(said, [(0, 1, "ddddddd", false)]);
}

// A dependent whose dependency's repair was ejected in its turn and never reverted: the mend that stands is named with that repair, which
// a prefix at the dependent lacks.
#[test]
fn a_mend_on_top_of_an_ejected_repair_is_named_with_it() {
    use crate::snapshot::waits::repaired;
    let done = |c: &str, detail: &str, of: &str, built_on: &[&str]| serde_json::json!({"event": "done", "handed_in": of.is_empty(), "commit": c, "detail": detail, "repair_of": of, "built_on": built_on});
    let pool = vec![
        done("aaaaaaa", "77 T58", "", &[]),
        done("bbbbbbb", "77 T62", "", &["aaaaaaa"]),
        done("ccccccc", "main r1", "r1", &[]),
        done("ddddddd", "main r2", "r2", &[]),
    ];
    let chain = ["bbbbbbb", "ccccccc", "ddddddd"].map(str::to_owned);
    let lane = [
        serde_json::json!({"event": "eject", "change": "aaaaaaa", "repair": "r1"}),
        serde_json::json!({"event": "revert", "branch": STAGING, "reverted": "aaaaaaa", "to": "rev1"}),
        serde_json::json!({"event": "eject", "change": "ccccccc", "repair": "r2"}),
    ];
    let none = Path::new("/nonexistent");
    let named = repaired(none, none, &chain, &pool.into(), &lane).unwrap();
    assert_eq!(named.len(), 1, "{named:?}");
    assert_eq!((named[0].from, named[0].to), (0, 2));
    assert_eq!(named[0].under, [(1, chain[1].clone())]);
}

// A blocking hand-in between a waiting dependent and its dependency's repair. The whole tip holds the repair, so nothing waits
// there, but the prefix through the blocking hand-in lacks it. Taken first, that prefix would be cut by its wait to `develop`
// itself and the step would end there at every poll, the whole tip never run. So a blocking hand-in whose prefix a wait holds is
// not taken first: the whole tip runs, the dependent with its repair.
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

// A hand-in that changed documents alone, built on a tree whose base held a change since ejected, waits for nothing: no check
// compiles or runs a file of its change, so none can be red for the missing change, and waiting would hold `develop` for nothing.
// Asserts DEPENDENT_WAITS_FOR_REPAIR.documents_wait_for_nothing.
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
            ("specs/open/features/77-x/plan.md", "p\n"),
        ],
        &[x.clone()],
    );
    assert!(step_once(&w), "the snapshot runs");
    assert_eq!(w.tip(DEVELOP), d);
    assert_eq!(ejected(&w), [x.clone()]);
    assert!(of(&w, "waits").is_empty(), "{:?}", of(&w, "waits"));
    // one with code behind it waits, and develop takes the documents before it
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
// Asserts DEPENDENT_WAITS_FOR_REPAIR.documents_wait_for_nothing.
#[test]
fn a_dependent_with_one_file_a_check_reads_beside_its_documents_waits() {
    for (tag, file) in [
        ("script", "scripts/run.sh"),
        ("setting", "docs/settings/switches.json"),
        ("setting-moved", ".settings/switches.json"),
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

// The pool's log with the `built_on` lists of the hand-ins `apart` in the lists' own file and out of their lines, as a writer of the
// second form (`lane_log::built`) leaves it.
pub(super) fn lists_apart(w: &World, apart: &[&String]) {
    let log = w.common.join(l7r_text::names::POOL_LOG);
    let (mut lines, mut lists) = (String::new(), String::new());
    for l in std::fs::read_to_string(&log).unwrap().lines() {
        let mut line: serde_json::Value = serde_json::from_str(l).unwrap();
        if apart.iter().any(|c| line["commit"] == c.as_str()) {
            lists += &format!("{line}\n");
            line.as_object_mut().unwrap().shift_remove("built_on");
        }
        lines += &format!("{line}\n");
    }
    std::fs::write(&log, lines).unwrap();
    std::fs::write(w.common.join(l7r_text::names::POOL_BUILT), lists).unwrap();
}

// The same dependents of an ejected change wait whether each one's list stands in its `done` line, in the lists' own file, or one in each:
// the logs hold both forms while builds that write either run side by side, and a list missed would promote its dependent.
#[test]
fn the_dependents_that_wait_are_the_same_in_either_form_of_the_log_and_in_both_mixed() {
    for (form, apart) in [
        ("in-line", 0..0),
        ("apart", 0..2),
        ("mixed-second", 1..2),
        ("mixed-first", 0..1),
    ] {
        let w = world(&format!("waits-form-{form}"));
        let x = hand(&w, "T58", &[("mod.txt", "m\n"), ("bad.txt", "b\n")], &[]);
        assert!(step_once(&w));
        let revert = w.tip(DEVELOP);
        let d = hand(&w, "T62", &[("uses.txt", "u\n")], &[x.clone()]);
        let e = hand(&w, "T63", &[("e.txt", "e\n")], &[x.clone(), d.clone()]);
        let both = [&d, &e];
        lists_apart(&w, &both[apart]);
        let chain = [d.clone(), e.clone()];
        let (pool, lane) = (crate::log::pool(&w.common), crate::log::read(&w.common));
        let waits = crate::snapshot::waits::all(&w.common, &w.root, &e, &chain, &pool, &lane);
        let on: Vec<_> = waits
            .unwrap()
            .into_iter()
            .map(|l| (l.change, l.repair))
            .collect();
        assert_eq!(on, [(d, "r1".to_owned()), (e, "r1".to_owned())], "{form}");
        // and the tier's own step promotes neither
        assert!(!step_once(&w), "{form}");
        assert_eq!(w.tip(DEVELOP), revert, "{form}: nothing promoted");
        assert_eq!(ejected(&w), [x], "{form}");
    }
}

// Catches the later hand-ins of one ejected change sought again for every change of the chain built on it: with many of each, promotion
// stood 8 minutes in that search (check-3923).
#[test]
fn an_ejected_change_is_asked_about_once_however_many_were_built_on_it() {
    use crate::snapshot::{later::WALKS, waits::repaired};
    let done = |c: &str, detail: &str, of: &str, on: &[&str]| serde_json::json!({"event": "done", "handed_in": of.is_empty(), "commit": c, "detail": detail, "repair_of": of, "built_on": on});
    let pool = vec![
        done("aaaaaaa", "77 T58", "", &[]),
        done("bbbbbbb", "77 T62", "", &["aaaaaaa"]),
        done("ccccccc", "77 T63", "", &["aaaaaaa"]),
        done("ddddddd", "main r1", "r1", &[]),
        done("eeeeeee", "77 T64", "", &["aaaaaaa"]),
    ];
    let chain = ["bbbbbbb", "ccccccc", "ddddddd", "eeeeeee"].map(str::to_owned);
    let lane = [
        serde_json::json!({"event": "eject", "change": "aaaaaaa", "repair": "r1"}),
        serde_json::json!({"event": "revert", "branch": STAGING, "reverted": "aaaaaaa", "to": "rev1"}),
    ];
    let none = Path::new("/nonexistent");
    WALKS.set(0);
    let named = repaired(none, none, &chain, &pool.into(), &lane).unwrap();
    let said: Vec<_> = named.iter().map(|r| (r.from, r.to)).collect();
    assert_eq!((said, WALKS.get()), (vec![(0, 2), (1, 2)], 1));
}

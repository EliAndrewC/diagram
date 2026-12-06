//! A REFUSED TICK SAID ONCE (feature 465 T18): a hand-in a batch's line names stays the lane's after its done ref goes
//! (`lane_log::on_lane`), so each step asked its tick on main again and wrote the same `owed` line again - 465 T14's "has no
//! report.md" first at 06:52:42Z on 2026-12-01 under lane-53, then four times at the step between 06:55Z and 07:03Z and a fifth at
//! 07:06Z (`grep '"why":"other-route-tick"' lane.jsonl`), each waking `make lane-wait` for nothing it could act on. A
//! refusal is said once; a task `staging` already ticks (the staged setting) is not ticked on main and says nothing: the snapshot
//! carries its tick there.

use super::*;

/// The `owed` lines of the lane's log.
fn owed(w: &World) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == "owed")
        .collect()
}

/// A hand-in of 461 T09 (no box in the world's `tasks.md`, so its tick is refused) pushed to `origin/main` by hand.
fn refused_on_main(w: &World) -> String {
    let one = w.hand_in("461", "T09", "a.txt", "a\n");
    git(&w.clone, &["push", "-q", "origin", &format!("{one}:main")]);
    one
}

/// The same refusal across two polls is one line: the hand-in still the lane's at the second step (its done ref back, as a batch's
/// line keeps 465 T14's), the tick asked again and refused again, nothing said again.
#[test]
fn the_same_refused_tick_across_two_polls_is_one_owed_line() {
    let w = world("lane-other-route-once");
    let one = refused_on_main(&w);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(false));
    assert_eq!(owed(&w).len(), 1, "{:?}", owed(&w));
    git(&w.clone, &["update-ref", "refs/l7r/done/461-T09", &one]);
    assert_eq!(step(&l), Ok(false));
    assert_eq!(owed(&w).len(), 1, "{:?}", owed(&w));
}

/// A landed batch `id` whose change is `commit`, written to the lane's log.
fn landed_batch(w: &World, id: &str, commit: &str) {
    for (event, fields) in [
        ("batch", json!({"batch": id, "changes": [commit]})),
        ("landed", json!({"batch": id, "landed": [commit]})),
    ] {
        log::append(&w.common, "t", event, &fields).unwrap();
    }
}

/// Said once A BATCH, not once for good (lane-54's tier review, f91): a refusal keyed by feature alone would otherwise silence a
/// later batch's hand-in for good. The same refusal through a step's repeats of one batch is one line; a second batch that rides it
/// says it again, its line naming that batch.
#[test]
fn the_same_refused_tick_in_a_second_batch_is_said_again() {
    let w = world("lane-other-route-batch");
    let one = refused_on_main(&w);
    landed_batch(&w, "lane-1", &one);
    let l = lane_of(&w);
    let _ = step(&l);
    let _ = step(&l);
    let said = owed(&w);
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(said[0]["batches"], json!(["lane-1"]));
    landed_batch(&w, "lane-2", &one);
    let _ = step(&l);
    let said = owed(&w);
    assert_eq!(said.len(), 2, "{said:?}");
    assert_eq!(said[1]["batches"], json!(["lane-2"]));
    assert_eq!(said[0]["refusals"], said[1]["refusals"]);
}

/// A task `staging` already ticks, under the staged setting, is no tick owed on main: no `owed` line, main's boxes untouched.
#[test]
fn a_refused_tick_staging_already_ticks_is_not_said() {
    let w = world("lane-other-route-staging");
    put(
        &w.clone,
        "dev/switches.json",
        r#"{"hand-in-base": {"state": "staged"}, "review-tier": {"state": "builder"}}"#,
    );
    let base = git(&w.clone, &["rev-parse", "origin/main"]);
    git(&w.clone, &["update-ref", "refs/heads/develop", &base]);
    // staging: the world's tasks with T09's box, ticked
    let tree = w.dir.path().join("staging-tree");
    git(
        &w.clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &tree.to_string_lossy(),
            &base,
        ],
    );
    let tasks = std::fs::read_to_string(tree.join("specs/461-x/tasks.md")).unwrap();
    put(
        &tree,
        "specs/461-x/tasks.md",
        &format!("{tasks}- [x] T09 nine\n"),
    );
    git(&tree, &["commit", "-qam", "461 T09 ticked on staging"]);
    let staging = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", "refs/heads/staging", &staging]);
    refused_on_main(&w);
    let _ = step(&lane_of(&w));
    assert!(
        owed(&w)
            .iter()
            .all(|x| x["why"] != super::super::other_route::OWED),
        "{:?}",
        owed(&w)
    );
    let boxes = super::landed::main_boxes(&w);
    assert!(!boxes.contains("T09"), "{boxes}");
}

/// A line from before `batches` keys by its `at`, and one from before `refusals` matches by its text.
#[test]
fn a_line_from_before_batches_keys_by_its_at() {
    let said_before = super::super::other_route::said_before;
    let legacy = [
        json!({"event": "owed", "why": super::super::other_route::OWED, "at": "lane-1", "line": "... 465: no report.md ..."}),
    ];
    let lane_1 = std::collections::BTreeSet::from(["lane-1".to_owned()]);
    let lane_2 = std::collections::BTreeSet::from(["lane-2".to_owned()]);
    assert!(said_before(&legacy, &lane_1, "465: no report.md"));
    assert!(!said_before(&legacy, &lane_2, "465: no report.md"));
    assert!(!said_before(&legacy, &lane_1, "465: another"));
    // a line from before `keyed` (r94's form): its `refusals` and `batches`
    let r94 = [
        json!({"event": "owed", "why": super::super::other_route::OWED, "at": "the step", "line": "x", "refusals": ["465: no report.md"], "batches": ["lane-1"]}),
    ];
    assert!(said_before(&r94, &lane_1, "465: no report.md"));
    assert!(!said_before(&r94, &lane_2, "465: no report.md"));
}

/// A hand-in of feature 463 (no `specs/463*` directory in the world, so its tick is refused by FEATURE, "463: no single specs/463*
/// directory", the same words for each of its tasks) pushed to `origin/main` by hand, on main as the coordinator's tree last fetched it.
fn refused_by_feature(w: &World, task: &str) -> String {
    git(&w.clone, &["fetch", "-q", "origin"]);
    let one = w.hand_in("463", task, &format!("{task}.txt"), "a\n");
    git(&w.clone, &["push", "-q", "origin", &format!("{one}:main")]);
    one
}

/// The refusals of the `owed` lines of the lane's log, one list a line.
fn refusals(w: &World) -> Vec<Value> {
    owed(w).into_iter().map(|x| x["refusals"].clone()).collect()
}

/// Two hand-ins no batch names (a hand push, the direct route) sharing a feature-keyed refusal: each is said, the second keyed by
/// its own commit, not by the step's `at` they both share (lane-54's fix-up review, f91 (1)) - before, the second's owed tick went
/// unsaid for good, its done ref deleted by the step.
#[test]
fn two_batchless_hand_ins_sharing_a_refusal_are_each_said() {
    let w = world("lane-other-route-batchless");
    let x = refused_by_feature(&w, "T01");
    let l = lane_of(&w);
    let _ = step(&l);
    let y = refused_by_feature(&w, "T02");
    let _ = step(&l);
    let said = owed(&w);
    assert_eq!(said.len(), 2, "{said:?}");
    assert_eq!(said[0]["batches"], json!([x]));
    assert_eq!(said[1]["batches"], json!([y]));
    let why = json!(["463: no single specs/463* directory"]);
    assert_eq!(refusals(&w), vec![why.clone(), why]);
}

/// A lane-1 hand-in still on the lane beside a lane-2 one, sharing a feature-keyed refusal: the lane-2 one's is said, since the
/// earlier line covers lane-1 alone (f91 (2): every key the hand-ins rode, not any); a step after says nothing, both covered.
#[test]
fn a_lane_one_hand_in_on_the_lane_does_not_silence_a_lane_two_one() {
    let w = world("lane-other-route-two-batches");
    let a = refused_by_feature(&w, "T01");
    landed_batch(&w, "lane-1", &a);
    let l = lane_of(&w);
    let _ = step(&l);
    assert_eq!(owed(&w).len(), 1, "{:?}", owed(&w));
    let b = refused_by_feature(&w, "T02");
    landed_batch(&w, "lane-2", &b);
    git(&w.clone, &["update-ref", "refs/l7r/done/463-T01", &a]);
    let _ = step(&l);
    let said = owed(&w);
    assert_eq!(said.len(), 2, "{said:?}");
    assert_eq!(said[1]["batches"], json!(["lane-1", "lane-2"]));
    git(&w.clone, &["update-ref", "refs/l7r/done/463-T01", &a]);
    git(&w.clone, &["update-ref", "refs/l7r/done/463-T02", &b]);
    let _ = step(&l);
    assert_eq!(owed(&w).len(), 2, "{:?}", owed(&w));
}

/// A refusal keyed on the hand-ins that GAVE it, not on every hand-in of the step (lane-56's tier review, f92): a lane-1 hand-in
/// whose refusal was said, beside a lane-2 one that ticks cleanly, says nothing again - and the line records no lane-2, so a later
/// lane-2 hand-in of the same feature, refused in the same words, is said. Before, the clean one's key brought the refusal back,
/// and its line then silenced the later one for good.
#[test]
fn a_cleanly_ticked_hand_in_with_a_new_key_does_not_bring_back_a_refusal() {
    let w = world("lane-other-route-clean-key");
    let a = refused_by_feature(&w, "T01");
    landed_batch(&w, "lane-1", &a);
    let l = lane_of(&w);
    let _ = step(&l);
    assert_eq!(owed(&w).len(), 1, "{:?}", owed(&w));
    git(&w.clone, &["fetch", "-q", "origin"]);
    let clean = w.hand_in("461", "T01", "c.txt", "c\n");
    git(
        &w.clone,
        &["push", "-q", "origin", &format!("{clean}:main")],
    );
    landed_batch(&w, "lane-2", &clean);
    git(&w.clone, &["update-ref", "refs/l7r/done/463-T01", &a]);
    let _ = step(&l);
    assert!(
        super::landed::main_boxes(&w).contains("- [x] T01 one"),
        "the clean one ticked"
    );
    assert_eq!(owed(&w).len(), 1, "{:?}", owed(&w));
    let later = refused_by_feature(&w, "T02");
    landed_batch(&w, "lane-2", &later);
    let _ = step(&l);
    let said = owed(&w);
    assert_eq!(said.len(), 2, "{said:?}");
    let keyed = &said[1]["keyed"]["463: no single specs/463* directory"];
    assert!(
        keyed.as_array().unwrap().contains(&json!("lane-2")),
        "{said:?}"
    );
    assert!(
        said[1]["line"].as_str().unwrap().contains("T02"),
        "{said:?}"
    );
}

/// 463 T051, the develop branch layout (`super::layout`): a hand-in pushed to main by hand is found open on `origin/main` as the
/// coordinator's tree, a linked worktree, reads it, and its task ticked on main by the lane - today's behavior.
#[test]
fn in_the_new_layout_a_hand_in_main_reached_by_another_route_is_ticked_from_the_coordinator_s_tree()
{
    let w = world("lane-other-route-layout");
    super::layout::coordinated(&w);
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    git(&w.clone, &["push", "-q", "origin", &format!("{one}:main")]);
    let _ = step(&lane_of(&w));
    assert!(owed(&w).is_empty(), "{:?}", owed(&w));
    let boxes = super::landed::main_boxes(&w);
    assert!(boxes.contains("- [x] T01 "), "{boxes}");
}

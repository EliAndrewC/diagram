//! A `[blocking]` HAND-IN FIRST IN THE SNAPSHOT ORDER (feature 468 T44, `first.rs`): where the chain `develop`..`staging` holds a
//! blocking hand-in behind other changes, the tier runs the prefix through it before the whole snapshot, so a red that only the
//! blocking change cures is cured on `develop`, and main by the direct route, before any prefix lacking it is bisected - the
//! bootstrap deadlock of 2026-12-01 (469 T11 queued behind the tier whose red it fixed, 2.5 hours).

use super::super::direct;
use super::direct::{bare_main, handed_in, stepped, world, BLOCKING};
use super::*;

/// Red where the tree lacks the blocking change's `fix.txt` (develop's own red, which only it cures) or holds `bad.txt`.
fn cured_only_by_the_fix(tree: &Path, _: &str) -> i32 {
    i32::from(!tree.join("fix.txt").exists() || tree.join("bad.txt").exists()) * 2
}

fn ejected(w: &World) -> Vec<String> {
    of(w, "eject")
        .iter()
        .filter_map(|l| l["change"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn a_red_only_the_blocking_hand_in_cures_is_cured_on_develop_and_main_first_and_ejects_no_change_before_it(
) {
    let (w, origin) = world("first-cures");
    let before = handed_in(&w, "T02", "- [ ] T02 an ordinary task", "x.txt");
    let b = handed_in(&w, "T01", BLOCKING, "fix.txt");
    let after = handed_in(&w, "T07", "- [ ] T07 another ordinary task", "bad.txt");
    assert!(stepped(&w, &cured_only_by_the_fix, &direct::push, &|_| Ok(
        ()
    )));
    // the prefix through the blocking hand-in ran first, as the tier's first snapshot, green
    let snaps = of(&w, "snapshot");
    assert_eq!(snaps[0]["snapshot"], b.as_str(), "{snaps:?}");
    assert_eq!(snaps[0]["first"], "77 T01");
    // main took it by the direct route at once (its tick commit on top), and nothing after it
    let main = bare_main(&origin);
    assert_eq!(git(&origin, &["rev-parse", &format!("{main}^")]), b);
    let landed = &of(&w, direct::EVENT)[0];
    assert_eq!(landed["develop"], b.as_str());
    assert_eq!(landed["pushed"], true);
    // the change before it was never charged with the red it cures; the change after it, red on its own, was
    let out = ejected(&w);
    assert!(!out.contains(&before), "{out:?}");
    assert_eq!(out, [after]);
}

#[test]
fn a_blocking_hand_in_at_the_tip_or_alone_runs_one_snapshot_as_before() {
    let (w, _origin) = world("first-tip");
    handed_in(&w, "T02", "- [ ] T02 an ordinary task", "x.txt");
    let b = handed_in(&w, "T01", BLOCKING, "fix.txt");
    assert!(stepped(&w, &cured_only_by_the_fix, &direct::push, &|_| Ok(
        ()
    )));
    let snaps = of(&w, "snapshot");
    assert_eq!(snaps.len(), 1, "{snaps:?}");
    assert!(snaps[0]["first"].is_null());
    assert_eq!(w.tip(DEVELOP), b);
}

#[test]
fn a_blocking_prefix_already_red_is_not_run_again_and_the_whole_snapshot_runs() {
    let (w, _origin) = world("first-red");
    // the change before the blocking one is red on its own (bad.txt), so the prefix through it is red too
    handed_in(&w, "T02", "- [ ] T02 an ordinary task", "bad.txt");
    let b = handed_in(&w, "T01", BLOCKING, "fix.txt");
    handed_in(&w, "T07", "- [ ] T07 another ordinary task", "z.txt");
    assert!(stepped(&w, &cured_only_by_the_fix, &direct::push, &|_| Ok(
        ()
    )));
    let firsts: Vec<Value> = of(&w, "snapshot")
        .into_iter()
        .filter(|l| l["first"].is_string())
        .collect();
    // once red at the prefix it is taken first no more; the rest of the step ran the snapshot over staging as the ejection left it
    assert_eq!(firsts.len(), 1, "{firsts:?}");
    assert_eq!(firsts[0]["snapshot"], b.as_str());
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
}

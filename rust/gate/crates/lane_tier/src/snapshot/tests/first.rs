// A `[blocking]` hand-in first in the snapshot order (`first.rs`): where the chain `develop`..`staging` holds a blocking hand-in
// behind other changes, the tier runs the prefix through it before the whole snapshot. So a red that only the blocking change cures
// is cured on `develop`, and on main by the direct route, before any prefix lacking it is bisected; otherwise the fix would queue
// behind the tier whose red it fixes.

use super::super::direct;
use super::direct::{bare_main, handed_in, handed_in_to, stepped, world, BLOCKING};
use super::*;

// Red where the tree lacks the blocking change's `fix.txt` (develop's own red, which only it cures) or holds `bad.txt`.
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
    // the change before it of another feature: main takes the blocking change alone, so a pick of it must apply
    let before = handed_in_to(&w, "78-y", "T02", "T02 an ordinary task", "x.txt");
    let b = handed_in(&w, "T01", &format!("T08 still open\n{BLOCKING}"), "fix.txt");
    let after = handed_in(&w, "T07", "T07 another ordinary task", "bad.txt");
    assert!(stepped(&w, &cured_only_by_the_fix, &direct::push, &|_| Ok(
        ()
    )));
    // the prefix through the blocking hand-in ran first, as the tier's first snapshot, green
    let snaps = of(&w, "snapshot");
    assert_eq!(snaps[0]["snapshot"], b.as_str(), "{snaps:?}");
    assert_eq!(snaps[0]["first"], "77 T01");
    // main took it by the direct route at once - a pick of it alone, the change before it left to the batch, no tick commit on top
    // - and nothing after it
    let main = bare_main(&origin);
    let landed = &of(&w, direct::EVENT)[0];
    assert_eq!(main, landed["picked"].as_str().unwrap());
    assert_eq!(landed["develop"], b.as_str());
    assert_eq!(landed["pushed"], true);
    assert_eq!(landed["left"], serde_json::json!(["78 T02"]));
    // the change before it was never charged with the red it cures; the change after it, red on its own, was
    let out = ejected(&w);
    assert!(!out.contains(&before), "{out:?}");
    assert_eq!(out, [after]);
}

#[test]
fn a_blocking_hand_in_at_the_tip_or_alone_runs_one_snapshot_as_before() {
    let (w, _origin) = world("first-tip");
    handed_in(&w, "T02", "T02 an ordinary task", "x.txt");
    let b = handed_in(&w, "T01", BLOCKING, "fix.txt");
    assert!(stepped(&w, &cured_only_by_the_fix, &direct::push, &|_| Ok(
        ()
    )));
    let snaps = of(&w, "snapshot");
    assert_eq!(snaps.len(), 1, "{snaps:?}");
    assert!(snaps[0]["first"].is_null());
    assert_eq!(develop_at(&w), b);
}

#[test]
fn a_blocking_prefix_already_red_is_not_run_again_and_the_whole_snapshot_runs() {
    let (w, _origin) = world("first-red");
    // the change before the blocking one is red on its own (bad.txt), so the prefix through it is red too
    handed_in(&w, "T02", "T02 an ordinary task", "bad.txt");
    let b = handed_in(&w, "T01", BLOCKING, "fix.txt");
    handed_in(&w, "T07", "T07 another ordinary task", "z.txt");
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
    assert_eq!(develop_at(&w), staging_at(&w));
}

// The prefix through the blocking hand-in is red for an earlier change's own red: the bisection's shorter prefixes run with the
// blocking change applied uncommitted, so the change before the red one is not charged with the red only the fix cures, and
// `develop` is moved to no prefix that lacks the fix.
#[test]
fn a_red_before_the_blocking_hand_in_is_bisected_with_the_fix_applied_to_each_prefix_lacking_it() {
    let (w, _origin) = world("first-cure");
    let a = handed_in(&w, "T02", "T02 an ordinary task", "a.txt");
    let x = handed_in(&w, "T03", "T03 a change red on its own", "bad.txt");
    let b = handed_in(&w, "T01", BLOCKING, "fix.txt");
    handed_in(&w, "T07", "T07 another ordinary task", "z.txt");
    assert!(stepped(&w, &cured_only_by_the_fix, &direct::push, &|_| Ok(
        ()
    )));
    // the red change, and it alone, charged with its red
    let out = ejected(&w);
    assert_eq!(out.first(), Some(&x), "{out:?}");
    assert!(!out.contains(&a), "{out:?}");
    // the first snapshot's prefixes lacking the fix ran with it applied, and moved develop to none of them
    let runs = prefix_runs(&w, "check-1");
    let at_a = runs.iter().find(|r| r["prefix"] == a.as_str()).unwrap();
    assert_eq!(at_a["code"], 0, "{runs:?}");
    assert_eq!(at_a["cured"], serde_json::json!([b]));
    let moved_a = of(&w, "moved")
        .iter()
        .any(|l| l["to"] == a.as_str() && l["id"] == "check-1");
    assert!(!moved_a);
}

// A blocking hand-in red itself - the prefix before it red with it applied, green alone - is the change charged.
#[test]
fn a_blocking_hand_in_red_itself_is_charged_not_the_change_before_it() {
    let (w, _origin) = world("first-cure-red");
    let a = handed_in(&w, "T02", "T02 an ordinary task", "a.txt");
    let b = handed_in(&w, "T01", BLOCKING, "bad.txt");
    handed_in(&w, "T07", "T07 another ordinary task", "z.txt");
    let red_on_bad = |tree: &Path, _: &str| i32::from(tree.join("bad.txt").exists()) * 2;
    assert!(stepped(&w, &red_on_bad, &direct::push, &|_| Ok(())));
    assert_eq!(ejected(&w), [b]);
    let alone: Vec<Value> = prefix_runs(&w, "check-1")
        .into_iter()
        .filter(|r| r["alone"] == true)
        .collect();
    // the change applies to each prefix before it, so each is run alone: the start's, and `a`'s
    assert_eq!(alone.len(), 2, "{alone:?}");
    assert!(alone.iter().all(|r| r["code"] == 0), "{alone:?}");
    assert_eq!(alone[1]["prefix"], a.as_str());
    assert!(alone[1]["attempt"]
        .as_str()
        .unwrap()
        .ends_with("check-1-p1-alone.log"));
}

// A cure that does not apply onto a shorter prefix - it changes a file a change after that prefix added - is left out there: the
// prefix is run without it, its tree put back at the prefix with the cures that did apply, and the cure is named on no run it was
// not applied to.
#[test]
fn a_cure_that_does_not_apply_onto_a_prefix_is_left_out_of_its_run() {
    let (w, _origin) = world("first-cure-unapplied");
    let a = handed_in(&w, "T02", "T02 an ordinary task", "a.txt");
    handed_in(&w, "T03", "T03 a change red on its own", "bad.txt");
    // an earlier blocking hand-in that does apply: picked, and picked again once the later cure is backed out
    let c = handed_in(&w, "T05", "T05 [blocking] another fix", "fix2.txt");
    handed_in(&w, "T04", "T04 a change adding a file", "y.txt");
    // the blocking hand-in changes y.txt as well, so it conflicts on every prefix before T04
    std::fs::write(w.root.with_file_name("hand").join("y.txt"), "changed\n").unwrap();
    let b = handed_in(&w, "T01", BLOCKING, "fix.txt");
    handed_in(&w, "T07", "T07 another ordinary task", "z.txt");
    assert!(stepped(&w, &cured_only_by_the_fix, &direct::push, &|_| Ok(
        ()
    )));
    // the first snapshot, the earlier cure's prefix, ends on develop's own red, which the later one mends: the whole tip is bisected
    assert_eq!(prefix_runs(&w, "check-1").len(), 1, "develop alone");
    let runs = prefix_runs(&w, "check-2");
    let at_a = runs.iter().find(|r| r["prefix"] == a.as_str()).unwrap();
    assert_eq!(at_a["cured"], serde_json::json!([c]), "{runs:?} {b}");
}

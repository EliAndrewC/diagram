//! AN EJECTION THE CANDIDATE CANNOT TAKE, REBUILT FROM THE SNAPSHOT (468 T110): lane-124's shape. Its fix-up r175 (ee42b338c8) arrived
//! on the candidate mending the lines of 475 T05 (08f76c0f43), the tier review's finding f174; the next attempt's open f174 ejected
//! T05, its revert on `staging` (67d6bee511) clean - but on the candidate, the fix-up's commit on top of the change, neither that
//! revert nor `git revert` of the change applied (the fix-up had rewritten the same lines), so the batch ended with landed [] - 14
//! green changes and 47 minutes of fix-up dropped. Now the candidate is formed again at the snapshot: the batch's own reverts, the
//! change's revert, then the fix-up picked again, its stops in the ejected change's own files taken as the revert left them.

use super::*;

/// The fix-up of batch lane-1 committed on its ref: `files` written in a tree at the ref.
fn fix_up(w: &World, files: &[(&str, &str)]) -> String {
    let name = "refs/l7r/batch/lane-1";
    let tree = w.dir.path().join("fix-lane-1");
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, name]);
    for (p, text) in files {
        put(&tree, p, text);
    }
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "the fix-up"]);
    let fix = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", name, &fix]);
    fix
}

#[test]
fn lane_124_a_fix_up_mending_the_ejected_change_s_lines_is_rebuilt_and_the_rest_lands() {
    let w = bad_world("lane-snapshot-rebuilt");
    std::fs::write(w.common.join("gap"), "b.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "x.txt", "x\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "fixup").len(), 1);
    // the fix-up mends T01's own lines (f174) and the one-pass red (fixed.txt)
    let fix = fix_up(&w, &[("x.txt", "x, mended\n"), ("fixed.txt", "fixed\n")]);
    let row = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  T01: owes its claims round\n";
    std::fs::write(w.common.join("refuse-T01"), row).unwrap();
    assert_eq!(step(&l), Ok(true));
    let said = w.owed().join("\n");
    assert!(!said.contains("cannot be made"), "{said}");
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["ejected"], json!([one]), "{:?}", w.events());
    assert_eq!(landed[0]["landed"], json!([two]), "{said}");
    // the fix-up's other work rode the rebuilt candidate to main; the ejected change's file, mended or not, did not
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
    assert!(!tree_holds(&w, "origin/main", "x.txt"));
    // the candidate's revert line names the rebuilt commit, which reverts T01 on the snapshot's chain
    let revert = of(&w, "revert");
    let on = revert
        .iter()
        .find(|x| x["branch"] == "refs/l7r/batch/lane-1");
    assert!(
        on.is_some_and(|x| x["reverted"] == one.as_str()),
        "{revert:?}"
    );
    // the fix-up's own commit is kept whole (its mend of T01 is the repair's to read): main lacks only that part of it
    assert!(
        said.contains("kept at refs/l7r/fixup-ended/lane-1"),
        "{said}"
    );
    assert_eq!(tip(&w, "refs/l7r/fixup-ended/lane-1"), fix);
    // ... and main holds the rest of it, so no hand carry is owed - one would conflict on T01's own file (468 T111)
    assert!(!said.contains("carry it onto staging by hand"), "{said}");
    assert!(
        said.contains("holds only the ejected change's mend (x.txt)"),
        "{said}"
    );
}

/// LANE-127'S REVIEW f187: a hold's cut (a hold-out since 468 T176) picks the fix-up onto the candidate it forms again as a NEW commit, so an ejection after it that
/// rebuilds the candidate must still take the fix-up (the batch's by its log, not by the candidate holding the `fixed` line's sha) -
/// before, it was left off with no drop recorded, and the rebuilt candidate ran red again in what the fix-up fixed.
#[test]
fn a_hold_out_then_a_rebuilding_ejection_keeps_the_fix_up_on_the_rebuilt_candidate() {
    let w = bad_world("lane-snapshot-cut-rebuilt");
    std::fs::write(w.common.join("gap"), "b.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "x.txt", "x\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let three = w.on_develop("T03", "f/T03.txt", "3\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "fixup").len(), 1);
    let fix = fix_up(&w, &[("x.txt", "x, mended\n"), ("fixed.txt", "fixed\n")]);
    // the fix-up's attempt held on T03 (once), the hold-out's then refused on T01, whose revert the fix-up's mend of x.txt stops
    std::fs::write(w.common.join("refuse"), HOLD.replace("@T@", "T03")).unwrap();
    std::fs::write(w.common.join("refuse-once"), "").unwrap();
    let row = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  T01: owes its claims round\n";
    std::fs::write(w.common.join("refuse-T01"), row).unwrap();
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "held-out")[0]["held"], json!([three]));
    let said = w.owed().join("\n");
    assert!(!said.contains("cannot be made"), "{said}");
    // the fix-up never dropped: no code-1 `fixed` line
    let codes: Vec<Value> = of(&w, "fixed").iter().map(|x| x["code"].clone()).collect();
    assert_eq!(codes, [json!(0)], "{said}");
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["ejected"], json!([one]), "{:?}", w.events());
    assert_eq!(landed[0]["landed"], json!([two]), "{said}");
    // its one-pass fix rode the rebuilt candidate to main
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
    assert!(!tree_holds(&w, "origin/main", "x.txt"));
    // review f245: the rebuild at the snapshot keeps the held change out - it never lands past its hold
    assert!(!tree_holds(&w, "origin/main", "f/T03.txt"));
    assert_eq!(fix.len(), 40);
}

/// A rebuilt candidate that cannot take the fix-up again even hunk by hunk (a hook refuses its message) drops it ON THE LOG, as a
/// cut does (464 T21): one code-1 `fixed` line, so no later set takes it and its red is read by the rules before it - never the
/// batch ended with the ejection unmade.
#[test]
fn a_rebuilt_candidate_that_cannot_take_the_fix_up_again_records_its_drop() {
    let w = bad_world("lane-snapshot-rebuilt-dropped");
    std::fs::write(w.common.join("gap"), "b.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "x.txt", "x\n");
    w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let fix = fix_up(&w, &[("x.txt", "x, mended\n"), ("fixed.txt", "fixed\n")]);
    let row = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  T01: owes its claims round\n";
    std::fs::write(w.common.join("refuse-T01"), row).unwrap();
    let hook = w.common.join("hooks/commit-msg");
    l7r_gate_core::write_executable(
        &hook,
        "#!/bin/sh\nhead -1 \"$1\" | grep -qx 'the fix-up' && exit 1\nexit 0\n",
    );
    assert_eq!(step(&l), Ok(true));
    std::fs::remove_file(&hook).unwrap();
    let said = w.owed().join("\n");
    assert!(!said.contains("cannot be made"), "{said}");
    let fixed = of(&w, "fixed");
    let codes: Vec<Value> = fixed.iter().map(|x| x["code"].clone()).collect();
    assert_eq!(codes, [json!(0), json!(1)], "{said}");
    assert_eq!(fixed[1]["commit"], json!(fix));
    assert_eq!(of(&w, "eject")[0]["change"], json!(one));
    assert!(!tree_holds(&w, "origin/main", "fixed.txt"));
}

/// REVIEW f193: one reading's two ejections each rebuilding the candidate. The first cannot take the fix-up again (a hook refuses its
/// first commit) and drops it, but its code-1 `fixed` line is written only once the reading ends - so the second rebuild, the hook
/// passing by then, picked it again: the candidate held the fix-up the log records dropped. Now a rebuild after a drop leaves it off.
#[test]
fn a_second_rebuilding_ejection_after_a_drop_does_not_pick_the_fix_up_again() {
    let w = bad_world("lane-snapshot-rebuilt-twice");
    std::fs::write(w.common.join("gap"), "b.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "x.txt", "x\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let three = w.on_develop("T03", "f/T03.txt", "3\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let fix = fix_up(&w, &[("x.txt", "x, mended\n"), ("fixed.txt", "fixed\n")]);
    // the fix-up's attempt refused on T01 and T03 at once: one reading, two ejections
    let rows = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  T01: owes its claims round\n  T03: owes its claims round\n";
    std::fs::write(w.common.join("refuse"), rows).unwrap();
    std::fs::write(w.common.join("refuse-once"), "").unwrap();
    // the fix-up's first commit refused, any later one let through
    let hook = w.common.join("hooks/commit-msg");
    let spent = w.common.join("hook-spent").to_string_lossy().into_owned();
    l7r_gate_core::write_executable(
        &hook,
        &format!("#!/bin/sh\nhead -1 \"$1\" | grep -qx 'the fix-up' || exit 0\n[ -f '{spent}' ] && exit 0\ntouch '{spent}'\nexit 1\n"),
    );
    // the second ejection's candidate moved past T03's revert (a commit over its file), so it too is rebuilt from the snapshot
    let clone = w.clone.clone();
    let side = w.dir.path().join("side").to_string_lossy().into_owned();
    crate::runner::run::snapshot::red::AFTER_EJECT.with(|s| {
        *s.borrow_mut() = Some(Box::new(move || {
            let (clone, side) = (clone.clone(), side.clone());
            crate::runner::run::snapshot::red::AFTER_EJECT.with(|s| {
                *s.borrow_mut() = Some(Box::new(move || {
                    let name = "refs/l7r/batch/lane-1";
                    git(&clone, &["worktree", "add", "-q", "--detach", &side, name]);
                    let moved = std::path::Path::new(&side);
                    put(moved, "f/T03.txt", "3, moved\n");
                    git(moved, &["commit", "-qam", "a commit over T03's file"]);
                    let sha = git(moved, &["rev-parse", "HEAD"]);
                    git(&clone, &["update-ref", name, &sha]);
                }));
            });
        }));
    });
    assert_eq!(step(&l), Ok(true));
    std::fs::remove_file(&hook).unwrap();
    let said = w.owed().join("\n");
    let ejected: Vec<Value> = of(&w, "eject")
        .iter()
        .map(|x| x["change"].clone())
        .collect();
    // T01 and T03 by the refusal; then T02, red again in what the dropped fix-up fixed - never a set run with it on
    assert_eq!(ejected, [json!(one), json!(three), json!(two)], "{said}");
    // the drop on the log, once
    let fixed = of(&w, "fixed");
    let codes: Vec<Value> = fixed.iter().map(|x| x["code"].clone()).collect();
    assert_eq!(codes, [json!(0), json!(1)], "{said}");
    assert_eq!(fixed[1]["commit"], json!(fix));
    // each ejection reverted on the candidate (T01's, T03's, then T02's), and the dropped fix-up's work never reaches main
    let on = of(&w, "revert")
        .iter()
        .filter(|x| x["branch"] == "refs/l7r/batch/lane-1")
        .count();
    assert_eq!(on, 3, "{:?}", w.events());
    assert!(!tree_holds(&w, "origin/main", "fixed.txt"));
}

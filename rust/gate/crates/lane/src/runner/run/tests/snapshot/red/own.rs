//! A SNAPSHOT BATCH'S FIX-UP RED ONLY IN ITS OWN FILES (feature 461 T156 item 1): the fix-up dropped, the candidate formed again
//! without it, and the red that asked it read by the rules before it - its change ejected, the rest landed.

use super::*;

/// The landing red in `a.txt` while the tree holds it and no `fixed.txt`, and - where the common directory holds `own` - red in
/// `fixed.txt`, the file the fix-up adds, while the tree holds that.
const OWN: &str = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f a.txt ] && [ ! -f fixed.txt ]; then echo 'a.txt - lines no test reaches: 3'; exit 1; fi; if [ -f \"$$c/own\" ] && [ -f fixed.txt ]; then echo 'fixed.txt - lines no test reaches: 1'; exit 1; fi\n";

#[test]
fn a_snapshot_fix_up_red_only_in_its_own_files_is_dropped_and_the_candidate_runs_again_without_it()
{
    let w = world("lane-snapshot-fixup-own");
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let makefile = makefile.replace("land:\n", &format!("land:\n{OWN}"));
    put(&w.clone, "Makefile", &format!("{makefile}done:\n{OWN}"));
    git(&w.clone, &["commit", "-qam", "the own red's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "fixup").len(), 1);
    let name = "refs/l7r/batch/lane-1";
    let tree = w.dir.path().join("fix-own-lane-1");
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, name]);
    put(&tree, "fixed.txt", "fixed\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "the fix-up"]);
    let fixed = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", name, &fixed]);
    std::fs::write(w.common.join("own"), "").unwrap();
    assert_eq!(step(&l), Ok(true));
    let dropped: Vec<Value> = of(&w, "fixed")
        .into_iter()
        .filter(|x| x["code"] != 0)
        .collect();
    assert_eq!(dropped.len(), 1, "{dropped:?}");
    assert_eq!(dropped[0]["commit"], json!(fixed));
    assert_eq!(dropped[0]["own"], json!(["fixed.txt cover-run"]));
    let ejected: Vec<Value> = of(&w, "eject")
        .iter()
        .map(|x| x["change"].clone())
        .collect();
    assert_eq!(ejected, [json!(one)]);
    assert_eq!(of(&w, "landed")[0]["landed"], json!([two]));
    assert!(!tree_holds(&w, "origin/main", "fixed.txt"));
    assert!(!tree_holds(&w, "origin/main", "a.txt"));
}

//! A BATCH THAT LANDED NOTHING HAVING EJECTED A CHANGE CARRIES ITS FIX-UP BUT FOR THE EJECTED FILES (468 T123): lane-124's shape. It
//! landed nothing after ejecting 475 T05, and its 47-minute fix-up r175 was kept whole at refs/l7r/fixup-ended/lane-124 for a hand
//! carry (465 T19's keep), which then conflicted in 5 files. Now the batch's end carries every hunk of the fix-up outside the ejected
//! change's files onto `staging` itself, and the commit kept whole holds the ejected change's mend for its repair to read.

use super::*;

/// lane-54's world (`superseded.rs`): T01 and T02 on the snapshot, a third change to `x.txt` on `staging` alone, the batch red only
/// in what one pass fixes; its fix-up writes `files` on the batch's ref and the next attempt, refused on T01, ejects it unrevertibly
/// and lands nothing. The world and the fix-up's commit.
fn ended(tag: &str, files: &[(&str, &str)]) -> (World, String) {
    let w = bad_world(tag);
    std::fs::write(w.common.join("gap"), "x.txt - lines no test reaches: 3\n").unwrap();
    w.on_develop("T01", "x.txt", "x\n");
    w.on_develop("T02", "x.txt", "y\n");
    let develop = tip(&w, "refs/heads/develop");
    w.on_develop("T03", "x.txt", "s\n");
    git(&w.clone, &["update-ref", "refs/heads/develop", &develop]);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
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
    let row = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  T01: owes its claims round\n";
    std::fs::write(w.common.join("refuse-T01"), row).unwrap();
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "landed")[0]["landed"], json!([]));
    assert!(!of(&w, "eject").is_empty(), "{:?}", w.owed());
    (w, fix)
}

#[test]
fn lane_124_a_batch_that_landed_nothing_carries_its_fix_up_outside_the_ejected_files_onto_staging()
{
    let (w, fix) = ended(
        "lane-snapshot-ejected-carry",
        &[("x.txt", "y mended\n"), ("fixed.txt", "fixed\n")],
    );
    let said = w.owed().join("\n");
    // fixed.txt carried onto staging by the lane: no hand carry owed
    assert!(said.contains("carried onto staging"), "{said}");
    assert!(!said.contains("by hand"), "{said}");
    assert_eq!(
        git(&w.clone, &["show", "refs/heads/staging:fixed.txt"]),
        "fixed"
    );
    // the ejected change's file left as staging had it: the carry's one commit touches fixed.txt alone
    assert_eq!(
        git(
            &w.clone,
            &[
                "diff",
                "--name-only",
                "refs/heads/staging^",
                "refs/heads/staging"
            ]
        ),
        "fixed.txt"
    );
    // the commit kept whole, named as holding the ejected change's mend
    assert_eq!(tip(&w, "refs/l7r/fixup-ended/lane-1"), fix);
    assert!(said.contains("the ejected change's mend (x.txt)"), "{said}");
}

#[test]
fn a_fix_up_that_mends_only_the_ejected_files_is_kept_and_no_carry_is_owed() {
    let (w, fix) = ended(
        "lane-snapshot-ejected-mend-only",
        &[("x.txt", "y mended\n")],
    );
    let said = w.owed().join("\n");
    assert!(!said.contains("carried onto staging"), "{said}");
    assert!(!said.contains("by hand"), "{said}");
    assert!(said.contains("no carry owed"), "{said}");
    assert_eq!(tip(&w, "refs/l7r/fixup-ended/lane-1"), fix);
    let staging = git(&w.clone, &["log", "--format=%s", "refs/heads/staging"]);
    assert!(!staging.contains("carried onto staging"), "{staging}");
}

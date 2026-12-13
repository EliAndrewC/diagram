//! A SNAPSHOT BATCH'S EJECTION OF A CHANGE ALREADY REVERTED ON STAGING (477 T467): settled, the batch goes on - lane-444's runner
//! stopped three times on "7237f27e26 changes nothing outside the record - nothing to revert" (483 T59, reverted by db397c48e7).

use super::*;

const REFUSED: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  T01: owes its claims round\n";

/// `sha` reverted by hand (git's own message naming it) on `develop`'s tip, `staging` moved there too unless `develop_too` is false.
fn reverted(w: &World, sha: &str, develop_too: bool) -> String {
    let tree = w.dir.path().join(format!("revert-{}", &sha[..7]));
    let tip = tip(w, "refs/heads/staging");
    git(
        &w.clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &tree.to_string_lossy(),
            &tip,
        ],
    );
    git(&tree, &["revert", "--no-edit", sha]);
    let revert = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", "refs/heads/staging", &revert]);
    if develop_too {
        git(&w.clone, &["update-ref", "refs/heads/develop", &revert]);
    }
    revert
}

fn info(w: &World) -> Vec<String> {
    of(w, "owed")
        .iter()
        .filter(|x| x["info"] == true)
        .map(|x| x["line"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_change_the_snapshot_holds_reverted_already_is_settled_and_the_rest_lands() {
    let w = bad_world("lane-snapshot-settled");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let revert = reverted(&w, &one, true);
    let two = w.on_develop("T02", "c.txt", "c\n");
    std::fs::write(w.common.join("refuse-T01"), REFUSED).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    // nothing ejected or filed, the runner going on: T02 lands, T01's code out of main
    assert!(of(&w, "eject").is_empty(), "{:?}", w.lane());
    assert!(of(&w, "stop").is_empty(), "{:?}", w.lane());
    assert!(crate::repairs::read(&w.common).is_empty());
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([two]), "{:?}", w.lane());
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(tree_holds(&w, "origin/main", "c.txt"));
    assert!(!tree_holds(&w, "origin/main", "a.txt"));
    let said = info(&w);
    assert!(
        said.iter().any(|x| x.contains(&format!(
            "already reverted from staging by the revert {}",
            &revert[..10]
        )) && x.contains("out of the candidate: settled")),
        "{said:?}"
    );
}

#[test]
fn a_change_reverted_on_staging_after_the_snapshot_froze_is_taken_out_of_the_candidate() {
    let w = bad_world("lane-snapshot-settled-later");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "c.txt", "c\n");
    // on staging alone, past the snapshot develop holds
    let revert = reverted(&w, &one, false);
    std::fs::write(w.common.join("refuse-T01"), REFUSED).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert!(of(&w, "eject").is_empty(), "{:?}", w.lane());
    let reverts = of(&w, "revert");
    assert_eq!(reverts.len(), 1, "{reverts:?}");
    assert_eq!(reverts[0]["branch"], "refs/l7r/batch/lane-1");
    assert_eq!(reverts[0]["staging"], revert.as_str());
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([two]), "{:?}", w.lane());
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(!tree_holds(&w, "origin/main", "a.txt"));
    let said = info(&w);
    assert!(
        said.iter()
            .any(|x| x.contains("taken out of the candidate by")),
        "{said:?}"
    );
}

#[test]
fn a_change_out_of_staging_by_no_named_revert_that_cannot_leave_the_candidate_is_held_out() {
    let w = bad_world("lane-snapshot-settled-held");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "a.txt", "b\n");
    // on staging alone: a.txt removed by a commit whose message names no change
    let tree = w.dir.path().join("drop-a");
    git(
        &w.clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &tree.to_string_lossy(),
            &two,
        ],
    );
    git(&tree, &["rm", "-q", "a.txt"]);
    git(&tree, &["commit", "-qm", "drop a"]);
    let drop = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", "refs/heads/staging", &drop]);
    std::fs::write(w.common.join("refuse-T01"), REFUSED).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert!(of(&w, "eject").is_empty(), "{:?}", w.lane());
    let out = of(&w, "held-out");
    assert_eq!(out.len(), 1, "{:?}", w.lane());
    assert_eq!(out[0]["held"], json!([one]));
    let owed: Vec<String> = of(&w, "owed")
        .iter()
        .map(|x| x["line"].as_str().unwrap().to_owned())
        .collect();
    assert!(
        owed.iter().any(|x| x
            .contains("already reverted from staging by a revert no message names")
            && x.contains("whose revert on the candidate cannot be made")),
        "{owed:?}"
    );
}

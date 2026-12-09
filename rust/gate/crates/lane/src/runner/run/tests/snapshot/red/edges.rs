//! A SNAPSHOT BATCH'S RED, ITS EDGES (feature 464 T42, the night's coverage debt): a first-pass row naming two changes, the second
//! reverted with the first and so passed by; a green prefix whose push fails; a prefix that cannot take main; and a bisection that
//! ends on a merge that took main.

use super::*;

const REFUSED: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  T01, T02: owe their claims round (specs/461-x/notes.md)\n";

fn ejected(w: &World) -> Vec<String> {
    of(w, "eject")
        .iter()
        .map(|x| x["change"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_row_naming_two_changes_ejects_the_first_and_passes_by_the_second_reverted_with_it() {
    let w = bad_world("lane-snapshot-refused-with");
    let one = w.on_develop_all("T01", &[("a.txt", "a\n"), ("specs/461-x/notes.md", "n\n")]);
    let two = w.on_develop("T02", "a.txt", "b\n");
    let three = w.on_develop("T03", "c.txt", "c\n");
    for t in ["T01", "T02"] {
        std::fs::write(w.common.join(format!("refuse-{t}")), REFUSED).unwrap();
    }
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let gone = ejected(&w);
    assert!(gone.contains(&one) && gone.contains(&two), "{gone:?}");
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([three]));
}

#[test]
fn a_green_prefix_whose_push_fails_still_reads_green_and_the_bad_change_is_ejected() {
    let w = bad_world("lane-snapshot-prefix-push");
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "c.txt", "c\n");
    std::fs::write(w.common.join("bad"), "c.txt\n").unwrap();
    std::fs::write(w.common.join("push-fail"), "").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(ejected(&w)[0], two);
    let failed = of(&w, "push");
    assert!(failed.iter().any(|x| x["failed"] == true), "{failed:?}");
}

#[test]
fn a_prefix_that_cannot_take_main_reads_red() {
    let w = bad_world("lane-snapshot-prefix-main");
    let one = w.on_develop("T01", "f.txt", "t\n");
    w.on_develop_all("T02", &[("f.txt", "m\n"), ("bad.txt", "b\n")]);
    std::fs::write(w.common.join("bad"), "bad.txt\n").unwrap();
    // main's own f.txt, as the whole snapshot has it: the snapshot takes main clean, its first change alone does not
    put(&w.clone, "f.txt", "m\n");
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "main's f.txt"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(ejected(&w)[0], one);
}

#[test]
fn a_bisection_ending_on_a_merge_that_took_main_files_one_integrate_entry() {
    let w = bad_world("lane-snapshot-bisect-merge");
    w.on_develop("T01", "a.txt", "a\n");
    // a side commit of main's, merged into develop with a file of the merge's own
    let side = w.dir.path().join("side");
    git(
        &w.clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &side.to_string_lossy(),
            "origin/main",
        ],
    );
    put(&side, "s.txt", "s\n");
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-qm", "main's side"]);
    let s = git(&side, &["rev-parse", "HEAD"]);
    let develop = git(&w.clone, &["rev-parse", "refs/heads/develop"]);
    git(&side, &["checkout", "-q", "--detach", &develop]);
    git(&side, &["merge", "-q", "--no-ff", "--no-commit", &s]);
    put(&side, "evil.txt", "e\n");
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-qm", "take main"]);
    let merge = git(&side, &["rev-parse", "HEAD"]);
    for b in ["refs/heads/staging", "refs/heads/develop"] {
        git(&w.clone, &["update-ref", b, &merge]);
    }
    w.on_develop("T02", "b.txt", "b\n");
    std::fs::write(w.common.join("bad"), "evil.txt\n").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let entries = repairs::read(&w.common);
    assert!(
        entries
            .iter()
            .any(|x| x["why"] == "main" && x["batch"] == format!("main-{merge}").as_str()),
        "{entries:?}"
    );
}

/// The gate's red record placing the change that touches `lib/two` (the batch's [`super::super::super::PHASE`]).
fn placed_on(w: &World, task: &str) {
    std::fs::write(
        w.common.join(format!("phase-{task}")),
        super::super::super::PHASE,
    )
    .unwrap();
}

#[test]
fn a_task_pinned_red_before_is_ejected_and_held_for_the_round_arbiter() {
    let w = bad_world("lane-snapshot-held");
    // its earlier hand-in, ejected red in another batch: its first pin
    let earlier = w.on_develop("T01", "lib/two/old.rs", "o\n");
    let main = tip(&w, "origin/main");
    for b in ["refs/heads/staging", "refs/heads/develop"] {
        git(&w.clone, &["update-ref", b, &main]);
    }
    log::append(
        &w.common,
        "2026-11-28T00:00:00Z",
        "eject",
        &json!({"batch": "lane-0", "change": earlier, "why": "red", "repair": "r0", "attempt": "/a/lane-0-1.log"}),
    )
    .unwrap();
    let one = w.on_develop("T01", "lib/two/x.rs", "x\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    placed_on(&w, "T01");
    let l = lane_of(&w);
    let ran = step(&l);
    let stops = of(&w, "stop");
    assert!(
        stops
            .iter()
            .any(|x| x["why"] == "arbiter" && x["held"] == json!([one])),
        "{ran:?} {:?}",
        w.lane()
    );
    // 477 T244: the hold's stop is the change's, never the batch's - marked open, so the batch reads open whether its revert on
    // the candidate is made or held out (`held_out`, which writes only an `owed` line after it)
    let held = stops.iter().find(|x| x["why"] == "arbiter").unwrap();
    assert_eq!(held[l7r_shared::lane_log::OPEN_FIELD], true, "{held}");
    let batch = held["batch"].as_str().unwrap();
    let lines: Vec<Value> = w
        .lane()
        .into_iter()
        .filter(|x| x["batch"] == batch)
        .take_while(|x| x["event"] != "landed")
        .collect();
    assert!(
        l7r_shared::lane_log::state_of(&lines) != l7r_shared::lane_log::BatchState::Stopped,
        "{lines:?}"
    );
    let asked = std::fs::read_to_string(w.common.join("asked")).unwrap();
    assert!(asked.contains("SUBJECT=lane-461-T01"), "{asked}");
    assert!(!ejected(&w).contains(&two));
}

/// A CHANGE WHOSE REVERT ON STAGING CANNOT BE MADE IS HELD OUT (468 T175; lane-170's r224 ended the batch with nothing landed): its
/// integrate repair filed, it and the changes built on it are held out of the candidate, and the rest lands in the same batch.
fn cannot_be_reverted(tag: &str, refuse: fn(&World)) {
    let w = bad_world(tag);
    let one = w.on_develop("T01", "lib/two/x.rs", "x\n");
    // T02 is built on T01 (its file), T03 stands apart
    let two = w.on_develop("T02", "lib/two/x.rs", "x and y\n");
    let three = w.on_develop("T03", "c.txt", "c\n");
    refuse(&w);
    // on staging past the snapshot: a merge bringing main's own change to the same file, which no revert is made with
    let side = w.dir.path().join("side-cannot");
    git(
        &w.clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &side.to_string_lossy(),
            &three,
        ],
    );
    put(&side, "lib/two/x.rs", "m\n");
    git(&side, &["commit", "-qam", "main's own"]);
    let s = git(&side, &["rev-parse", "HEAD"]);
    git(&side, &["checkout", "-q", "--detach", &three]);
    git(&side, &["merge", "-q", "--no-ff", "-m", "take main", &s]);
    let merge = git(&side, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", "refs/heads/staging", &merge]);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let eject = of(&w, "eject");
    assert_eq!(eject.len(), 1, "{eject:?}");
    assert_eq!(eject[0]["why"], "revert", "{eject:?}");
    let out = of(&w, "held-out");
    assert_eq!(out.len(), 1, "{:?}", w.lane());
    assert_eq!(out[0]["held"], json!([one]));
    assert_eq!(out[0]["built_on"], json!([two]));
    let landed = of(&w, "landed");
    assert_eq!(landed.len(), 1, "{:?}", w.lane());
    assert_eq!(landed[0]["landed"], json!([three]), "{:?}", w.lane());
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(tree_holds(&w, "origin/main", "c.txt"));
    assert!(!tree_holds(&w, "origin/main", "lib/two/x.rs"));
    let owed = of(&w, "owed");
    assert!(
        owed.iter().any(|x| x["line"]
            .as_str()
            .unwrap()
            .contains("whose revert on staging cannot be made (",)
            && x["line"].as_str().unwrap().contains("held out")),
        "{owed:?}"
    );
}

#[test]
fn a_change_whose_revert_on_staging_cannot_be_made_is_held_out_and_the_rest_lands() {
    cannot_be_reverted("lane-snapshot-cannot", |w| placed_on(w, "T01"));
}

/// A land refusal's named change is ejected by the same revert, so its revert that cannot be made holds it out too.
#[test]
fn a_refused_change_whose_revert_on_staging_cannot_be_made_is_held_out_and_the_rest_lands() {
    cannot_be_reverted("lane-snapshot-cannot-refused", |w| {
        let row = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  T01: owes its claims round (lib/two/x.rs)\n";
        std::fs::write(w.common.join("refuse-T01"), row).unwrap();
    });
}

/// A CHANGE REVERTED ON STAGING WHOSE REVERT ON THE CANDIDATE CANNOT BE MADE IS HELD OUT (468 T176): its ejection on `staging`
/// stands, the change and those built on it leave the candidate, and the rest lands in the same batch - where until T176 the batch
/// ended there with nothing landed.
#[test]
fn a_change_reverted_on_staging_but_not_on_the_candidate_is_held_out_and_the_rest_lands() {
    let w = bad_world("lane-snapshot-candidate");
    let one = w.on_develop("T01", "x.txt", "x\n");
    let two = w.on_develop("T02", "x.txt", "y\n");
    let four = w.on_develop("T04", "c.txt", "c\n");
    // past the snapshot, on staging alone: a third change to the same file
    let develop = tip(&w, "refs/heads/develop");
    w.on_develop("T03", "x.txt", "s\n");
    git(&w.clone, &["update-ref", "refs/heads/develop", &develop]);
    let row = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  T01: owes its claims round\n";
    std::fs::write(w.common.join("refuse-T01"), row).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let out = of(&w, "held-out");
    assert_eq!(out.len(), 1, "{:?}", w.lane());
    let held: Vec<Value> = [&out[0]["held"], &out[0]["built_on"]]
        .iter()
        .filter_map(|x| x.as_array())
        .flatten()
        .cloned()
        .collect();
    assert!(
        held.contains(&json!(one)) && held.contains(&json!(two)),
        "{held:?}"
    );
    let landed = of(&w, "landed");
    assert_eq!(landed.len(), 1, "{:?}", w.lane());
    assert_eq!(landed[0]["landed"], json!([four]), "{:?}", w.lane());
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(tree_holds(&w, "origin/main", "c.txt"));
    assert!(!tree_holds(&w, "origin/main", "x.txt"));
    let owed = of(&w, "owed");
    assert!(
        owed.iter().any(|x| {
            let line = x["line"].as_str().unwrap();
            line.contains("whose revert on the candidate cannot be made")
                && line.contains("held out of the candidate")
        }),
        "{owed:?}"
    );
}

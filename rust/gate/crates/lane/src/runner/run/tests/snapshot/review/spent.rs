//! A STOPPING FINDING ON A SPENT FIX-UP'S OWN COMMIT (468 T157; the round arbiter's ruling `ask:468-lane-169-stopped`, its
//! `tooling_fix`): lane-169's sequence - a finding answered by the batch's one fix-up, whose check files a `stops: yes` finding on the
//! fix-up's own commit - no longer stops the runner. The batch ends, nothing landed and nothing ejected, its fix-up carried onto
//! `staging`, the finding filed as ONE integrate repair `why` `spent` held under `main`, and no snapshot batch forms again until
//! that repair's commit is on `develop`. Its own file to keep review.rs under the file-scale bar (464 T155).

use super::*;
use l7r_shared::builder_queue::repairs as queue;

/// The pool log's `done` line answering repair `r` with `commit`, as an integrate repair's hand-in writes it.
fn answered(w: &World, r: &str, commit: &str) {
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    let line = json!({"utc": "u", "event": "done", "base": "staged", "detail": format!("main {r}"), "repair_of": r, "commit": commit});
    let _ = writeln!(text, "{line}");
    std::fs::write(&log, text).unwrap();
}

/// A commit writing `file` on `staging`'s tip, `staging` moved to it (not `develop`): its sha.
fn on_staging(w: &World, file: &str) -> String {
    let tree = w.dir.path().join(format!("staging-{file}"));
    let tip = git(&w.clone, &["rev-parse", "refs/heads/staging"]);
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, &tip]);
    put(&tree, file, "mended\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "main r2: the finding mended"]);
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", "refs/heads/staging", &sha]);
    sha
}

/// Lane-169 at 03:10:13Z (2026-12-05): f1 answered by the fix-up, f2 filed on the fix-up's own commit `stops: yes`, the fix-up spent.
#[test]
fn a_stopping_finding_on_the_spent_fix_up_s_own_commit_ends_the_batch_files_its_repair_and_holds_the_next_snapshot(
) {
    let w = review_world("lane-snapshot-review-spent");
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &two[..10]),
    );
    assert_eq!(step(&l), Ok(true));
    let fixed = fix_up(&w, "lane-1");
    assert_eq!(step(&l), Ok(true));
    let reply = format!("ANSWERED f1 | covered\nFINDING {} | scope | dependent: no | occurred: no | stops: yes | the fix-up's own empty case\nVERDICT: FINDINGS\nSTOPS: yes\n", &fixed[..10]);
    assert_eq!(check(&w, "lane-1", &fixed, &reply), 1);
    // the old code: `Err("... no ejection takes out ... the runner stopped, the batch open ...")`
    assert_eq!(step(&l), Ok(true));
    // the batch ended, nothing landed, nothing ejected
    let landed = of(&w, "landed");
    assert_eq!(landed.len(), 1);
    assert_eq!(landed[0]["landed"], json!([]));
    assert_eq!(landed[0]["ejected"], json!([]));
    assert!(of(&w, "eject").is_empty());
    assert!(log::batches(&w.lane()).iter().all(|b| !b.open()));
    // its fix-up carried onto `staging`
    assert_eq!(
        git(&w.clone, &["show", "refs/heads/staging:fixed.txt"]),
        "fixed"
    );
    // the finding filed as ONE integrate repair `why` `spent`, held under `main` and offered
    let entries = repairs::read(&w.common);
    let entry = entries.last().unwrap();
    assert_eq!(entry["repair"], "r2");
    assert_eq!(entry["kind"], "integrate");
    assert_eq!(entry["why"], "spent");
    assert_eq!(entry["batch"], "spent-lane-1");
    assert_eq!(entry["units"], json!(["review f2 scope"]));
    let open = queue::open(&w.common);
    let r = open.iter().find(|r| r.id == "r2").unwrap();
    assert_eq!((r.key.as_str(), r.brief_kind()), ("main", "fix"));
    assert!(r.read().contains("review f2 scope"), "{}", r.read());
    let owed = w.owed();
    let said = owed.iter().find(|x| x.contains("repair r2")).unwrap();
    assert!(said.contains("the fix-up's own empty case"), "{owed:?}");
    assert!(said.contains("nothing ejected"), "{owed:?}");
    // develop moves: no batch forms while the repair is open
    let three = w.on_develop("T03", "c.txt", "c\n");
    assert_eq!(step(&l), Ok(false));
    assert_eq!(of(&w, "batch").len(), 1);
    // answered on `staging` alone: still held
    let mend = on_staging(&w, "mend.txt");
    answered(&w, "r2", &mend);
    assert_eq!(step(&l), Ok(false));
    assert_eq!(of(&w, "batch").len(), 1);
    // on `develop`: the next snapshot forms
    git(&w.clone, &["update-ref", "refs/heads/develop", &mend]);
    assert_eq!(step(&l), Ok(true));
    let batches = of(&w, "batch");
    assert_eq!(batches.len(), 2);
    assert_eq!(batches[1]["batch"], "lane-2");
    assert!(
        batches[1]["changes"]
            .as_array()
            .unwrap()
            .contains(&json!(three)),
        "{batches:?}"
    );
}

/// The same end where the fix-up's carry onto `staging` stops in conflict and the runner dispatches: the fix-up kept at
/// `refs/l7r/fixup-ended/<batch>` and named on the repair as its first step, the builder asked through the tier's owe (none starts
/// here: the tier's line is the session's) - and a repair mooted with no done line holds the next snapshot no longer.
#[test]
fn a_spent_end_whose_carry_stops_names_the_kept_fix_up_on_its_repair_and_a_mooted_repair_holds_nothing(
) {
    use l7r_shared::tiers::{set, By, LANE_DISPATCH};
    let w = review_world("lane-snapshot-review-spent-kept");
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let by = |why| By {
        why,
        who: "test",
        utc: "2026-12-05T00:00:00Z",
    };
    // no shell to brief with: the brief is asked and fails, the tier's line the session's
    let env =
        |k: &str| (k == crate::dispatch::builder::SHELL).then(|| "/nonexistent/sh".to_owned());
    let l = Lane {
        env: &env,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &two[..10]),
    );
    assert_eq!(step(&l), Ok(true));
    let fixed = fix_up(&w, "lane-1");
    assert_eq!(step(&l), Ok(true));
    let reply = format!("ANSWERED f1 | covered\nFINDING {} | scope | dependent: no | occurred: no | stops: yes | its own case\nVERDICT: FINDINGS\nSTOPS: yes\n", &fixed[..10]);
    assert_eq!(check(&w, "lane-1", &fixed, &reply), 1);
    // `staging` writes the fix-up's file otherwise: its carry stops in conflict
    on_staging(&w, "fixed.txt");
    // the runner dispatches for this step alone: elsewhere it would start a real agent on the review's owed line
    set(
        &w.clone,
        LANE_DISPATCH,
        "runner",
        by("the trial of 468 T157"),
    )
    .unwrap();
    assert_eq!(step(&l), Ok(true));
    set(&w.clone, LANE_DISPATCH, "session", by("the trial ends")).unwrap();
    let kept = git(&w.clone, &["rev-parse", "refs/l7r/fixup-ended/lane-1"]);
    assert_eq!(kept, fixed);
    // 477 T29: the stopped carry filed apart (r2, its delta to pick), the findings' repair (r3) naming it, never taking it twice
    let all = repairs::read(&w.common);
    let carried = &all[all.len() - 2];
    assert_eq!(
        (&carried["why"], &carried["ejected"]),
        (&json!("ended"), &json!([fixed]))
    );
    let entry = all.last().unwrap().clone();
    let unit =
        "carry refs/l7r/fixup-ended/lane-1: filed apart as repair r2, whose hand-in carries it";
    assert_eq!(entry["units"], json!(["review f2 scope", unit]));
    let owed = w.owed();
    let said = owed.iter().rev().find(|x| x.contains("repair r3")).unwrap();
    assert!(
        said.contains(&unit) && said.contains("its builder not started"),
        "{owed:?}"
    );
    // held while open; mooted, the next snapshot forms
    w.on_develop("T03", "c.txt", "c\n");
    assert_eq!(step(&l), Ok(false));
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = writeln!(
        text,
        "{}",
        json!({"utc": "u", "event": "moot", "repair_of": "r3"})
    );
    std::fs::write(&log, text).unwrap();
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "batch").len(), 2);
}

// The correctness tier's eject of a change already reverted (`eject_revert`'s `Ejected::Settled`) is settled: one `owed` line
// marked `info`, naming the revert, `staging` unmoved, nothing ejected or filed - never an error, which would stop the tier's
// runner. Its line names the change by its hand-in, or a lane repair's commit by the repair's `done` line.

use std::fmt::Write as _;

use super::*;

#[test]
fn an_eject_of_a_change_reverted_by_hand_is_settled_and_said_once() {
    let w = World::new("check-settled");
    let sha = w.hand_in("bad.txt");
    let (said, revert) = settled(&w, &sha);
    assert!(
        said.contains(&format!(
            "already reverted from staging by {}",
            &revert[..10]
        )),
        "{said}"
    );
    // no done line names the commit: said so, never a blank name
    assert!(
        said.contains(&format!("on a change no done line names ({})", &sha[..10])),
        "{said}"
    );
}

// A lane repair's `done` line has no `handed_in`, so its commit is no hand-in; the line names the repair, and never a blank feature
// and task.
#[test]
fn a_lane_repairs_commit_is_named_by_its_done_line() {
    let w = World::new("check-settled-repair");
    let sha = w.hand_in("bad.txt");
    let line = serde_json::json!({"event": "done", "tree": "/x/b4", "detail": "main r674", "commit": sha,
        "repair_of": "r674", "utc": "2026-12-21T00:20:00Z"});
    let log = w.common.join(karo_text::names::POOL_LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = writeln!(text, "{line}");
    std::fs::write(&log, text).unwrap();
    let (said, _) = settled(&w, &sha);
    assert!(
        said.contains(&format!("on main r674 ({}), already reverted", &sha[..10])),
        "{said}"
    );
}

// `sha` reverted by hand on `staging`, then ejected by the tier: its one owed line, and the revert.
fn settled(w: &World, sha: &str) -> (String, String) {
    let side = w.root.with_file_name("hand");
    git(&side, &["rm", "-q", "bad.txt"]);
    git(
        &side,
        &[
            "commit",
            "-qm",
            &format!("Revert bad\n\nThis reverts commit {sha}."),
        ],
    );
    let revert = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &revert]);
    let checks = checks();
    let clock = || 100.0;
    let t = |c: &str| brought(&w.common, c);
    let make = |_: &Path, _: &str, _: &Path| 0;
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    let d = w.tip(DEVELOP);
    let chain = [sha.to_owned(), revert.clone()];
    let units = ["bad.txt".to_owned()];
    let check = w.check_tree();
    let snap = super::super::red::Snap {
        id: "check-9",
        s: &revert,
        d: &d,
        tree: &check,
        attempt: Path::new("/attempts/check-9.log"),
        span: (&d, &revert),
        red: &units,
        unrun: &[],
        chain: &chain,
        since: None,
        part: None,
        nth: 0,
        from: 0,
        asked: &[],
    };
    let moved = super::super::red::one(&tier, &snap, &[], sha, &units, &d).unwrap();
    assert!(!moved);
    assert_eq!(w.tip(STAGING), revert);
    assert!(of(w, "eject").is_empty());
    assert!(crate::repairs::read(&w.common).is_empty());
    let owed = of(w, "owed");
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert_eq!(owed[0]["info"], true);
    (owed[0]["line"].as_str().unwrap().to_owned(), revert)
}

//! THE CORRECTNESS TIER'S EJECT OF A CHANGE ALREADY REVERTED (477 T467, `eject_revert`'s `Ejected::Settled`): settled - one `owed`
//! line marked `info`, naming the revert, `staging` unmoved, nothing ejected or filed - never the error that stopped the lane's runner.

use super::*;

#[test]
fn an_eject_of_a_change_reverted_by_hand_is_settled_and_said_once() {
    let w = World::new("check-settled");
    let sha = w.hand_in("bad.txt");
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
    let t = |c: &str| tree(&w.common, c);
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
    };
    let d = w.tip(DEVELOP);
    let chain = [sha.clone(), revert.clone()];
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
        chain: &chain,
    };
    let moved = super::super::red::one(&tier, &snap, &[], &sha, &units, &d).unwrap();
    assert!(!moved);
    assert_eq!(w.tip(STAGING), revert);
    assert!(of(&w, "eject").is_empty());
    assert!(crate::repairs::read(&w.common).is_empty());
    let owed = of(&w, "owed");
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert_eq!(owed[0]["info"], true);
    let said = owed[0]["line"].as_str().unwrap();
    assert!(
        said.contains(&format!(
            "already reverted from staging by {}",
            &revert[..10]
        )),
        "{said}"
    );
}

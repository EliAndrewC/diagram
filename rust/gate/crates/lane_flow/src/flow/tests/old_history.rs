// A LANDING OF WORK ON THE HISTORY MAIN'S REWRITE REPLACED is refused by its first pass: `develop` holds a commit that the record on main
// gives another id, though the two share their early commits, and main does not move. The same work lands once the record gives that
// commit its own id, so nothing else refused it.

use karo_gate_core::ci::fixtures::{git, put};

use super::{handed, World, DEVELOP};

#[test]
fn a_develop_holding_a_commit_main_s_rewrite_replaced_is_not_landed() {
    // Asserts UNRELATED_HISTORY_REFUSED.unrelated_tree_refused.
    let w = World::new("flow-old-history");
    handed(&w.hand_in());
    assert!(w.promote());
    let lane = w.lane();
    let commit = |on: &str, file: &str, text: &str| {
        git(&lane, &["checkout", "-q", "--detach", on]);
        put(&lane, file, text);
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", file]);
        git(&lane, &["rev-parse", "HEAD"])
    };
    let kept = w.tip("origin/main");
    let old = commit(DEVELOP, "dropped", "a page the rewrite dropped\n");
    git(&w.root, &["update-ref", DEVELOP, &old]);
    // main records the rewrite's new id of the old commit, and `develop` takes main in
    let recorded = |new: &str| {
        let part = ".tooling/logs/history-rewrite-301/00-ff.md";
        let main = commit("origin/main", part, &format!("    {old} {new}\n"));
        git(&lane, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
        git(&lane, &["fetch", "-q", "origin"]);
        git(&lane, &["checkout", "-q", "--detach", DEVELOP]);
        git(&lane, &["merge", "-q", "--no-edit", &main]);
        let tip = git(&lane, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", DEVELOP, &tip]);
        main
    };
    let main = recorded(&kept);
    assert_ne!(w.land().code, 0);
    assert_eq!(w.tip("origin/main"), main);
    let main = recorded(&old);
    let said = w.land();
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    assert_ne!(w.tip("origin/main"), main);
}

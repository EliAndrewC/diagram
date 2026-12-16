// CASE: THE COORDINATOR'S FILING REPLAYED, NEVER MERGED (477 T591; 477 T577's criss-cross stops C5, C7, R1, R3 of 2026-12-15).
// Two rounds of the coordinator committing in its tree while another writer moves `staging`, each filed by `make file-staged
// COMMITTED=1`: `staging` takes the coordinator's commits laid on its tip, no merge of the coordinator's, and the coordinator's tree
// is moved onto the tip it filed, so its HEAD and `staging` share one merge base and a hand merge between them has no virtual base.

use l7r_gate_core::ci::fixtures::{git, put};

use super::{World, STAGING};

// The coordinator's own commit of `rel` in its tree, then `staging` moved by another writer, then the filing; the filing's reply.
fn a_round(w: &World, rel: &str, [was, task]: [&str; 2]) -> String {
    let c = &w.coordinator;
    put(c, rel, "the coordinator's\n");
    git(c, &["add", "-A"]);
    git(c, &["commit", "-qm", &format!("900: {rel}")]);
    w.file_tasks(&|text| text.replace(was, task));
    let said = l7r_gate_land::land::file_staged::file_committed(c, None);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    said.stdout
}

#[test]
fn the_coordinator_s_filings_are_replayed_onto_staging_and_its_tree_moved_there() {
    let w = World::new("flow-filing-replayed");
    let start = w.tip(STAGING);
    let rounds = [
        ("docs/one.md", ["the flow's second task", "a task, once"]),
        ("docs/two.md", ["a task, once", "a task, twice"]),
    ];
    for (rel, task) in rounds {
        let said = a_round(&w, rel, task);
        assert!(said.contains("(replayed, 1 commit(s))"), "{said}");
        let tip = w.tip(STAGING);
        assert_eq!(
            git(&w.root, &["log", "-1", "--format=%s", &tip]),
            format!("900: {rel}")
        );
        assert_eq!(git(&w.coordinator, &["rev-parse", "HEAD"]), tip);
    }
    let range = format!("{start}..{STAGING}");
    assert_eq!(git(&w.root, &["rev-list", "--merges", &range]), "");
    let bases = git(&w.coordinator, &["merge-base", "--all", "HEAD", STAGING]);
    assert_eq!(bases.lines().count(), 1, "{bases}");
}

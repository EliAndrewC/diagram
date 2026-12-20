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
    let said = l7r_gate_land_filing::file_staged::file_committed(c, None);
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

// CASE: A FILING STAGING HOLDS IS NOT REPLAYED AGAIN (477 T619; 2026-12-16's T616 and T617 doubled). The coordinator's tree, off
// `staging`, files T03 in a commit of its own while `staging` already holds a copy of that box (an earlier filing's), the boxes
// above it changed since, so git's patch ids differ: the filing replays nothing (`staging` holds every change of its own), T03
// stands once, no id is taken twice, and the coordinator's tree is moved onto `staging`'s tip.
#[test]
fn a_task_filing_staging_already_holds_is_skipped_and_the_tree_moved_onto_staging() {
    let w = World::new("flow-filing-held");
    let c = &w.coordinator;
    let t03 = "- [ ] T03 [kind: local/tooling] the flow's third task\n      research: rendering\n";
    let path = c.join("specs/900-flow/tasks.md");
    let text = std::fs::read_to_string(&path).unwrap();
    put(c, "specs/900-flow/tasks.md", &format!("{text}{t03}"));
    git(
        c,
        &["commit", "-qam", "T03 filed from the coordinator's tree"],
    );
    let t04 = "- [ ] T04 [kind: local/tooling] the flow's fourth task\n      research: rendering\n";
    w.file_tasks(&|text| {
        let (head, _) = text.split_once("- [ ] T01").unwrap();
        format!("{head}{t04}{t03}")
    });
    let tip = w.tip(STAGING);
    let said = l7r_gate_land_filing::file_staged::file_committed(c, None);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    assert!(said.stdout.contains("nothing to file"), "{}", said.stdout);
    assert_eq!(w.tip(STAGING), tip);
    assert!(w.taken_at(&tip).is_empty());
    assert_eq!(git(c, &["rev-parse", "HEAD"]), tip);
}

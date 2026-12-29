// THE COORDINATOR'S FILING REPLAYED, NEVER MERGED. Two rounds of the coordinator committing in its tree while another writer moves
// `staging`, each filed by `make file-staged COMMITTED=1`: `staging` takes the coordinator's commits laid on its tip, no merge of the
// coordinator's, and the coordinator's tree is moved onto the tip it filed, so its HEAD and `staging` share one merge base and a hand merge
// between them has no virtual base.

use karo_gate_core::ci::fixtures::{git, put};

use super::{World, STAGING};

// The coordinator's own commit of `rel` in its tree, then `staging` moved by another writer, then the filing; the filing's reply.
fn a_round(w: &World, rel: &str, title: &str) -> String {
    let c = &w.coordinator;
    put(c, rel, "the coordinator's\n");
    git(c, &["add", "-A"]);
    git(c, &["commit", "-qm", &format!("900: {rel}")]);
    // the first commit takes the world's switches file too, a setting and no record
    w.answered();
    w.file_tasks(&|tree| super::retitled(tree, title));
    let said = karo_gate_land_filing::file_staged::file_committed(c, None);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    said.stdout
}

// Asserts FILING_REPLAYED_NEVER_MERGED.own_commits_replayed.
// Asserts FILING_REPLAYED_NEVER_MERGED.held_commit_skipped.
// Asserts FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout.
#[test]
fn the_coordinator_s_filings_are_replayed_onto_staging_once_and_its_tree_moved_there() {
    let w = World::new("flow-filing-replayed");
    let start = w.tip(STAGING);
    let rounds = [
        ("docs/records/one.md", "a task, once"),
        ("docs/records/two.md", "a task, twice"),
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
    a_filing_staging_holds_is_skipped(&w);
}

// A FILING STAGING HOLDS IS NOT REPLAYED AGAIN. The coordinator's tree, off `staging`, files T03 in a commit of its own while `staging`
// already holds a copy of that file (an earlier filing's), filed with another task, so git's patch ids differ: the filing replays
// nothing (`staging` holds every change of its own), T03 stands once, no id is taken twice, and the coordinator's tree is moved onto
// `staging`'s tip.
fn a_filing_staging_holds_is_skipped(w: &World) {
    let c = &w.coordinator;
    const T03: &str = "T03 [kind: local/tooling] the flow's third task";
    const T04: &str = "T04 [kind: local/tooling] the flow's fourth task";
    let spec = "specs/open/features/900-flow";
    karo_gate_core::ci::fixtures::tasks(c, spec, &[T03]);
    git(c, &["add", "-A"]);
    git(
        c,
        &["commit", "-qm", "T03 filed from the coordinator's tree"],
    );
    w.file_tasks(&|tree| karo_gate_core::ci::fixtures::tasks(tree, spec, &[T04, T03]));
    let tip = w.tip(STAGING);
    let said = karo_gate_land_filing::file_staged::file_committed(c, None);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let none = said.stdout.contains("(replayed, 0 commit(s))");
    assert!(none, "{}", said.stdout);
    assert_eq!(w.tip(STAGING), tip);
    assert!(w.taken_at(&tip).is_empty());
    assert_eq!(git(c, &["rev-parse", "HEAD"]), tip);
}

// THE TREE'S OWN MERGE OF `staging` TAKEN WHERE THE REPLAY STOPS. The coordinator's tree settles a conflict by merging `staging` in, and
// another writer moves `staging` before the filing: the replay of the older commit alone conflicts again, so `staging` takes the tree's
// merge, its own tip first.
// Asserts FILING_REPLAYED_NEVER_MERGED.own_merge_taken.
#[test]
fn a_filing_whose_tree_merged_staging_itself_files_though_staging_moved_since() {
    let w = World::new("flow-filing-own-merge");
    let c = &w.coordinator;
    let rel = "docs/records/one.md";
    let committed = |tree: &std::path::Path, text: &str, subject: &str| {
        put(tree, rel, text);
        git(tree, &["add", "-A"]);
        git(tree, &["commit", "-qm", subject]);
        git(tree, &["rev-parse", "HEAD"])
    };
    let start = git(c, &["rev-parse", "HEAD"]);
    let theirs = committed(c, "the other writer's\n", "the other writer's one");
    git(&w.root, &["update-ref", STAGING, &theirs]);
    git(c, &["checkout", "-q", "--detach", &start]);
    committed(c, "the coordinator's\n", "900: one");
    // the merge conflicts, and the next commit settles it
    let _ = karo_gate_land_base::unfinished::git(c, &["merge", "-q", "--no-commit", STAGING]);
    let merge = committed(c, "both\n", "staging merged in");
    w.file_tasks(&|tree| super::retitled(tree, "a task, once"));
    let tip = w.tip(STAGING);
    let said = karo_gate_land_filing::file_staged::file_committed(c, None);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let filed = w.tip(STAGING);
    let parents = git(&w.root, &["log", "-1", "--format=%P", &filed]);
    assert_eq!(parents, format!("{tip} {merge}"));
    let text = git(&w.root, &["show", &format!("{filed}:{rel}")]);
    assert_eq!(text, "both");
    assert!(w.tasks_at(&filed).contains("a task, once"));
}

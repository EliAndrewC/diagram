// The hand-in reads the layout through `karo_text::layout`. The launcher its re-run line names is the coordinator's tree's, by the
// registry's entry, and never the common directory's parent, which is the main checkout where work stands on a develop branch.

use std::path::Path;

use super::super::run;
use super::{commit, handed_out, has, nothing_done, pool, put};
use karo_gate_core::ci::fixtures::git;
use karo_text::builder_pool::{self, Tree};

// The registry of `root`'s repository, holding `tree` for 9001 T01 and `coordinator` as the coordinator's tree: that entry is what
// makes it the develop branch layout.
fn registered(root: &Path, tree: &Path, coordinator: &Path) {
    std::fs::create_dir_all(coordinator).unwrap();
    let held = Tree {
        tree: tree.to_path_buf(),
        feature: "9001".to_owned(),
        tasks: vec!["T01".to_owned()],
        since: String::new(),
    };
    let coordinator = Tree {
        tree: coordinator.to_path_buf(),
        feature: String::new(),
        tasks: vec![builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    builder_pool::write(&root.join(".git"), &[coordinator, held]).unwrap();
}

#[test]
fn in_the_layout_at_staged_the_script_form_is_the_coordinator_s_launcher() {
    let (dir, root, tree) = pool("hand-in-layout-staged");
    let coordinator = dir.join("coordinator");
    registered(&root, &tree, &coordinator);
    commit(
        &root,
        "the Makefile",
        &[("Makefile", "all:\n\t@echo base\n")],
    );
    handed_out(&root, &tree);
    commit(
        &root,
        "the clone's",
        &[("Makefile", "all:\n\t@echo clone\n")],
    );
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&tree, "Makefile", "all:\n\t@echo builder\n");
    let args = ["T01".to_owned(), "9001".to_owned()];
    let said = run(
        &args,
        &tree,
        ("9001 T01: the work", "the reason", ""),
        &super::clear,
    );
    nothing_done(&root, &said, 2, "hand-in: STOPPED - nothing committed: ");
    let (t, c) = (tree.display(), coordinator.display());
    has(
        &said.stderr,
        &format!("cd {t} && MSG='9001 T01: the work' GUARD='the reason' KARO_GATE_STALE_OK=1 {c}/scripts/gates/karo-gate.sh land --hand-in T01 9001 (make cannot parse"),
    );
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    // the running build's launcher, told the tree the recipe would have run it from
    let kept = root.join(".git/kept");
    put(&kept, "scripts/gates/karo-gate.sh", "");
    put(&kept, "scripts/hooks/karo-guard.sh", "");
    karo_text::env::set("KARO_GATE_STARTED", kept.join("karo-gate"));
    let said = run(
        &args,
        &tree,
        ("9001 T01: the work", "the reason", ""),
        &super::clear,
    );
    let k = kept.display();
    has(
        &said.stderr,
        &format!("edit it after {k}/scripts/hooks/karo-guard.sh permit grant"),
    );
    has(
        &said.stderr,
        &format!("cd {t} && KARO_PROJECT_TREE={c} MSG='9001 T01: the work' GUARD='the reason' KARO_GATE_STALE_OK=1 {k}/scripts/gates/karo-gate.sh land"),
    );
}

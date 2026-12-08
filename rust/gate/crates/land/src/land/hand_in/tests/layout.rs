//! 463 T048 (Step 3, unit T8): the hand-in reads the layout through `l7r_shared::layout` - the re-run's launcher at `staged` is the
//! coordinator's tree's (the registry's entry in the develop branch layout), never the common directory's parent,
//! which in the new layout is the main checkout; and the knob's base is read from the common directory the resolver finds from the
//! files, the coordinator's switch record in the new layout.

use std::path::Path;

use super::super::{base_of, run};
use super::{commit, handed_out, has, nothing_done, pool, put};
use l7r_gate_core::ci::fixtures::git;
use l7r_shared::builder_pool::{self, Base, Tree};

/// The registry of `root`'s repository holding `tree` for 9001 T01 and `coordinator` as the coordinator's tree: the develop branch
/// layout's switch (463 D3).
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
        &Ok(Base::Staged),
        &super::clear,
    );
    nothing_done(&root, &said, 2, "hand-in: STOPPED - nothing committed: ");
    let (t, c) = (tree.display(), coordinator.display());
    has(
        &said.stderr,
        &format!("cd {t} && MSG='9001 T01: the work' GUARD='the reason' L7R_GATE_STALE_OK=1 {c}/scripts/gates/l7r-gate.sh land --hand-in T01 9001 (make cannot parse"),
    );
}

#[test]
fn in_the_layout_the_base_is_the_coordinator_s_record_and_no_repository_is_refused() {
    let (dir, root, tree) = pool("hand-in-layout-base");
    let coordinator = dir.join("coordinator");
    registered(&root, &tree, &coordinator);
    // the common directory's parent - the main checkout in the new layout - says nothing; the coordinator's record is the knob
    put(
        &root,
        "docs/settings/switches.json",
        "{\"hand-in-base\": {\"state\": \"clone\"}}",
    );
    assert_eq!(base_of(&tree, None), Ok(Base::Origin));
    put(
        &coordinator,
        "docs/settings/switches.json",
        "{\"hand-in-base\": {\"state\": \"staged\"}}",
    );
    for cwd in [&tree, &root, &tree.join("rust")] {
        assert_eq!(base_of(cwd, None), Ok(Base::Staged), "{}", cwd.display());
    }
    let err = base_of(&dir.join("nowhere"), None).unwrap_err();
    has(
        &err,
        "is in no git repository: the hand-in's base cannot be read",
    );
}

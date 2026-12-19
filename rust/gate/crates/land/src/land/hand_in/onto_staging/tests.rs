// The edges of a tree brought onto `staging` (494 T56) the lane crate's flow test (`flow/tests/onto_staging.rs`) does not meet: the
// trees that stand on a base of their own, markers left in a resolution, the first work remembered for the same hold alone.

use std::path::Path;

use l7r_base::builder_pool::{self, Base};
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;

use super::super::super::hand_in_with;
use super::super::super::tests::has;
use super::super::tests::{commit, files, handed_out, holds, nothing_done, pool, SCRATCH};
use super::super::{none, run_named, Named};
use super::{asked, crates_of};

const STAGING: &str = "refs/heads/staging";

fn brought(tree: &Path) -> Reply {
    let args = ["T01".to_owned(), "9001".to_owned()];
    super::run(&args, tree, Named::default())
}

fn staging_at_head(root: &Path) {
    git(root, &["update-ref", STAGING, "HEAD"]);
}

#[test]
fn the_form_is_asked_of_a_hand_in_alone() {
    let on = |_: &str| "1".to_owned();
    let off = |_: &str| " ".to_owned();
    let args = |verb: &str| vec![verb.to_owned(), "T01".to_owned()];
    assert!(asked(&args("--hand-in"), &on));
    assert!(!asked(&args("--hand-in"), &off));
    assert!(!asked(&args("--tick"), &on));
    assert!(!asked(&[], &on));
}

#[test]
fn a_tree_that_stands_on_a_base_of_its_own_is_refused_where_it_stands() {
    let (_dir, root, tree) = pool("onto-own-base");
    let at = git(&tree, &["rev-parse", "HEAD"]);
    commit(&root, "later", &[("rust/b.rs", "fn b() {}\n")]);
    staging_at_head(&root);
    put(&tree, "rust/a.rs", "fn a() {}\n");
    let entry = |kind: &str, why: &str| {
        format!("{{\"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"{kind}\", \"ejected\": [], \"batch\": \"b\", \"why\": \"{why}\", \"units\": [], \"attempt\": \"a\"}}\n")
    };
    let head = git(&root, &["rev-parse", "HEAD"]);
    let eject = serde_json::json!({"event": "eject", "batch": "b", "change": head, "repair": "r1", "why": "revert"});
    put(&root, ".git/l7r-lane/lane.jsonl", &format!("{eject}\n"));
    for (kind, repairs, what) in [
        ("build-half", String::new(), "a build half"),
        ("fixup", entry("fixup", "fixup"), "a batch's fix-up"),
        ("fix", entry("integrate", "revert"), "an integrate repair"),
    ] {
        let brief = serde_json::json!({"event": "brief", "tree": tree, "detail": "9001 T01", "kind": kind, "repair": "r1"});
        put(&root, ".git/builder-pool.log", &format!("{brief}\n"));
        put(&root, ".git/l7r-lane/repairs.jsonl", &repairs);
        nothing_done(&root, &brought(&tree), 2, what);
        assert_eq!(git(&tree, &["rev-parse", "HEAD"]), at);
    }
}

#[test]
fn markers_left_in_a_resolution_stop_it_and_a_makefile_holding_them_is_rerun_by_the_script() {
    let (_dir, root, tree) = pool("onto-markers");
    commit(
        &root,
        "the Makefile",
        &[("Makefile", "all:\n\t@echo base\n")],
    );
    handed_out(&root, &tree);
    commit(
        &root,
        "the other's",
        &[("Makefile", "all:\n\t@echo other\n")],
    );
    staging_at_head(&root);
    put(&tree, "Makefile", "all:\n\t@echo mine\n");
    let said = brought(&tree);
    nothing_done(&root, &said, 2, "hand-in: STOPPED - ");
    has(&said.stderr, " && ONTO_STAGING=1 MSG=");
    // added with its markers still in it
    git(&tree, &["add", "--", "Makefile"]);
    nothing_done(&root, &brought(&tree), 2, "markers stand in Makefile of ");
    assert!(holds(&root, SCRATCH));
    put(&tree, "Makefile", "all:\n\t@echo both\n");
    let said = brought(&tree);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(&said.stdout, "it changes no Rust crate");
}

#[test]
fn the_first_work_is_remembered_for_the_same_hold_alone() {
    let (_dir, root, tree) = pool("onto-remembered");
    commit(&root, "later", &[("rust/b.rs", "fn b() {}\n")]);
    staging_at_head(&root);
    put(&tree, "rust/a.rs", "fn a() {}\n");
    assert_eq!(brought(&tree).code, 0);
    let kept = files(&tree).join("9001-T01.brought");
    let first = std::fs::read_to_string(&kept).unwrap();
    // brought on again, the first work is still the one remembered
    commit(&root, "later still", &[("rust/c.rs", "fn c() {}\n")]);
    staging_at_head(&root);
    assert_eq!(brought(&tree).code, 0);
    assert_eq!(std::fs::read_to_string(&kept).unwrap(), first);
    // another hold of the tree starts its own
    let mut trees = builder_pool::read_all(&root.join(".git"));
    for t in trees.iter_mut().filter(|t| t.tree == tree) {
        "later".clone_into(&mut t.since);
    }
    builder_pool::write(&root.join(".git"), &trees).unwrap();
    assert_eq!(brought(&tree).code, 0);
    assert_ne!(std::fs::read_to_string(&kept).unwrap(), first);
    // the hand-in that follows leaves nothing of it
    let args = ["T01".to_owned(), "9001".to_owned()];
    let words = ("9001 T01: the work", "");
    let base = Ok(Base::Staged);
    let said = run_named(&args, &tree, words, Named::default(), &base, &none);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert!(!kept.exists());
}

#[test]
fn a_path_under_no_package_names_no_crate_and_each_crate_is_named_once() {
    let (_dir, _root, tree) = pool("onto-crates");
    put(&tree, "rust/Cargo.toml", "[workspace]\n");
    put(&tree, "rust/x/Cargo.toml", "[package]\nname = \"x\"\n");
    let paths = [
        "docs/a.md",
        "rust/x/src/a.rs",
        "rust/b.rs",
        "rust/x/Cargo.toml",
    ];
    assert_eq!(crates_of(&tree, paths.into_iter()), ["rust/x"]);
}

// `make builder-done T=T01 F=9001 ONTO_STAGING=1` as the binary reads its variables.
fn asked_by_make(tree: &Path) -> Reply {
    let args = ["T01".to_owned(), "9001".to_owned()];
    let var = |name: &str| if name == super::VAR { "1" } else { "" }.to_owned();
    hand_in_with(&args, tree, &var)
}

#[test]
fn a_clean_tree_is_moved_to_the_tip_and_stays_held() {
    let (_dir, root, tree) = pool("onto-clean");
    commit(&root, "later", &[("rust/b.rs", "fn b() {}\n")]);
    staging_at_head(&root);
    let said = asked_by_make(&tree);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(&said.stdout, "held no work and stands on staging's tip ");
    let tip = git(&root, &["rev-parse", STAGING]);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), tip);
    assert!(!builder_pool::read(&root.join(".git"))[0].free());
}

#[test]
fn the_crates_to_check_are_named_and_a_recorded_start_is_moved_to_the_tip() {
    let (_dir, root, tree) = pool("onto-started");
    let manifest = ("rust/x/Cargo.toml", "[package]\nname = \"x\"\n");
    commit(&root, "the crate", &[manifest]);
    handed_out(&root, &tree);
    let common = root.join(".git");
    let from = builder_pool::Started {
        start: "develop".to_owned(),
        base: git(&tree, &["rev-parse", "HEAD"]),
    };
    builder_pool::set_started(&common, &tree, &from).unwrap();
    commit(&root, "later", &[("rust/b.rs", "fn b() {}\n")]);
    staging_at_head(&root);
    put(&tree, "rust/x/src/lib.rs", "fn x() {}\n");
    let said = asked_by_make(&tree);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(&said.stdout, "make builder-checks CRATE=\"rust/x\"");
    let now = builder_pool::started(&common, &tree).unwrap();
    let tip = git(&root, &["rev-parse", STAGING]);
    assert_eq!((now.start.as_str(), now.base), ("staging", tip));
}

//! 476 T92: a tree named for a tools' role is never a builder's. 463 step 7's move named every tree it made FREE in the registry,
//! `review` and `pages` among them, and the cutover reserved only the coordinator's, the lane's and the correctness tier's; so at
//! 2026-12-06T18:59:58Z `make builder-brief T=T65 F=476` was handed `.worktrees/review`, the map reviews' tree, and
//! `make builder-trees` counted 8 of 5.

use l7r_gate_core::ci::fixtures::git;
use l7r_shared::builder_pool::{self, Tree};

use super::{common_of, coordinator_entry, env, layout_world, pool_of, words};
use crate::builder_tree::run;

fn free(tree: std::path::PathBuf) -> Tree {
    Tree {
        tree,
        feature: String::new(),
        tasks: Vec::new(),
        since: "2026-12-02T16:35:39Z".to_owned(),
    }
}

#[test]
fn a_free_role_tree_first_in_the_registry_is_passed_over_for_a_builder_s() {
    let (dir, root) = layout_world("pool-role");
    let mut e = env(&dir);
    e.cap = 5;
    let at = |name: &str| dir.join("repo/.worktrees").join(name);
    for name in ["review", "pages", "b1"] {
        git(
            &root,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                &at(name).to_string_lossy(),
                "HEAD",
            ],
        );
    }
    let coordinator = coordinator_entry(&at("coordinator"));
    let entries = [
        coordinator,
        free(at("review")),
        free(at("pages")),
        free(at("b1")),
    ];
    builder_pool::write(&common_of(&root), &entries).unwrap();
    // the handout passes over both and takes the builder's tree
    let took = run(&words(&["take", "T92", "476"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    assert_eq!(took.stdout, format!("{}\n", at("b1").display()));
    // the roles' trees are no builders': not counted, not read as the builders' pool
    let listed = run(&words(&["list"]), &root, &e);
    assert!(
        listed.stdout.starts_with("builder-trees: 1 of 5"),
        "{}",
        listed.stdout
    );
    assert_eq!(
        pool_of(&root)
            .iter()
            .map(|t| t.tree.clone())
            .collect::<Vec<_>>(),
        vec![at("b1")]
    );
    // with no builder's tree free, a new one is made rather than a role's handed out
    let next = run(&words(&["take", "T93", "476"]), &root, &e);
    assert_eq!(
        next.stdout,
        format!("{}\n", at("b2").display()),
        "{}",
        next.stderr
    );
    let all = builder_pool::read_all(&common_of(&root));
    let role_free = all.iter().filter(|t| t.free()).count();
    assert_eq!(role_free, 2, "{all:?}");
    // and the pages tree is no builder's to adopt
    let adopt = run(
        &words(&["adopt", &at("pages").to_string_lossy()]),
        &root,
        &e,
    );
    assert!(
        adopt.code == 2 && adopt.stderr.contains("is not a builder's worktree"),
        "{}",
        adopt.stderr
    );
}

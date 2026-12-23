// A mark made, read live, gone stale, cleared; a path resolved as Python resolves it.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool::{Tree, COORDINATOR};
use l7r_base::layout::{Layout, Shape};
use l7r_base::tempdir::TempDir;

use super::{clear, live, mark, now, resolved, MAX_AGE_S};

// The develop branch layout under a fresh directory (feature 463 T045, FR-008; built so by 476 T30): the main checkout `diagram`,
// its `.git` the common directory, and the worktrees `.worktrees/coordinator` and `.worktrees/land`, each `.git` a FILE naming
// `<checkout>/.git/worktrees/<role>`, whose `commondir` names the common one; the registry names the coordinator's tree, so the
// resolver answers [`Shape::Layout`]. Answers (the world, kept while the test runs; the checkout; the coordinator's and the land tree).
fn layout(tag: &str) -> (TempDir, PathBuf, [PathBuf; 2]) {
    let world = crate::checks::scratch(tag);
    let checkout = world.canonicalize().unwrap().join("diagram");
    let common = checkout.join(".git");
    let trees = ["coordinator", "land"].map(|role| {
        let gd = common.join("worktrees").join(role);
        std::fs::create_dir_all(&gd).unwrap();
        std::fs::write(gd.join("commondir"), "../..\n").unwrap();
        let tree = checkout.join(".worktrees").join(role);
        std::fs::create_dir_all(&tree).unwrap();
        std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
        tree
    });
    let entry = Tree {
        tree: trees[0].clone(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_base::builder_pool::write(&common, &[entry]).unwrap();
    assert_eq!(Layout::of(&trees[0]).unwrap().shape(), Shape::Layout);
    (world, checkout, trees)
}

// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.in_flight_waits.
#[test]
fn a_mark_is_live_until_cleared_or_stale() {
    let (_world, checkout, [root, _]) = layout("claims-flight");
    let bundle = root.join("b");
    std::fs::create_dir_all(&bundle).unwrap();
    mark(&root, &bundle).unwrap();
    let t = now();
    assert_eq!(
        live(&root, t).unwrap(),
        vec![bundle
            .canonicalize()
            .unwrap()
            .to_string_lossy()
            .into_owned()]
    );
    assert!(live(&root, t + MAX_AGE_S + 1.0).unwrap().is_empty());
    let d = checkout.join(".git/claims-in-flight");
    std::fs::write(d.join("bad.json"), "{").unwrap();
    std::fs::write(d.join("odd.json"), "{\"at\": 1e18, \"bundle\": 3}").unwrap();
    std::fs::write(d.join("bare.json"), "{\"at\": 1e18}").unwrap();
    std::fs::create_dir(d.join("dir.json")).unwrap();
    std::fs::write(d.join("note.txt"), "x").unwrap();
    let got = live(&root, 1e18).unwrap();
    assert_eq!(got, vec!["bare.json".to_owned(), "3".to_owned()]);
    clear(&root, &bundle);
    assert_eq!(
        live(&root, t).unwrap(),
        vec!["bare.json".to_owned(), "3".to_owned()]
    );
    std::fs::write(d.join("str.json"), "{\"at\": \" 1e18 \", \"bundle\": true}").unwrap();
    std::fs::write(d.join("tru.json"), "{\"at\": true}").unwrap();
    assert_eq!(
        live(&root, 1e18).unwrap(),
        vec!["bare.json".to_owned(), "3".to_owned(), "True".to_owned()]
    );
    std::fs::write(d.join("x.json"), "{\"at\": \"soon\"}").unwrap();
    assert!(live(&root, t).unwrap_err().starts_with("ValueError"));
    std::fs::write(d.join("x.json"), "{\"at\": null}").unwrap();
    assert!(live(&root, t).unwrap_err().starts_with("TypeError"));
    std::fs::write(d.join("x.json"), "[1]").unwrap();
    assert!(live(&root, t).unwrap_err().starts_with("AttributeError"));
    std::fs::remove_file(d.join("x.json")).unwrap();
    // a mark with no `at` reads as 0, as Python's `float(rec.get("at", 0))` does: live at time 0
    std::fs::write(d.join("noat.json"), "{}").unwrap();
    assert!(live(&root, 0.0).unwrap().contains(&"noat.json".to_owned()));
    std::fs::remove_file(d.join("noat.json")).unwrap();
    let outside = crate::checks::scratch("claims-flight-plain");
    assert_eq!(live(&outside, t).unwrap(), Vec::<String>::new());
    assert!(mark(Path::new("/proc/no/such"), &bundle).is_err());
    assert_eq!(
        resolved(&root.join("b/../b/./x/y")),
        bundle.canonicalize().unwrap().join("x/y")
    );
    assert_eq!(resolved(Path::new("/")), Path::new("/"));
}

// The develop branch layout (feature 463 T045, FR-008): the session works in the coordinator's worktree, whose `.git` is a FILE naming
// `<checkout>/.git/worktrees/coordinator`. A mark made there lands in the common directory - where the landing's tree, another
// worktree of it, and the main checkout read it - and never under the file.
// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.in_flight_waits.
#[test]
fn a_coordinator_worktree_s_marks_are_kept_in_the_common_directory() {
    let (_world, checkout, trees) = layout("claims-flight-layout");
    let bundle = trees[0].join("b");
    std::fs::create_dir_all(&bundle).unwrap();
    mark(&trees[0], &bundle).unwrap();
    assert!(checkout.join(".git/claims-in-flight").is_dir());
    assert!(!trees[0].join(".git").is_dir());
    let want = vec![bundle.to_string_lossy().into_owned()];
    assert_eq!(live(&trees[1], now()).unwrap(), want);
    assert_eq!(live(&checkout, now()).unwrap(), want);
    clear(&trees[1], &bundle);
    assert!(live(&trees[0], now()).unwrap().is_empty());
}

// A mark made, read as live, gone stale, and cleared; and how a path is resolved.

use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;
use karo_text::builder_pool::{Tree, COORDINATOR};
use karo_text::layout::{Layout, Shape};

use super::{clear, live, mark, now, resolved, MAX_AGE_S};

// A checkout with worktrees, built under a fresh directory: the main checkout `diagram`, whose `.git` is the common directory, and the
// worktrees `.worktrees/coordinator` and `.worktrees/land`, whose `.git` is a file naming `<checkout>/.git/worktrees/<role>`, where
// `commondir` names the common one. The registry names the coordinator's tree, so the resolver answers [`Shape::Layout`]. Returns the
// scratch directory, kept while the test runs; the checkout; and the coordinator's and the landing's trees.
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
    karo_text::builder_pool::write(&common, &[entry]).unwrap();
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
    // a mark with no `at` reads as made at 0, and is live at time 0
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

// The session works in the coordinator's worktree, whose `.git` is a file naming `<checkout>/.git/worktrees/coordinator`. A mark made there
// must land in the common directory, where the main checkout and the landing's tree read it, and never under that file.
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

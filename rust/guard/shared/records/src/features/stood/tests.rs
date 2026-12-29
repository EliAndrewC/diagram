// Where a feature stood at the base.

use super::Stood;
use karo_os::tempdir::TempDir;

fn git(d: &std::path::Path, words: &str) -> String {
    let words: Vec<&str> = words.split(' ').collect();
    let said = karo_os::testkit::git::run(&d.to_string_lossy(), &words);
    assert!(said.ok(), "{words:?}: {}", said.err);
    said.out
}

// A feature that changed its folder is found at the base by its name; one that did not move, a new one of a number the base has under
// another name, a file of no feature and a base git cannot list each answer as never moved.
#[test]
fn a_moved_feature_is_found_at_the_base_by_its_name() {
    let root = TempDir::new("stood");
    for home in ["specs/open/features/1-a", "specs/open/features/2-b"] {
        std::fs::create_dir_all(root.join(home)).unwrap();
        std::fs::write(root.join(home).join("spec.md"), home).unwrap();
    }
    git(&root, "init -q");
    git(&root, "add -A");
    git(&root, "-c user.name=t -c user.email=t@t commit -qm x");
    let base = git(&root, "rev-parse HEAD");
    let base = base.trim();
    let stood = Stood::at(&root, base);
    let path = |p: &str| stood.path(p);
    assert_eq!(
        path("specs/closed/features/1-a/plan/01-x.md").as_deref(),
        Some("specs/open/features/1-a/plan/01-x.md")
    );
    assert_eq!(
        path("specs/closed/features/2-b/spec.md").as_deref(),
        Some("specs/open/features/2-b/spec.md")
    );
    for same in [
        "specs/open/features/1-a/spec.md",
        "specs/open/features/1-other/spec.md",
        "docs/a.md",
    ] {
        assert_eq!(path(same), None, "{same}");
    }
    let moved = "specs/open/features/1-a";
    assert_eq!(stood.dir(moved), "specs/open/features/1-a");
    let new = "specs/open/features/1-other";
    assert_eq!(stood.dir(new), new);
    assert_eq!(Stood::at(&root, "no-such-rev").dir(moved), moved);
}

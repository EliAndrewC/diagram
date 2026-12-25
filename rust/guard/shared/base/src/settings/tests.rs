// A record missing from a tree of this project is said; one present, or missing from a scratch world, is not.

use super::{missing, PROJECT_MARK};
use l7r_os::tempdir::TempDir;

// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_record_missing_from_a_tree_of_this_project_is_said_with_its_path_and_the_build() {
    let t = TempDir::new("settings-missing");
    let root = t.path();
    let rel = "docs/settings/step-back.json";
    // a scratch world: no manifest, so a missing record reads as unset
    assert_eq!(missing(root, rel), None);
    std::fs::create_dir_all(root.join("rust")).unwrap();
    std::fs::write(root.join(PROJECT_MARK), "").unwrap();
    let build = std::env::current_exe().unwrap();
    let tree = root.display();
    assert_eq!(
        missing(root, rel).unwrap(),
        format!(
            "{} is missing: deleted (git -C {tree} checkout HEAD -- {rel}), or moved by the tree's layout, this build ({}) being \
             older than the move (build develop's tools again: bash {tree}/scripts/hooks/lib/tool-source.sh wait \
             \"$(dirname \"$(git -C {tree} rev-parse --path-format=absolute --git-common-dir)\")\")",
            root.join(rel).display(),
            build.display()
        )
    );
    // the record there: nothing to say
    std::fs::create_dir_all(root.join("docs/settings")).unwrap();
    std::fs::write(root.join(rel), "{}").unwrap();
    assert_eq!(missing(root, rel), None);
}

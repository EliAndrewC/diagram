// Is this an engine edit that must wait?

use std::path::Path;

use l7r_os::tempdir::TempDir;

use super::{real, waits};

fn tree(ours: bool) -> TempDir {
    let root = TempDir::new("engine-edit");
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    if ours {
        std::fs::write(root.join("scripts/gates/l7r-gate.sh"), "").unwrap();
    }
    root
}

// A file not written yet waits as one that stands does, and a Rust file's whatever is changed in it.
// Asserts REVIEWED_TREE_FROZEN.engine_edit_waits.
#[test]
fn an_engine_edit_waits_and_anything_else_passes() {
    let root = tree(true);
    std::fs::create_dir_all(root.join("pool")).unwrap();
    std::fs::write(root.join("pool/a.json"), "{}").unwrap();
    for engine in ["pool/a.json", "pool/missing.json", "rust/phases/src/a.rs"] {
        assert!(waits(&root, &root.join(engine)), "{engine}");
    }
    assert!(!waits(&root, &root.join("docs.md")));
    assert!(!waits(&root, Path::new("/etc/hostname")));
}

// Asserts REVIEWED_TREE_FROZEN.engine_edit_waits.
#[test]
fn a_tree_that_is_not_the_diagram_is_not_this_guard_s() {
    let root = tree(false);
    assert!(!waits(&root, &root.join("rust/phases/src/a.rs")));
}

#[test]
fn a_path_that_does_not_exist_is_resolved_as_far_as_it_goes() {
    assert_eq!(real(Path::new("no/such/path")), Path::new("no/such/path"));
    assert!(real(Path::new("/tmp/no/such")).ends_with("no/such"));
}

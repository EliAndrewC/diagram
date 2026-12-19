// The place's one reading of the disk, and what it answers from memory (491 T12).

use std::path::Path;

use serde_json::json;

use super::Place;

#[test]
fn a_place_reads_its_tree_and_each_phase_line_s_clone_canonical_and_a_missing_one_as_named() {
    let dir = l7r_shared::tempdir::TempDir::new("lane-place");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    let (real, link) = (root.join("real"), root.join("link"));
    std::fs::create_dir(&real).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let (by_link, by_name) = (link.to_str().unwrap(), real.to_str().unwrap());
    let events = [
        json!({"ev": "Phase", "clone": by_link}),
        json!({"ev": "Phase", "clone": by_link}),
        json!({"ev": "Phase", "clone": "/no/such/clone"}),
        json!({"ev": "Phase"}),
        json!({"ev": "PreToolUse", "clone": "/not/a/phase"}),
    ];
    let place = Place::read(&link, &events);
    assert_eq!(place.roots(), [link.clone(), real.clone()]);
    let clones: Vec<(&str, &Path)> = place
        .clones
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_path()))
        .collect();
    let mut want = vec![
        ("/no/such/clone", Path::new("/no/such/clone")),
        (by_link, real.as_path()),
    ];
    want.sort_unstable();
    assert_eq!(clones, want);
    assert!(place.is(by_link));
    // a clone no event named is read as it is spelled
    assert!(place.is(by_name));
    assert!(!place.is("/no/such/clone"));
}

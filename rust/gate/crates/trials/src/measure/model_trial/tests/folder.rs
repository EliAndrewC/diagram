// A map's folder, asked of the project.

use std::path::Path;

// Catches a list that cannot answer read as a map that is not there, after which a trial would run with no snapshot, and a project with no
// maps taken for a fault.
#[test]
fn a_maps_folder_that_the_project_cannot_give_is_an_error_and_no_maps_are_none() {
    let dir = karo_os::tempdir::TempDir::new("mt-map-folder");
    let at = dir.path();
    let ask = || crate::measure::model_trial::case::folder_of(at, Path::new("/checkout"), "x");
    assert_eq!(ask(), Ok(None));
    std::fs::create_dir_all(at.join(".settings/project")).unwrap();
    let list = at.join(".settings/project/measures.toml");
    std::fs::write(&list, "map-folder = \"sh folder.sh\"\n").unwrap();
    std::fs::write(at.join("folder.sh"), "echo \"$1/$2\"\n").unwrap();
    assert_eq!(ask(), Ok(Some("/checkout/x".to_owned())));
    std::fs::write(at.join("folder.sh"), "echo why >&2; exit 1\n").unwrap();
    assert_eq!(ask(), Err("map-folder x failed: why".to_owned()));
}

// The tooling home's paths.

use super::{path, point, pointer, HOME};
use crate::tempdir::TempDir;

// What stands in `.specify/`, another directory of a tree, is not read.
#[test]
fn a_name_stands_in_the_one_home_whatever_the_old_one_holds() {
    let d = TempDir::new("tooling-path");
    std::fs::create_dir_all(d.join(".specify")).unwrap();
    std::fs::write(d.join(".specify/x.lock"), "").unwrap();
    assert_eq!(path(&d, "x.lock"), d.join(".tooling/x.lock"));
}

#[test]
fn the_pointer_is_written_in_the_home_and_nowhere_else() {
    let d = TempDir::new("tooling-pointer");
    // a tree with no home, then the same tree again
    for text in ["a", "b"] {
        point(&d, text).unwrap();
        assert_eq!(std::fs::read_to_string(pointer(&d)).unwrap(), text);
    }
    assert_eq!(std::fs::read_dir(&*d).unwrap().count(), 1);
}

#[test]
fn a_pointer_that_cannot_be_written_is_an_error() {
    let d = TempDir::new("tooling-pointer-file");
    std::fs::write(d.join(HOME), "a file").unwrap();
    assert!(point(&d, "x").is_err());
    let d = TempDir::new("tooling-pointer-dir");
    std::fs::create_dir_all(pointer(&d)).unwrap();
    assert!(point(&d, "x").is_err());
}

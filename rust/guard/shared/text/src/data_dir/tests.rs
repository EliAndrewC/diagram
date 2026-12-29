// Tests of `data_dir.rs`: a path of the data folder has two names, and any other path one. The folder is made up, `ledgers`, before
// `old/books`; what a caller asks is tried on the folder this project names.

use super::{both, dir, dirs, named, named_lines, named_of, other, other_of, path, Dirs};

const DIRS: Dirs = ("ledgers", "old/books");

// Catches a folder that only opens as the name does (`old/bookshop`) taken for the folder.
#[test]
fn a_path_of_the_folder_has_another_name_either_way() {
    let at = |p: &str| other_of(p, DIRS).unwrap_or_default();
    assert_eq!(at("old/books/a/b.json"), "ledgers/a/b.json");
    assert_eq!(at("ledgers/a/b.json"), "old/books/a/b.json");
    assert_eq!(at("old/books"), "ledgers");
    assert_eq!(at("ledgers/"), "old/books/");
    for outside in ["old/bookshop/a", "ledgers-old/a", "old", "x/ledgers/a", ""] {
        assert_eq!(other_of(outside, DIRS), None, "{outside}");
    }
}

// Catches a path of an old revision left by its old name, and one named as today changed.
#[test]
fn a_file_is_named_as_it_is_today() {
    let at = |p: &str| named_of(p, DIRS);
    assert_eq!(at("old/books/a.md").as_deref(), Some("ledgers/a.md"));
    let quoted = at("\"old/books/\\303.md\"");
    assert_eq!(quoted.as_deref(), Some("\"ledgers/\\303.md\""));
    for same in ["ledgers/a.md", "docs/a.html", "\"x\"", ""] {
        assert_eq!(at(same), None, "{same}");
        assert_eq!(named(same), same);
    }
}

// Catches a caller's answer that does not follow the project's own settings.
#[test]
fn the_folder_is_the_one_the_project_names() {
    karo_project::testkit::shop();
    let (now, before) = dirs().unwrap();
    assert_eq!(dir(), Some(now));
    assert_eq!(path("a.md"), format!("{now}/a.md"));
    assert_eq!(path(""), format!("{now}/"));
    assert!(std::ptr::eq(path("a.md"), path("a.md")));
    let (new, old) = (format!("{now}/x/"), format!("{before}/x/"));
    assert_eq!(other(&new).as_ref(), Some(&old));
    assert_eq!(both(&["docs/", &new]), ["docs/", &new, &old]);
    let listing = format!("{before}/a\nrust/b");
    assert_eq!(named_lines(&listing), format!("{now}/a\nrust/b\n"));
}

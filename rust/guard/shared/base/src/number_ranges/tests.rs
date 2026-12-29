use std::path::Path;

use super::{folder, home, is_folder, is_split, listed, misplaced, name_of, new_file, place};
use karo_os::tempdir::TempDir;

// Catches a range whose edges fall in the wrong folder, and a name taken for a folder that no number gives.
#[test]
fn a_number_is_filed_in_the_folder_of_its_ten_thousand() {
    for (number, want) in [
        (10, "00000"),
        (9_999, "00000"),
        (10_000, "10000"),
        (40_210, "40000"),
        (120_000, "120000"),
    ] {
        assert_eq!(folder(number), want);
        assert!(is_folder(want));
    }
    for other in ["", "0000", "10010", "000000", "010-works-cited", "+10000"] {
        assert!(!is_folder(other), "{other}");
    }
    let d = Path::new("d");
    assert_eq!(place(d, "20700-a-b.json"), d.join("20000/20700-a-b.json"));
    assert_eq!(place(d, "README.md"), d.join("README.md"));
    assert_eq!(place(d, "x-y.md"), d.join("x-y.md"));
}

// Catches a reader that misses either place, or that takes a number folder for one of the directory's own entries.
#[test]
fn a_listing_reads_the_folders_and_the_files_beside_them() {
    let d = TempDir::new("number-ranges");
    for rel in [
        "0010-a.html",
        "00000/0020-b.html",
        "10000/10010-c.html",
        "other/0030-d.html",
    ] {
        let at = d.join(rel);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, "").unwrap();
    }
    let mut names: Vec<String> = listed(&d).iter().map(|p| name_of(p)).collect();
    names.sort();
    assert_eq!(
        names,
        ["0010-a.html", "0020-b.html", "10010-c.html", "other"]
    );
    assert!(listed(&d.join("gone")).is_empty());
    // a new file follows the directory: split or not yet
    assert!(is_split(&d));
    assert_eq!(new_file(&d, "20700-e.html"), d.join("20000/20700-e.html"));
    let flat = d.join("other");
    assert!(!is_split(&flat));
    assert_eq!(new_file(&flat, "20700-e.html"), flat.join("20700-e.html"));
}

// Catches a file of one range filed in another's folder going unseen, and one lying directly in the directory being refused.
#[test]
fn a_files_home_and_a_file_in_another_ranges_folder() {
    for file in ["d/0010-a.html", "d/00000/0010-a.html"] {
        assert_eq!(home(Path::new(file)), Some(Path::new("d")));
        assert!(!misplaced(Path::new(file)));
    }
    assert!(misplaced(Path::new("d/10000/0010-a.html")));
    assert_eq!(home(Path::new("/")), None);
    assert_eq!(name_of(Path::new("/")), "");
}

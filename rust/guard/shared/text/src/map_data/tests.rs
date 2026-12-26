// Tests of `map_data.rs`: a path of the map data's folder has two names, and any other path one.

use super::{both, named, named_lines, other, DIR};

// Catches a folder that only opens as the name does (`l7r/diagrams`) taken for the folder.
#[test]
fn a_path_of_the_folder_has_another_name_either_way() {
    let at = |p: &str| other(p).unwrap_or_default();
    assert_eq!(
        at("l7r/diagram/buildings/types.json"),
        "map-data/buildings/types.json"
    );
    assert_eq!(
        at("map-data/buildings/types.json"),
        "l7r/diagram/buildings/types.json"
    );
    assert_eq!(
        (at("l7r/diagram"), at("map-data/")),
        ("map-data".to_owned(), "l7r/diagram/".to_owned())
    );
    for outside in [
        "l7r/diagrams/a",
        "map-data-old/a",
        "l7r",
        "pool/map-data/a",
        "",
    ] {
        assert_eq!(other(outside), None, "{outside}");
    }
}

// Catches a path of an old revision left by its old name, and one the code already names changed.
#[test]
fn a_file_is_named_as_the_code_names_it() {
    assert_eq!(named("l7r/diagram/a.md"), "map-data/a.md");
    assert_eq!(named("\"l7r/diagram/\\303.md\""), "\"map-data/\\303.md\"");
    for same in ["map-data/a.md", "research/a.html", "\"x\"", ""] {
        assert_eq!(named(same), same);
    }
    assert_eq!(named_lines("l7r/diagram/a\nrust/b"), "map-data/a\nrust/b\n");
}

// Catches the macro's folder and the constant's parting.
#[test]
fn a_path_in_the_folder_opens_with_it() {
    assert_eq!(crate::map_data_path!("a.md"), format!("{DIR}/a.md"));
    assert_eq!(crate::map_data_path!(""), format!("{DIR}/"));
}

#[test]
fn git_is_asked_for_both_names() {
    assert_eq!(
        both(&["research/", "map-data/x/"]),
        ["research/", "map-data/x/", "l7r/diagram/x/"]
    );
}

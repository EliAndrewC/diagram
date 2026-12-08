//! Every unit in scope in the Python's order: the Rust's, then the procedure sections; a `.py` file is read no more (feature 449 T158).

use super::all_units;
use crate::claims::tests::fixture;
use crate::record::testkit::put;

#[test]
fn the_units_are_the_rust_then_the_sections_and_a_python_file_is_not_read() {
    let root = fixture("claims-scope");
    put(
        &root,
        "l7r/diagram/m.py",
        "\"\"\"Research: m - NONE\"\"\"\n",
    );
    let got: Vec<String> = all_units(&root, true)
        .unwrap()
        .iter()
        .map(|(u, _)| u.uid())
        .collect();
    assert!(got[0].starts_with("rust/phases/src/lib.rs::"));
    assert!(got
        .last()
        .unwrap()
        .starts_with("docs/guidance/maps/buildings.md::"));
    assert!(!got.iter().any(|u| u.starts_with("l7r/")));
    std::fs::remove_file(root.join("docs/guidance/maps/buildings.md")).unwrap();
    assert!(!all_units(&root, false)
        .unwrap()
        .iter()
        .any(|(u, _)| u.path.starts_with("docs/")));
    std::fs::write(root.join("docs/guidance/maps/buildings.md"), [0xff_u8]).unwrap();
    assert!(all_units(&root, true).is_err());
}

/// 484 T36: a procedure document split into a head and parts is read whole under its own path - the same units, keys, line numbers
/// and fingerprints as before the split, so no claim is rekeyed or owed again - and a section's text is shown from the whole too.
#[test]
fn a_split_procedure_document_is_read_whole_under_its_own_path() {
    let root = fixture("claims-scope-split");
    let docs = |root: &std::path::Path| -> Vec<(String, usize, String)> {
        all_units(root, false)
            .unwrap()
            .into_iter()
            .filter(|(u, _)| u.path.starts_with("docs/"))
            .map(|(u, _)| (u.uid(), u.lineno, u.core))
            .collect()
    };
    let whole = docs(&root);
    crate::claims::tests::split_buildings(&root);
    assert_eq!(docs(&root), whole);
    let (unit, _) = all_units(&root, false)
        .unwrap()
        .into_iter()
        .find(|(u, _)| u.qualname == "Walls")
        .unwrap();
    let (first, src) = crate::claims::index::source_span(&root, &unit)
        .unwrap()
        .unwrap();
    assert_eq!((first, src.lines().next()), (3, Some("## Walls")));
}

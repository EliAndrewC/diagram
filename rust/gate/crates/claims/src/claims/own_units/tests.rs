// The units of some files alone are the ones the whole walk gives for them.

use std::collections::BTreeSet;
use std::path::Path;

use crate::claims::scope::all_units;
use crate::claims::tests::fixture_with;
use crate::claims::units::{Pair, SOURCE_READS, TOKENIZED};
use karo_gate_core::ci::fixtures::put;

use super::units_in;

const COURSE: &str = "rust/phases/src/course.rs";
const DOC: &str = "map-data/buildings/drawing.md";

// A file reading constants every way one is named: its own, by a `use`, by a path, a type's, and one two files define.
fn tree(root: &Path) {
    put(
        root,
        COURSE,
        "// Research: course - NONE\n\nuse crate::sizes::WIDE;\n\nconst OWN: u32 = 1;\n\npub fn far() -> u32 { WIDE + OWN }\n\npub fn by_path() -> u32 { crate::sizes::TALL + Bank::SLOPE + crate::other::TWICE }\n",
    );
    put(
        root,
        "rust/phases/src/sizes.rs",
        "// Research: sizes - NONE\n\npub const WIDE: u32 = 2;\npub static TALL: u32 = 3;\npub const TWICE: u32 = 4;\n",
    );
    put(
        root,
        "rust/phases/src/other.rs",
        "// Research: other - NONE\n\npub const TWICE: u32 = 5;\nimpl Bank {\n    pub const SLOPE: u32 = 6;\n}\n",
    );
    put(root, "rust/phases/src/plain.rs", "pub fn plain() {}\n");
    put(root, "rust/loose.rs", "pub fn loose() {}\n");
    put(root, "rust/notes.md", "no source\n");
}

// The whole walk's units of `files`.
fn whole(root: &Path, files: &BTreeSet<String>) -> Vec<Pair> {
    let mut all = all_units(root, true).unwrap();
    all.retain(|(u, _)| files.contains(&u.path));
    all
}

fn same(root: &Path, files: &[&str]) -> usize {
    let files: BTreeSet<String> = files.iter().map(|f| (*f).to_owned()).collect();
    let got = units_in(root, &files).unwrap();
    assert_eq!(got, whole(root, &files));
    got.len()
}

// Would fail were a file that defines a constant left out: the unit's core would hold no value of it.
#[test]
fn a_file_s_units_are_the_whole_walk_s_with_every_constant_they_read() {
    let root = fixture_with("claims-own-units", &tree);
    assert_eq!(same(&root, &[COURSE]), 3);
    let one = units_in(&root, &BTreeSet::from([COURSE.to_owned()])).unwrap();
    let reads = |q: &str| {
        let unit = one.iter().find(|(u, _)| u.qualname == q).unwrap();
        !unit.0.reads.is_empty()
    };
    assert!(reads("far") && reads("by_path"));
    assert!(same(&root, &[COURSE, "rust/phases/src/lib.rs", DOC]) > 5);
    assert_eq!(same(&root, &["rust/loose.rs"]), 1);
    // a file the walk leaves out, and one that is not there
    assert_eq!(
        same(&root, &["rust/gate/src/lib.rs", "rust/phases/src/gone.rs"]),
        0
    );
}

// A crate with a `\r` in one file has its table built from the files as they stand; its units are still the whole walk's.
#[test]
fn a_crate_with_a_carriage_return_gives_the_whole_walk_s_units() {
    let root = fixture_with("claims-own-units-cr", &|root| {
        tree(root);
        put(root, "rust/phases/src/crlf.rs", "pub fn crlf() {}\r\n");
    });
    assert_eq!(same(&root, &[COURSE]), 3);
}

// The other crates' files are not read, and a file of the crate that defines no name the units read is not tokenized.
#[test]
fn only_the_files_crate_is_read_and_only_their_units_are_fingerprinted() {
    let root = fixture_with("claims-own-units-reads", &|root| {
        tree(root);
        put(
            root,
            "rust/building_maps/src/lib.rs",
            "pub fn far_off() {}\n",
        );
    });
    SOURCE_READS.with(|n| n.set(0));
    TOKENIZED.with(|n| n.set(0));
    let _ = units_in(&root, &BTreeSet::from([COURSE.to_owned()])).unwrap();
    // `lib.rs` of the fixture and the four files of `tree` in the crate
    assert_eq!(SOURCE_READS.with(std::cell::Cell::get), 5);
    // the three units of the file, and the values of `WIDE`, `OWN`, `TALL` and `SLOPE`: `TWICE` is read by a path that settles it too
    assert_eq!(TOKENIZED.with(std::cell::Cell::get), 3 + 5);
}

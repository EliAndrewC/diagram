// The claims that a change's files still owe, as the gate reads them, and the claims that a check in flight is judging.

use std::path::Path;

use crate::claims::bundle::read_pages;
use crate::claims::index::{current, load_map, owed, INDEX, QUESTIONS, STORE};
use crate::claims::tests::{fixture, fixture_with, record_all};
use crate::claims::units::{SOURCE_READS, TOKENIZED};
use karo_gate_core::ci::fixtures::put;

use super::{in_flight_keys, owed_in, unit_file, unit_of, Owed};

const LIB: &str = "rust/phases/src/lib.rs";
const PAGE: &str = "research/questions/0001-gap.html";
const REACH: &str = "rust/phases/src/lib.rs::reach#reach";

fn files(of: &[&str]) -> Vec<String> {
    of.iter().map(|f| (*f).to_owned()).collect()
}

fn keys(root: &Path, of: &[&str]) -> Vec<String> {
    owed_in(root, &files(of))
        .unwrap()
        .into_iter()
        .map(|o| o.key)
        .collect()
}

// What the gate's whole reading, over every claim of the tree, names for `of`.
fn whole(root: &Path, of: &[String]) -> Vec<Owed> {
    let qdir = root.join(QUESTIONS);
    let cur = current(root, &qdir).unwrap();
    let index = load_map(&root.join(INDEX)).unwrap();
    let store = load_map(&root.join(STORE)).unwrap();
    let mut out = Vec::new();
    for (key, why) in owed(&cur, &index, Some(&qdir), Some(&store)).unwrap() {
        let pages = read_pages(&cur.get(&key).unwrap().claim, &qdir);
        let bears = |f: &&String| {
            unit_file(f) == unit_of(&key) || pages.iter().any(|p| **f == format!("{QUESTIONS}/{p}"))
        };
        let by: Vec<String> = of.iter().filter(bears).cloned().collect();
        if !by.is_empty() {
            out.push(Owed { key, why, by });
        }
    }
    out
}

// The claims named for `of`, once they are found to be the ones the whole reading names.
fn as_whole(root: &Path, of: &[&str]) -> Vec<Owed> {
    let got = owed_in(root, &files(of)).unwrap();
    assert_eq!(got, whole(root, &files(of)));
    got
}

// A key's unit is what stands before its `::`, or the whole key where it has none.
#[test]
fn a_key_s_unit_is_its_file() {
    assert_eq!(unit_of(REACH), LIB);
    assert_eq!(unit_of("no-unit"), "no-unit");
}

// A claim whose code moved since its row is owed to the change that holds its unit's file and to no other; once recorded, it is not owed.
// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.owing_change_held_out.
#[test]
fn a_claim_whose_code_moved_is_owed_to_the_change_holding_its_file() {
    let root = fixture("claims-owed-in");
    record_all(&root);
    assert!(keys(&root, &[LIB]).is_empty());
    let text = std::fs::read_to_string(root.join(LIB)).unwrap();
    assert!(text.contains("x + GAP + y"));
    put(
        &root,
        LIB,
        &text.replace("x + GAP + y", "x + GAP + y * 1.0"),
    );
    assert_eq!(keys(&root, &[LIB]), vec![REACH.to_owned()]);
    let got = owed_in(&root, &files(&[LIB, "a.txt"])).unwrap();
    assert!(got[0].why.contains("code"), "{got:?}");
    assert_eq!(got[0].by, files(&[LIB]));
    assert!(keys(&root, &["rust/phases/src/other.rs"]).is_empty());
}

// A claim owed because its page moved is owed to the change that edited the page, through that page alone.
// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.owing_change_held_out.
#[test]
fn a_claim_whose_page_moved_is_owed_to_the_change_that_edited_the_page() {
    let root = fixture("claims-owed-in-page");
    record_all(&root);
    let text = std::fs::read_to_string(root.join(PAGE)).unwrap();
    put(&root, PAGE, &text.replace("12 ft", "13 ft"));
    let got = owed_in(&root, &files(&[PAGE])).unwrap();
    let named: Vec<&str> = got.iter().map(|o| o.key.as_str()).collect();
    assert!(named.contains(&REACH), "{got:?}");
    assert!(got.iter().all(|o| o.by == files(&[PAGE])), "{got:?}");
    assert!(keys(&root, &["research/questions/0002-other.drawing.html"]).is_empty());
}

// Nothing is owed where no file lies under a path the claims read, nor in a tree with no engine, where `claims-gate.sh` asks nothing.
#[test]
fn specs_alone_and_a_tree_with_no_engine_owe_nothing() {
    let root = fixture("claims-owed-in-none");
    // no claim is recorded, so every one is owed, and still none is named for these files
    assert!(keys(&root, &["specs/open/features/497-x/tasks.md", "rusty/x.rs"]).is_empty());
    assert!(!keys(&root, &[LIB]).is_empty());
    std::fs::remove_dir_all(root.join("rust/phases")).unwrap();
    assert!(keys(&root, &[LIB]).is_empty());
}

// The checks in flight judge the keys that their bundles name, an impl-drift bundle in `units.json` and a triage in `triage.json`; a live
// bundle that names none in a form that reads covers none.
// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.owing_change_held_out.
#[test]
fn a_check_in_flight_covers_the_claims_its_bundle_names_and_an_unreadable_one_none() {
    let root = fixture("claims-in-flight");
    assert!(in_flight_keys(&root).is_empty());
    let drift = root.join("b-drift");
    put(&drift, "units.json", "{\"a::x#1\": {}}\n");
    crate::claims::flight::mark(&root, &drift).unwrap();
    let triage = root.join("b-triage");
    put(&triage, "triage.json", "{\"units\": {\"b::y#2\": {}}}\n");
    crate::claims::flight::mark(&root, &triage).unwrap();
    let bare = root.join("b-bare");
    put(&bare, "units.json", "[1]\n");
    crate::claims::flight::mark(&root, &bare).unwrap();
    let got: Vec<String> = in_flight_keys(&root).into_iter().collect();
    assert_eq!(got, vec!["a::x#1".to_owned(), "b::y#2".to_owned()]);
}

// A procedure document split into parts is one unit file, its head: a change to a part owes the document's claims, as one to the head does.
// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.owing_change_held_out.
#[test]
fn a_change_to_a_part_of_a_procedure_document_owes_its_claims() {
    let root = fixture("claims-owed-in-part");
    let part = "map-data/buildings/drawing/part-1.md";
    put(
        &root,
        part,
        "# Buildings\n\nPart 1.\n\n## Roofs\n<!-- Research: roofs - CONVENTION -->\n\nTiled.\n",
    );
    let got = owed_in(&root, &files(&[part])).unwrap();
    let height = got.iter().any(|o| o.key.contains("#wall height"));
    assert!(height, "{got:?}");
    assert!(got.iter().all(|o| o.by == files(&[part])), "{got:?}");
}

// The narrow reading names what the whole one names, whatever moved: a constant in another file of the crate, a page reached by a split's
// pointer alone, a page that is gone, a claim new to the index. Would fail were a file or a page that a claim is read from left out.
// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.owing_change_held_out.
#[test]
fn the_reading_of_one_change_names_what_the_whole_reading_names() {
    const COURSE: &str = "rust/phases/src/course.rs";
    const SIZES: &str = "rust/phases/src/sizes.rs";
    const SPLIT: &str = "research/questions/0003-split.html";
    let root = fixture_with("claims-owed-in-whole", &|root| {
        put(root, COURSE, "use crate::sizes::WIDE;\n\n// Research: far - research/questions/0002-other.drawing.html: 40 ft\npub fn far() -> u32 { WIDE }\n");
        put(
            root,
            SIZES,
            "// Research: wide - NONE\npub const WIDE: u32 = 2;\n",
        );
        put(
            root,
            SPLIT,
            "<h2 id=\"split\">Split</h2>\n<p>The ford is 9 ft.</p>\n",
        );
        put(root, "research/questions/0002-other.drawing.html", "<h2 id=\"other\">Other</h2>\n<p>It is 40 ft, drawn.</p>\n<p>See <a class=\"moved\" href=\"0003-split.html\">the ford</a>.</p>\n");
    });
    let every = [
        LIB,
        COURSE,
        SIZES,
        PAGE,
        SPLIT,
        "map-data/buildings/drawing.md",
        "rust/gate/src/lib.rs",
    ];
    // nothing recorded: each claim is new, and is named for its own file and pages alone
    for f in every {
        as_whole(&root, &[f]);
    }
    assert_eq!(as_whole(&root, &[SPLIT]).len(), 1);
    assert!(as_whole(&root, &every).len() > 5);
    record_all(&root);
    assert!(as_whole(&root, &every).is_empty());
    // the constant moves, so its reader does, though the reader's own file does not change
    put(
        &root,
        SIZES,
        "// Research: wide - NONE\npub const WIDE: u32 = 3;\n",
    );
    assert_eq!(as_whole(&root, &[COURSE]).len(), 1);
    assert_eq!(as_whole(&root, &[SIZES]).len(), 1);
    put(
        &root,
        SPLIT,
        "<h2 id=\"split\">Split</h2>\n<p>The ford is 7 ft.</p>\n",
    );
    assert_eq!(as_whole(&root, &[SPLIT]).len(), 1);
    std::fs::remove_file(root.join(PAGE)).unwrap();
    assert!(!as_whole(&root, &[PAGE]).is_empty());
}

// A claim whose unit moved to another file with its code unchanged owes nothing, and one that a file still holds under the same name was
// not moved from there, so it is new. Would fail were the old file's claims not read.
// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.owing_change_held_out.
#[test]
fn a_claim_is_read_as_moved_only_from_a_file_that_holds_it_no_more() {
    const NEW: &str = "rust/phases/src/new.rs";
    const OLD: &str = "rust/phases/src/old.rs";
    let text = "// Research: ford - NONE\npub fn ford() -> u32 { 9 }\n";
    let root = fixture_with("claims-owed-in-moved", &|root| put(root, OLD, text));
    record_all(&root);
    put(&root, NEW, text);
    let copied = as_whole(&root, &[NEW]);
    assert_eq!(copied.len(), 1);
    assert_eq!(copied[0].why, "new");
    std::fs::remove_file(root.join(OLD)).unwrap();
    assert!(as_whole(&root, &[NEW, OLD]).is_empty());
}

// A change of the tooling's code, which no claim sits in, opens no source of the engine and fingerprints nothing.
// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.owing_change_held_out.
#[test]
fn a_change_of_the_tooling_reads_no_source() {
    let root = fixture("claims-owed-in-tooling");
    SOURCE_READS.with(|n| n.set(0));
    TOKENIZED.with(|n| n.set(0));
    assert!(keys(&root, &["rust/gate/src/lib.rs", "rust/phases/Cargo.toml"]).is_empty());
    assert_eq!(SOURCE_READS.with(std::cell::Cell::get), 0);
    assert_eq!(TOKENIZED.with(std::cell::Cell::get), 0);
}

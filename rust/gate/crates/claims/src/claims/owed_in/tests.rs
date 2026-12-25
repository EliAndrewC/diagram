// The claims that a change's files still owe, as the gate reads them, and the claims that a check in flight is judging.

use std::path::Path;

use crate::claims::tests::{fixture, record_all};
use crate::record::testkit::put;

use super::{in_flight_keys, owed_in, unit_of};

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
    assert!(keys(&root, &["specs/497-x/tasks.md", "rusty/x.rs"]).is_empty());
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
